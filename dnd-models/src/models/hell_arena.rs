//! Blood Arena (#239), 3x3. Pieces: base, canopy and two portcullises.
use crate::geom::{linspace, modulo, v};
use crate::kits::infernal::{
    basalt_face, bones, chained_figure, flags, flame, frieze, glyph, hook, horned_mask, iron_chain, lava_plate, maw, outer,
    soul_face, tip, ZG,
};
use crate::kits::underdark::{ball, frustum, inset, lathe, turn};
use crate::kits::village::{add2, arange, bx, chain, cone, cyl, cyl_x, diff, hull_points, minmax, union};
use crate::kits::village_props::skull;
use crate::kits::village_walls::pointed_shape;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// radius of the floor, radius of the arena wall
const RF: f64 = 25.7;
/// arena floor
const FZ: f64 = 3.6;
/// half-size of the stands
const HB: f64 = 35.2;
/// (inner radius, seat height)
const TIERS: [[f64; 2]; 4] = [[29.4, 13.0], [33.4, 17.0], [38.0, 21.0], [43.0, 25.0]];
/// radius of the floor, radius of the arena wall
const RW: f64 = 29.4;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(239);
    let lim = bx(-37.9, 37.9, -37.9, 37.9, 0.0, 200.0);
    let sg = cfg.seg(160);
    let mut m = vec![
        lava_plate(cfg, 37.9, 37.9, &mut rng, 5.6, &cyl(0.0, 0.0, 0.0, 33.0, 9.0, sg)),
        cyl(0.0, 0.0, 0.0, RF, FZ - 0.4, sg),
        cone(0.0, 0.0, FZ - 0.41, RF, RF - 0.4, 0.41, sg),
    ];
    // lava ring: drifting crust plates on the melt
    let mut k = 0.0;
    while k < 356.0 {
        for q in [RF + 1.05, RF + 2.75] {
            let a = k + rng.uniform(0.0, 3.0) + (if q > RF + 2.0 { 3.0 } else { 0.0 });
            let (cx, cy) = (q * a.to_radians().sin(), -q * a.to_radians().cos());
            let t0 = rng.uniform(0.0, 1.0);
            let mut crust: Vec<[f64; 2]> = Vec::new();
            for i in 0..6 {
                let e = rng.uniform(0.75, 1.2);
                let t = i as f64 * PI / 3.0 + t0;
                crust.push([cx + e * t.cos(), cy + e * t.sin()]);
            }
            let z = ZG + rng.uniform(0.35, 0.8);
            m.push(hull_points(
                &[
                    crust.iter().copied().map(|[u_, w]| v(u_, w, ZG - 0.4)).collect::<Vec<_>>(),
                    crust.iter().copied().map(|[u_, w]| v(cx + (u_ - cx) * 0.85, cy + (w - cy) * 0.85, z)).collect::<Vec<_>>(),
                ]
                .concat(),
            ));
        }
        k += 6.2;
    }
    // stands
    let block = |ri: f64, h: f64| &bx(-HB, HB, -HB, HB, 0.0, h) - &cyl(0.0, 0.0, -1.0, ri, h + 2.0, sg);
    for [ri, h] in TIERS {
        m.push(block(ri, h));
    }
    let mut cut: Vec<Manifold> = Vec::new();
    let g = cfg.pick(0.2, 0.32);
    // joints between the seat slabs, a lip shadow under each seat
    for (i, [ri, h]) in TIERS.into_iter().enumerate() {
        let ro = if i < 3 { TIERS[i + 1][0] } else { 54.0 };
        let step = if i < 3 { 9.0 } else { 8.0 };
        for a in arange(2.0, 362.0, step) {
            cut.push(turn(&bx(-g, g, ri + 0.7, ro - 0.5, h - 0.4, h + 2.0), 0.0, 0.0, a + step * 0.5 * modulo(i as f64, 2.0)));
        }
    }
    let mut m = vec![diff(&union(&m), &cut)];
    // blunt ends where a tier runs out in a wedge at an outer face or the stairs
    for [ri, h] in TIERS {
        for (f, y) in [(0, HB), (180, HB), (90, HB), (-90, HB), (0, HB - 4.4)] {
            if ri > y {
                let e = (ri * ri - y * y).sqrt();
                for q in [-1.0, 1.0] {
                    if e < 30.0 {
                        m.push(
                            bx(minmax(q * e, q * (e + 4.0))[0], minmax(q * e, q * (e + 4.0))[1], -y, -y + 1.7, 0.0, h)
                                .rotate(0.0, 0.0, f as f64),
                        );
                    }
                }
            }
        }
    }
    // arena wall: basalt columns, horns leaning in over the lava, trapped faces
    let skip = |a: i64, w: f64| [90, 270].into_iter().any(|b| (((a - b + 180).rem_euclid(360) - 180).abs() as f64) < w);
    let mut col: Vec<Manifold> = Vec::new();
    for a in arange(0.0, 360.0, 5.0) {
        if skip(a as i64, 23.0) {
            continue;
        }
        let h = TIERS[0][1] + rng.uniform(0.1, 1.5);
        let rr = rng.uniform(1.4, 1.75);
        col.push(turn(&cyl(0.0, RW + 0.75 + rng.uniform(-0.25, 0.25), 0.0, rr, h, 6).rotate(0.0, 0.0, 0.0), 0.0, 0.0, a));
        if (modulo(a + 180.0, 360.0) - 180.0).abs() > 27.0 && (a as i64).rem_euclid(10) == 0 {
            col.push(turn(
                &hook(
                    cfg,
                    &[v(0.0, RW + 1.2, h - 0.8), v(0.0, RW + 1.4, h + 3.6), v(0.0, RW - 1.9, h + 5.6)],
                    1.15,
                    tip(cfg),
                    8,
                    12,
                ),
                0.0,
                0.0,
                a,
            ));
        }
    }
    let mut add = [
        col,
        [
            (38, 8.2, 1, 6.0),
            (57, 8.0, 0, -8.0),
            (-38, 8.0, 2, -5.0),
            (-57, 8.4, 0, 8.0),
            (122, 8.2, 1, 5.0),
            (146, 8.0, 0, -8.0),
            (170, 8.6, 2, 5.0),
            (-122, 8.0, 0, -6.0),
            (-146, 8.3, 1, 5.0),
            (-168, 8.0, 0, 9.0),
        ]
        .into_iter()
        .map(|(a, z, kd, tl)| {
            turn(&soul_face(cfg, 0.0, z, kd, cfg.pick(1.0, 1.2), tl).translate(0.0, RW - 0.3, 0.0), 0.0, 0.0, a as f64)
        })
        .collect::<Vec<_>>(),
    ]
    .concat();
    // outer faces: columnar basalt up to the seats behind, crowned with horned merlons
    let prof = [
        vec![bx(-14.7, 14.7, -9.0, 9.0, TIERS[1][1] - 0.3, 99.0), bx(-26.0, 26.0, -9.0, 9.0, TIERS[2][1] - 0.3, 99.0)],
        [-1.0, 1.0]
            .into_iter()
            .map(|q| bx(minmax(q * 25.88, q * 40.0)[0], minmax(q * 25.88, q * 40.0)[1], -9.0, 9.0, 0.0, 99.0))
            .collect::<Vec<_>>(),
    ]
    .concat();
    let r = [-HB, HB, -HB, HB];
    let mut mer: Vec<Manifold> = Vec::new();
    for [u0, u1, z] in [[-25.4, -14.4, 21.0], [14.4, 25.4, 21.0]] {
        let n = (f64::round_ties_even((u1 - u0) / 5.6) as i64).max(1);
        let mut ms = vec![bx(u0, u1, -0.6, 1.5, z - 0.6, z + 2.2)];
        for j in 0..n {
            let u_ = u0 + (u1 - u0) * (j as f64 + 0.5) / n as f64;
            ms.push(union(
                &[-1.0, 1.0]
                    .into_iter()
                    .map(|q| {
                        hook(
                            cfg,
                            &[v(u_ + q * 0.9, 0.5, z + 1.8), v(u_ + q * 2.6, 0.3, z + 3.4), v(u_ + q * 1.2, 0.5, z + 6.8)],
                            1.05,
                            tip(cfg),
                            7,
                            12,
                        )
                    })
                    .collect::<Vec<_>>(),
            ));
        }
        mer.push(union(&ms));
    }
    let mut stair: Vec<Manifold> = Vec::new();
    let (big_n, x0, run) = (11, 6.6, 1.72);
    let rise = (TIERS[2][1] - ZG) / big_n as f64;
    // two stairs climb outward along the front
    for s in [-1.0, 1.0] {
        for i in 0..big_n {
            let (xa, xb) = (x0 + run * i as f64, x0 + run * (i as f64 + 1.0) + (if i < big_n - 1 { 0.0 } else { 0.6 }));
            stair.push(bx(
                minmax(s * xa, s * xb)[0],
                minmax(s * xa, s * xb)[1],
                -HB - 5.0,
                -HB + 4.4,
                ZG + rise * (i as f64 + 1.0),
                60.0,
            ));
        }
    }
    for f in ["front", "back", "left", "right"] {
        let mut cc = prof.clone();
        if matches!(f, "left" | "right") {
            cc.push(bx(-11.4, 11.4, -9.0, 9.0, 0.0, 99.0));
        }
        if f == "front" {
            cc.push(bx(-6.6, 6.6, -9.0, 9.0, 0.0, 99.0));
        }
        if f == "back" {
            cc.push(bx(-13.45, 13.45, -9.0, 9.0, 0.0, 99.0));
        }
        add.push(outer(&basalt_face(cfg, 2.0 * HB, ZG, 25.0, &mut rng, [2.8, 4.4], [6.0, 13.0], [0.15, 0.8], &cc), f, r));
        // the stairs arrive there
        if f != "front" {
            for q in &mer {
                add.push(outer(q, f, r));
            }
        }
        let fs = match f {
            "front" => vec![
                [-20.6, 7.8, 0.0, 1.0, 6.0],
                [20.6, 7.6, 0.0, 1.0, -6.0],
                [-14.0, 5.6, 0.0, 0.75, -8.0],
                [14.0, 5.6, 0.0, 0.75, 8.0],
            ],
            "back" => vec![[-19.6, 9.4, 1.0, 1.0, -4.0], [19.6, 9.8, 2.0, 1.0, 6.0]],
            "left" => vec![[-19.0, 9.4, 1.0, 0.95, 4.0], [18.8, 10.0, 2.0, 1.0, -5.0]],
            "right" => vec![[-19.0, 10.0, 0.0, 1.05, 6.0], [18.6, 9.4, 1.0, 0.95, -4.0]],
            _ => unreachable!(),
        };
        for q in fs.iter().copied() {
            add.push(outer(&soul_face(cfg, q[0], q[1], q[2] as i64, q[3], q[4]), f, r));
        }
    }
    let mut m = vec![diff(
        &union(&[m, add].concat()),
        &[stair, vec![pointed_shape(cfg, 0.0, ZG + 0.6, 10.2, 14.2, -HB - 5.0, -HB + 2.2, 0.0, None)]].concat(),
    )];
    // stringers
    for s in [-1.0, 1.0] {
        for i in 0..big_n {
            m.push(bx(
                minmax(s * (x0 + run * i as f64 - 0.01), s * (x0 + run * (i as f64 + 1.0)).min(26.0))[0],
                minmax(s * (x0 + run * i as f64 - 0.01), s * (x0 + run * (i as f64 + 1.0)).min(26.0))[1],
                -HB - 0.8,
                -HB + 0.6,
                ZG + rise * (i as f64 + 1.0) - 2.6,
                ZG + rise * (i as f64 + 1.0),
            ));
        }
    }
    // stair dress: rail horns, inner parapet; the gate of the front wall with the devil's head
    let mut dr: Vec<Manifold> = Vec::new();
    for s in [-1.0, 1.0] {
        for i in (1..big_n).step_by(2) {
            let z = ZG + rise * (i as f64 + 1.0);
            dr.push(hook(
                cfg,
                &[
                    v(s * (x0 + run * (i as f64 + 0.5)), -HB + 0.7, z - 0.4),
                    v(s * (x0 + run * (i as f64 + 0.5)), -HB - 0.3, z + 3.0),
                    v(s * (x0 + run * (i as f64 + 0.2)), -HB + 0.6, z + 5.6),
                ],
                1.05,
                tip(cfg),
                7,
                12,
            ));
        }
    }
    dr.extend([horned_mask(cfg, 1.12).translate(0.0, -HB + 2.0, 9.0), bx(-6.4, 6.4, -HB - 0.7, -HB + 1.4, 16.6, 19.4)]);
    for (k, u_) in [-3.6, 0.0, 3.6].into_iter().enumerate() {
        dr.push(glyph(cfg, k, 2.4, 2.0, -HB - 1.3, -HB, Some(cfg.pick(0.7, 0.95))).translate(u_, 0.0, 17.0));
    }
    for u_ in [-4.6, -1.6, 1.6, 4.6] {
        dr.push(hook(
            cfg,
            &[v(u_, -HB + 0.4, 18.8), v(u_ * 1.3, -HB, 21.4), v(u_ * 0.95, -HB + 0.4, 24.0)],
            1.1,
            tip(cfg),
            7,
            12,
        ));
    }
    // corner pylons with fire bowls
    let pc = 30.6;
    for i in [-1, 1] {
        for j in [-1.0, 1.0] {
            let (x, y) = (i as f64 * pc, j * pc);
            let sq = |a: f64| [x - a, x + a, y - a, y + a];
            dr.extend([
                bx(sq(4.7)[0], sq(4.7)[1], sq(4.7)[2], sq(4.7)[3], 0.5, 26.6),
                frustum(&sq(4.6), 20.4, &sq(5.2), 21.6),
                bx(sq(5.2)[0], sq(5.2)[1], sq(5.2)[2], sq(5.2)[3], 21.59, 23.0),
                frustum(&sq(4.7), 26.59, &sq(2.9), 29.0),
                frustum(&sq(2.9), 28.9, &sq(2.4), 39.0),
                frustum(&sq(2.4), 38.9, &sq(3.9), 40.6),
                frustum(&sq(3.9), 40.59, &sq(3.9), 42.0),
            ]);
            dr.push(flame(cfg, x, y, 41.6, 9.0, 3.0, &mut rng, 6));
            for a in [-1, 1] {
                for b in [-1, 1] {
                    dr.push(hook(
                        cfg,
                        &[
                            v(x + a as f64 * 3.4, y + b as f64 * 3.4, 41.4),
                            v(x + a as f64 * 5.4, y + b as f64 * 5.4, 43.4),
                            v(x + a as f64 * 3.6, y + b as f64 * 3.6, 48.0),
                        ],
                        1.15,
                        tip(cfg),
                        8,
                        12,
                    ));
                }
            }
            for q in 0..4 {
                dr.push(
                    turn(
                        &glyph(cfg, (q as f64 + 2.0 * i as f64 + j + 4.0) as usize, 3.0, 6.2, -0.7, 0.4, None)
                            .translate(0.0, -2.55, 30.6),
                        0.0,
                        0.0,
                        90.0 * q as f64,
                    )
                    .translate(x, y, 0.0),
                );
            }
            for (f, _) in [(if j < 0.0 { 0 } else { 180 }, 1.0), (if i > 0 { 90 } else { -90 }, 1.0)] {
                dr.push(
                    turn(
                        &(&({
                            let q = cfg.choose([0.82, 0.74, 0.86], [0.92, 0.78, 1.0]);
                            chained_soul(cfg, &mut rng).scale(q[0], q[1], q[2])
                        })
                        .translate(0.0, cfg.pick(-4.6, -4.25), 6.4)
                            + &bx(-3.8, 3.8, -6.2, -4.0, 4.6, 6.5)),
                        0.0,
                        0.0,
                        f as f64,
                    )
                    .translate(x, y, 0.0),
                );
            }
        }
    }
    // beast gates left and right, the lord's box at the back
    let [gs, gd, gc] = beast_gate(cfg, &mut rng);
    let (bs, bd, posts, zp) = lord_box(cfg, &mut rng);
    let solid = diff(
        &union(
            &[m, dr, {
                let mut list = Vec::new();
                for a in [90, -90] {
                    for q in &gs {
                        list.push(q.rotate(0.0, 0.0, a as f64));
                    }
                }
                list
            }]
            .concat(),
        ),
        &[
            vec![pointed_shape(cfg, 0.0, ZG, 9.0, 17.0, HB - 1.6, HB + 9.0, 0.0, None)],
            [90, -90].into_iter().map(|a| union(&gc).rotate(0.0, 0.0, a as f64)).collect::<Vec<_>>(),
        ]
        .concat(),
    );
    let dress = {
        let mut list = Vec::new();
        for a in [90, -90] {
            for q in &gd {
                list.push(q.rotate(0.0, 0.0, a as f64));
            }
        }
        list
    };
    let slot =
        union(&[90, -90].into_iter().map(|a| bx(-8.7, 8.7, 30.8, 33.1, FZ, 99.0).rotate(0.0, 0.0, a as f64)).collect::<Vec<_>>());
    let dress = diff(&union(&dress), &[slot]);
    // floor: the great circle of the pit, claw marks, relics of the last bout, a chain ring
    let fc = vec![sigil(cfg, FZ)];
    let solid = diff(&solid, &[&union(&fc) ^ &cyl(0.0, 0.0, 0.0, RF - 1.0, 99.0, sg)]);
    // all of it near the front and back rim, clear of two 25 mm bases side by side on the x axis
    let mut rl = vec![bones(cfg, -7.4, 18.6, &mut rng, FZ - 0.1), bones(cfg, 2.6, -18.8, &mut rng, FZ - 0.1)];
    rl.extend([
        cyl(0.0, 15.4, FZ - 0.5, 2.5, 1.1, 8),
        &cyl(0.0, 15.4, FZ + 0.3, 1.9, 1.3, 32) - &cyl(0.0, 15.4, FZ, 0.95, 3.0, 24),
    ]);
    rl.extend([
        iron_chain(cfg, v(1.5, 16.0, FZ + 0.9), v(10.6, 19.0, FZ + 0.55), 0.0, None),
        &cyl(11.8, 19.5, FZ - 0.2, 1.7, 1.3, 20) - &cyl(11.8, 19.5, FZ + 0.4, cfg.pick(0.85, 0.7), 3.0, 16),
    ]);
    let sw = vec![
        hull_points(
            &[
                {
                    let mut list = Vec::new();
                    for b in [-0.95, 0.95] {
                        for q in [0.0, 6.4] {
                            for z in [-0.2, 0.75] {
                                list.push(v(q, b, z));
                            }
                        }
                    }
                    list
                },
                vec![v(8.4, 0.0, -0.2), v(8.4, 0.0, 0.6)],
            ]
            .concat(),
        ),
        bx(-0.8, 0.2, -2.3, 2.3, -0.2, 1.15),
        cyl_x(0.0, 0.45, 0.7, -3.2, 0.0, 12),
        ball(cfg, -3.4, 0.0, 0.45, 1.0, [1.0, 1.0, 1.0], 12),
    ];
    rl.push(union(&sw).rotate(0.0, 0.0, 200.0).translate(-10.0, -15.4, FZ));
    rl.push(
        &(&cyl(11.6, -18.0, FZ - 0.2, 3.3, 1.1, 40) + &ball(cfg, 11.6, -18.0, FZ + 0.7, 1.3, [1.0, 1.0, 0.7], 16))
            - &bx(12.6, 16.0, -17.6, -14.0, 0.0, 9.0),
    );
    let base = &union(&[vec![solid, dress], bs, bd, rl].concat()) ^ &lim;
    let gate = portcullis(cfg);
    Ok(Built {
        pieces: vec![
            ("base", base),
            ("canopy", canopy(cfg, &posts, zp)),
            ("portcullis_left", gate.rotate(0.0, 0.0, 90.0)),
            ("portcullis_right", gate.rotate(0.0, 0.0, -90.0)),
        ],
        info: Vec::new(),
    })
}

fn chained_soul(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut m = chained_figure(cfg, rng.integers(0, 4));
    // a core in the waist chain: its links are too thin once scaled down
    if cfg.pick(0.0, 1.0) != 0.0 {
        m = &m
            + &chain(
                &(0..7)
                    .map(|i| {
                        v(
                            -3.6 + 1.2 * i as f64,
                            -1.7 - 0.75 * (PI * i as f64 / 6.0).sin(),
                            5.0 - 0.5 * (PI * i as f64 / 6.0).sin(),
                        )
                    })
                    .collect::<Vec<_>>(),
                &[0.95],
                12,
            );
    }
    m
}

/// Gatehouse on the +y side: a fanged mouth to the arena and one to the outside, a slot for the loose portcullis (open at the
/// top) and a bridge over the lava. Returns (solids, dress, cutters); foot at the arena floor.
fn beast_gate(cfg: &Cfg, rng: &mut Rng) -> [Vec<Manifold>; 3] {
    let (y0, y1, w, h, x) = (28.2, 35.8, 14.0, 32.0, 11.6);
    let zt = FZ + 38.0;
    let dz = FZ - ZG;
    let s = vec![
        bx(-x, x, y0, y1, 0.0, zt),
        hull_points(&{
            let mut list = Vec::new();
            for q in [-1.0, 1.0] {
                for [a, b, z] in [
                    [x + 0.0, y0 - 0.0, zt - 1.6],
                    [x + 1.3, y0 - 1.3, zt],
                    [x + 1.3, y0 - 1.3, zt + 1.6],
                    [x, y1, zt - 1.6],
                    [x + 1.3, y1 + 1.3, zt],
                    [x + 1.3, y1 + 1.3, zt + 1.6],
                ] {
                    list.push(v(q * a, b, z));
                }
            }
            list
        }),
    ];
    let [a, _] = maw(cfg, w, h, 3.0, 0.6, 3.6, true, 0.0);
    let mut d_ = vec![a.translate(0.0, y0, dz), a.rotate(0.0, 0.0, 180.0).translate(0.0, y1, dz)];
    let cut = vec![pointed_shape(cfg, 0.0, FZ, w, h, y0 - 9.0, y1 + 9.0, 0.0, None), bx(-8.7, 8.7, 30.8, 33.1, FZ, zt + 9.0)];
    let br = vec![bx(-7.6, 7.6, 24.6, 37.9, 0.0, FZ)];
    let br = [
        vec![diff(
            &union(&br),
            &arange(26.0, 37.0, 2.2)
                .into_iter()
                .map(|b| bx(-6.4, 6.4, b - 0.2, b + 0.2, FZ - 0.35, FZ + 1.0))
                .collect::<Vec<_>>(),
        )],
        {
            let mut list = Vec::new();
            for q in [-1.0, 1.0] {
                for b in arange(25.6, 28.0, 1.8) {
                    list.push(ball(cfg, q * 7.0, b, FZ, 0.65, [1.0, 1.0, 1.0], 10));
                }
            }
            list
        },
    ]
    .concat();
    // flanking talons, crown of horns
    for q in [-1.0, 1.0] {
        d_.push(hook(
            cfg,
            &[
                v(q * (x - 0.6), y0 - 0.4, 0.8),
                v(q * (x + 0.4), y0 - 2.2, 16.0),
                v(q * (x - 1.4), y0 - 0.2, 30.0),
                v(q * (x - 0.2), y0 - 1.6, 37.0),
            ],
            1.7,
            tip(cfg),
            14,
            12,
        ));
        for yy in [y0 + 0.6, y1 - 0.6] {
            d_.push(hook(
                cfg,
                &[v(q * x, yy, zt + 0.8), v(q * (x + 2.0), yy, zt + 5.0), v(q * (x - 1.6), yy, zt + 10.5)],
                1.75,
                tip(cfg),
                10,
                14,
            ));
        }
    }
    for u_ in [-7.6, -3.8, 0.0, 3.8, 7.6] {
        for [yy, b] in [[y0 + 0.4, -0.9], [y1 - 0.4, 0.9]] {
            d_.push(hook(
                cfg,
                &[v(u_, yy, zt + 1.0), v(u_, yy + b, zt + 3.6), v(u_, yy - b * 0.4, zt + 6.4)],
                1.2,
                tip(cfg),
                7,
                12,
            ));
        }
    }
    // sides of the gatehouse
    for q in [-1.0, 1.0] {
        d_.push(turn(&soul_face(cfg, 0.0, 29.0, 0, cfg.pick(0.95, 1.1), 0.0), 0.0, 0.0, 90.0 * q).translate(
            q * x,
            (y0 + y1) / 2.0 + 0.4,
            0.0,
        ));
        d_.push(
            turn(
                &basalt_face(cfg, y1 - y0 - 0.6, 14.0, zt - 2.0, rng, [2.8, 4.4], [6.0, 13.0], [0.15, 0.8], &[]),
                0.0,
                0.0,
                90.0 * q,
            )
            .translate(q * x, (y0 + y1) / 2.0, 0.0),
        );
    }
    [[s, br].concat(), d_, cut]
}

/// The lord's box over the back of the arena wall. Returns (solids, dress, post positions, height of the posts).
fn lord_box(cfg: &Cfg, rng: &mut Rng) -> (Vec<Manifold>, Vec<Manifold>, Vec<[f64; 2]>, f64) {
    let (zb, zp, x) = (23.0, 51.0, 13.4);
    let (yf, yb) = (25.6, HB);
    let mut s = vec![
        bx(-x, x, RW - 0.4, yb, 0.0, zb),
        hull_points(&{
            let mut list = Vec::new();
            for q in [-1.0, 1.0] {
                for [b, z] in [[RW, 17.2], [RW, zb], [yf, 20.8], [yf, zb]] {
                    list.push(v(q * x, b, z));
                }
            }
            list
        }),
    ];
    s.extend([bx(-x, x, yf, yf + 1.5, zb - 0.1, zb + 4.4), bx(-x, x, yf - 0.5, yf + 1.9, zb + 4.2, zb + 5.6)]);
    for q in [-1.0, 1.0] {
        s.push(bx(minmax(q * (x - 1.5), q * x)[0], minmax(q * (x - 1.5), q * x)[1], yf, yb, zb - 0.1, zb + 4.4));
    }
    for q in [-1.0, 1.0] {
        s.push(bx(minmax(q * (x - 1.9), q * (x + 0.4))[0], minmax(q * (x - 1.9), q * (x + 0.4))[1], yf, yb, zb + 4.2, zb + 5.6));
    }
    let mut s = vec![diff(&union(&s), &[flags(cfg, -x + 2.0, x - 2.0, yf + 2.0, yb - 0.6, zb, rng, 4.4, 0x39d)])];
    let mut d_: Vec<Manifold> = Vec::new();
    // front of the parapet: devil mask, marks and fangs; the banner of the house below
    d_.push(horned_mask(cfg, 1.0).translate(0.0, yf + 0.2, zb + 1.6));
    for (k, u_) in [-10.4, -6.9, 6.9, 10.4].into_iter().enumerate() {
        d_.push(glyph(cfg, k, 2.9, 3.2, -0.65, 0.3, None).translate(u_, yf, zb + 0.6));
    }
    let ban = hull_points(&{
        let mut list = Vec::new();
        for q in [-1.0, 1.0] {
            for [a, z] in [[3.6, 17.6], [3.6, 9.0], [0.3, 5.6]] {
                for b in [RW - 2.0, RW + 0.8] {
                    list.push(v(q * a, b, z));
                }
            }
        }
        list
    });
    d_.extend([
        ban,
        glyph(cfg, 4, 4.6, 6.2, RW - 2.75, RW - 1.5, Some(cfg.pick(0.9, 1.2))).translate(0.0, 0.0, 9.4),
        cyl_x(RW - 1.4, 17.6, 1.1, -5.0, 5.0, 16),
    ]);
    // throne
    let y = 31.6;
    let mut th = vec![
        bx(-3.6, 3.6, y - 2.8, yb - 0.4, zb - 0.1, zb + 1.2),
        bx(-2.7, 2.7, y - 1.8, yb - 0.6, zb, zb + 5.6),
        hull_points(&{
            let mut list = Vec::new();
            for q in [-1.0, 1.0] {
                for b in [y + 1.4, yb - 0.6] {
                    for [a, z] in [[2.7, zb], [3.2, zb + 13.0], [1.0, zb + 18.0]] {
                        list.push(v(q * a, b, z));
                    }
                }
            }
            list
        }),
    ];
    for q in [-1.0, 1.0] {
        th.push(bx(minmax(q * 2.2, q * 3.5)[0], minmax(q * 2.2, q * 3.5)[1], y - 2.0, yb - 0.7, zb, zb + 8.2));
    }
    for q in [-1.0, 1.0] {
        th.push(ball(cfg, q * 2.9, y - 2.0, zb + 8.0, 1.05, [1.0, 1.0, 1.0], 14));
    }
    for q in [-1.0, 1.0] {
        th.push(hook(
            cfg,
            &[v(q * 2.6, y + 2.0, zb + 13.6), v(q * 6.6, y + 1.6, zb + 14.4), v(q * 5.4, y + 1.8, zb + 20.6)],
            1.25,
            tip(cfg),
            9,
            12,
        ));
    }
    th.extend([
        skull(cfg, 0.0, y + 1.0, zb + 14.4, 3.4, 0.0),
        glyph(cfg, 2, 3.0, 4.2, y + 0.85, y + 1.6, None).translate(0.0, 0.0, zb + 7.4),
    ]);
    d_.extend(th);
    let posts = {
        let mut list = Vec::new();
        for q in [-1.0, 1.0] {
            for b in [yf + 1.5, yb - 1.7] {
                list.push([q * (x - 1.4), b]);
            }
        }
        list
    };
    for [px, py] in posts.iter().copied() {
        d_.extend([
            lathe(
                cfg,
                &[
                    [0.0, 0.0],
                    [2.1, 0.0],
                    [2.1, 1.2],
                    [1.35, 2.4],
                    [1.35, zp - zb - 8.0],
                    [2.1, zp - zb - 7.1],
                    [2.1, zp - zb - 5.8],
                    [0.0, zp - zb - 5.8],
                ],
                px,
                py,
                zb + 5.4,
                20,
            ),
            cyl(px, py, zp - 0.5, 1.0, 2.4, 20),
        ]);
        for f in linspace(0.0, 1.0, 26) {
            d_.push(ball(
                cfg,
                px + 1.35 * (3.6 * f * 2.0).cos(),
                py + 1.35 * (3.6 * f * 2.0).sin(),
                zb + 8.0 + f * (zp - zb - 11.0),
                0.8,
                [1.0, 1.0, 1.0],
                10,
            ));
        }
    }
    // back of the box: parapet, a blind fanged door, the throne's back with its mark
    s.extend([bx(-x, x, yb - 1.5, yb, zb - 0.1, zb + 4.4), bx(-x, x, yb - 1.9, yb + 0.4, zb + 4.2, zb + 5.6)]);
    let [a, _] = maw(cfg, 9.0, 17.0, 3.0, 0.6, 2.4, false, 0.0);
    let leaf = [
        vec![bx(-5.0, 5.0, 1.3, 3.0, ZG - 0.5, ZG + 18.0)],
        [-2.6, 0.0, 2.6].into_iter().map(|q| bx(q - 0.75, q + 0.75, 0.7, 2.0, ZG - 0.5, ZG + 18.0)).collect::<Vec<_>>(),
        [5.0, 11.0].into_iter().map(|z| bx(-5.0, 5.0, 0.5, 2.0, z, z + 1.4)).collect::<Vec<_>>(),
        {
            let mut list = Vec::new();
            for q in [-2.6, 0.0, 2.6] {
                for z in [5.0, 11.0] {
                    list.push(ball(cfg, q, 0.45, z + 0.7, 0.62, [1.0, 1.0, 1.0], 10));
                }
            }
            list
        },
    ]
    .concat();
    let mut back = vec![
        a,
        basalt_face(
            cfg,
            2.0 * x,
            ZG,
            19.0,
            rng,
            [2.8, 4.4],
            [6.0, 13.0],
            [0.15, 0.8],
            &[pointed_shape(cfg, 0.0, ZG - 1.0, 9.0, 18.0, -9.0, 9.0, 2.6, None)],
        ),
        frieze(cfg, 2.0 * x, 20.0, 6.0, 3.6, 5.2, 0.6),
    ];
    for q in [-1.0, 1.0] {
        back.push(soul_face(cfg, q * 9.6, 10.0, 0, cfg.pick(0.95, 1.05), 6.0 * q));
    }
    back.push(glyph(cfg, 6, 3.6, 7.0, -0.7, 0.6, None).translate(0.0, 0.6, zb + 6.6));
    let s = vec![diff(&union(&s), &[pointed_shape(cfg, 0.0, ZG, 9.0, 17.0, yb - 1.6, yb + 3.0, 0.0, None)])];
    for q in [back, vec![&union(&leaf) ^ &pointed_shape(cfg, 0.0, ZG - 0.4, 9.0, 17.4, 0.0, 3.0, 0.4, None)]].concat() {
        d_.push(q.rotate(0.0, 0.0, 180.0).translate(0.0, yb, 0.0));
    }
    (s, d_, posts, zp)
}

/// Cutter: the circle of the pit, two rings with invented marks between them and a seven-pointed star, 0.5 mm deep.
fn sigil(cfg: &Cfg, z: f64) -> Manifold {
    let lw = cfg.pick(0.8, 0.95);
    let ring = |q: f64, w: f64| {
        &cyl(0.0, 0.0, z - 0.5, q + w / 2.0, 1.5, cfg.seg(128)) - &cyl(0.0, 0.0, z - 1.0, q - w / 2.0, 3.0, cfg.seg(128))
    };
    let mut m = vec![ring(23.2, 1.0), ring(17.0, lw), ring(5.2, lw)];
    let p =
        (0..7).map(|k| [16.6 * (2.0 * PI * k as f64 / 7.0).sin(), 16.6 * (2.0 * PI * k as f64 / 7.0).cos()]).collect::<Vec<_>>();
    m.push(
        &union(
            &(0..7)
                .map(|k| {
                    hull_points(&{
                        let mut list = Vec::new();
                        for a in [p[k], p[(k + 3) % 7]] {
                            for d in [[lw / 2.0, 0.0], [-lw / 2.0, 0.0], [0.0, lw / 2.0], [0.0, -lw / 2.0]] {
                                for zz in [z - 0.5, z + 1.0] {
                                    list.push({
                                        let pt = add2(a, d);
                                        v(pt[0], pt[1], zz)
                                    });
                                }
                            }
                        }
                        list
                    })
                })
                .collect::<Vec<_>>(),
        ) - &cyl(0.0, 0.0, 0.0, 5.2, 9.0, 64),
    );
    // round nodes at the points: no slivers between star and ring
    for q in p.iter().copied() {
        m.push(cyl(q[0], q[1], z - 0.5, 1.5, 1.5, 24));
    }
    for k in 0..14 {
        m.push(turn(
            &glyph(cfg, k, 3.4, cfg.pick(3.4, 3.0), -0.5, 1.0, Some(lw)).rotate(90.0, 0.0, 0.0).translate(
                0.0,
                -cfg.pick(18.35, 18.6),
                z,
            ),
            0.0,
            0.0,
            360.0 * k as f64 / 14.0 + 13.0,
        ));
    }
    union(&m)
}

/// Loose portcullis for a beast gate, standing in its slot: spiked bars, cross bars, a head beam with a skull to lift it by.
fn portcullis(cfg: &Cfg) -> Manifold {
    let (y, r) = (31.95, cfg.pick(0.72, 0.8));
    let t = 0.85;
    let zt = FZ + 40.6;
    let mut m = [
        arange(FZ + 4.4, zt - 6.0, 6.6).into_iter().map(|z| bx(-8.3, 8.3, y - t, y + t, z, z + 1.7)).collect::<Vec<_>>(),
        vec![bx(-8.3, 8.3, y - t, y + t, zt - 3.0, zt)],
    ]
    .concat();
    for u_ in linspace(-7.5, 7.5, 6) {
        m.extend([
            bx(u_ - r, u_ + r, y - t, y + t, FZ + 2.6, zt - 1.0),
            hull_points(
                &[
                    {
                        let mut list = Vec::new();
                        for a in [-r - 0.25, r + 0.25] {
                            for b in [y - t, y + t] {
                                list.push(v(u_ + a, b, FZ + 2.61));
                            }
                        }
                        list
                    },
                    {
                        let mut list = Vec::new();
                        for a in [-0.45, 0.45] {
                            for b in [-0.45, 0.45] {
                                list.push(v(u_ + a, y + b, FZ + 0.1));
                            }
                        }
                        list
                    },
                ]
                .concat(),
            ),
        ]);
        for z in arange(FZ + 4.4, zt - 6.0, 6.6) {
            m.push(ball(cfg, u_, y - t, z + 0.85, 0.62, [1.0, 0.5, 1.0], 10));
        }
    }
    for q in [-1.0, 1.0] {
        m.push(hook(cfg, &[v(q * 7.4, y, zt - 0.8), v(q * 9.0, y, zt + 1.6), v(q * 7.4, y, zt + 5.0)], 1.0, tip(cfg), 8, 12));
    }
    m.extend([bx(-2.0, 2.0, y - t, y + t, zt - 1.0, zt + 2.6), skull(cfg, 0.0, y - 0.3, zt + 3.2, 4.0, 0.0)]);
    // flat back: prints lying down
    &union(&m) ^ &bx(-20.0, 20.0, 0.0, y + t, 0.0, 200.0)
}

/// Canopy of the lord's box: a swept tent roof on four sockets, hollow under 45 degrees or steeper.
fn canopy(cfg: &Cfg, posts: &[[f64; 2]], zp: f64) -> Manifold {
    let a = [-14.4, 14.4, 24.5, 36.6];
    let yc = (a[2] + a[3]) / 2.0;
    let prof = [[0.0, 0.0], [1.6, 0.0], [4.0, 1.7], [8.5, 4.2], [13.0, 5.4]];
    let m = prof
        .windows(2)
        .map(|w| (w[0], w[1]))
        .map(|([z0, q0], [z1, q1])| frustum(&inset(a, q0), zp + z0, &inset(a, q1), zp + z1))
        .collect::<Vec<_>>();
    let m = vec![union(&m), frustum(&inset(a, -0.0), zp, &inset(a, 0.0), zp + 2.8)];
    let inn = vec![
        frustum(&inset(a, 2.2), zp - 0.1, &inset(a, 2.2), zp + 0.3),
        frustum(&inset(a, 2.2), zp + 0.29, &inset(a, 5.6), zp + 6.2),
    ];
    let c = cfg.pick(0.25, 0.32);
    let blk = posts.iter().copied().map(|[px, py]| cyl(px, py, zp, 2.3, 5.0, 24)).collect::<Vec<_>>();
    let hole = [
        posts.iter().copied().map(|[px, py]| cyl(px, py, zp - 1.0, 1.0 + c, 3.4, 24)).collect::<Vec<_>>(),
        posts.iter().copied().map(|[px, py]| cone(px, py, zp + 2.39, 1.0 + c, 0.1, 1.2, 24)).collect::<Vec<_>>(),
    ]
    .concat();
    let m = union(&[diff(&union(&m), &inn), &union(&blk) ^ &frustum(&a, zp, &inset(a, 1.2), zp + 5.0)]);
    let mut x: Vec<Manifold> = Vec::new();
    let n = 9;
    // pennant border on the long sides, three on each end
    for k in 0..n {
        let u_ = -14.4 + 28.8 * (k as f64 + 0.5) / n as f64;
        for [e, s] in [[a[2], 1.0], [a[3], -1.0]] {
            x.push(hull_points(&{
                let mut list = Vec::new();
                for b in [e - 0.65 * s, e + 0.6 * s] {
                    for [p, z] in [[-1.3, 2.5], [1.3, 2.5], [0.35, 0.25], [-0.35, 0.25]] {
                        list.push(v(u_ + p, b, zp + z));
                    }
                }
                list
            }));
        }
    }
    for e in [a[0], a[1]] {
        for u_ in [yc - 3.9, yc, yc + 3.9] {
            x.push(hull_points(&{
                let mut list = Vec::new();
                for b in [-0.65, 0.65] {
                    for [p, z] in [[-1.4, 2.5], [1.4, 2.5], [0.35, 0.25], [-0.35, 0.25]] {
                        list.push(v(e + b, u_ + p, zp + z));
                    }
                }
                list
            }));
        }
    }
    x.push(bx(a[0] - 0.7, a[1] + 0.7, a[2] - 0.7, a[3] + 0.7, zp + 2.4, zp + 3.8));
    // ridge ribs and corner horns
    for q in [-1.0, 1.0] {
        for [e, sy] in [[a[2], 1.0], [a[3], -1.0]] {
            let pts = [[2.8, 0.4], [4.0, 1.7], [8.5, 4.2], [13.0, 5.4]]
                .into_iter()
                .map(|[z, o]| v(q * (14.4 - o), e + sy * o, zp + z + 0.5))
                .collect::<Vec<_>>();
            x.extend([
                chain(&pts, &[0.95], 12),
                hook(
                    cfg,
                    &[
                        v(q * 13.6, e + sy * 0.9, zp + 3.0),
                        v(q * 15.0, e - sy * 0.0, zp + 6.0),
                        v(q * 13.4, e + sy * 0.8, zp + 10.0),
                    ],
                    1.35,
                    tip(cfg),
                    8,
                    12,
                ),
            ]);
        }
    }
    for u_ in [-7.0, 0.0, 7.0] {
        for [e, sy] in [[a[2], 1.0], [a[3], -1.0]] {
            x.push(chain(
                &[[2.8, 0.2], [4.0, 1.7], [8.5, 4.2], [13.0, 5.4]]
                    .into_iter()
                    .map(|[z, o]| v(u_, e + sy * o, zp + z + 0.15))
                    .collect::<Vec<_>>(),
                &[0.8],
                10,
            ));
        }
    }
    x.push(bx(-9.4, 9.4, yc - 1.4, yc + 1.4, zp + 12.0, zp + 14.2));
    for [u_, h] in [[-8.0, 6.0], [-4.0, 7.5], [4.0, 7.5], [8.0, 6.0]] {
        x.push(hook(
            cfg,
            &[v(u_, yc, zp + 13.6), v(u_ * 1.05, yc, zp + 13.6 + h * 0.6), v(u_ * 0.95, yc, zp + 13.6 + h)],
            1.25,
            tip(cfg),
            7,
            12,
        ));
    }
    x.extend([
        horned_mask(cfg, 0.95).translate(0.0, a[2] + 3.0, zp + 8.0),
        horned_mask(cfg, 0.95).rotate(0.0, 0.0, 180.0).translate(0.0, a[3] - 3.0, zp + 8.0),
        hook(cfg, &[v(0.0, yc, zp + 13.0), v(0.6, yc, zp + 20.0), v(-0.6, yc, zp + 26.0)], 1.7, tip(cfg), 9, 14),
    ]);
    &diff(&union(&[vec![m], x].concat()), &hole) ^ &bx(-37.9, 37.9, 20.0, 37.9, zp, 200.0)
}

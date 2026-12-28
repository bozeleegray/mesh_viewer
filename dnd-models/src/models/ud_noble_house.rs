//! Noble House Spire (#102), 3x3. Pieces: base, great_chamber, great_cap, west_cap, east_cap.
use crate::geom::{linspace, v, V3};
use crate::kits::cavern::paving;
use crate::kits::underdark::{
    bed, bracket, cave_plate, chest, crescent, crystals, emblem, foot, fungi, glow_lamp, lancet, lathe, polar, portal, profile,
    rock, room, seat_cut, seat_plug, spider, spire, stool, table, toadstool, turn, urn, Area, PH,
};
use crate::kits::village::{arange, bx, cone, cyl, cyl_y, diff, hull, make_room, minmax, union};
use crate::kits::village_arch::column;
use crate::kits::village_walls::pointed_shape;
use crate::rng::Rng;
use crate::sdf::add;
use crate::{Built, Cfg, Manifold, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 102;
    let mut rng = Rng::new(seed as u64);
    let (z1, z2) = (48.0, 86.0);
    let a = (
        0.0,
        10.0,
        vec![[0.0, 24.4], [8.0, 22.6], [z1, 18.6], [z2, 14.0], [z2 + 4.0, 13.7], [106.0, 8.6], [122.0, 3.8], [136.0, 0.7]],
    );
    let b = (-26.0, -9.0, vec![[0.0, 11.0], [6.0, 10.2], [z1, 8.6], [z1 + 4.0, 8.3], [76.0, 4.6], [100.0, 0.7]]);
    let c = (26.4, -11.0, vec![[0.0, 10.6], [6.0, 9.8], [z1, 8.2], [z1 + 4.0, 7.9], [66.0, 4.6], [84.0, 0.7]]);
    let r = |s: (f64, f64, Vec<[f64; 2]>), z: f64| profile(&s.2, z);
    let s_ = |s: (f64, f64, Vec<[f64; 2]>), a_: f64, b_: f64| (r(s.clone(), a_) - r(s.clone(), b_)) / (b_ - a_);
    let prim = |s: &(f64, f64, Vec<[f64; 2]>), k: i64, n: f64, amp: f64, blend: f64| {
        add(spire(s.0, s.1, &s.2, seed + k, n, amp, [0.0, 0.0]), blend)
    };
    let pa = |blend| prim(&a, 0, 15.0, 1.1, blend);
    let pb = |blend| prim(&b, 5, 9.0, 0.8, blend);
    let pc = |blend| prim(&c, 9, 9.0, 0.8, blend);
    let lim = bx(-37.9, 37.9, -37.9, 37.9, 0.0, 300.0);
    let body = &rock(cfg, &[pa(0.0), pb(3.0), pc(3.0)], 0.3) ^ &bx(-99.0, 99.0, -99.0, 99.0, 0.0, z1);
    let plate = cave_plate(
        cfg,
        3.0,
        3.0,
        seed,
        &[Area::Rect([-15.0, 15.0, -38.0, -10.0])],
        &[[27.5, 29.5, 6.5, 4.8], [-22.5, -30.0, 5.5, 4.0]],
        &[
            [-34.0, 33.0, 16.0, 2.8],
            [-28.5, 35.0, 9.0, 2.0],
            [-35.0, 23.0, 8.0, 1.9],
            [35.0, 18.0, 14.0, 2.4],
            [35.6, 11.0, 7.0, 1.7],
            [-35.0, -34.8, 10.0, 2.0],
            [34.5, -34.5, 13.0, 2.4],
            [29.5, -36.0, 6.0, 1.6],
        ],
        Vec::new(),
        0.7,
        0.2,
    );
    // porch: cross-vaulted, its flat top is the balcony
    let (px, y0, y1) = (14.4, -37.6, a.1 - r(a.clone(), 30.0) + 2.0);
    let vy = -26.6;
    let porch = bx(-px, px, y0, y1, 0.0, z1);
    let mut trim = Vec::new();
    // stepped orders sunk behind the pier faces
    for [g, d] in [[3.4, 1.4], [2.2, 0.9], [1.1, 0.4]] {
        trim.push(pointed_shape(cfg, 0.0, PH - 1.0, 14.0 + 2.0 * g, 32.0 + g, y0 - 3.0, y0 + 1.7 - d, 0.0, None));
    }
    let mut cuts = [vec![pointed_shape(cfg, 0.0, PH, 14.0, 31.0, y0 - 5.0, a.1 - 13.0, 0.0, None)], trim].concat();
    let side = pointed_shape(cfg, 0.0, PH, 13.0, 28.0, -60.0, 60.0, 0.0, None).rotate(0.0, 0.0, 90.0).translate(0.0, vy, 0.0);
    cuts.push(&side ^ &bx(-px - 0.6, px + 0.6, -60.0, -12.0, 0.0, z1));
    for s in [-1.0, 1.0] {
        for [g, d] in [[2.0, 1.0], [1.0, 0.5]] {
            let m = pointed_shape(cfg, 0.0, PH - 1.0, 13.0 + 2.0 * g, 29.0 + g, -px - 3.0, -px + 1.4 - d, 0.0, None);
            cuts.push(m.rotate(0.0, 0.0, 90.0 * s).translate(0.0, vy, 0.0));
        }
    }
    // sunk panels on the piers
    let pan = |u: f64, w: f64, h: f64| pointed_shape(cfg, u, PH + 4.5, w, h, -3.0, 0.55, 0.0, Some(48));
    let mut pans = {
        let mut list = Vec::new();
        for s in [-1.0, 1.0] {
            for q in [0.0, 14.0] {
                list.push(pan(s * 12.4, cfg.pick(2.0, 1.5), 11.0).translate(0.0, y0, q));
            }
        }
        list
    };
    pans.extend(if cfg.fdm {
        Vec::new()
    } else {
        {
            let mut list = Vec::new();
            for s in [-1.0, 1.0] {
                for u in [-9.75, 9.75] {
                    for q in [0.0, 14.0] {
                        list.push(pan(u, 1.1, 11.0).rotate(0.0, 0.0, 90.0 * s).translate(s * px, vy, q));
                    }
                }
            }
            list
        }
    });
    let porch = diff(&porch, &[cuts.clone(), pans].concat());
    let mut rel = vec![emblem(cfg, 4.0, -1.0, 0.4).translate(0.0, y0, z1 - 7.2)];
    for s in [-1.0, 1.0] {
        rel.extend([
            crescent(cfg, 2.0, -0.7, 0.4, 90.0).translate(s * 10.6, y0, z1 - 6.0),
            &bx(s * 12.0 - 2.7, s * 12.0 + 2.7, y0 - 0.0, y0 + 4.2, PH - 0.5, PH + 3.0) ^ &lim,
        ]);
        rel.push(turn(&emblem(cfg, 3.4, -0.9, 0.4), 0.0, 0.0, 90.0 * s).translate(s * px, vy, z1 - 8.2));
        rel.push(turn(&crescent(cfg, 1.8, -0.7, 0.4, 90.0), 0.0, 0.0, 90.0 * s).translate(s * px, vy - 7.0, z1 - 6.0));
    }
    let cor = hull(&[bx(-px, px, y0, y1, z1 - 1.6, z1 - 1.5), bx(-px - 0.5, px + 0.5, y0 - 0.3, y1, z1 - 1.0, z1)]);
    // balcony parapet: pointed openwork
    let (t, hp) = (1.5, 9.5);
    let mut par = Vec::new();
    let fr = vec![
        bx(-px, px, y0, y0 + t, z1 - 0.1, z1 + hp),
        bx(-px - 0.4, px + 0.4, y0 - 0.2, y0 + t + 0.2, z1 + hp - 0.4, z1 + hp + 1.0),
    ];
    par.push(diff(
        &union(&fr),
        &linspace(-11.2, 11.2, 7)
            .map(|u| pointed_shape(cfg, u, z1 + 1.6, 2.6, 6.0, y0 - 2.0, y0 + 4.0, 0.0, Some(48)))
            .collect::<Vec<_>>(),
    ));
    let ye = a.1 - r(a.clone(), z1) + 0.6;
    let ye = ye.min(-13.5);
    for s in [-1.0, 1.0] {
        let [a_, b_] = minmax(s * px, s * (px - t));
        let m = vec![bx(a_, b_, y0, ye, z1 - 0.1, z1 + hp), bx(a_ - 0.2, b_ + 0.2, y0, ye, z1 + hp - 0.4, z1 + hp + 1.0)];
        let c_ = linspace(y0 + 4.6, ye - 2.6, 5)
            .map(|v_| pointed_shape(cfg, v_, z1 + 1.6, 2.6, 6.0, -60.0, 60.0, 0.0, Some(48)).rotate(0.0, 0.0, 90.0))
            .collect::<Vec<_>>();
        par.push(diff(&union(&m), &c_));
        par.extend([y0 + 0.95].into_iter().map(|y| {
            lathe(
                cfg,
                &[[0.0, 0.0], [1.5, 0.0], [1.5, 1.2], [0.8, 2.4], [0.6, 5.4], [0.0, 5.8]],
                s * (px - 0.9),
                y,
                z1 + hp + 0.9,
                16,
            )
        }));
    }
    let mut deck = arange(y0 + 5.0, -14.0, 4.4)
        .into_iter()
        .map(|y| bx(-px + t, px - t, y - 0.2, y + 0.2, z1 - 0.35, z1 + 1.0))
        .collect::<Vec<_>>();
    deck.extend([-8.6, -2.9, 2.9, 8.6].into_iter().map(|x| bx(x - 0.2, x + 0.2, y0 + t, -13.0, z1 - 0.35, z1 + 1.0)));
    // ground rooms
    let (ra0, ra1, rb0, rb1, rc0, rc1) = (
        r(a.clone(), PH) - 3.6,
        r(a.clone(), z1) - 3.0,
        r(b.clone(), PH) - 2.9,
        r(b.clone(), z1) - 2.9,
        r(c.clone(), PH) - 2.9,
        r(c.clone(), z1) - 2.9,
    );
    let (dps, dpc) = portal(cfg, 13.0, 31.0, a.1 - r(a.clone(), 2.0) - 0.6, a.1 - 14.0, PH, 0.0, "none");
    let mut cu = vec![
        room(cfg, a.0, a.1, ra0, PH, ra1, z1 + 1.0, 18, 0.6),
        room(cfg, b.0, b.1, rb0, PH, rb1, z1 + 1.0, 9, 0.4),
        room(cfg, c.0, c.1, rc0, PH, rc1, z1 + 1.0, 9, 0.4),
        dpc,
        seat_cut(cfg, a.0, a.1, ra1, z1, 180.0),
        seat_cut(cfg, b.0, b.1, rb1, z1, 180.0),
        seat_cut(cfg, c.0, c.1, rc1, z1, 180.0),
    ];
    let mut fr_ = vec![dps];
    // passages from the hall to the side towers
    for s in [b.clone(), c.clone()] {
        let ang = (s.0 - a.0).atan2(a.1 - s.1).to_degrees();
        cu.push(turn(&pointed_shape(cfg, 0.0, PH, 8.0, 26.0, -30.0, -14.0, 0.0, Some(64)), a.0, a.1, ang));
    }
    for (s, a_, z, h) in [
        (a.clone(), 100.0, 18.0, 16.0),
        (a.clone(), -100.0, 18.0, 16.0),
        (a.clone(), 142.0, 18.0, 16.0),
        (a.clone(), -142.0, 18.0, 16.0),
        (b.clone(), -20.0, 14.0, 13.0),
        (b.clone(), -95.0, 14.0, 13.0),
        (c.clone(), 20.0, 14.0, 13.0),
        (c.clone(), 95.0, 14.0, 13.0),
        (b.clone(), -55.0, 33.0, 9.0),
        (c.clone(), 55.0, 33.0, 9.0),
    ] {
        let (f, c_) = lancet(
            cfg,
            s.0,
            s.1,
            a_,
            z,
            3.4,
            h,
            r(s.clone(), z) + 0.8,
            r(s.clone(), z) - 6.0,
            false,
            0.7,
            s_(s.clone(), z, z + h),
            0.0,
        );
        fr_.push(f.clone());
        cu.push(c_.clone());
    }
    let base = diff(
        &union(
            &[vec![body, plate, porch, cor], fr_.iter().map(|f| f ^ &bx(-99.0, 99.0, -99.0, 99.0, 0.0, z1)).collect::<Vec<_>>()]
                .concat(),
        ),
        &[
            cu.clone(),
            vec![&union(&cuts) ^ &bx(-99.0, 99.0, y0 - 9.0, -14.5, PH, z1 - 2.0)],
            deck,
            vec![
                paving(cfg, a.0, a.1, ra0, PH, &mut rng),
                paving(cfg, b.0, b.1, rb0, PH, &mut rng),
                paving(cfg, c.0, c.1, rc0, PH, &mut rng),
            ],
        ]
        .concat(),
    );
    let mut hall = {
        let mut list = Vec::new();
        for sx in [-1.0, 1.0] {
            for dy in [-6.0, 7.0] {
                list.push(column(cfg, sx * 9.6, a.1 + dy, PH - 0.3, z1 - 3.4, 1.5, 0.9));
            }
        }
        list
    };
    hall.extend([
        &cyl(0.0, 25.0, PH - 0.3, 9.0, 1.9, 64) ^ &bx(-9.0, 9.0, 10.0, 29.0, 0.0, 9.0),
        &cyl(0.0, 25.0, PH, 6.8, 3.1, 64) ^ &bx(-9.0, 9.0, 10.0, 29.0, 0.0, 9.0),
        throne(cfg, 0.0, 23.6, PH + 3.0),
    ]);
    let run = bx(-2.8, 2.8, -4.0, 17.5, PH - 0.2, PH + 0.5);
    hall.push(diff(
        &run,
        &[-1.0, 1.0].into_iter().map(|s| bx(s * 2.0 - 0.17, s * 2.0 + 0.17, -9.0, 18.0, PH + 0.2, 9.0)).collect::<Vec<_>>(),
    ));
    hall.extend([-1.0, 1.0].into_iter().map(|s| glow_lamp(cfg, s * 7.6, 22.0, PH, 9.0)));
    hall.extend([
        {
            let p = polar(b.0, b.1, rb0 - 1.6, -150.0);
            rack(cfg, p[0], p[1], PH, 30.0)
        },
        chest(cfg, c.0 + 3.2, c.1 - 1.0, PH, 90.0, 5.6, 3.6, 3.2),
        urn(cfg, c.0 - 1.0, c.1 - 5.0, PH, 1.8, 5.0),
        urn(cfg, c.0 + 1.8, c.1 + 4.6, PH, 1.6, 4.4),
        stool(cfg, b.0 - 3.4, b.1 - 2.6, PH, 5.0, 1.8),
    ]);
    let mut grow = vec![
        crystals(cfg, -34.4, 6.0, PH, 6, 12.0, &mut rng, 1.5, 2.4, 26.0),
        crystals(cfg, 17.5, 33.6, PH, 6, 9.0, &mut rng, 1.3, 2.4, 26.0),
        fungi(cfg, -15.5, 34.2, PH + 0.2, &mut rng, 6, 1.0, 3.2),
        fungi(cfg, 20.6, -26.6, PH + 0.2, &mut rng, 6, 0.95, 3.2),
        fungi(cfg, 33.0, 2.6, PH + 0.2, &mut rng, 5, 0.8, 3.2),
        toadstool(cfg, -29.5, 27.0, PH, 9.0, 4.6, None, Some(&mut rng), 32),
        glow_lamp(cfg, 20.5, -34.0, PH, 11.0),
        glow_lamp(cfg, -19.5, -35.4, PH, 11.0),
    ];
    grow.extend(
        [
            (a.clone(), 170.0, 14.0, 3.0),
            (a.clone(), 178.0, 20.0, 2.5),
            (a.clone(), 164.0, 25.0, 2.0),
            (a.clone(), -168.0, 34.0, 2.6),
            (a.clone(), 120.0, 38.0, 2.4),
            (a.clone(), -120.0, 40.0, 2.4),
            (b.clone(), -140.0, 26.0, 2.2),
            (b.clone(), -132.0, 21.0, 1.8),
            (c.clone(), 140.0, 30.0, 2.2),
            (c.clone(), 130.0, 25.0, 1.8),
            (c.clone(), -20.0, 24.0, 1.8),
            (b.clone(), 18.0, 36.0, 1.8),
        ]
        .into_iter()
        .map(|(s, a_, z, r_)| {
            let p = polar(s.0, s.1, r(s.clone(), z) + 0.4, a_);
            bracket(cfg, p[0], p[1], z, r_, a_)
        }),
    );
    let base = &union(&[vec![base.clone()], hall, grow, rel, par].concat()) ^ &lim;
    // great chamber
    let ma = rock(cfg, &[pa(0.0)], 0.3);
    let up = &ma ^ &bx(-99.0, 99.0, -99.0, 99.0, z1, z2);
    let fz = z1 + 2.0;
    let (ups, upc) = portal(cfg, 11.0, 30.5, a.1 - r(a.clone(), fz) - 0.6, a.1 - 8.0, fz, 0.0, "crescent");
    let ups = &ups ^ &bx(-50.0, 50.0, -50.0, 50.0, z1, z2 - 0.0);
    let (mut fr_, mut cu) = (vec![ups], vec![upc]);
    for a_ in [75.0, -75.0, 128.0, -128.0, 180.0] {
        let z = z1 + 11.0;
        let (f, c_) = lancet(
            cfg,
            0.0,
            a.1,
            a_,
            z,
            3.4,
            16.0,
            r(a.clone(), z) + 0.9,
            r(a.clone(), z) - 6.0,
            false,
            0.7,
            s_(a.clone(), z, z + 16.0),
            0.0,
        );
        fr_.push(f.clone());
        cu.push(c_.clone());
    }
    let ra2 = r(a.clone(), z2) - 3.0;
    let gc = diff(
        &union(&[vec![up], fr_].concat()),
        &[
            vec![
                room(cfg, 0.0, a.1, ra1, fz, ra2, z2 + 1.0, 16, 0.5),
                seat_cut(cfg, 0.0, a.1, ra2, z2, 180.0),
                paving(cfg, 0.0, a.1, ra1, fz, &mut rng),
            ],
            cu,
        ]
        .concat(),
    );
    let gc = union(&[
        gc.clone(),
        seat_plug(cfg, 0.0, a.1, ra1, z1, 180.0, 0.0),
        bed(cfg, -6.4, 14.0, fz, 8.4, 16.0, 0.0),
        table(cfg, 7.0, 8.0, fz, 3.8, 8.0),
        stool(cfg, 1.6, 5.6, fz, 5.0, 1.9),
        chest(cfg, 8.6, 17.4, fz, 125.0, 6.0, 4.0, 3.6),
        urn(cfg, 1.6, 22.6, fz, 1.7, 4.8),
    ]);
    let gc = union(
        &[
            vec![gc.clone()],
            [v(44.0, 62.0, 2.4), v(50.0, 57.0, 1.9), v(-150.0, 60.0, 2.4), v(-156.0, 55.0, 1.9), v(155.0, 72.0, 2.2)]
                .into_iter()
                .map(|V3([a_, z, r_])| {
                    let p = polar(0.0, a.1, r(a.clone(), z) + 0.4, a_);
                    bracket(cfg, p[0], p[1], z, r_, a_)
                })
                .collect::<Vec<_>>(),
        ]
        .concat(),
    );
    let gc = foot(cfg, &gc, 0.0, a.1, r(a.clone(), z1), z1);
    // caps
    let cap = |m: &Manifold, s: (f64, f64, Vec<[f64; 2]>), z: f64, rr: f64, angs: &[f64], dz: f64, w: f64, h: f64| {
        let b_ = angs
            .iter()
            .copied()
            .map(|a_| {
                lancet(
                    cfg,
                    s.0,
                    s.1,
                    a_,
                    z + dz,
                    w,
                    h,
                    r(s.clone(), z + dz) + 0.6,
                    r(s.clone(), z + dz) - 3.0,
                    false,
                    0.7,
                    s_(s.clone(), z + dz, z + dz + h),
                    1.3,
                )
            })
            .collect::<Vec<_>>();
        let top = s.2[s.2.len() - 1][0];
        let orn = vec![turn(&crescent(cfg, 3.0, -0.8, 0.8, 90.0), 0.0, 0.0, 0.0).translate(s.0, s.1, top + 1.6)];
        return foot(
            cfg,
            &union(
                &[
                    vec![
                        diff(
                            &union(
                                &[
                                    vec![m ^ &bx(-99.0, 99.0, -99.0, 99.0, z, 300.0)],
                                    b_.iter().cloned().map(|(f, _)| f).collect::<Vec<_>>(),
                                ]
                                .concat(),
                            ),
                            &b_.iter().cloned().map(|(_, c_)| c_).collect::<Vec<_>>(),
                        ),
                        seat_plug(cfg, s.0, s.1, rr, z, 180.0, (rr - 2.2).max(0.0)),
                    ],
                    orn,
                ]
                .concat(),
            ),
            s.0,
            s.1,
            r(s, z),
            z,
        );
    };
    let mut pieces = vec![
        ("base", base),
        ("great_chamber", gc),
        ("great_cap", cap(&ma, a, z2, ra2, &[0.0, 60.0, 120.0, 180.0, 240.0, 300.0], 4.0, 2.8, 12.0)),
        ("west_cap", cap(&rock(cfg, &[pb(0.0)], 0.3), b, z1, rb1, &[0.0, 90.0, 180.0, 270.0], 5.0, 2.4, 11.0)),
        ("east_cap", cap(&rock(cfg, &[pc(0.0)], 0.3), c, z1, rc1, &[0.0, 90.0, 180.0, 270.0], 4.0, 2.4, 9.0)),
    ];
    make_room(&mut pieces, "base", "east_cap", 60.0, 80.0);
    make_room(&mut pieces, "great_chamber", "great_cap", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

/// High seat with a pointed web-carved back and scrolled arms, facing -Y.
fn throne(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let back = &pointed_shape(cfg, 0.0, z - 0.3, 7.6, 15.5, 1.4, 2.8, 0.0, None)
        - &pointed_shape(cfg, 0.0, z + 4.4, 5.6, 9.8, 0.0, 1.9, 0.0, None);
    let mut m = vec![
        back,
        bx(-3.4, 3.4, -2.8, 2.8, z - 0.3, z + 4.0),
        bx(-2.5, 2.5, -2.6, 1.6, z + 3.9, z + 4.8),
        spider(cfg, 1.9, 1.3, 2.2).translate(0.0, 0.0, z + 9.0),
    ];
    for s in [-1.0, 1.0] {
        let [a, b] = minmax(s * 2.4, s * 3.8);
        m.extend([
            bx(a, b, -2.8, 2.0, z - 0.3, z + 6.6),
            cyl_y(s * 3.1, z + 6.6, 0.95, -3.1, 2.0, 20),
            cone(s * 3.3, 2.0, z + 6.0, 0.8, 0.55, 8.4, 6),
        ]);
    }
    union(&m).translate(x, y, 0.0)
}

/// Wall rack with three pointed glaives and a round shield.
fn rack(cfg: &Cfg, x: f64, y: f64, z: f64, ang: f64) -> Manifold {
    let r = cfg.pick(0.55, 0.65);
    let mut m = vec![
        bx(-4.6, 4.6, -1.0, 0.6, z - 0.3, z + 1.6),
        bx(-4.6, 4.6, -0.6, 0.6, z + 10.0, z + 11.2),
        bx(-4.6, -3.4, -0.6, 0.6, z, z + 11.0),
        bx(3.4, 4.6, -0.6, 0.6, z, z + 11.0),
    ];
    for u in [-2.2, 0.0, 2.2] {
        m.extend([
            cyl(u, -0.7, z + 1.0, r, 15.0, 12),
            hull(&[
                bx(u - 0.5, u + 0.5, -1.2, -0.2, z + 14.5, z + 14.6),
                bx(u - 1.0, u + 1.0, -1.25, -0.15, z + 17.0, z + 17.1),
                bx(u - 0.5, u + 0.5, -1.25, -0.15, z + 21.0, z + 21.1),
            ]),
        ]);
    }
    m.extend([cyl_y(0.0, z + 6.0, 2.4, -2.0, -0.6, 32), cyl_y(0.0, z + 6.0, 0.8, -2.6, -1.8, 16)]);
    turn(&union(&m), x, y, ang)
}

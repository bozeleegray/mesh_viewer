//! Sorcerers' Academy (#104), 3x2. Pieces: base, roof.
use crate::geom::{v, V3};
use crate::kits::cavern::{path, paving};
use crate::kits::underdark::{
    ball, bracket, cabinet, cave_plate, crescent, crystal, crystals, filled, fungi, glow_lamp, lancet, lathe, polar, portal,
    profile, rock, room, seat_cut, seat_plug, spire, stool, toadstool, turn, up, urn, web_panel, Area, PH,
};
use crate::kits::village::{arange, bx, cyl, diff, hull, hull_points, minmax, section, union};
use crate::kits::village_walls::pointed_shape;
use crate::rng::Rng;
use crate::sdf::add;
use crate::{Built, Cfg, Manifold, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 104;
    let mut rng = Rng::new(seed as u64);
    let (zw, cx, cy) = (44.0, 17.9, 2.4);
    let pf = vec![[0.0, 18.4], [5.0, 16.2], [16.0, 16.2], [zw - 6.0, 18.6], [zw, 18.9]];
    let r = |z: f64| profile(&pf, z);
    let lim = bx(-37.9, 37.9, -25.2, 25.2, 0.0, 300.0);
    let drums = [-1, 1]
        .into_iter()
        .map(|s| add(spire(s as f64 * cx, cy, &pf, seed + 7 * i64::from(s > 0), 13.0, 0.75, [0.0, 0.0]), 2.0))
        .collect::<Vec<_>>();
    let body = &rock(cfg, &drums, 0.3) ^ &bx(-99.0, 99.0, -99.0, 99.0, 0.0, zw);
    let (y0, y1) = (-14.4, 17.6);
    let hallb = bx(-7.6, 7.6, y0, y1, 0.0, zw);
    let plate = cave_plate(
        cfg,
        3.0,
        2.0,
        seed,
        &[Area::Rect([-7.0, 7.0, -26.0, -14.0])],
        &[[-14.0, -20.8, 5.4, 2.8]],
        &[
            [-35.6, -22.6, 12.0, 2.2],
            [-30.5, -23.2, 6.0, 1.5],
            [35.4, -22.8, 9.0, 1.9],
            [0.0, 23.0, 14.0, 2.2],
            [4.6, 23.6, 7.0, 1.6],
            [-36.0, 22.6, 9.0, 1.9],
            [35.8, 23.0, 12.0, 2.1],
        ],
        Vec::new(),
        0.7,
        0.2,
    );
    let (r0, r1) = (r(PH + 3.0) - 2.9, r(zw) - 3.0);
    let (ps, pc) = portal(cfg, 11.0, 31.0, y0 - 1.6, y0 + 3.0, PH, 0.0, "none");
    let mut parts = vec![body, plate, hallb, ps];
    let mut cuts = vec![
        room(cfg, -cx, cy, r0, PH, r1, zw + 1.0, 14, 0.4),
        room(cfg, cx, cy, r0, PH, r1, zw + 1.0, 14, 0.4),
        seat_cut(cfg, -cx, cy, r1, zw, 180.0),
        seat_cut(cfg, cx, cy, r1, zw, 180.0),
        bx(-5.0, 5.0, y0 + 2.6, y1 - 2.6, PH, zw + 1.0),
        pc,
    ];
    for s in [-1, 1] {
        cuts.push(pointed_shape(cfg, cy, PH, 12.0, 34.0, -8.0, 8.0, 0.0, None).rotate(0.0, 0.0, 90.0).translate(
            s as f64 * 7.6,
            0.0,
            0.0,
        ));
        // no feather edges where the round rooms meet the hall
        cuts.push(hull_points(
            &[4.8, 6.5]
                .into_iter()
                .flat_map(|x| {
                    [-1.0, 1.0].into_iter().flat_map(move |q| {
                        [[PH, 6.8], [zw + 1.0, 11.4]].into_iter().map(move |[z, w]| v(s as f64 * x, cy + q * w, z))
                    })
                })
                .collect::<Vec<_>>(),
        ));
    }
    let specs = [
        [-28.0, -72.0, -118.0, -160.0].into_iter().map(|a| [-1.0, a, 20.0, 14.0]).collect::<Vec<_>>(),
        [28.0, 58.0, 122.0, 152.0].into_iter().map(|a| [1.0, a, 20.0, 14.0]).collect::<Vec<_>>(),
    ]
    .concat();
    for [s, a, z, h] in specs.iter().copied() {
        let (f, c) = lancet(cfg, s * cx, cy, a, z, 3.8, h, r(z) + 0.8, r(z) - 6.0, true, 0.7, (r(z) - r(z + h)) / h, 0.0);
        parts.push(f.clone());
        cuts.push(c.clone());
    }
    // back window of the vestibule with web tracery, blind arches on its side panels, frieze over the door
    parts.push(pointed_shape(cfg, 0.0, 14.0, 7.0, 22.0, -y1 - 0.7, -y1 + 3.0, 1.5, None).rotate(0.0, 0.0, 180.0));
    cuts.push(pointed_shape(cfg, 0.0, 14.0, 7.0, 22.0, -y1 - 5.0, -y1 + 6.0, 0.0, None).rotate(0.0, 0.0, 180.0));
    let web = web_panel(cfg, 7.0, 22.0, 14.0, -y1 + 0.5, -y1 + 1.9, 0.0, 9, 3, 0.4, None).rotate(0.0, 0.0, 180.0);
    let (cs, cand) = summon(cfg, cx, cy, PH, 7.4);
    cuts.extend([
        cs,
        paving(cfg, -cx, cy, r0, PH, &mut rng),
        union(
            &arange(y0 + 6.0, y1 - 2.0, 4.6)
                .into_iter()
                .map(|y| bx(-5.0, 5.0, y - 0.2, y + 0.2, PH - 0.35, PH + 1.0))
                .collect::<Vec<_>>(),
        ),
    ]);
    let base = diff(&union(&parts), &cuts);
    let _star = vec![turn(&crystal(cfg, 0.0, 0.0, 0.0, 0.9, 3.4, 90.0, 0.0, 0.0), 0.0, 0.0, 0.0)];
    let mut inside = vec![
        web,
        cand,
        tiers(cfg, -cx, cy, PH, r0, -150.0, -30.0),
        lectern(cfg, -cx + 5.6, cy, PH, -90.0),
        cabinet(cfg, cx, cy, 90.0, r0 + 1.6, PH, 11.5, 27.0, 5.4, 3, 2),
        cabinet(cfg, cx, cy, 180.0, r0 + 1.6, PH, 11.5, 27.0, 5.4, 3, 2),
        cabinet(cfg, cx, cy, 0.0, r0 + 1.6, PH, 11.5, 27.0, 5.4, 3, 2),
        stool(cfg, -cx + 1.0, cy + 9.6, PH, 5.0, 1.9),
        urn(cfg, -cx + 3.6, cy - 9.6, PH, 1.7, 4.8),
    ];
    // books left on the benches
    inside.extend(
        [
            [-140.0, -100.0, -60.0].into_iter().map(|a| up(polar(-cx, cy, r0 - 2.0, a), 7.5)).collect::<Vec<_>>(),
            [-120.0, -45.0].into_iter().map(|a| up(polar(-cx, cy, r0 - 5.4, a), 4.9)).collect::<Vec<_>>(),
        ]
        .concat()
        .into_iter()
        .map(|V3([x, y, z])| {
            hull(&[
                bx(x - 0.95, x + 0.95, y - 1.3, y + 1.3, PH + z, PH + z + 0.4),
                bx(x - 0.8, x + 0.8, y - 1.1, y + 1.1, PH + z + 0.9, PH + z + 1.0),
            ])
        }),
    );
    let zt = 37.6;
    let mut front =
        vec![crescent(cfg, 2.6, -0.9, 0.5, 90.0).translate(0.0, y0, zt + 2.6), bx(-7.9, 7.9, y0 - 0.5, y0 + 1.0, zw - 1.4, zw)];
    front.push(crystal(cfg, 0.0, y0 - 0.1, zt + 1.6, 0.8, 4.4, 0.0, 0.0, 0.0));
    let mut grow = vec![
        glow_lamp(cfg, 9.6, -21.6, PH, 11.0),
        glow_lamp(cfg, -6.8, -22.4, PH, 11.0),
        crystals(cfg, 21.6, -20.6, PH, 7, 11.0, &mut rng, 1.4, 2.4, 26.0),
        fungi(cfg, 28.6, -21.6, PH + 0.2, &mut rng, 5, 0.85, 3.2),
        fungi(cfg, -23.6, -21.4, PH + 0.2, &mut rng, 5, 0.8, 3.2),
        crystals(cfg, -6.4, 21.6, PH, 5, 8.0, &mut rng, 1.2, 2.4, 26.0),
        path(&[[0.4, -19.4], [-0.8, -22.6]], &mut rng, PH, [1.9, 2.7]),
        toadstool(cfg, 11.0, 22.6, PH, 5.0, 2.4, None, Some(&mut rng), 32),
    ];
    grow.extend(
        [
            (-1, -50.0, 30.0, 2.4),
            (-1, -45.0, 25.5, 1.9),
            (-1, -95.0, 14.0, 2.4),
            (-1, 170.0, 13.0, 2.2),
            (1, 90.0, 33.0, 2.4),
            (1, 94.0, 28.0, 2.0),
            (1, 40.0, 13.0, 2.0),
            (1, 170.0, 12.0, 2.2),
            (1, 138.0, 14.0, 1.9),
        ]
        .into_iter()
        .map(|(s, a, z, r_)| {
            let p = polar(s as f64 * cx, cy, r(z) + 0.3, a);
            bracket(cfg, p[0], p[1], z, r_, a)
        }),
    );
    let base = &union(&[vec![base.clone()], inside, front, grow].concat()) ^ &lim;
    // roof: two fluted spires joined by a ridge, each holding a crystal
    // tower roof up to zt: [z, radius]
    let tower =
        |zt: f64| [[zw, 19.0], [zw + 4.0, 18.7], [zw + 10.0, 15.6], [zw + 0.55 * (zt - zw), 9.4], [zt - 5.0, 3.6], [zt, 2.6]];
    let tops = ([-1.0, 80.0], [1.0, 92.0]);
    let mut sp = Vec::new();
    for [s, zt] in [tops.0, tops.1] {
        let pr = tower(zt);
        sp.push(add(spire(s * cx, cy, &pr, seed + 20 + s as i64, 13.0, 0.75, [0.0, 0.0]), 3.0));
    }
    let mut roof = vec![rock(cfg, &sp, 0.3)];
    let ym = (y0 + y1) / 2.0;
    let d = y1 - y0;
    let ridge = hull(&[
        bx(-8.0, 8.0, y0 - 0.5, y1 + 0.5, zw, zw + 1.4),
        bx(-8.0, 8.0, ym - 0.6, ym + 0.6, zw + d / 2.0 + 2.0, zw + d / 2.0 + 2.1),
    ]);
    roof.push(ridge);
    // stone roof courses on the ridge
    for k in 0..5 {
        let q = (k as f64 + 0.5) / 5.6;
        for s in [-1, 1] {
            let (y, z) = (ym + s as f64 * (d / 2.0 + 0.5) * (1.0 - q), zw + 1.4 + (d / 2.0 + 0.6) * q);
            roof.push(hull(&[
                bx(-8.2, 8.2, y - 0.6, y + 0.6, z - 0.9, z - 0.8),
                bx(-8.2, 8.2, y + s as f64 * 0.5 - 0.3, y + s as f64 * 0.5 + 0.3, z + 0.0, z + 0.5),
                bx(-8.2, 8.2, y - s as f64 * 1.6 - 0.3, y - s as f64 * 1.6 + 0.3, z + 1.4, z + 1.5),
            ]));
        }
    }
    let mut cu = Vec::new();
    for [s, zt] in [tops.0, tops.1] {
        let pr = tower(zt);
        let rr = |z: f64| profile(&pr, z);
        for a in if s < 0.0 { [-20.0, -65.0, -110.0, -160.0] } else { [20.0, 65.0, 110.0, 160.0] } {
            let z = zw + 5.0;
            let (f, c) = lancet(
                cfg,
                s * cx,
                cy,
                a,
                z,
                3.0,
                11.0,
                rr(z) + 0.7,
                rr(z) - 3.0,
                false,
                0.7,
                (rr(z) - rr(z + 11.0)) / 11.0,
                1.4,
            );
            roof.push(f);
            cu.push(c);
        }
        roof.push(seat_plug(cfg, s * cx, cy, r1, zw, 180.0, r1 - 2.2));
    }
    let mut roof = diff(&union(&roof), &cu);
    let rl = cfg.pick(0.6, 0.75);
    // crystal in four claws
    for [s, zt] in [tops.0, tops.1] {
        let mut add_ = vec![
            crystal(cfg, s * cx, cy, zt, 2.0, 15.0, 0.0, 0.0, 0.0),
            crystal(cfg, s * cx + 1.2, cy - 0.6, zt - 0.4, 1.2, 8.5, 14.0, 60.0, 0.0),
            crystal(cfg, s * cx - 1.2, cy + 0.6, zt - 0.4, 1.1, 7.0, 14.0, 240.0, 0.0),
        ];
        for k in 0..4 {
            let p = [[2.2, -2.0], [4.0, 2.0], [3.2, 5.2]]
                .into_iter()
                .map(|[q, dz]| up(polar(s * cx, cy, q, 45.0 + (90 * k) as f64), zt + dz))
                .collect::<Vec<_>>();
            add_.extend((0..2).map(|i| {
                hull(&[
                    {
                        let p = p[i as usize];
                        ball(cfg, p[0], p[1], p[2], rl * (1.3 - 0.25 * i as f64), [1.0, 1.0, 1.0], 12)
                    },
                    {
                        let p = p[(i + 1) as usize];
                        ball(cfg, p[0], p[1], p[2], rl * (1.05 - 0.2 * i as f64), [1.0, 1.0, 1.0], 12)
                    },
                ])
            }));
        }
        roof = union(&[vec![roof.clone()], add_].concat());
    }
    filled(vec![("base", base), ("roof", &roof ^ &lim)])
}

/// Three curved stone benches stepping up to the wall between the angles a0..a1.
fn tiers(_cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, a0: f64, a1: f64) -> Manifold {
    let mut out = Vec::new();
    for V3([ro, ri, h]) in [v(r + 0.6, r - 3.6, 7.6), v(r - 3.5, r - 6.9, 5.0), v(r - 6.8, r - 10.0, 2.4)] {
        out.push(&cyl(0.0, 0.0, z - 0.3, ro, h + 0.3, 96) - &cyl(0.0, 0.0, z - 1.0, ri, 20.0, 96));
        // nosing
        out.push(&cyl(0.0, 0.0, z + h - 0.9, ri + 0.4, 0.9, 96) - &cyl(0.0, 0.0, z + h - 2.0, ri - 0.45, 4.0, 96));
    }
    let n = 10;
    let wedge = Manifold::extrude(
        &section(
            &[
                vec![[0.0, 0.0]],
                (0..n + 1).map(|k| polar(0.0, 0.0, 40.0, a0 + (a1 - a0) * k as f64 / n as f64)).collect::<Vec<_>>(),
            ]
            .concat(),
        ),
        60.0,
    )
    .translate(0.0, 0.0, -5.0);
    let m = &union(&out) ^ &wedge;
    m.translate(x, y, 0.0)
}

fn lectern(cfg: &Cfg, x: f64, y: f64, z: f64, ang: f64) -> Manifold {
    let mut m = vec![
        lathe(cfg, &[[0.0, -0.3], [2.0, -0.3], [2.0, 0.6], [1.0, 1.8], [0.9, 7.0], [1.7, 8.2], [0.0, 8.2]], 0.0, 0.0, z, 32),
        hull(&[
            bx(-1.2, 1.2, -0.8, 0.8, z + 7.6, z + 7.7),
            bx(-2.8, 2.8, -2.0, -1.9, z + 9.2, z + 10.4),
            bx(-2.8, 2.8, 1.9, 2.0, z + 11.6, z + 12.8),
        ]),
    ];
    // open book
    for s in [-1.0, 1.0] {
        let [a, b] = minmax(s * 0.05, s * 2.2);
        m.push(hull(&[bx(a, b, -1.5, -1.4, z + 10.4, z + 11.5 + 0.0), bx(a, b, 1.4, 1.5, z + 12.2, z + 13.3)]));
    }
    turn(&union(&m), x, y, ang)
}

/// Summoning circle: grooves of two rings, a seven-pointed star and rune ticks, and seven candles.
fn summon(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64) -> (Manifold, Manifold) {
    let g = cfg.pick(0.4, 0.55);
    let ring = |q: f64| &cyl(x, y, z - 0.45, q + g / 2.0, 2.0, 96) - &cyl(x, y, z - 1.0, q - g / 2.0, 4.0, 96);
    let mut c = vec![ring(r), ring(r - 1.8), ring(2.0)];
    let pts = (0..7).map(|k| polar(x, y, r - 1.8, (360 * k) as f64 / 7.0)).collect::<Vec<_>>();
    for k in 0..7 {
        let [ax, ay] = pts[k as usize];
        let [bx_, by] = pts[((k + 3) % 7) as usize];
        let l = (bx_ - ax).hypot(by - ay);
        c.push(
            bx(0.0, l, -g / 2.0, g / 2.0, z - 0.45, z + 1.0)
                .rotate(0.0, 0.0, (by - ay).atan2(bx_ - ax).to_degrees())
                .translate(ax, ay, 0.0),
        );
    }
    c.extend((0..14).map(|k| {
        turn(
            &bx(-g / 2.0, g / 2.0, -r + 0.2, -r + 1.6, z - 0.45, z + 1.0),
            x,
            y,
            360.0 * (k as f64 + 0.5) / 14.0 + (6 * (k % 2)) as f64,
        )
    }));
    let mut cand = Vec::new();
    for k in 0..7 {
        let [px, py] = polar(x, y, r + 0.2, 360.0 * (k as f64 + 0.5) / 7.0);
        cand.push(lathe(
            cfg,
            &[
                [0.0, -0.3],
                [1.2, -0.3],
                [1.0, 0.5],
                [0.65, 0.6],
                [0.65, 2.2 + 0.7 * (k % 3) as f64],
                [0.45, 2.8 + 0.7 * (k % 3) as f64],
                [0.0, 3.6 + 0.7 * (k % 3) as f64],
            ],
            px,
            py,
            z,
            16,
        ));
    }
    (union(&c), union(&cand))
}

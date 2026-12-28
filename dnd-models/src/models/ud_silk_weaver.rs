//! Spider-Silk Weaver (#106), 2x2. Pieces: base, roof.
use crate::geom::{linspace, v, V3};
use crate::kits::cavern::{cocoon, path, paving};
use crate::kits::underdark::{
    ball, basket, bracket, cave_plate, crescent, crystals, filled, foot, fungi, glow_lamp, lathe, polar, portal, profile, rock,
    room, seat_cut, seat_plug, spider, spire, stool, turn, up, web_panel, Area, PH,
};
use crate::kits::village::{arange, bx, cyl, cyl_x, cyl_y, diff, hull, make_room, minmax, rod, union};
use crate::kits::village_walls::pointed_shape;
use crate::rng::Rng;
use crate::sdf::add;
use crate::{Built, Cfg, Manifold, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 106;
    let mut rng = Rng::new(seed as u64);
    let (cx, cy, zw) = (0.0, 3.4, 40.0);
    let pf = vec![[0.0, 21.3], [5.0, 20.4], [zw, 19.6]];
    let r = |z: f64| profile(&pf, z);
    let plate = cave_plate(
        cfg,
        2.0,
        2.0,
        seed,
        &[Area::Disc([0.0, -20.0, 6.0])],
        &[[15.4, -20.8, 3.8, 2.4]],
        &[
            [-22.0, -21.5, 11.0, 2.1],
            [-17.5, -23.0, 6.0, 1.4],
            [22.6, -20.8, 8.0, 1.8],
            [22.0, 22.4, 10.0, 2.0],
            [-22.4, 22.6, 7.0, 1.7],
        ],
        Vec::new(),
        0.7,
        0.2,
    );
    let body = rock(cfg, &[add(spire(cx, cy, &pf, seed, 17.0, 0.8, [0.0, 0.0]), 0.0)], 0.3);
    let (r0, r1) = (r(PH) - 3.4, r(zw) - 3.0);
    let (ps, pc) = portal(cfg, 12.0, 31.0, cy - r(2.0) - 1.3, cy - 12.0, PH, 0.0, "none");
    let (mut fr, mut cu) = (vec![ps], vec![pc]);
    let mut webs = Vec::new();
    for a in [55.0, 125.0, 180.0, -125.0, -55.0] {
        let (w, h, z) = (6.4, 19.0, 14.0);
        fr.push(turn(&pointed_shape(cfg, 0.0, z, w, h, -r(z) - 0.9, -r(z) + 5.0, 1.5, None), cx, cy, a));
        fr.push(turn(
            &hull(&[
                bx(-w / 2.0 - 2.2, w / 2.0 + 2.2, -r(z) - 1.6, -r(z) + 3.0, z - 1.7, z + 0.05),
                bx(-w / 2.0 - 1.4, w / 2.0 + 1.4, -r(z) + 1.2, -r(z) + 3.0, z - 4.4, z - 4.3),
            ]),
            cx,
            cy,
            a,
        ));
        cu.push(turn(&pointed_shape(cfg, 0.0, z, w, h, -r(z) - 5.0, -r(z) + 8.0, 0.0, None), cx, cy, a));
        webs.push(turn(&web_panel(cfg, w, h, z, -r(z) + 0.6, -r(z) + 1.9, 0.0, 9, 3, 0.4, None), cx, cy, a));
    }
    let base = diff(
        &union(&[vec![body, plate], fr].concat()),
        &[
            vec![
                room(cfg, cx, cy, r0, PH, r1, zw + 1.0, 16, 0.5),
                seat_cut(cfg, cx, cy, r1, zw, 180.0),
                paving(cfg, cx, cy, r0, PH, &mut rng),
            ],
            cu,
        ]
        .concat(),
    );
    let sg = vec![
        &cyl_y(0.0, 38.0 - 0.6, 3.4, cy - r(38.0) - 0.6, cy - r(38.0) + 2.0, 48) ^ &bx(-9.0, 9.0, -40.0, 0.0, 0.0, zw),
        &spider(cfg, 2.2, cy - r(38.0) - 1.4, cy - r(38.0)).translate(0.0, 0.0, 37.0) ^ &bx(-9.0, 9.0, -40.0, 0.0, 0.0, zw),
    ];
    // pen: low walls, a barred grating with a web across it, the spinner and an egg sac
    let (px0, _px1, py0, _py1, hp) = (2.4, 15.0, 5.6, 18.4, 10.0);
    let pen = vec![
        bx(px0 - 1.6, px0, py0 - 1.6, cy + r0 + 1.0, PH - 0.3, PH + hp),
        bx(px0 - 1.6, cx + r0 + 1.0, py0 - 1.6, py0, PH - 0.3, PH + hp),
        bx(px0 - 1.9, cx + r0 + 1.0, py0 - 1.9, py0 + 0.3, PH + hp - 0.1, PH + hp + 1.0),
        bx(px0 - 1.9, px0 + 0.3, py0 - 1.9, cy + r0 + 1.0, PH + hp - 0.1, PH + hp + 1.0),
    ];
    let (u, gw, gh) = ((px0 + 13.4) / 2.0, 9.0, 8.4);
    let op = pointed_shape(cfg, u, PH + 1.0, gw, gh, py0 - 4.0, py0 + 2.0, 0.0, None);
    let mut pen = vec![&diff(&union(&pen), &[op]) ^ &cyl(cx, cy, 0.0, r0 + 0.8, 60.0, 96)];
    pen.extend(linspace(u - 3.2, u + 3.2, 3).map(|q| {
        &bx(q - 0.55, q + 0.55, py0 - 0.9, py0 - 0.1, PH + 0.5, PH + 9.4)
            ^ &pointed_shape(cfg, u, PH + 0.5, gw, gh + 0.5, py0 - 4.0, py0 + 2.0, 0.4, None)
    }));
    pen.push(web_panel(cfg, gw, gh, PH + 1.0, py0 - cfg.pick(1.9, 2.2), py0 - 0.8, u, 8, 2, 0.4, Some(PH + 4.4)));
    pen.extend([
        giant_spider(cfg, 8.0, 10.6, PH, 0.85, 20.0),
        ball(cfg, 13.0, 8.0, PH + 1.5, 1.9, [1.0, 1.0, 1.0], 20),
        cocoon(cfg, 4.4, 16.6, PH - 0.1, 1.3, 4.6, 0.0, 0.0),
    ]);
    let inside = [
        pen,
        webs,
        vec![
            loom(cfg, -6.4, 6.4, PH, -30.0),
            stool(cfg, -8.6, 1.0, PH, 5.0, 1.9),
            silk_rack(cfg, r0 + 0.2, PH, -90.0, cx, cy),
            basket(cfg, 9.8, -3.4, PH, 2.4, 3.6, None),
            spool(cfg, -3.6, 15.6, PH, 1.7, 4.2, false),
            spool(cfg, -0.4, 17.0, PH, 1.4, 3.4, false),
            cocoon(cfg, 12.8, 0.4, PH - 0.1, 1.5, 5.2, 0.0, 0.0),
        ],
    ]
    .concat();
    let mut grow = vec![
        glow_lamp(cfg, -9.8, -22.2, PH, 11.0),
        crystals(cfg, 22.4, -8.0, PH, 5, 7.0, &mut rng, 1.1, 2.4, 26.0),
        fungi(cfg, -21.6, -12.2, PH + 0.2, &mut rng, 4, 0.9, 3.2),
        path(&[[0.0, -21.0], [1.4, -23.4]], &mut rng, PH, [1.9, 2.7]),
        cocoon(cfg, 9.2, -21.4, PH - 0.1, 1.6, 5.4, 0.0, 0.0),
        cocoon(cfg, 11.0, -23.0, PH - 0.1, 1.2, 4.0, 0.0, 0.0),
    ];
    grow.extend(
        [
            v(90.0, 16.0, 2.4),
            v(95.0, 11.0, 1.9),
            v(-90.0, 24.0, 2.4),
            v(-84.0, 19.5, 1.9),
            v(152.0, 12.0, 2.2),
            v(-152.0, 28.0, 2.2),
            v(30.0, 27.0, 2.0),
        ]
        .into_iter()
        .map(|V3([a, z, r_])| {
            let p = polar(cx, cy, r(z) + 0.4, a);
            bracket(cfg, p[0], p[1], z, r_, a)
        }),
    );
    let lim = bx(-25.2, 25.2, -25.2, 25.2, 0.0, 200.0);
    let base = &union(&[vec![base.clone()], sg, inside, grow].concat()) ^ &lim;
    // roof: fluted cone, its vent closed by a conical web
    let zr = zw + 17.0;
    let prof = vec![[zw, 19.6], [zw + 4.0, 19.2], [zr - 2.0, 9.6], [zr, 9.2]];
    let r_ = rock(cfg, &[add(spire(cx, cy, &prof, seed + 3, 17.0, 0.8, [0.0, 0.0]), 0.0)], 0.3);
    let b = r1 - 2.2;
    let r_ = diff(
        &union(&[
            r_.clone(),
            seat_plug(cfg, cx, cy, r1, zw, 180.0, 0.0),
            lathe(cfg, &[[0.0, 0.0], [9.6, 0.0], [9.6, 1.5], [0.0, 1.5]], cx, cy, zr - 0.8, 64),
        ]),
        &[lathe(
            cfg,
            &[[0.0, 0.0], [b, 0.0], [b, 4.0], [6.8, 4.0 + (b - 6.8) * 1.62], [6.8, 40.0], [0.0, 40.0]],
            cx,
            cy,
            zw - 3.1,
            64,
        )],
    );
    let s = cfg.pick(0.55, 0.65);
    let (zv, h_) = (zr + 0.2, 7.6);
    let pt = |q: f64, a: f64| up(polar(cx, cy, 8.0 * (1.0 - q) + 0.2, a), zv + h_ * q);
    let mut vent = vec![
        ball(cfg, cx, cy, zv + h_, 1.5, [1.0, 1.0, 1.0], 20),
        crescent(cfg, 1.9, -0.8, 0.8, 90.0).translate(cx, cy, zv + h_ + 2.4),
    ];
    let n = 9;
    for k in 0..n {
        let (a0, a1) = ((360 * k) as f64 / n as f64, (360 * (k + 1)) as f64 / n as f64);
        vent.push(rod(pt(0.0, a0), pt(1.0, a0), s, 10));
        for q in [0.3, 0.62] {
            let mid = (pt(q, a0) + pt(q, a1)) / 2.0 + v(0.0, 0.0, 0.7);
            vent.extend([a0, a1].into_iter().map(|a| {
                hull(&[
                    {
                        let p = pt(q, a);
                        ball(cfg, p[0], p[1], p[2], s, [1.0, 1.0, 1.0], 10)
                    },
                    ball(cfg, mid[0], mid[1], mid[2], s, [1.0, 1.0, 1.0], 10),
                ])
            }));
        }
    }
    let mut dress = Vec::new();
    let rr = |z: f64| profile(&prof, z);
    // carved web straps down the slope
    for a in (36..360).step_by(72) {
        let pts = linspace(zw + 4.4, zr - 1.0, 6).map(|z| [rr(z) + 0.6, z]).collect::<Vec<_>>();
        dress.push(turn(
            &union(
                &pts[..pts.len() - 1]
                    .iter()
                    .copied()
                    .zip(pts[1..].iter().copied())
                    .map(|([r0_, z0], [r1_, z1])| {
                        hull(&[
                            bx(-0.9, 0.9, -r0_ - 0.6, -r0_ + 1.4, z0, z0 + 0.02),
                            bx(-0.9, 0.9, -r1_ - 0.6, -r1_ + 1.4, z1, z1 + 0.02),
                        ])
                    })
                    .collect::<Vec<_>>(),
            ),
            cx,
            cy,
            a as f64,
        ));
    }
    let roof = foot(cfg, &union(&[vec![r_], vent, dress].concat()), cx, cy, r(zw), zw);
    let mut pieces = vec![("base", base), ("roof", &roof ^ &lim)];
    make_room(&mut pieces, "base", "roof", 60.0, 80.0);
    filled(pieces)
}

/// Upright loom: posts on sled feet, warp and cloth beams, warp strands, part-woven cloth with a web motif, shuttle.
fn loom(cfg: &Cfg, x: f64, y: f64, z: f64, ang: f64) -> Manifold {
    let (w, h) = (11.0, 18.0);
    let p = 1.5;
    let mut m = Vec::new();
    for s in [-1.0, 1.0] {
        let [a, b] = minmax(s * w / 2.0, s * (w / 2.0 + p));
        m.extend([
            bx(a, b, -0.75, 0.75, z - 0.3, z + h),
            hull(&[bx(a, b, -3.0, 3.0, z - 0.3, z + 0.9), bx(a, b, -0.75, 0.75, z + 3.8, z + 3.9)]),
            hull(&[
                bx(a, b, -0.75, 0.75, z + h - 0.1, z + h),
                bx((a + b) / 2.0 - 0.4, (a + b) / 2.0 + 0.4, -0.3, 0.3, z + h + 1.8, z + h + 1.9),
            ]),
        ]);
    }
    m.extend([
        cyl_x(0.0, z + 3.4, 1.25, -w / 2.0 - 0.1, w / 2.0 + 0.1, 24),
        cyl_x(0.0, z + h - 1.8, 1.35, -w / 2.0 - 0.1, w / 2.0 + 0.1, 24),
        bx(-w / 2.0, w / 2.0, -0.7, 0.7, z + 10.6, z + 11.8),
    ]);
    let t = cfg.pick(0.45, 0.6);
    let mut cloth = bx(-w / 2.0 + 0.9, w / 2.0 - 0.9, -t, t, z + 3.0, z + 10.8);
    if !cfg.fdm {
        cloth = diff(
            &cloth,
            &[-1.0, 1.0]
                .into_iter()
                .flat_map(|s| {
                    arange(z + 5.0, z + 10.4, 0.9).into_iter().map(move |q| bx(-w, w, s * t - 0.12, s * t + 0.12, q, q + 0.25))
                })
                .collect::<Vec<_>>(),
        );
    }
    m.extend([cloth, spider(cfg, 2.0, -t - 0.45, 0.0).translate(0.0, 0.0, z + 7.6)]);
    let [sw, pitch] = cfg.choose([0.8, 1.75], [1.1, 2.3]);
    let n = ((w - 1.8) / pitch) as i64;
    m.extend((0..n + 1).map(|k| {
        bx(
            -n as f64 * pitch / 2.0 + k as f64 * pitch - sw / 2.0,
            -n as f64 * pitch / 2.0 + k as f64 * pitch + sw / 2.0,
            -0.45,
            0.45,
            z + 10.5,
            z + h - 1.6,
        )
    }));
    m.push(hull(&[bx(-1.4, 1.4, -1.6, -0.6, z + cfg.pick(10.9, 10.5), z + 11.7), bx(-2.6, 2.6, -1.2, -0.8, z + 11.0, z + 11.5)]));
    turn(&union(&m), x, y, ang)
}

fn spool(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64, lying: bool) -> Manifold {
    let e = cfg.pick(0.6, 1.2);
    let m = lathe(
        cfg,
        &[
            [0.0, 0.0],
            [r, 0.0],
            [r, e],
            [r * 0.72, e + 0.2],
            [r * 0.86, h / 2.0],
            [r * 0.72, h - e - 0.2],
            [r, h - e],
            [r, h],
            [0.0, h],
        ],
        0.0,
        0.0,
        0.0,
        24,
    );
    if lying {
        m.rotate(90.0, 0.0, 0.0).translate(x, y + h / 2.0, z + r)
    } else {
        m.translate(x, y, z - 0.05)
    }
}

/// Crouching giant spider (scenery), body radius about 3 s.
fn giant_spider(cfg: &Cfg, x: f64, y: f64, z: f64, s: f64, ang: f64) -> Manifold {
    let r = cfg.pick(0.6, 0.72);
    let mut m = vec![
        ball(cfg, 0.0, 2.8 * s, z + 3.3 * s, 2.9 * s, [0.9, 1.1, 0.9], 20),
        ball(cfg, 0.0, -1.2 * s, z + 2.6 * s, 1.8 * s, [1.0, 1.1, 0.8], 20),
        ball(cfg, 0.0, 1.0 * s, z + 1.0 * s, 1.5 * s, [1.0, 1.6, 1.0], 20),
    ];
    m.extend([-0.75, 0.75].into_iter().map(|q| ball(cfg, q * s, -2.9 * s, z + 3.1 * s, 0.42 * s + 0.1, [1.0, 1.0, 1.0], 10)));
    m.extend([-1.0, 1.0].into_iter().map(|q| {
        hull(&[
            ball(cfg, q * s * 0.6, -2.6 * s, z + 2.0 * s, 0.6, [1.0, 1.0, 1.0], 10),
            ball(cfg, q * s * 0.5, -3.3 * s, z + 0.5, 0.45, [1.0, 1.0, 1.0], 10),
        ])
    }));
    for sx in [-1.0, 1.0] {
        for [ky, fy] in [[-3.4, -5.2], [-1.4, -2.2], [0.8, 1.4], [3.0, 5.0]] {
            let (a, k, f) = (
                v(sx * 1.2 * s, (-1.2 + 0.3 * ky) * s, z + 2.6 * s),
                v(sx * 3.6 * s, ky * s, z + 5.0 * s),
                v(sx * 5.0 * s, fy * s, z + 0.1),
            );
            m.extend([
                hull(&[
                    ball(cfg, a[0], a[1], a[2], r * 1.15, [1.0, 1.0, 1.0], 12),
                    ball(cfg, k[0], k[1], k[2], r, [1.0, 1.0, 1.0], 12),
                ]),
                hull(&[
                    ball(cfg, k[0], k[1], k[2], r, [1.0, 1.0, 1.0], 12),
                    ball(cfg, f[0], f[1], f[2], r * 0.85, [1.0, 1.0, 1.0], 12),
                ]),
            ]);
        }
    }
    turn(&union(&m), x, y, ang)
}

/// Open rack against a round wall: uprights and three shelves of spools and cocoons.
fn silk_rack(cfg: &Cfg, r_in: f64, z: f64, ang: f64, cx: f64, cy: f64) -> Manifold {
    let (w, dep) = (12.5, 4.4);
    let ya = -(r_in.powi(2) - (w / 2.0_f64).powi(2)).sqrt() + dep;
    let mut m = [-1.0, 1.0]
        .into_iter()
        .map(|s| bx(s * (w / 2.0 - 0.7) - 0.7, s * (w / 2.0 - 0.7) + 0.7, -r_in - 0.5, ya, z - 0.3, z + 22.0))
        .collect::<Vec<_>>();
    let b = cfg.pick(1.2, 1.4);
    for q in [3.0, 9.6, 16.2].into_iter() {
        m.push(bx(-w / 2.0, w / 2.0, -r_in - 0.5, ya, z + q, z + q + b));
        m.push(hull(&[
            bx(-w / 2.0, w / 2.0, -r_in - 0.5, -r_in + 1.4, z + q - 2.4, z + q - 2.3),
            bx(-w / 2.0, w / 2.0, -r_in - 0.5, ya - 0.6, z + q, z + q + 0.1),
        ]));
    }
    let yy = ya - 1.7;
    let mut zz = z + 3.0 + b;
    m.extend([-3.9, -0.9, 2.1].into_iter().map(|u| spool(cfg, u, yy, zz, 1.35, 3.6, false)));
    m.extend([spool(cfg, 4.4, yy, zz, 0.95, 2.6, false)]);
    zz += 6.6;
    m.extend([-3.6, 0.0, 3.6].into_iter().map(|u| cocoon(cfg, u, yy, zz - 0.1, 1.35, 4.4, 0.0, 0.0)));
    zz += 6.6;
    m.extend([-3.8, -1.3, 1.2].into_iter().map(|u| spool(cfg, u, yy + 0.1, zz - 0.1, 1.2, 3.0, true)));
    m.extend([spool(cfg, -2.55, yy + 0.1, zz + 1.8, 1.2, 3.0, true), cocoon(cfg, 4.0, yy, zz - 0.1, 1.2, 3.8, 0.0, 0.0)]);
    turn(&(&union(&m) ^ &cyl(0.0, 0.0, z - 2.0, r_in + 0.7, 40.0, 96)), cx, cy, ang)
}

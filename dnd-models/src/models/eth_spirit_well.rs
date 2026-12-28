//! Spirit Well (#1505), 2x2. One piece.
use crate::geom::rot;
use crate::geom::{M3, V3, linspace, modulo, v};
use crate::kits::eth::{Drift, bank, curl, drift, extrude, mark, mist_plate, shard, star, wisp};
use crate::kits::eth_house::star_finial;
use crate::kits::underdark::Area;
use crate::kits::underdark::{PH, ball, crystal, filled, lathe, polar, rock, turn};
use crate::kits::village::sign;
use crate::kits::village::{arange, bx, cyl, diff, hull, hull_points, minmax, section, union};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Func, Local, Op, add, sub};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// half size of a 2-square plate, less a hair
const LIM2: f64 = 25.3;
/// rim of the well, outside and inside
const RI: f64 = 8.4;
/// rim of the well, outside and inside
const RO: f64 = 13.4;
/// the two steps
const Z2: f64 = PH + 4.4;
/// the two steps
const Z1: f64 = PH + 2.2;
/// top of the rim
const ZR: f64 = PH + 11.0;
/// floor of the shaft
const SKY: f64 = PH + 1.2;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1505;
    let mut rng = Rng::new(seed);
    let l = LIM2;
    let mut ops = Vec::new();
    for [x, y, q, h] in [
        [-22.0, -21.5, 4.0, 4.2],
        [22.0, -21.0, 4.4, 4.0],
        [-21.5, 21.5, 4.6, 4.8],
        [14.5, 21.8, 4.0, 3.0],
        [22.4, 11.5, 3.4, 2.8],
        [-23.0, -9.5, 2.6, 2.4],
        [23.0, -8.5, 2.6, 2.2],
    ] {
        ops.extend(bank(x, y, q, h, &mut rng, 6));
    }
    let plate = mist_plate(
        cfg,
        2,
        2,
        seed,
        &[Area::Disc([0.0, 0.0, 20.0]), Area::Rect([-6.5, 6.5, -26.0, -18.0]), Area::Rect([-6.5, 6.5, 18.0, 26.0])],
        &[[-14.6, -22.0, 3.6, 1.0], [15.0, -22.0, 3.6, -1.0], [-22.0, 14.0, 3.4, 1.0]],
        ops,
        0.3,
    )?;
    let ground = union(&[plate, steps(cfg, &mut rng)]);
    let ground = &ground - &cyl(0.0, 0.0, PH - 0.5, RI, 60.0, cfg.seg(96));
    let mut parts = vec![ground, rim(cfg, &mut rng), sky(cfg, &mut rng), arch(cfg, &mut rng)];
    // the broken quarter of the steps drifts away
    parts.extend([
        drift(
            cfg,
            &[v(12.6, 13.6, PH + 1.5), v(16.8, 15.8, 9.5), v(19.6, 17.8, 16.0), v(18.0, 20.6, 23.0)],
            &mut rng,
            Drift { n: 4, size: [4.4, 2.4], r: 1.0, end: 5.0, ang: 150.0 },
        ),
        drift(
            cfg,
            &[v(17.6, 9.8, PH + 0.8), v(21.2, 12.2, 8.0), v(22.6, 15.0, 13.0)],
            &mut rng,
            Drift { n: 2, size: [3.6, 2.6], r: 0.9, end: 3.6, ang: 100.0 },
        ),
        shard(v(16.6, 12.4, PH + 1.8), 4.4, &mut rng),
        shard(v(12.0, 17.4, PH + 1.4), 3.6, &mut rng),
    ]);
    for (k, a) in [-48.0, 58.0, 236.0].into_iter().enumerate() {
        parts.push({
            let p = polar(0.0, 0.0, if k < 2 { 19.0 } else { 18.8 }, a);
            bowl(cfg, p[0], p[1], Z1, k as f64, &mut rng)
        });
    }
    parts.push({
        let p = polar(0.0, 0.0, 19.0, 208.0);
        bowl(cfg, p[0], p[1], Z1, 3.0, &mut rng)
    });
    parts.extend([
        curl(cfg, v(-22.6, -17.0, PH + 0.4), 7.0, 100.0, 1.0),
        curl(cfg, v(22.4, -16.6, PH + 0.4), 6.4, 80.0, 0.95),
        curl(cfg, v(-20.4, 22.6, PH + 1.0), 8.0, 0.0, 1.05),
        curl(cfg, v(-23.2, 6.0, PH), 5.0, -90.0, 0.9),
    ]);
    // breath of the well spilling over the rim
    parts.extend([
        wisp(
            cfg,
            &[
                v(4.6, -6.4, ZR - 2.0),
                v(6.6, -9.0, ZR + 0.9),
                v(9.2, -12.6, ZR + 0.7),
                v(10.6, -14.6, ZR - 2.6),
                v(11.4, -15.6, Z2 + 0.8),
                v(13.4, -16.6, Z2 + 0.1),
            ],
            1.1,
            0.8,
            14,
        ),
        wisp(
            cfg,
            &[
                v(-5.6, 5.6, ZR - 2.0),
                v(-7.6, 8.0, ZR + 0.9),
                v(-9.4, 11.0, ZR + 0.7),
                v(-10.6, 12.6, ZR - 2.6),
                v(-11.4, 13.6, Z2 + 0.8),
                v(-12.8, 14.8, Z2 + 0.1),
            ],
            1.1,
            0.8,
            14,
        ),
    ]);
    parts.push(spirits(cfg, seed));
    filled(vec![("well", &union(&parts) ^ &bx(-l, l, -l, l, 0.0, 90.0))])
}

fn ring(cfg: &Cfg, r0: f64, r1: f64, z0: f64, z1: f64, seg: i64) -> Manifold {
    &cyl(0.0, 0.0, z0, r1, z1 - z0, cfg.seg(seg as usize)) - &cyl(0.0, 0.0, z0 - 1.0, r0, z1 - z0 + 2.0, cfg.seg(seg as usize))
}

/// Ring block from angle a0 to a1 (degrees from the front, counterclockwise seen from above), its sides moved in by g.
fn sector(r0: f64, r1: f64, a0: f64, a1: f64, z0: f64, z1: f64, g: f64) -> Manifold {
    let n = 6;
    let mut p = Vec::new();
    for (r, aa) in
        [(r1, linspace(a0, a1, n as usize).collect::<Vec<_>>()), (r0, linspace(a1, a0, n as usize).collect::<Vec<_>>())]
    {
        let e = (g / r).to_degrees();
        p.extend(aa.into_iter().map(|a| polar(0.0, 0.0, r, a.max(a0 + e).min(a1 - e))));
    }
    extrude(&section(&p), z0, z1)
}

/// Round platform of two steps in separate slabs. Broad flights in front and at the back; the rear right quarter has begun
/// to break up and float off.
fn steps(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut out = vec![
        cyl(0.0, 0.0, PH - 1.0, 21.2, Z1 - PH + 0.6, cfg.seg(128)),
        cyl(0.0, 0.0, PH - 1.0, 17.0, Z2 - PH + 0.6, cfg.seg(128)),
    ];
    let gone = |a: f64| 118.0 < modulo(a, 360.0) && modulo(a, 360.0) < 158.0;
    let e = cfg.pick(0.28, 0.4);
    for (r0, r1, z, n, off) in [(16.0, 21.8, Z1, cfg.choose(18, 12), 0.0), (12.0, 17.6, Z2, cfg.choose(14, 10), 6.0)] {
        for i in 0..n {
            let (k, n) = (i, n as f64);
            let i = i as f64;
            let a = 360.0 * i / n + off;
            if gone(a + 180.0 / n) {
                continue;
            }
            let h = rng.uniform(-0.12, 0.12);
            let b = sector(r0, r1, a, a + 360.0 / n, z - 1.5, z + h, e);
            out.push(b);
            // marks on the risers and stars let into the treads
            if r1 > 20.0 {
                let [x, y] = polar(0.0, 0.0, 19.7, a + 180.0 / n);
                if k % 3 == 1 {
                    out.push(
                        extrude(&star(cfg, 1.35, 8, 0.4), z - 0.3, z + h + cfg.pick(0.35, 0.5))
                            .rotate(0.0, 0.0, a)
                            .translate(x, y, 0.0),
                    );
                }
            }
        }
    }
    // flights up to the rim in front and at the back
    for s in [-1.0, 1.0] {
        for V3([y0, y1, z]) in [v(21.0, 24.4, PH + 1.1), v(16.8, 18.7, Z1 + 1.1)] {
            for [x0, x1] in [[-5.6, -1.7], [-1.6, 2.2], [2.3, 5.6]] {
                let [ya, yb] = minmax(s * y0, s * y1);
                let q = [x0 + 0.1, x1 - 0.1, ya, yb];
                out.push(hull_points(&{
                    let mut list = Vec::new();
                    for [h, g] in [[z - 1.6, 0.0], [z - 0.3, 0.0], [z, 0.3]] {
                        for x in [q[0] + g, q[1] - g] {
                            for y in [q[2] + g, q[3] - g] {
                                list.push(v(x, y, h));
                            }
                        }
                    }
                    list
                }));
            }
        }
    }
    let m = union(&out);
    let cut = vec![sector(18.4, 30.0, 112.0, 162.0, PH + 0.4, 60.0, 0.0), sector(14.9, 30.0, 122.0, 150.0, PH + 1.6, 60.0, 0.0)];
    diff(&m, &cut)
}

/// Curb: battered ashlar, marks in roundels, and star tracery round the top.
fn rim(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let e = cfg.pick(0.2, 0.32);
    let z0 = Z2 - 0.8;
    let mut out = vec![ring(cfg, RI, RO - 0.55, SKY - 1.0, ZR - 1.8, 96)];
    let zs = [z0, Z2 + 2.3, ZR - 1.7];
    for (k, (a, b)) in zs[..2].iter().copied().zip(zs[1..].iter().copied()).enumerate() {
        let n = 16;
        for i in 0..n {
            let t = 360.0 * (i as f64 + 0.5 * k as f64) / n as f64 + rng.uniform(-1.5, 1.5);
            out.push(sector(
                RI + 1.0,
                RO + rng.uniform(-0.12, 0.18),
                t,
                t + 360.0 / n as f64 - 0.6,
                a + (if k != 0 { e } else { 0.0 }),
                b - e / 2.0,
                e,
            ));
        }
    }
    // moulded coping: flares at 45 degrees, flat on top
    out.push(lathe(
        cfg,
        &[
            [RI, ZR - 3.0],
            [RO - 0.6, ZR - 3.0],
            [RO + 0.9, ZR - 1.5],
            [RO + 0.9, ZR - 0.3],
            [RO + 0.6, ZR],
            [RI + 0.3, ZR],
            [RI, ZR - 0.3],
        ],
        0.0,
        0.0,
        0.0,
        128,
    ));
    let h = cfg.pick(0.45, 0.6);
    let w = cfg.pick(0.6, 1.2);
    // tracery: two rings, stars between, links from star to star
    for r in [RI + 0.8, RO - 0.2] {
        out.push(ring(cfg, r - w / 2.0, r + w / 2.0, ZR - 0.5, ZR + h, 128));
    }
    let (n, rm) = (12, (RI + RO + 0.6) / 2.0);
    for i in 0..n {
        let a = 360.0 * (i as f64 + 0.5) / n as f64;
        let [x, y] = polar(0.0, 0.0, rm, a);
        let big = i % 2 == 0;
        out.push(
            extrude(
                &{
                    let (r, k) = if big { cfg.choose((2.05, 8), (2.35, 4)) } else { (cfg.pick(1.45, 1.8), 4) };
                    star(cfg, r, k, 0.4)
                },
                ZR - 0.5,
                ZR + h + 0.1,
            )
            .rotate(0.0, 0.0, a)
            .translate(x, y, 0.0),
        );
        if !big || !cfg.fdm {
            let p = linspace(0.0, 1.0, 9)
                .map(|t| polar(0.0, 0.0, rm + 0.75 * (2.0 * PI * t).sin(), a + 360.0 / n as f64 * t))
                .collect::<Vec<_>>();
            for (p_, q) in p[..p.len() - 1].iter().copied().zip(p[1..].iter().copied()) {
                out.push(hull(&[
                    cyl(p_[0], p_[1], ZR - 0.5, w / 2.0, h + 0.4, 12),
                    cyl(q[0], q[1], ZR - 0.5, w / 2.0, h + 0.4, 12),
                ]));
            }
        }
    }
    // roundels with invented marks
    for i in 0..8 {
        let m = mark(cfg, i, 1.75, -0.6, 0.45).translate(0.0, -RO, Z2 + 2.7);
        let d = cyl(0.0, 0.0, -1.0, 2.75, 1.25, cfg.seg(40)).rotate(90.0, 0.0, 0.0).translate(0.0, -RO, Z2 + 2.7);
        out.push(turn(&union(&[d, m]), 0.0, 0.0, (45 * i) as f64 + 22.5));
    }
    union(&out)
}

/// Floor of the shaft: another night sky, stars standing in a spiral of cloud.
fn sky(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut out = vec![cyl(0.0, 0.0, PH - 1.0, RI + 0.5, SKY - PH + 1.0, cfg.seg(96))];
    let w = cfg.pick(0.7, 1.1);
    for arm in 0..3 {
        let p =
            linspace(0.0, 1.0, 14).map(|t| polar(0.0, 0.0, 2.4 + 5.6 * t, (120 * arm) as f64 + 150.0 * t)).collect::<Vec<_>>();
        for (p_, q) in p[..p.len() - 1].iter().copied().zip(p[1..].iter().copied()) {
            out.push(hull(&[cyl(p_[0], p_[1], SKY - 0.5, w, 1.0, 14), cyl(q[0], q[1], SKY - 0.5, w, 1.0, 14)]));
        }
        for [t, r] in [[0.2, 1.0], [0.55, 1.3], [0.88, 0.95]] {
            let [x, y] = polar(0.0, 0.0, 2.6 + 5.0 * t, (120 * arm) as f64 + 150.0 * t + 62.0);
            out.push(
                extrude(&star(cfg, r, 4, 0.4), SKY - 0.5, SKY + 0.8)
                    .rotate(0.0, 0.0, rng.uniform(0.0, 90.0))
                    .translate(x, y, 0.0),
            );
        }
    }
    union(&out)
}

/// Hooded spirit as SDF ops. c: middle of the head; yaw, pitch turn it; wail: how far the mouth is open; arms: list of
/// (elbow, hand) points; root: where its shroud leaves the column of mist.
fn spirit(cfg: &Cfg, c: V3, yaw: f64, pitch: f64, s: f64, wail: f64, arms: &[(f64, V3, V3, V3)], root: V3) -> Vec<Op> {
    let l = Local { c, r: rot(0.0, 0.0, yaw) * rot(pitch, 0.0, 0.0), s };
    let neck = l.p(v(0.0, 0.7, -2.6));
    let sh = l.p(v(0.0, 0.9, -4.6));
    let mut ops = vec![
        add(Cone(root, sh, 3.3 * s, 2.5 * s), 1.6),
        add(Ellipsoid(sh, v(3.5, 2.0, 1.7) * s, l.r), 1.0),
        add(Cone(sh, neck, 1.7 * s, 1.3 * s), 0.8),
        add(l.ball(v(0.0, 0.35, 0.35), v(2.35, 2.6, 2.75)), 0.7),
        add(l.ball(v(0.0, -0.7, -1.5 - 0.3 * wail), v(1.6, 1.6, 1.7 + 0.35 * wail)), 0.7),
        // wisp trailing off the crown
        add(l.cone(v(0.0, 1.6, 1.4), v(0.0, 4.4, 2.7), 1.6, 0.6), 1.0),
    ];
    for x in [-1.0, 1.0] {
        ops.extend([
            add(l.ball(v(x * 1.15, -1.75, -0.55), v(0.75, 0.6, 0.55)), 0.4),
            add(l.cone(v(x * 0.35, -2.2, 0.95), v(x * 1.6, -1.7, 0.75 - 0.35 * wail), 0.36, 0.3), 0.3),
            sub(l.ell(v(x * 0.95, -2.35, 0.2), v(0.66, 0.85, 0.62 + 0.12 * wail), rot(0.0, x * 14.0, 0.0)), 0.25),
        ]);
    }
    ops.extend([
        add(l.cone(v(0.0, -2.2, 0.35), v(0.0, -2.65, -0.65), 0.3, 0.42), 0.2),
        sub(l.ball(v(0.0, -2.35, -1.95 - 0.25 * wail), v(0.5 + 0.22 * wail, 0.95, 0.35 + 0.6 * wail)), 0.2),
    ]);
    // folds of the shroud
    for k in 0..cfg.choose(5, 0) {
        let (sa, ca) = (-0.9 + 0.45 * k as f64).sin_cos();
        let (a, b) = (sh + l.r * v(2.3 * sa, -2.3 * ca, -0.5) * s, root + l.r * v(3.4 * sa, -3.4 * ca, 0.0) * s);
        ops.push(sub(Cone(a, b, 0.28 * s, 0.4 * s), 0.35));
    }
    for &(sx, elbow, hand, palm) in arms {
        let shoulder = sh + l.r * v(sx * 2.6, 0.0, 0.2) * s;
        let d = (hand - elbow) / (hand - elbow).len();
        ops.extend([
            add(Cone(shoulder, elbow, 1.35 * s, 1.05 * s), 0.6),
            add(Cone(elbow, hand, 1.05 * s, cfg.pick(0.72, 0.8)), 0.3),
            // torn sleeve
            add(Cone(elbow - v(0.0, 0.0, 0.3), elbow - v(0.0, 0.0, 2.6), 0.9 * s, cfg.pick(0.4, 0.55)), 0.7),
        ]);
        // direction of the fingers
        let f = palm / palm.len();
        let side = f.cross(if f.dot(d).abs() < 0.9 { d } else { v(0.0, 0.0, 1.0) });
        let side = side / side.len();
        ops.push(add(Ellipsoid(hand + f * 0.5, v(1.0, 1.0, 0.75), M3::ID), 0.3));
        let n = cfg.choose(4, 3);
        for i in 0..n {
            let o = (i as f64 - (n - 1) as f64 / 2.0) * cfg.pick(0.62, 1.0);
            let (a, b) = (hand + f * 0.6 + side * o, hand + f * 2.0 + side * (o * 1.45));
            let e = b + (f * 0.55 - v(0.0, 0.0, if f[2] < 0.5 { 0.75 } else { -0.2 })) * 1.3;
            let rf = cfg.pick(0.4, 0.6);
            ops.extend([add(Cone(a, b, rf * 1.1, rf), 0.12), add(Cone(b, e, rf, rf * 0.9), 0.08)]);
        }
        // thumb
        let k = sign(sx);
        ops.push(add(Cone(hand + side * (0.8 * k), hand + f * 1.3 + side * (1.9 * k), 0.45, cfg.pick(0.4, 0.55)), 0.2));
    }
    ops
}

fn spirits(cfg: &Cfg, seed: u64) -> Manifold {
    let n1 = Noise3::new(3.6, seed);
    // twisting mist: a spread foot, slim waist, wide head
    let column = move |V3([gx, gy, gz]): V3| {
        let t = ((gz - SKY) / 22.0).clamp(0.0, 1.0);
        let (dx, dy) = (gx - 0.5 * (4.0 * t).sin(), gy - 0.6 - 0.8 * t);
        let (a, r) = (dy.atan2(dx), (dx * dx + dy * dy).sqrt());
        let r_ = 5.8 - 5.6 * t + 3.3 * t * t;
        let fl = (2.5 * a + 5.5 * t).cos().abs();
        return ((r - r_ + 1.1 * (1.0 - (fl + 0.02).sqrt()) - 0.35 * n1.at(v(gx, gy, gz))) * 0.6)
            .max((SKY - 0.6 - gz).max((gz - SKY - 21.0 + 0.5 * r) * 0.7));
    };
    let mut ops = vec![add(Func(column, v(-9.0, -9.0, SKY - 0.6), v(9.0, 9.0, SKY + 21.0)), 0.0)];
    let top = ZR + cfg.pick(0.9, 1.0);
    // the tall one in the middle, arms thrown up; one leaning over the front of the rim; one looking back over its shoulder
    ops.extend(spirit(
        cfg,
        v(0.4, 1.0, 34.6),
        8.0,
        -14.0,
        1.08,
        1.0,
        &[
            (-1.0, v(-5.6, 0.0, 31.4), v(-6.3, -1.8, 36.2), v(-0.25, -0.2, 1.0)),
            (1.0, v(6.2, 0.4, 30.4), v(6.6, -1.6, 35.0), v(0.25, -0.25, 1.0)),
        ],
        v(0.2, 1.2, 21.0),
    ));
    ops.extend(spirit(
        cfg,
        v(-3.6, -6.4, 22.4),
        -22.0,
        12.0,
        0.92,
        0.35,
        &[
            (-1.0, v(-8.0, -5.4, 17.2), v(-9.4, -7.6, top + 0.7), v(-0.6, -0.8, -0.05)),
            (1.0, v(0.6, -7.8, 17.0), v(0.8, -10.6, top + 0.7), v(0.15, -1.0, -0.05)),
        ],
        v(-1.4, -1.6, 12.5),
    ));
    ops.extend(spirit(
        cfg,
        v(5.6, 4.6, 21.8),
        118.0,
        6.0,
        0.86,
        0.7,
        &[(1.0, v(7.2, 8.4, 16.8), v(7.0, 10.0, top + 0.7), v(0.5, 0.9, -0.05))],
        v(2.2, 2.0, 12.5),
    ));
    rock(cfg, &ops, 0.26)
}

/// Pointed arch of long faceted crystals over the well, on two clusters that stand on the platform; star at the crown.
fn arch(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut out = Vec::new();
    // foot, springing, crown
    let (xs, zs, zt) = (16.4, 20.0, 50.0);
    for s in [-1.0, 1.0] {
        // path: up the jamb, then the arc about the opposite side
        let mut p = vec![v(s * xs, 0.8, Z1 - 0.8), v(s * (xs + 0.2), 0.8, 12.0), v(s * xs, 0.8, zs)];
        let r = (xs.powi(2) + (zt - zs).powi(2)) / (2.0 * xs);
        let a1 = ((zt - zs) / r).asin();
        p.extend(
            linspace(0.0, a1, 6).collect::<Vec<_>>()[1..]
                .iter()
                .copied()
                .map(|a| v(s * (xs - r + r * a.cos()), 0.8, zs + r * a.sin())),
        );
        let r_ = linspace(2.7, 1.75, p.len()).collect::<Vec<_>>();
        // each segment is one six-sided crystal, its shoulder over the next
        for i in 0..p.len() as i64 - 1 {
            let (a, b) = (p[i as usize], p[(i + 1) as usize]);
            let d = (b - a) / (b - a).len();
            let u = v(0.0, 1.0, 0.0);
            let w = d.cross(u);
            let ring = |c: V3, q: f64, tw: f64| {
                arange(0.0, 360.0, 60.0)
                    .iter()
                    .map(|q| q + tw)
                    .map(f64::to_radians)
                    .collect::<Vec<_>>()
                    .into_iter()
                    .map(|t| c + (u * t.cos() + w * t.sin()) * q)
                    .collect::<Vec<_>>()
            };
            let tw = 14 * i;
            let l = (b - a).len();
            out.push(hull_points(
                &[
                    ring(a - d * 0.5, r_[i as usize] * 0.74, tw as f64),
                    ring(a + d * l * 0.72, r_[i as usize], tw as f64),
                    ring(b + d * 0.7, r_[i as usize] * 0.52, tw as f64),
                ]
                .concat(),
            ));
            // splinters along the outer side
            if 1 <= i && i < p.len() as i64 - 1 {
                let o = v(s * d[2], 0.0, -s * d[0]);
                let c = a + d * l * 0.35;
                let mut e = d * 0.88 + o * 0.45;
                e = e / e.len();
                let (h, q) = (5.4 - 0.4 * i as f64, cfg.pick(0.85, 1.1));
                let f = vec![v(0.0, 1.0, 0.0), e.cross(v(0.0, 1.0, 0.0))];
                let rr = |c: V3, q: f64| {
                    arange(0.0, 360.0, 60.0)
                        .into_iter()
                        .map(f64::to_radians)
                        .collect::<Vec<_>>()
                        .into_iter()
                        .map(|t| c + (f[0] * t.cos() + f[1] * t.sin()) * q)
                        .collect::<Vec<_>>()
                };
                out.push(hull_points(
                    &[
                        rr(c + o * r_[i as usize] * 0.4, q * 0.8),
                        rr(c + o * r_[i as usize] * 0.6 + e * h * 0.7, q),
                        rr(c + o * r_[i as usize] * 0.6 + e * h, q * cfg.pick(0.3, 0.55)),
                    ]
                    .concat(),
                ));
            }
        }
        for (k, [dx, dy, h, q, tilt, a]) in [
            [2.6, 0.8, 13.0, 1.35, 9.0, 90.0],
            [0.6, 3.6, 16.0, 1.6, 6.0, 180.0],
            [0.8, -2.8, 9.5, 1.35, 9.0, 0.0],
            [3.0, 3.4, 8.0, 1.1, 16.0, 135.0],
            [2.8, -2.0, 6.2, 1.05, 20.0, 45.0],
        ]
        .into_iter()
        .enumerate()
        {
            let ang = if s > 0.0 { a } else { -a };
            out.push(crystal(
                cfg,
                s * (xs + dx),
                0.8 + dy,
                Z1 - 1.0,
                q * cfg.pick(1.0, 1.2),
                h + rng.uniform(-0.8, 0.8),
                tilt,
                ang,
                17.0 * k as f64,
            ));
        }
    }
    out.push(ball(cfg, 0.0, 0.8, zt - 0.3, 2.1, [1.0, 1.0, 1.0], 8));
    out.push(star_finial(cfg, 0.0, 0.8, zt + 0.6, 4.0, 1.2));
    union(&out)
}

/// Offering bowl on a foot: kind 0 fruit, 1 coins, 2 a pale flame, 3 a rose of crystal.
fn bowl(cfg: &Cfg, x: f64, y: f64, z: f64, kind: f64, rng: &mut Rng) -> Manifold {
    let (w, sg) = (cfg.pick(0.8, 1.6), 40);
    let mut m = vec![lathe(
        cfg,
        &[
            [0.0, -0.5],
            [1.7, -0.5],
            [1.7, 0.4],
            [1.1, 1.0],
            [1.4, 1.5],
            [2.9, 3.0],
            [2.9, 3.6],
            [2.9 - w, 3.6],
            [2.9 - w - 0.3, 2.8],
            [0.0, 2.4],
        ],
        x,
        y,
        z,
        sg as usize,
    )];
    if kind == 0.0 {
        m.extend([
            ball(cfg, x + 0.9, y, z + 3.0, 1.15, [1.0, 1.0, 1.0], 20),
            ball(cfg, x - 0.7, y + 0.8, z + 3.0, 1.05, [1.0, 1.0, 1.0], 20),
            ball(cfg, x - 0.4, y - 0.9, z + 3.0, 1.0, [1.0, 1.0, 1.0], 20),
            ball(cfg, x + 0.05, y, z + 4.1, 0.95, [1.0, 1.0, 1.0], 20),
        ]);
    } else if kind == 1.0 {
        for k in 0..9 {
            let (a, q) = (rng.uniform(0.0, 360.0), rng.uniform(0.0, 1.0));
            let [px, py] = polar(x, y, q, a);
            m.push(
                cyl(0.0, 0.0, -0.35, 0.95, cfg.pick(0.6, 1.15), cfg.seg(24))
                    .rotate(rng.uniform(-35.0, 35.0), rng.uniform(-35.0, 35.0), 0.0)
                    .translate(px, py, z + 2.7 + 0.16 * k as f64),
            );
        }
    } else if kind == 2.0 {
        m.extend([
            lathe(
                cfg,
                &[[0.0, 2.0], [1.5, 2.2], [1.7, 3.4], [1.1, 4.8], [0.5, 6.2], [cfg.pick(0.3, 0.45), 7.2], [0.0, 7.3]],
                x,
                y,
                z,
                7,
            ),
            curl(cfg, v(x - 0.3, y, z + 2.8), 3.6, 40.0, 0.75),
        ]);
    } else {
        m.extend([crystal(cfg, x, y, z + 2.2, cfg.pick(0.75, 1.15), 5.0, 0.0, 0.0, 0.0)]);
        m.extend([cfg.choose(5, 3)].into_iter().flat_map(|n| {
            (0..n).map(move |k| {
                let p = polar(x, y, 0.9, 360.0 / n as f64 * k as f64);
                crystal(cfg, p[0], p[1], z + 2.3, cfg.pick(0.6, 0.95), 3.6, 24.0, 360.0 / n as f64 * k as f64, 0.0)
            })
        }));
    }
    union(&m)
}

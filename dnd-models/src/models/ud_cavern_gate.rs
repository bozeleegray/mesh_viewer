//! Cavern Gatehouse (#111), 3x1. Pieces: gate, portcullis, clip.
use crate::geom::{linspace, v, M3, V3};
use crate::kits::cavern::{clip, flags, merlons, niche, HY, WALK};
use crate::kits::underdark::{ball, bracket, cave_plate, crystals, filled, rock, spire, toadstool, turn, Area, PH};
use crate::kits::village::{bx, cyl_x, diff, hull_points, minmax, rod, union};
use crate::kits::village_join::dogbone_socket;
use crate::kits::village_walls::pointed_shape;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, Cone, Cuboid, Displace, Ellipsoid};
use crate::{Built, Cfg, Manifold, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 111;
    let mut rng = Rng::new(seed as u64);
    let n = Noise3::new(3.4, seed as u64);
    let disp = move |V3([gx, gy, gz]): V3| 0.7 * n.at(v(gx, gy, gz * 0.5));
    // passage width and height, gate deck
    let (w, hp, zt) = (14.0, 31.5, 41.0);
    let mut ops = [-1.0, 1.0]
        .into_iter()
        .map(|s| {
            add(
                Displace(Cuboid(v(s * 24.0, 1.6, WALK / 2.0), v(15.4, 9.6, WALK / 2.0 + 1.0), 0.8, M3::ID), disp.clone(), 0.8),
                1.6,
            )
        })
        .collect::<Vec<_>>();
    ops.push(add(Displace(Cuboid(v(0.0, 1.6, zt / 2.0), v(14.2, 9.6, zt / 2.0 + 1.0), 0.8, M3::ID), disp.clone(), 0.5), 1.6));
    let prof = |r: f64, h: f64| vec![[0.0, r * 1.25], [5.0, r], [h * 0.6, r * 0.66], [h - 6.0, r * 0.38], [h, 0.7]];
    ops.extend(
        [
            [35.0, -9.4, 3.2, 47.0],
            [-35.0, -9.4, 3.2, 45.0],
            [12.4, -10.0, 2.6, 52.0],
            [-12.4, -10.0, 2.6, 54.0],
            [30.6, 10.4, 2.4, 26.0],
            [-32.0, 10.2, 2.6, 30.0],
            [15.4, 10.6, 2.2, 20.0],
        ]
        .into_iter()
        .enumerate()
        .map(|(i, [x, y, r, h])| add(spire(x, y, &prof(r, h), seed + (7 * i) as i64, 7.0, 0.7, [0.0, 0.0]), 1.3)),
    );
    let plate = cave_plate(cfg, 3.0, 1.0, seed, &[Area::Rect([-7.0, 7.0, -13.0, 13.0])], &[], &[], ops, 0.7, 0.2);
    let lim = bx(-37.9, 37.9, -HY, HY, 0.0, 200.0);
    let body = &plate ^ &lim;
    let yf = -9.0;
    // corbelled parapet over the faces and the arch
    let mut par = Vec::new();
    for V3([a, b, z]) in [v(-37.9, -14.6, WALK), v(14.6, 37.9, WALK), v(-14.6, 14.6, zt)] {
        par.push(hull_points(
            &[a, b]
                .into_iter()
                .flat_map(|x| {
                    [[yf + 1.0, z - 5.0], [yf - 0.1, z - 5.0], [yf - 3.2, z - 1.8], [yf - 3.2, z + 1.0], [yf + 1.0, z + 1.0]]
                        .into_iter()
                        .map(move |[y, q]| v(x, y, q))
                })
                .collect::<Vec<_>>(),
        ));
        par.push(bx(a, b, yf - 3.2, yf - 0.6, z + 0.9, z + 4.2));
        let k = (((b - a) / 7.6).round_ties_even() as i64).max(2);
        let p = (b - a) / k as f64;
        for i in 0..k {
            let x = a + (i as f64 + 0.5) * p;
            // carved lozenges
            par.push(hull_points(
                &[[yf - 3.5, 0.55], [yf - 2.8, 1.0]]
                    .into_iter()
                    .flat_map(|[y, g]| {
                        [[-1.7 * g, z + 1.6], [1.7 * g, z + 1.6], [0.0, z + 1.6 - 2.1 * g], [0.0, z + 1.6 + 2.1 * g]]
                            .into_iter()
                            .map(move |[q, zz]| v(x + q, y, zz))
                    })
                    .collect::<Vec<_>>(),
            ));
            par.push(hull_points(
                &[-1.0, 1.0]
                    .into_iter()
                    .flat_map(|s| {
                        [
                            v(p * 0.31, yf - 3.2, z + 4.1),
                            v(p * 0.31, yf - 0.6, z + 4.1),
                            v(p * 0.27, yf - 3.0, z + 6.6),
                            v(p * 0.27, yf - 0.8, z + 6.6),
                            v(0.6, yf - 2.4, z + 9.4),
                            v(0.6, yf - 1.4, z + 9.4),
                        ]
                        .into_iter()
                        .map(move |V3([q, y, zz])| v(x + s * q, y, zz))
                    })
                    .collect::<Vec<_>>(),
            ));
        }
    }
    // arch surround front and back
    let arch = [
        [[-HY, 1.4], [-HY + 1.0, 3.0]]
            .into_iter()
            .map(|[y, g]| pointed_shape(cfg, 0.0, PH, w, hp, y, 0.0, g, None))
            .collect::<Vec<_>>(),
        [[HY, 1.4], [HY - 1.0, 3.0]]
            .into_iter()
            .map(|[y, g]| pointed_shape(cfg, 0.0, PH, w, hp, 0.0, y, g, None))
            .collect::<Vec<_>>(),
    ]
    .concat();
    let mut back = Vec::new();
    let mut bcut = Vec::new();
    let mut binn = Vec::new();
    // guard niches at the back
    for (u, m) in [(-24.6, "web"), (24.6, "spider")] {
        let (f, c, i) = niche(cfg, u, PH + 1.0, 11.0, 26.0, -HY + 1.6, 7.4, m, &mut rng);
        back.push(turn(&f, 0.0, 0.0, 180.0));
        bcut.push(turn(&c, 0.0, 0.0, 180.0));
        binn.extend(i.iter().map(|q| turn(q, 0.0, 0.0, 180.0)));
        let back_seat = hull_points(
            &[-1.0, 1.0]
                .into_iter()
                .flat_map(|s| {
                    [[-HY + 5.8, PH + 1.0], [-HY + 9.4, PH + 1.0], [-HY + 5.8, PH + 5.4], [-HY + 9.4, PH + 5.4]]
                        .into_iter()
                        .map(move |[y, z]| v(u + s * 5.6, y, z))
                })
                .collect::<Vec<_>>(),
        );
        binn.push(turn(&back_seat, 0.0, 0.0, 180.0));
    }
    let decks = vec![
        bx(-60.0, -14.6, -60.0, 60.0, WALK, 100.0),
        bx(14.6, 60.0, -60.0, 60.0, WALK, 100.0),
        bx(-14.61, 14.61, -60.0, 60.0, zt, 100.0),
    ];
    let c = cfg.pick(0.35, 0.45);
    // portcullis width and thickness
    let (pw, pt) = (17.6, 2.6);
    let yp = -4.6;
    let slot = vec![bx(-pw / 2.0 - c, pw / 2.0 + c, yp - pt / 2.0 - c, yp + pt / 2.0 + c, PH - 0.4, zt + 1.0)];
    let holes = [[-5.4, 2.4], [0.0, 2.4], [5.4, 2.4], [-2.7, 7.4], [2.7, 7.4]]
        .into_iter()
        .map(|[x, y]| {
            hull_points(
                &[-1.0, 1.0]
                    .into_iter()
                    .flat_map(|q| {
                        [-1.0, 1.0].into_iter().flat_map(move |t| {
                            [[1.2, PH + 20.0], [1.2, zt - 1.5], [1.7, zt + 0.1]]
                                .into_iter()
                                .map(move |[a, z]| v(x + q * a, y + t * a, z))
                        })
                    })
                    .collect::<Vec<_>>(),
            )
        })
        .collect::<Vec<_>>();
    let mut st = Vec::new();
    // two steps up from the wall walk to the gate deck
    for s in [-1.0, 1.0] {
        let [x0, x1] = minmax(s * 14.0, s * 19.4);
        st.extend([bx(x0, x1, 2.4, HY - 0.6, WALK - 0.3, WALK + 1.7), {
            let p = minmax(s * 14.0, s * 17.0);
            bx(p[0], p[1], 2.4, HY - 0.6, WALK - 0.3, WALK + 3.4)
        }]);
    }
    let gate = diff(&union(&[vec![body], arch, back].concat()), &[decks, bcut].concat());
    par.extend(merlons(cfg, &[v(34.6, -10.0, 11.5), v(-34.6, -10.0, 9.5), v(12.0, -10.0, 16.5), v(-12.0, -10.0, 18.0)], seed));
    let gate = diff(
        &union(&[vec![gate.clone()], par].concat()),
        &[
            flags(cfg, -37.9, -14.6, yf - 0.6, HY, WALK, 1),
            flags(cfg, 14.6, 37.9, yf - 0.6, HY, WALK, 2),
            &flags(cfg, -14.6, 14.6, yf - 0.6, HY, zt, 3) - &bx(-9.4, 9.4, -3.4, 9.8, zt - 2.0, zt + 5.0),
        ],
    );
    // windlass frame behind the slot
    let r = cfg.pick(1.0, 1.1);
    let mut wl = Vec::new();
    for s in [-1.0, 1.0] {
        wl.extend([
            hull_points(
                &[10.2, 12.4]
                    .into_iter()
                    .flat_map(|x| {
                        [[yp + 1.9, zt - 0.5], [yp + 7.6, zt - 0.5], [yp + 2.6, zt + 9.0], [yp + 5.2, zt + 9.0]]
                            .into_iter()
                            .map(move |[y, z]| v(s * x, y, z))
                    })
                    .collect::<Vec<_>>(),
            ),
            ball(cfg, s * 12.5, yp + 3.9, zt + 7.0, 0.9, [1.0, 1.0, 1.0], 12),
        ]);
    }
    wl.extend([cyl_x(yp + 3.9, zt + 7.0, 1.5, -10.4, 10.4, cfg.seg(24))]);
    wl.extend([-6.4, -3.6, 3.6, 6.4].into_iter().map(|q| cyl_x(yp + 3.9, zt + 7.0, 2.3, q - 0.7, q + 0.7, cfg.seg(24))));
    wl.extend(
        [-1.0, 1.0].into_iter().map(|s| rod(v(s * 13.0 - s * 1.0, yp + 3.9, zt + 7.0), v(s * 14.0, yp + 3.9, zt + 7.0), r, 14)),
    );
    wl.extend([
        hull_points(
            &[0.0, 1.3]
                .into_iter()
                .flat_map(|a| {
                    [[-0.8, 6.2], [0.8, 6.2], [-0.8, 10.6], [0.8, 10.6]]
                        .into_iter()
                        .map(move |[b, z]| v(13.2 + a, yp + 3.9 + b, zt + z))
                })
                .collect::<Vec<_>>(),
        ),
        rod(v(13.4, yp + 3.9, zt + 10.2), v(16.6, yp + 3.9, zt + 10.2), 0.75, 12),
    ]);
    let gate = diff(&gate, &[vec![pointed_shape(cfg, 0.0, PH, w, hp, -30.0, 30.0, 0.0, None)], slot, holes].concat());
    let faces = [-1.0, 1.0].into_iter().map(|s| guard_face(cfg, s * 23.8, yf + 1.1, 5.4, seed as f64 + s)).collect::<Vec<_>>();
    let keystone = vec![
        &hull_points(
            &[[-HY, 0.0], [yf + 2.0, 0.0]]
                .into_iter()
                .flat_map(|[y, _dz]| {
                    [[-1.6, 32.6], [1.6, 32.6], [-2.6, 36.4], [2.6, 36.4]].into_iter().map(move |[q, z]| v(q, y, z))
                })
                .collect::<Vec<_>>(),
        ) - &pointed_shape(cfg, 0.0, PH, w, hp, -30.0, 30.0, 0.0, None),
    ];
    let grow = vec![
        crystals(cfg, -15.4, -10.6, PH, 4, 7.0, &mut rng, 1.0, 1.5, 26.0),
        toadstool(cfg, 17.4, -10.1, PH, 5.2, 2.2, None, None, 32),
        bracket(cfg, 37.0, -2.0, 18.0, 2.0, 90.0),
        bracket(cfg, 37.0, 1.6, 13.5, 1.6, 90.0),
        bracket(cfg, -36.8, 1.0, 21.0, 2.0, -90.0),
    ];
    let gate = &diff(
        &union(&[vec![gate.clone()], st, wl, faces, binn, keystone, grow].concat()),
        &[
            dogbone_socket(cfg, [38.1, 1.6, 0.0], WALK, 3.0, 2.4, 2.2, 4.0),
            dogbone_socket(cfg, [-38.1, 1.6, 180.0], WALK, 3.0, 2.4, 2.2, 4.0),
        ],
    ) ^ &lim;
    // portcullis: strapped grid with pointed feet, built in its slot, half raised
    let up = 14.0;
    let b = cfg.pick(1.6, 1.8);
    let (z0, h_) = (PH + up, 34.0);
    let mut pc = Vec::new();
    for x in linspace(-pw / 2.0 + b / 2.0, pw / 2.0 - b / 2.0, 6) {
        pc.extend([
            bx(x - b / 2.0, x + b / 2.0, yp - pt / 2.0, yp + pt / 2.0, z0 + 2.6, z0 + h_),
            hull_points(
                &[-1.0, 1.0]
                    .into_iter()
                    .flat_map(|s| {
                        [-1.0, 1.0].into_iter().flat_map(move |t| {
                            [v(b / 2.0, pt / 2.0, z0 + 2.61), v(0.4, 0.5, z0)]
                                .into_iter()
                                .map(move |V3([q, w_, z])| v(x + s * q, yp + t * w_, z))
                        })
                    })
                    .collect::<Vec<_>>(),
            ),
        ]);
    }
    for z in linspace(z0 + 4.6, z0 + h_ - 1.0, 7) {
        pc.push(bx(-pw / 2.0, pw / 2.0, yp - pt / 2.0 + 0.6, yp + pt / 2.0 - 0.6, z - b / 2.0, z + b / 2.0));
        pc.extend(
            linspace(-pw / 2.0 + b / 2.0, pw / 2.0 - b / 2.0, 6).collect::<Vec<_>>()
                [..linspace(-pw / 2.0 + b / 2.0, pw / 2.0 - b / 2.0, 6).collect::<Vec<_>>().len() - 1]
                .iter()
                .map(|q| q + (pw - b) / 10.0)
                .collect::<Vec<_>>()
                .into_iter()
                .flat_map(|x| {
                    [-1.0, 1.0].into_iter().map(move |q| ball(cfg, x, yp + q * (pt / 2.0 - 0.6), z, 0.8, [1.0, 0.9, 1.0], 20))
                }),
        );
    }
    pc.push(bx(-pw / 2.0, pw / 2.0, yp - pt / 2.0, yp + pt / 2.0, z0 + h_ - 1.8, z0 + h_ + 0.8));
    let pc = &union(&pc) ^ &bx(-pw / 2.0, pw / 2.0, yp - pt / 2.0, yp + pt / 2.0, 0.0, 200.0);
    filled(vec![("gate", gate), ("portcullis", pc), ("clip", clip(cfg, 26.0, 1.6))])
}

/// Carved guardian: a stern helmed face about 17 mm wide and 27 mm tall, relief about 4 mm, on the plane y.
fn guard_face(cfg: &Cfg, u: f64, y: f64, z: f64, _seed: f64) -> Manifold {
    let e = |c: V3, r: V3| add(Ellipsoid(v(u + c[0], y + c[1], z + c[2]), r, M3::ID), 0.8);
    let k = |a: V3, b: V3, ra: f64, rb: f64, kk: f64| {
        add(Cone(v(u + a[0], y + a[1], z + a[2]), v(u + b[0], y + b[1], z + b[2]), ra, rb), kk)
    };
    let mut ops = vec![e(v(0.0, 0.6, 14.5), v(6.4, 3.6, 9.0))];
    for s in [-1.0, 1.0] {
        ops.extend([
            k(v(s * 6.2, -1.6, 19.4), v(s * 1.0, -3.4, 17.4), 1.1, 1.2, 0.6),
            e(v(s * 3.9, -1.9, 13.2), v(2.2, 1.7, 1.7)),
            k(v(s * 1.4, -2.9, 9.7), v(s * 4.2, -2.0, 8.0), 0.8, 0.6, 0.4),
        ]);
        // beard locks
        ops.extend([
            k(v(s * 4.6, -0.8, 8.0), v(s * 3.4, -2.0, -0.4), 1.7, 0.9, 0.6),
            k(v(s * 1.8, -1.6, 7.0), v(s * 1.3, -2.8, -2.2), 1.6, 0.9, 0.6),
        ]);
    }
    ops.extend([
        k(v(0.0, -3.4, 17.6), v(0.0, -4.6, 12.0), 0.9, 1.5, 0.6),
        k(v(-1.7, -2.9, 7.6), v(1.7, -2.9, 7.6), 0.7, 0.7, 0.4),
    ]);
    let m = rock(cfg, &ops, 0.25);
    let mut cut = [-1.0, 1.0]
        .into_iter()
        .map(|s| {
            hull_points(
                &[-6.0, -1.5]
                    .into_iter()
                    .flat_map(|b| {
                        [[1.5, 15.2], [4.9, 16.6], [3.4, 17.3], [3.2, 14.9]]
                            .into_iter()
                            .map(move |[a, c]| v(u + s * a, y + b, z + c))
                    })
                    .collect::<Vec<_>>(),
            )
        })
        .collect::<Vec<_>>();
    cut.push(hull_points(
        &[-6.0, -2.3]
            .into_iter()
            .flat_map(|b| {
                [[-2.4, 9.0], [2.4, 9.0], [-1.6, 8.4], [1.6, 8.4], [0.0, 9.5]]
                    .into_iter()
                    .map(move |[a, c]| v(u + a, y + b, z + c))
            })
            .collect::<Vec<_>>(),
    ));
    let m = &diff(&m, &cut)
        + &union(
            &[-1.0, 1.0]
                .into_iter()
                .map(|s| ball(cfg, u + s * 3.2, y - 1.3, z + 16.0, 0.95, [1.0, 1.0, 1.0], 14))
                .collect::<Vec<_>>(),
        );
    // helmet: riveted brow band, domed crown with a pointed ridge, cheek guards
    let band = hull_points(
        &[-1.0, 1.0]
            .into_iter()
            .flat_map(|s| {
                [[8.4, 1.5], [8.0, -1.4], [4.6, -3.4]]
                    .into_iter()
                    .flat_map(move |[a, b]| [19.6, 22.6].into_iter().map(move |c| v(u + s * a, y + b, z + c)))
            })
            .collect::<Vec<_>>(),
    );
    let crown = hull_points(
        &[-1.0, 1.0]
            .into_iter()
            .flat_map(|s| {
                [v(8.0, 1.5, 22.5), v(7.6, -1.0, 22.5), v(4.4, -2.9, 22.5), v(5.6, 1.5, 26.8), v(3.0, -1.4, 26.6)]
                    .into_iter()
                    .map(move |V3([a, b, c])| v(u + s * a, y + b, z + c))
            })
            .collect::<Vec<_>>(),
    );
    let ridge = hull_points(
        &[-1.0, 1.0]
            .into_iter()
            .flat_map(|s| {
                [v(0.9, -4.4, 18.6), v(0.9, 1.0, 18.6), v(0.9, -4.2, 23.4), v(0.7, -1.6, 28.6), v(0.7, 1.5, 28.6)]
                    .into_iter()
                    .map(move |V3([a, b, c])| v(u + s * a, y + b, z + c))
            })
            .collect::<Vec<_>>(),
    );
    let cheek = [-1.0, 1.0]
        .into_iter()
        .map(|s| {
            hull_points(
                &[
                    v(8.4, 1.5, 19.7),
                    v(6.2, 1.5, 19.7),
                    v(8.2, -1.4, 19.7),
                    v(6.0, -2.2, 19.7),
                    v(7.8, 1.5, 9.6),
                    v(5.8, 1.5, 7.6),
                    v(7.4, -1.2, 9.6),
                    v(5.6, -1.7, 7.6),
                ]
                .into_iter()
                .map(|V3([a, b, c])| v(u + s * a, y + b, z + c))
                .collect::<Vec<_>>(),
            )
        })
        .collect::<Vec<_>>();
    let riv = [-1.0, 1.0]
        .into_iter()
        .flat_map(|s| {
            [[2.6, 3.4], [5.4, 2.8], [7.6, 1.7]]
                .into_iter()
                .map(move |[a, b]| ball(cfg, u + s * a, y - b, z + 21.1, 0.75, [1.0, 1.0, 1.0], 12))
        })
        .collect::<Vec<_>>();
    union(&[vec![m, band, crown, ridge], cheek, riv].concat())
}

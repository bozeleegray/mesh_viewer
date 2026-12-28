//! Cacao House (#131), 2x2. Pieces: base (yard with drying racks, cane house) and the thatch roof.
use crate::geom::{V3, v};
use crate::kits::deepworks::on_side;
use crate::kits::jungle::{
    Surface, WALL, basket, bowl, broadleaf, cane_house, fern, flags, jaguar_mask, jar, jungle_plate, litter, litter_on, metate,
    plinth, pod, root, serpent_band, small, step_fret, sun_disk, thatch_roof, vine,
};
use crate::kits::underdark::{Area, PH, ball, filled, inset, lathe, polar, stool, up};
use crate::kits::village::{arange, bx, cyl, cyl_y, diff, hull, hull_points, rod, union};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 131;
    let mut rng = Rng::new(seed as u64);
    let b = [-21.6, 8.6, -13.0, 21.4];
    let (zf, zw) = (PH + 3.0, PH + 39.0);
    let i = inset(b, WALL);
    let xc = (b[0] + b[1]) / 2.0;
    let plate = jungle_plate(
        cfg,
        2.0,
        2.0,
        seed,
        &[Area::Rect(inset(b, -1.5)), Area::Rect([xc - 6.0, xc + 6.0, -25.2, -14.0]), Area::Rect([10.0, 24.6, -23.6, 23.0])],
        Vec::new(),
        0.8,
        0.2,
        &[],
        0.3,
    );
    let path = flags(cfg, xc - 5.6, xc + 5.6, -24.4, -18.2, PH, &mut rng, 4.6, 0.4);
    let pl = plinth(cfg, b, PH, zf, &mut rng, 1.2);
    let st = (0..2)
        .map(|k| bx(xc - 6.4, xc + 6.4, -18.0 + 1.9 * k as f64, -13.0, PH - 0.3, PH + 1.0 * (k + 1) as f64))
        .collect::<Vec<_>>();
    let wins = vec![("left", -7.0, 14.0), ("left", 8.6, 14.0), ("right", 8.0, 14.0), ("back", 0.0, 14.0)];
    let house = cane_house(cfg, b, zf, zw, &mut rng, ("front", 0.0), &wins, 8.0);
    let base = union(&[
        diff(
            &union(&[vec![plate, pl], st].concat()),
            &[path, {
                let p = inset(i, 0.3);
                flags(cfg, p[0], p[1], p[2], p[3], zf, &mut rng, 5.6, 0.4)
            }],
        ),
        house.clone(),
    ]);
    // outside: cacao trees on the wall faces, pods over the door, masks
    let mut x = vec![on_side(&jaguar_mask(cfg, 0.0, zf + 33.6, 1.9, -1.9, 0.4), "front", b)];
    x.extend([-1.0, 1.0].into_iter().flat_map(|q| {
        [[13.0, 14.0], [19.0, -14.0], [25.0, 14.0]]
            .into_iter()
            .map(move |[z, a]| on_side(&pod_relief(cfg, q * 10.6, zf + z, 2.3, q * a), "front", b))
    }));
    x.extend(
        [-1.0, 1.0]
            .into_iter()
            .map(|q| on_side(&rod(v(q * 10.6, 0.0, zf + 9.4), v(q * 10.6, 0.0, zf + 29.0), 0.9, 12), "front", b)),
    );
    x.extend([
        on_side(&sun_disk(cfg, -9.2, zf + 21.0, 4.2, -1.1, 0.8, 16), "back", b),
        on_side(&sun_disk(cfg, 9.2, zf + 21.0, 4.2, -1.1, 0.8, 16), "back", b),
    ]);
    x.extend([
        on_side(&cacao_tree(cfg, -6.0, zf + 9.0, 22.0), "right", b),
        on_side(&jaguar_mask(cfg, 0.8, zf + 21.0, 3.0, -1.4, 0.4), "left", b),
    ]);
    x.extend(
        [("left", -14.0, -1.0, 1.0), ("left", 1.0, 14.0, -1.0), ("back", -12.0, -1.0, 1.0), ("back", 1.0, 12.0, -1.0)]
            .into_iter()
            .map(|(s, a, b_, f)| on_side(&serpent_band(cfg, a, b_, zf + 29.6, 3.6, -0.9, 0.8, f), s, b)),
    );
    // inside: griddle on a stone hearth, grinding stones, frothing jars, stores
    let (hx, hy) = (i[0] + 7.0, i[3] - 7.0);
    let mut f = vec![
        lathe(cfg, &[[0.0, -0.3], [6.6, -0.3], [6.6, 0.8], [6.2, 1.2], [0.0, 1.2]], hx, hy, zf, 32),
        comal(cfg, hx, hy, zf + 1.2, 4.6, 32),
    ];
    f.extend([
        metate(cfg, -13.6, -5.6, zf, 90.0, 7.0),
        metate(cfg, -13.6, 1.4, zf, 90.0, 7.0),
        basket(cfg, i[0] + 2.9, -8.0, zf, 2.2, 3.0, "beans"),
        bowl(cfg, i[0] + 2.4, 5.0, zf, 1.6, 1.4, "fruit"),
    ]);
    // bench with the frothing jars
    let t = [i[1] - 6.0, i[1], -2.0, 12.0];
    f.extend([
        diff(
            &bx(t[0], t[1], t[2], t[3], zf - 0.3, zf + 6.4),
            &(0..3)
                .map(|k| bx(t[0] - 1.0, t[0] + 0.8, t[2] + 1.2 + 4.2 * k as f64, t[2] + 4.2 + 4.2 * k as f64, zf + 1.2, zf + 5.2))
                .collect::<Vec<_>>(),
        ),
        bx(t[0] - 0.6, t[1], t[2] - 0.6, t[3] + 0.6, zf + 6.3, zf + 7.4),
    ]);
    let zt = zf + 7.4;
    f.extend([
        jar(cfg, t[0] + 2.4, 0.4, zt, 1.9, 5.0),
        jar(cfg, t[0] + 2.4, 5.0, zt, 1.9, 5.0),
        jar(cfg, t[0] + 2.6, 9.6, zt, 1.6, 3.8),
    ]);
    let rr = cfg.pick(0.6, 0.75);
    // frothing stick
    f.extend([
        cyl(t[0] + 2.4, 5.0, zt + 4.0, rr, 6.4, 12),
        ball(cfg, t[0] + 2.4, 5.0, zt + 10.2, rr + 0.45, [1.0, 1.0, 1.0], 12),
    ]);
    f.extend(
        [2.7, 7.4].into_iter().map(|y| lathe(cfg, &[[0.0, -0.1], [0.9, -0.1], [1.2, 2.0], [0.0, 2.0]], t[0] + 1.1, y, zt, 14)),
    );
    f.extend([
        ball(cfg, t[0] + 2.4, 0.4, zt + 5.0, 1.0, [1.0, 1.0, 0.8], 12),
        ball(cfg, t[0] + 2.6, 9.6, zt + 3.8, 0.85, [1.0, 1.0, 0.8], 12),
    ]);
    f.extend([
        basket(cfg, i[1] - 3.2, i[3] - 3.2, zf, 2.6, 4.0, "pods"),
        basket(cfg, i[1] - 3.0, -7.4, zf, 2.4, 3.4, "pods"),
        jar(cfg, xc, i[3] - 2.6, zf, 2.0, 5.4),
        jar(cfg, xc + 4.6, i[3] - 2.4, zf, 1.7, 4.2),
        stool(cfg, -9.0, -2.2, zf, 3.4, 1.6),
    ]);
    f.extend(["back"].into_iter().map(|s| {
        on_side(
            &union(&[sun_disk(cfg, -9.6, zf + 27.0, 3.4, -0.9, 0.4, 16), jaguar_mask(cfg, 9.4, zf + 26.0, 2.6, -1.2, 0.4)])
                .mirror([0.0, 1.0, 0.0]),
            s,
            i,
        )
    }));
    f.extend([
        on_side(
            &union(
                &[
                    [-8.0, -4.6, -1.2].into_iter().map(|u| pod_relief(cfg, u, zf + 24.4, 1.8, 0.0)).collect::<Vec<_>>(),
                    vec![rod(v(-10.0, 0.0, zf + 27.2), v(1.0, 0.0, zf + 27.2), 0.8, 12)],
                ]
                .concat(),
            )
            .mirror([0.0, 1.0, 0.0]),
            "right",
            i,
        ),
        on_side(
            &union(
                &[-1.8, 3.4]
                    .into_iter()
                    .map(|u| step_fret(cfg, u, zf + 26.0, 2.2, -0.8, 0.4, if u > 0.0 { 1.0 } else { -1.0 }))
                    .collect::<Vec<_>>(),
            )
            .mirror([0.0, 1.0, 0.0]),
            "left",
            i,
        ),
    ]);
    let yard = vec![
        rack(cfg, 17.4, -15.6, 11.0),
        rack(cfg, 17.4, 0.6, 11.0),
        basket(cfg, 14.0, 11.6, PH, 2.6, 3.8, "pods"),
        basket(cfg, 20.4, 11.0, PH, 2.4, 3.4, "beans"),
        jar(cfg, 21.4, 17.0, PH, 2.2, 5.8),
        pod(cfg, 15.4, 16.6, PH, 4.0, 1.25, 30.0),
        pod(cfg, 17.2, 20.0, PH, 4.0, 1.25, 110.0),
    ];
    let house = union(&[vec![base.clone()], x, f].concat());
    // climbers follow the house, not the props in the yard
    let sb = Surface::new(&house);
    let base = union(&[vec![house], yard].concat());
    let sy = Surface::new(&base);
    let gr = vec![
        vine(
            cfg,
            &sb,
            &[[-19.6, zf + 1.0], [-20.6, zf + 10.0], [-19.4, zf + 20.0], [-20.6, zf + 31.0]],
            &mut rng,
            Some(0.0),
            2,
            3.0,
            1.6,
        ),
        vine(
            cfg,
            &sb,
            &[[-2.0, PH + 1.0], [0.0, zf + 8.0], [-3.0, zf + 18.0], [0.0, zf + 32.0]],
            &mut rng,
            Some(180.0),
            2,
            3.0,
            1.6,
        ),
        root(
            cfg,
            &sb,
            &[[16.6, PH + 1.0], [14.4, zf + 9.0], [17.0, zf + 20.0], [15.0, zf + 32.0]],
            Some(180.0),
            1.6,
            0.8,
            1.8,
            0.25,
        ),
        vine(cfg, &sb, &[[-9.0, PH + 1.0], [-6.0, zf + 6.0], [-8.0, zf + 11.0]], &mut rng, Some(-90.0), 2, 3.0, 1.6),
        vine(
            cfg,
            &sb,
            &[[-16.0, PH + 1.0], [-18.0, zf + 10.0], [-15.4, zf + 22.0], [-17.0, zf + 31.0]],
            &mut rng,
            Some(-90.0),
            2,
            3.0,
            1.6,
        ),
        vine(cfg, &sb, &[[18.6, PH + 1.0], [19.8, zf + 12.0], [18.0, zf + 24.0]], &mut rng, Some(90.0), 2, 3.0, 1.6),
        small(cfg, || fern(cfg, -20.6, -20.4, PH + 0.2, 4.0, &mut rng, 8)),
        broadleaf(cfg, -15.6, -20.6, PH + 0.2, 3.8, &mut rng, 5, 52.0),
        broadleaf(cfg, 4.4, -20.8, PH + 0.2, 3.8, &mut rng, 5, 52.0),
        small(cfg, || broadleaf(cfg, 11.6, 21.6, PH + 0.1, 3.0, &mut rng, 5, 52.0)),
        litter(
            cfg,
            &sy,
            &[[-24.0, -13.0, -24.4, -16.4], [1.0, 24.4, -24.4, -22.6], [10.6, 24.0, 9.6, 24.0]],
            cfg.choose(14, 4),
            &mut rng,
            [2.6, 3.8],
        ),
    ];
    let base = &union(&[vec![base.clone()], gr].concat()) ^ &bx(-25.3, 25.3, -25.3, 25.3, 0.0, 200.0);
    let roof = thatch_roof(cfg, b, zw, &mut rng, 2.8, 50.0, WALL, 3.2, 0.35);
    let sr = Surface::new(&roof);
    let roof = union(&[
        roof.clone(),
        vine(cfg, &sr, &[[-22.0, -13.0], [-17.0, -6.0], [-18.0, 2.0], [-13.0, 8.0]], &mut rng, None, 2, 3.0, 1.6),
        vine(cfg, &sr, &[[9.0, 20.0], [4.0, 14.0], [5.0, 6.0]], &mut rng, None, 2, 3.0, 1.6),
        litter_on(cfg, &sr, b, 9, &mut rng),
    ]);
    filled(vec![("base", base), ("roof", &roof ^ &bx(-25.3, 25.3, -25.3, 25.3, zw, 200.0))])
}

/// Roasting griddle: three hearth stones, a bed of embers and split logs, and a rimmed clay disc with beans.
fn comal(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, seg: i64) -> Manifold {
    let mut m = [0.0, 120.0, 240.0]
        .into_iter()
        .map(|a| {
            let p = polar(x, y, r * 0.72, a);
            ball(cfg, p[0], p[1], z + 1.2, 1.8, [1.0, 1.0, 1.15], 14)
        })
        .collect::<Vec<_>>();
    m.push(lathe(cfg, &[[0.0, -0.2], [r * 0.85, -0.2], [r * 0.6, 1.2], [r * 0.62, 3.2], [0.0, 3.2]], x, y, z, 20));
    m.extend([60.0, 180.0, 300.0].into_iter().map(|a| {
        hull_points(
            &[r * 0.3, r * 1.35]
                .into_iter()
                .flat_map(|d| {
                    [if d > r { -9.0 } else { -30.0 }, if d > r { 9.0 } else { 30.0 }]
                        .into_iter()
                        .flat_map(move |e| [-0.2, 1.1].into_iter().map(move |q| up(polar(x, y, d, a + e), z + q)))
                })
                .collect::<Vec<_>>(),
        )
    }));
    m.push(lathe(
        cfg,
        &[[0.0, 2.6], [r * 0.7, 2.6], [r, 3.6], [r, 4.9], [r - 1.1, 4.9], [r - 1.5, 4.3], [0.0, 4.3]],
        x,
        y,
        z,
        seg as usize,
    ));
    let q = cfg.pick(0.55, 0.75);
    m.extend([(0.0, 1), (1.5, 5), (2.7, 9)].into_iter().flat_map(|(d, k)| {
        (0..k).map(move |i| f64::from(i) * 360.0 / f64::from(k)).map(move |a| {
            let p = polar(x, y, d, a);
            ball(cfg, p[0], p[1], z + 4.4, q, [1.0, 1.3, 0.9], 10)
        })
    }));
    union(&m)
}

/// Cacao pod carved on a face (face-local): a ribbed teardrop about 2.4 s tall.
fn pod_relief(cfg: &Cfg, u: f64, z: f64, s: f64, ang: f64) -> Manifold {
    let m = vec![hull(&[
        ball(cfg, 0.0, 0.1, 0.0, s * 0.62, [1.0, 0.9, 1.1], 16),
        ball(cfg, 0.0, 0.1, -s * 0.95, s * 0.3, [1.0, 0.9, 1.0], 12),
        ball(cfg, 0.0, 0.1, s * 0.6, s * 0.4, [1.0, 0.9, 1.0], 12),
    ])];
    let g = if s < 1.6 || cfg.fdm {
        Vec::new()
    } else {
        [-0.25, 0.25].into_iter().map(|q| bx(q * s - 0.15, q * s + 0.15, -3.0, -0.3 * s, -1.3 * s, 1.1 * s)).collect::<Vec<_>>()
    };
    (&diff(&union(&m), &g) ^ &bx(-9.0, 9.0, -9.0, 0.5, -99.0, 99.0)).rotate(0.0, ang, 0.0).translate(u, 0.0, z)
}

/// Carved cacao tree on a face: trunk, forked branches, leaves, pods growing from the trunk.
fn cacao_tree(cfg: &Cfg, u: f64, z0: f64, h: f64) -> Manifold {
    let r = 1.1;
    let bar = |a: [f64; 2], b: [f64; 2], ra: f64, rb: f64| {
        hull(&[cyl_y(a[0], a[1], ra, -1.0, 0.4, 14), cyl_y(b[0], b[1], rb, -1.0, 0.4, 14)])
    };
    let mut m = vec![bar([u, z0], [u, z0 + 0.6 * h], r * 1.5, r)];
    let zt = z0 + 0.6 * h;
    for s in [-1.0, 1.0] {
        for [a, l] in [[22.0, 0.4], [52.0, 0.44], [80.0, 0.4]] {
            let q = [u + s * l * h * a.to_radians().sin(), zt + l * h * a.to_radians().cos()];
            m.push(bar([u, zt - 1.0], q, r * 0.8, 0.7));
            m.extend([[s * 1.0, 0.3], [0.0, 1.1], [s * 0.6, -0.9]].into_iter().map(|[d, e]| {
                hull(&[cyl_y(q[0] + d, q[1] + e, 1.1, -1.3, 0.4, 12), cyl_y(q[0] + d * 2.6, q[1] + e * 2.6, 0.6, -1.0, 0.4, 10)])
            }));
        }
    }
    m.extend(
        [[-1.0, 0.2], [1.0, 0.32], [-1.0, 0.46], [1.0, 0.55]]
            .into_iter()
            .map(|[s, q]| pod_relief(cfg, u + s * 2.5, z0 + q * h, 1.5, s * -25.0)),
    );
    m.extend(
        [[-1.0, 0.2], [1.0, 0.32], [-1.0, 0.46], [1.0, 0.55]]
            .into_iter()
            .map(|[s, q]| bar([u, z0 + q * h + 0.9], [u + s * 2.3, z0 + q * h + 1.0], 0.65, 0.6)),
    );
    union(&m)
}

/// Two-tier drying rack, 11 x 13: splayed posts, slatted trays with a rim; beans above, halved pods below.
fn rack(cfg: &Cfg, x: f64, y: f64, top: f64) -> Manifold {
    let r = cfg.pick(0.85, 0.95);
    let mut m = [-1.0, 1.0]
        .into_iter()
        .flat_map(|a| [-1.0, 1.0].into_iter().map(move |b| cyl(x + a * 4.9, y + b * 5.9, PH - 0.4, r, top + 1.6, 14)))
        .collect::<Vec<_>>();
    m.extend([-1.0, 1.0].into_iter().flat_map(|a| {
        [-1.0, 1.0].into_iter().map(move |b| ball(cfg, x + a * 4.9, y + b * 5.9, PH + top + 1.3, r + 0.35, [1.0, 1.0, 1.0], 12))
    }));
    let r_ = [x - 5.4, x + 5.4, y - 6.4, y + 6.4];
    for z in [PH + 5.0, PH + top] {
        let tr = &bx(r_[0], r_[1], r_[2], r_[3], z - 1.2, z + 1.0)
            - &{
                let p = inset(r_, 1.1);
                bx(p[0], p[1], p[2], p[3], z, z + 2.0)
            };
        let g = cfg.pick(0.35, 0.55);
        m.push(diff(
            &tr,
            &arange(y - 4.2, y + 5.0, 2.1)
                .into_iter()
                .map(|q| {
                    &bx(r_[0] - 1.0, r_[1] + 1.0, q - g / 2.0, q + g / 2.0, z - 0.35, z + 0.3)
                        ^ &{
                            let p = inset(r_, 1.1);
                            bx(p[0], p[1], p[2], p[3], 0.0, 99.0)
                        }
                })
                .collect::<Vec<_>>(),
        ));
    }
    let q = cfg.pick(0.65, 0.8);
    m.extend((0..5).flat_map(|i| {
        (0..6).map(move |j| {
            ball(
                cfg,
                x - 3.3 + 1.65 * i as f64 + 0.4 * (j % 2) as f64 - 0.2,
                y - 4.4 + 1.75 * j as f64,
                PH + top + 0.25,
                q,
                [1.0, 1.35, 0.9],
                10,
            )
        })
    }));
    m.extend(
        [v(-2.4, -3.2, 10.0), v(2.0, -3.4, -20.0), v(-2.2, 0.8, 95.0), v(2.4, 1.4, 60.0), v(-2.0, 3.8, 80.0), v(2.2, 4.2, 100.0)]
            .into_iter()
            .map(|V3([a, b, c])| pod(cfg, x + a, y + b, PH + 5.05, 4.0, 1.25, c)),
    );
    union(&m)
}

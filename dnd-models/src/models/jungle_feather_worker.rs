//! Featherworker's Workshop (#132), 2x2. Pieces: base (yard with aviary and headdress, workshop) and the roof.
use crate::geom::{V3, linspace, v};
use crate::kits::deepworks::on_side;
use crate::kits::jungle::{
    Surface, WALL, basket, bowl, brazier, broadleaf, cane_house, feather, feather_shield, fern, flags, folded, jaguar_mask, jar,
    jungle_plate, lash, litter, litter_on, plinth, root, serpent_band, small, step_fret, sun_disk, thatch_roof, vine,
};
use crate::kits::underdark::{Area, PH, ball, filled, frustum, inset, lathe, polar, stool, up};
use crate::kits::village::{bx, cyl, cyl_x, diff, hull, rod, union};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 132;
    let mut rng = Rng::new(seed as u64);
    let b = [-21.6, 21.6, -5.4, 21.4];
    let (zf, zw) = (PH + 3.0, PH + 39.0);
    let i = inset(b, WALL);
    let plate = jungle_plate(
        cfg,
        2.0,
        2.0,
        seed,
        &[
            Area::Rect(inset(b, -1.5)),
            Area::Rect([-6.0, 6.0, -25.2, -5.0]),
            Area::Disc([-16.4, -16.6, 7.6]),
            Area::Disc([16.2, -16.6, 5.4]),
        ],
        Vec::new(),
        0.8,
        0.2,
        &[],
        0.3,
    );
    let pl = plinth(cfg, b, PH, zf, &mut rng, 1.2);
    let st = (0..2).map(|k| bx(-6.4, 6.4, -10.4 + 1.9 * k as f64, -5.4, PH - 0.3, PH + 1.0 * (k + 1) as f64)).collect::<Vec<_>>();
    let wins = vec![("left", 0.0, 14.0), ("right", 0.0, 14.0), ("back", -11.0, 14.0), ("back", 11.0, 14.0)];
    let house = cane_house(cfg, b, zf, zw, &mut rng, ("front", 0.0), &wins, 8.0);
    let base = union(&[
        diff(
            &union(&[vec![plate, pl], st].concat()),
            &[flags(cfg, -5.8, 5.8, -24.6, -10.8, PH, &mut rng, 5.0, 0.4), {
                let p = inset(i, 0.3);
                flags(cfg, p[0], p[1], p[2], p[3], zf, &mut rng, 5.6, 0.4)
            }],
        ),
        house.clone(),
    ]);
    // shields: a row on the front wall and one on the back wall inside
    let mut x = [v(-1.0, 17.0, 1.0), v(-1.0, 10.8, 0.0), v(1.0, 10.8, 3.0), v(1.0, 17.0, 2.0)]
        .into_iter()
        .map(|V3([q, u, k])| on_side(&feather_shield(cfg, q * u, zf + 23.0, 3.1, k, -1.5), "front", b))
        .collect::<Vec<_>>();
    x.extend(
        [-1.0, 1.0].into_iter().map(|q| on_side(&lash(11.4, zf + 27.4, 0.9, 0.8).translate(q * 13.9, 0.0, 0.0), "front", b)),
    );
    x.extend([
        on_side(&jaguar_mask(cfg, 0.0, zf + 33.6, 1.9, -1.9, 0.4), "front", b),
        on_side(&sun_disk(cfg, 0.0, zf + 22.0, 5.6, -1.2, 0.8, 16), "back", b),
    ]);
    x.extend(
        [v(-18.0, -6.4, 1.0), v(6.4, 18.0, -1.0)]
            .into_iter()
            .map(|V3([a, b_, f])| on_side(&serpent_band(cfg, a, b_, zf + 29.6, 3.6, -0.9, 0.8, f), "back", b)),
    );
    let t = cfg.pick(1.1, 1.35);
    let fan = |u: f64, z: f64| {
        union(
            &[
                [-50.0, -25.0, 0.0, 25.0, 50.0]
                    .into_iter()
                    .map(|a| feather(cfg, 5.4, 1.8, t).rotate(0.0, a, 0.0).translate(u, -0.2, z))
                    .collect::<Vec<_>>(),
                vec![ball(cfg, u, -0.4, z, 1.4, [1.0, 1.0, 1.0], 14)],
            ]
            .concat(),
        )
    };
    x.extend({
        let mut list = Vec::new();
        for s in ["left", "right"] {
            for u in [-8.4, 8.4] {
                list.push(on_side(&fan(u, zf + 22.0), s, b));
            }
        }
        list
    });
    x.extend(["left", "right"].into_iter().map(|s| on_side(&step_fret(cfg, 0.0, zf + 29.6, 1.7, -0.8, 0.4, 1.0), s, b)));
    let mut f = vec![on_side(
        &union(
            &[[-3.4, 0.0], [3.4, 1.0]]
                .into_iter()
                .map(|[u, k]| {
                    feather_shield(
                        cfg,
                        u,
                        if u.abs() < 5.0 { zf + 24.6 } else { zf + 30.0 },
                        if u.abs() < 5.0 { 2.8 } else { 2.4 },
                        k,
                        -1.5,
                    )
                })
                .collect::<Vec<_>>(),
        )
        .mirror([0.0, 1.0, 0.0]),
        "back",
        i,
    )];
    f.extend(
        [[-15.0, 2.0], [15.0, 3.0], [-9.0 - 0.3, 1.0], [9.3, 0.0]].into_iter().map(|[u, k]| {
            on_side(&union(&[feather_shield(cfg, u, zf + 23.6, 2.8, k, -1.5)]).mirror([0.0, 1.0, 0.0]), "front", i)
        }),
    );
    let t_ = [-8.0, 8.0, 6.6, 14.4];
    f.extend([trays(cfg, t_, zf + 7.6), stool(cfg, 0.0, 3.4, zf, 4.4, 1.9), stool(cfg, -6.0, 3.6, zf, 4.4, 1.7)]);
    f.extend([
        basket(cfg, 14.8, 14.6, zf, 2.8, 4.4, "feathers"),
        basket(cfg, -15.6, 15.4, zf, 2.5, 3.8, "feathers"),
        basket(cfg, -16.2, 9.4, zf, 2.1, 3.2, "feathers"),
        jar(cfg, -10.6, 16.6, zf, 1.8, 4.6),
        folded(cfg, -15.8, -0.2, zf, 4.8, 3.8, 5),
        brazier(cfg, 16.2, 1.0, zf - 0.1, 4.4, 2.0),
        jar(cfg, 11.8, -0.4, zf, 1.5, 3.4),
        jar(cfg, 16.2, 6.2, zf, 1.7, 4.0),
    ]);
    f.extend(["left", "right"].into_iter().map(|s| {
        on_side(&union(&[-7.2, 7.2].into_iter().map(|u| fan(u, zf + 21.6)).collect::<Vec<_>>()).mirror([0.0, 1.0, 0.0]), s, i)
    }));
    let yard = vec![
        aviary(cfg, -16.4, -16.6, 5.4, 12.0),
        headdress(cfg, 16.2, -15.6, PH, 0.86, 10.0),
        jar(cfg, 8.4, -20.8, PH, 1.8, 4.6),
        basket(cfg, 9.0, -13.0, PH, 1.9, 2.8, "feathers"),
    ];
    let house = union(&[vec![base.clone()], x, f].concat());
    // climbers follow the house, not the props in the yard
    let sb = Surface::new(&house);
    let base = union(&[vec![house], yard].concat());
    let sy = Surface::new(&base);
    let gr = vec![
        vine(cfg, &sb, &[[-20.6, zf + 1.0], [-19.4, zf + 8.0], [-20.8, zf + 16.0]], &mut rng, Some(0.0), 2, 3.0, 1.6),
        vine(
            cfg,
            &sb,
            &[[8.4, zf + 1.0], [11.0, zf + 6.0], [8.6, zf + 12.0], [12.0, zf + 16.0]],
            &mut rng,
            Some(0.0),
            2,
            3.0,
            1.6,
        ),
        vine(
            cfg,
            &sb,
            &[[-19.0, PH + 1.0], [-17.0, zf + 10.0], [-19.4, zf + 20.0], [-18.0, zf + 28.0]],
            &mut rng,
            Some(180.0),
            2,
            3.0,
            1.6,
        ),
        root(
            cfg,
            &sb,
            &[[4.0, PH + 1.0], [7.0, zf + 10.0], [4.8, zf + 14.0], [6.8, zf + 32.0]],
            Some(180.0),
            1.6,
            0.8,
            1.8,
            0.25,
        ),
        vine(cfg, &sb, &[[-5.0, PH + 1.0], [-3.0, zf + 7.0], [-6.0, zf + 14.0]], &mut rng, Some(180.0), 2, 3.0, 1.6),
        vine(cfg, &sb, &[[17.0, PH + 1.0], [19.0, zf + 10.0], [17.0, zf + 22.0]], &mut rng, Some(180.0), 2, 3.0, 1.6),
        vine(cfg, &sb, &[[4.0, PH + 1.0], [7.0, zf + 8.0], [4.6, zf + 13.0]], &mut rng, Some(90.0), 2, 3.0, 1.6),
        vine(cfg, &sb, &[[-12.0, PH + 1.0], [-10.0, zf + 9.0], [-12.0, zf + 18.0]], &mut rng, Some(90.0), 2, 3.0, 1.6),
        vine(cfg, &sb, &[[-4.0, PH + 1.0], [-7.0, zf + 8.0], [-4.6, zf + 14.0]], &mut rng, Some(-90.0), 2, 3.0, 1.6),
        vine(cfg, &sb, &[[11.0, PH + 1.0], [12.0, zf + 9.0], [10.4, zf + 18.0]], &mut rng, Some(-90.0), 2, 3.0, 1.6),
        small(cfg, || fern(cfg, -8.4, -20.8, PH + 0.1, 3.0, &mut rng, 7)),
        broadleaf(cfg, 21.6, -21.6, PH + 0.2, 3.2, &mut rng, 5, 52.0),
        small(cfg, || broadleaf(cfg, 10.4, -23.0, PH + 0.2, 2.2, &mut rng, 5, 52.0)),
        small(cfg, || fern(cfg, 22.0, -9.6, PH + 0.2, 2.8, &mut rng, 7)),
        litter(cfg, &sy, &[[-24.0, 24.0, -24.4, -8.0]], cfg.choose(8, 4), &mut rng, [2.6, 3.8]),
    ];
    let base = &union(&[vec![base.clone()], gr].concat()) ^ &bx(-25.3, 25.3, -25.3, 25.3, 0.0, 200.0);
    let roof = thatch_roof(cfg, b, zw, &mut rng, 2.8, 50.0, WALL, 3.2, 0.35);
    let sr = Surface::new(&roof);
    let roof = union(&[
        roof.clone(),
        vine(cfg, &sr, &[[-20.0, -7.0], [-15.0, 0.0], [-17.0, 6.0], [-12.0, 9.0]], &mut rng, None, 2, 3.0, 1.6),
        vine(cfg, &sr, &[[20.0, 22.0], [15.0, 16.0], [16.0, 10.0]], &mut rng, None, 2, 3.0, 1.6),
        litter_on(cfg, &sr, b, 9, &mut rng),
    ]);
    filled(vec![("base", base), ("roof", &roof ^ &bx(-25.3, 25.3, -25.3, 25.3, zw, 200.0))])
}

/// Feather headdress on a carved stand: foot, post, head form with a jaguar brow band, two rows of plumes.
fn headdress(cfg: &Cfg, x: f64, y: f64, z: f64, s: f64, h: f64) -> Manifold {
    let t = cfg.pick(1.15, 1.35);
    let zc = z + h + 2.6 * s;
    let mut m = vec![lathe(
        cfg,
        &[
            [0.0, -0.3],
            [3.4 * s, -0.3],
            [3.4 * s, 0.9],
            [2.4 * s, 1.9],
            [1.2, 2.6],
            [1.2, h - 1.2],
            [2.3 * s, h],
            [2.3 * s, h + 0.8],
            [0.0, h + 0.8],
        ],
        x,
        y,
        z,
        28,
    )];
    m.extend([
        ball(cfg, x, y, zc, 2.5 * s, [1.0, 1.0, 1.15], 24),
        cyl(x, y, zc + 0.2 * s, 2.9 * s, 1.7, 28),
        jaguar_mask(cfg, x, zc + 1.0, 2.0 * s, y - 3.7 * s, y - 1.5),
    ]);
    for (q, l, w, yy) in [(9, 9.6 * s, 2.3 * s, 0.9), (8, 6.4 * s, 2.0 * s, -0.5)] {
        m.extend(linspace(-58.0, 58.0, q as usize).map(|a| {
            feather(cfg, l, w, t).rotate(0.0, a, 0.0).translate(
                x + 2.0 * s * a.to_radians().sin(),
                y + yy,
                zc + 1.2 * s + 1.6 * s * a.to_radians().cos(),
            )
        }));
    }
    m.extend(
        [-1, 1]
            .into_iter()
            .map(|q| ball(cfg, x + q as f64 * 2.9 * s, y - 0.3, zc - 0.2, cfg.pick(0.8, 0.95), [1.0, 1.0, 1.2], 14)),
    );
    union(&m)
}

/// Perched parrot facing local -Y, feet at z, about 6.5 s tall with a long tail.
fn parrot(cfg: &Cfg, x: f64, y: f64, z: f64, ang: f64, s: f64) -> Manifold {
    let e = |c: V3, r: f64, q: [f64; 3], n: usize| ball(cfg, s * c[0], s * c[1], s * c[2], s * r, q, n);
    let one = [1.0, 1.0, 1.0];
    let mut m = vec![
        hull(&[e(v(0.0, 0.2, 1.6), 1.25, [1.0, 1.0, 1.1], 18), e(v(0.0, -0.5, 3.7), 1.25, one, 18)]),
        e(v(0.0, -0.8, 5.3), 1.3, [0.95, 1.05, 1.0], 18),
        hull(&[e(v(0.0, -1.8, 5.5), 0.75, [0.8, 1.0, 1.0], 12), e(v(0.0, -2.35, 4.7), 0.48, one, 10)]),
        hull(&[e(v(0.0, 0.8, 1.6), 0.95, [1.0, 0.8, 1.0], 12), e(v(0.0, 1.9, -2.2), 0.62, [1.2, 0.9, 1.0], 10)]),
    ];
    for q in [-1.0, 1.0] {
        m.extend([
            hull(&[e(v(q * 1.15, -0.1, 3.7), 0.75, [0.7, 1.1, 1.0], 12), e(v(q * 0.95, 1.1, 0.9), 0.55, [0.8, 1.0, 1.0], 10)]),
            e(v(q * 1.05, -1.25, 5.6), 0.42, [0.8, 1.0, 1.0], 10),
            e(v(q * 0.6, -0.5, 0.3), 0.6, [0.9, 1.2, 1.0], 10),
        ]);
    }
    union(&m).rotate(0.0, 0.0, ang).translate(x, y, z)
}

/// Domed cage on a stone drum: bars, hoops, a perch with two parrots, seed bowl.
fn aviary(cfg: &Cfg, x: f64, y: f64, r: f64, h: f64) -> Manifold {
    let n = cfg.choose(12, 10);
    let b = cfg.pick(0.5, 0.65);
    let z0 = PH + 3.0;
    let mut m = vec![lathe(
        cfg,
        &[[0.0, -0.4], [r + 1.4, -0.4], [r + 1.4, 1.0], [r + 0.8, 1.6], [r + 0.8, 3.0], [0.0, 3.0]],
        x,
        y,
        PH,
        40,
    )];
    let p = (0..n).map(|k| polar(x, y, r, 360.0 * (k as f64 + 0.5) / n as f64)).collect::<Vec<_>>();
    let za = z0 + h + r * 1.15;
    for p_ in p.iter().copied() {
        let q = v((p_[0] + x) / 2.0 + (p_[0] - x) * 0.22, (p_[1] + y) / 2.0 + (p_[1] - y) * 0.22, z0 + h + r * 0.62);
        m.extend([
            cyl(p_[0], p_[1], z0 - 0.2, b, h + 0.2, 10),
            rod(up(p_, z0 + h), q, b, 10),
            rod(q, v(x, y, za), b, 10),
            ball(cfg, p_[0], p_[1], z0 + h, b + 0.05, [1.0, 1.0, 1.0], 10),
            ball(cfg, q[0], q[1], q[2], b + 0.03, [1.0, 1.0, 1.0], 10),
        ]);
    }
    for z in [z0 + 0.4, z0 + h - 0.6] {
        m.push(&cyl(x, y, z, r + b + 0.15, 1.1, 40) - &cyl(x, y, z - 1.0, r - b - 0.15, 3.0, 40));
    }
    m.push(lathe(cfg, &[[0.0, -1.2], [1.6, -0.6], [1.6, 0.4], [0.8, 1.2], [0.7, 2.0], [1.1, 2.7], [0.0, 3.6]], x, y, za, 20));
    let zp = z0 + 2.4;
    m.extend([
        cyl_x(y, zp, 0.75, x - r, x + r, 12),
        cyl(x, y, z0 - 0.2, 0.9, zp - z0 + 0.2, 12),
        parrot(cfg, x - 2.3, y, zp + 0.3, -18.0, 1.0),
        parrot(cfg, x + 2.3, y, zp + 0.3, 22.0, 0.95),
        bowl(cfg, x, y - 2.9, z0, 1.2, 1.0, "fruit"),
    ]);
    m.extend((0..360).step_by(30).map(|a| {
        let p = polar(x, y, r + 0.9, a as f64);
        cyl(p[0], p[1], PH + 1.6, 0.7, 1.0, 12)
    }));
    union(&m)
}

/// Work table over rectangle R with six compartments of sorted feathers, top at z.
fn trays(cfg: &Cfg, r: [f64; 4], z: f64) -> Manifold {
    let mut m = vec![
        {
            let p = inset(r, 1.0);
            bx(p[0], p[1], p[2], p[3], PH, z - 1.2)
        },
        frustum(&inset(r, 1.0), z - 2.2, &r, z - 1.2),
        bx(r[0], r[1], r[2], r[3], z - 1.21, z),
    ];
    let nx = 4;
    let w = (r[1] - r[0]) / nx as f64;
    let e = cfg.pick(0.55, 0.65);
    m.push(
        &bx(r[0], r[1], r[2], r[3], z - 0.1, z + 1.3)
            - &union(
                &(0..nx)
                    .flat_map(|i| {
                        [[r[2] + 2.0 * e, (r[2] + r[3]) / 2.0 - e], [(r[2] + r[3]) / 2.0 + e, r[3] - 2.0 * e]].into_iter().map(
                            move |[a, b]| {
                                bx(
                                    r[0] + i as f64 * w + (if i != 0 { e } else { 2.0 * e }),
                                    r[0] + (i + 1) as f64 * w - (if i < nx - 1 { e } else { 2.0 * e }),
                                    a,
                                    b,
                                    z,
                                    z + 3.0,
                                )
                            },
                        )
                    })
                    .collect::<Vec<_>>(),
            ),
    );
    let d = (r[3] - r[2]) / 2.0 - 3.0 * e;
    let t = cfg.pick(1.0, 1.3);
    for i in 0..nx {
        for j in 0..2 {
            let (cx, cy) = (r[0] + (i as f64 + 0.5) * w, r[2] * (0.75 - 0.5 * j as f64) + r[3] * (0.25 + 0.5 * j as f64));
            // one broad, two slim or three short feathers a tray (FDM: one)
            let k = if cfg.fdm { 1 } else { 1 + (i + j) % 3 };
            let ww = (w - 2.0 * e - 0.3) / k as f64;
            m.extend((0..k).map(|q| {
                feather(cfg, d * 0.92, (ww * 0.95).min(cfg.pick(2.6, 2.2 + 0.4 * ((i + j) % 2) as f64)), t)
                    .rotate(-90.0, 0.0, 0.0)
                    .translate(cx + (q as f64 - (k - 1) as f64 / 2.0) * ww, cy - d * 0.45, z + 0.45)
            }));
        }
    }
    union(&m)
}

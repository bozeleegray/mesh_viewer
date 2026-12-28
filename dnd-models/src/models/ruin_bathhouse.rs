//! ruin_bathhouse
use crate::geom::{V3, linspace, v};
use crate::kits::ruin::{
    Hole, PH, block, column_stump, course, creeper, drum, flags, gap, halfspace_cut, mound, paving_plate, rubble, sector, tuft,
    wall,
};
use crate::kits::ruin_props::{pebbles, place, plan, plan_crack};
use crate::kits::village::{G, T, arange, bx, cone, cyl, cyl_y, diff, relief_slab, sphere, union};
use crate::kits::village_arch::{arch_shape, column, voussoirs};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// half width and half depth (outer faces)
const BY: f64 = 22.0;
/// half width and half depth (outer faces)
const BX: f64 = 34.0;
/// bath floor
const BF: f64 = PH + 7.0;
/// pool bottom
const PB: f64 = PH + 1.0;
/// pool
const PX0: f64 = -27.4;
/// pool
const PX1: f64 = 7.4;
/// pool
const PY0: f64 = -18.2;
/// pool
const PY1: f64 = 7.6;
/// flat bottom starts here, right of the steps
const FX0: f64 = -20.2;
/// colonnade line
const CY: f64 = 11.4;
/// fallen-in floor: x from HX0, y up to HY1
const HX0: f64 = 13.0;
/// fallen-in floor: x from HX0, y up to HY1
const HY1: f64 = 1.6;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 214;
    Ok(Built { pieces: vec![("base", bathhouse(cfg, &mut Rng::new(seed as u64)))], info: Vec::new() })
}

/// Mosaic fish in relief p high, swimming +X, about 7.6 long.
fn fish(cfg: &Cfg, p: f64) -> Manifold {
    let up = vec![[3.6, 0.2], [2.6, 1.2], [1.0, 1.75], [-0.6, 1.5], [-2.0, 0.75]];
    let body = [
        up.clone(),
        vec![[-3.9, 2.0], [-3.3, 0.0], [-3.9, -2.0]],
        up.iter().rev().copied().collect::<Vec<_>>().into_iter().map(|[x, y]| [x, -y]).collect::<Vec<_>>(),
    ]
    .concat();
    let fin = vec![[0.6, 1.4], [-0.6, 2.7], [-1.4, 1.2]];
    let m = union(&[plan(&body, -0.4, p), plan(&fin, -0.4, p * 0.99)]);
    let mut cuts = vec![cyl(2.2, 0.35, p - 0.3, cfg.pick(0.35, 0.45), 2.0, 16)];
    if !cfg.fdm {
        cuts.extend(
            [2.2, 0.8, -0.6].into_iter().map(|x| sector(cfg, 1.3, 1.62, 110.0, 250.0, p - 0.28, 3.0).translate(x, 0.0, 0.0)),
        );
    }
    diff(&m, &cuts)
}

/// Star, two fish chasing each other and a ring of waves.
fn mosaic(cfg: &Cfg, cx: f64, cy: f64, z: f64) -> Manifold {
    let p = 0.4;
    let r = (0..16).map(|k| if k % 2 == 0 { 2.9 } else { 1.45 }).collect::<Vec<_>>();
    let star = plan(
        &(0..16)
            .map(|k| [r[k as usize] * (PI * k as f64 / 8.0).cos(), r[k as usize] * (PI * k as f64 / 8.0).sin()])
            .collect::<Vec<_>>(),
        -0.4,
        p,
    );
    let mut parts = vec![star];
    for a in [0.0, 180.0] {
        parts.push(fish(cfg, p).translate(0.0, -6.2, 0.0).rotate(0.0, 0.0, a + 28.0));
    }
    let ring = &cyl(0.0, 0.0, -0.4, 11.6, 0.4 + p, cfg.seg(96)) - &cyl(0.0, 0.0, -1.0, 10.5, 3.0, cfg.seg(96));
    let nw = cfg.choose(16, 12);
    let waves = (0..nw)
        .map(|k| {
            plan(&[[10.7, -1.3], [10.7, 1.6], [9.7, 1.3], [9.0, 0.5], [9.3, -0.2], [9.9, 0.1]], -0.4, p * 0.99).rotate(
                0.0,
                0.0,
                360.0 * k as f64 / nw as f64,
            )
        })
        .collect::<Vec<_>>();
    union(&[parts, vec![ring], waves].concat()).translate(cx, cy, z)
}

/// Pool lining: bottom with the mosaic, steps at the left, scummy water in the front right corner.
fn pool(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (fx, fy) = ((FX0 + PX1) / 2.0, (PY0 + PY1) / 2.0);
    let g = 0.3;
    let bed = bx(PX0 - 0.5, PX1 + 0.5, PY0 - 0.5, PY1 + 0.5, PH - 0.5, PB);
    let lines = if cfg.fdm {
        Vec::new()
    } else {
        [
            arange(FX0 + 1.9, PX1 - 0.6, 1.9)
                .into_iter()
                .map(|x| bx(x - g / 2.0, x + g / 2.0, PY0, PY1, PB - 0.22, PB + 1.0))
                .collect::<Vec<_>>(),
            arange(PY0 + 1.9, PY1 - 0.6, 1.9)
                .into_iter()
                .map(|y| bx(FX0, PX1, y - g / 2.0, y + g / 2.0, PB - 0.22, PB + 1.0))
                .collect::<Vec<_>>(),
        ]
        .concat()
    };
    let mos = mosaic(cfg, fx, fy, PB);
    let ck = vec![[FX0, 3.0], [-15.0, 1.0], [-11.6, 3.4], [-7.4, 0.6], [-4.0, 2.4], [-2.0, 1.2]];
    // tesserae gone in the back left
    let lost = vec![plan(&[[-17.6, 7.7], [-17.0, 4.6], [-13.4, 3.6], [-10.6, 5.0], [-9.0, 7.7]], PB - 0.25, PB + 2.0)];
    let m =
        diff(&union(&[diff(&bed, &lines), mos]), &[vec![plan_crack(&ck, cfg.pick(0.5, 0.7), PB - 0.5, PB + 2.0)], lost].concat());
    let mut parts = vec![m];
    // steps down from the left, two of them chipped
    let rs = (BF - PB) / 4.0;
    for k in 0..3 {
        let x0 = PX0 + 2.4 * k as f64;
        let s = union(&[
            bx(PX0 - 0.5, x0 + 2.4, PY0 - 0.5, PY1 + 0.5, PB - 0.5, BF - rs * (k + 1) as f64),
            bx(PX0, x0 + 2.7, PY0 - 0.2, PY1 + 0.2, BF - rs * (k + 1) as f64 - cfg.pick(0.7, 1.2), BF - rs * (k + 1) as f64),
        ]);
        let y = [-9.0, 2.6, -3.0][k as usize];
        parts.push(diff(
            &s,
            &[&halfspace_cut(v(x0 + 2.0, y, BF - rs * (k + 1) as f64), v(1.0, 0.0, 0.9), 20.0)
                ^ &bx(x0, x0 + 9.0, y - 2.2, y + 1.6, 0.0, 40.0)],
        ));
    }
    // water
    let st = if cfg.draft { 1.2 } else { 0.45 };
    let xs = linspace(-3.0, PX1 + 0.3, ((10.7 / st) as i64) as usize).collect::<Vec<_>>();
    let ys = linspace(-3.2, PY1 + 0.3, ((11.1 / st) as i64) as usize).collect::<Vec<_>>();
    let zw = PB + 1.3;
    let depth = cfg.pick(0.12, 0.2);
    let w = relief_slab(&xs, &ys, PB - 0.3, |x, y| zw + depth * ((x - 5.6).hypot(y - 4.8) * 2.6).sin());
    let shore =
        vec![[8.0, -2.4], [4.6, -3.0], [2.8, -1.2], [0.2, -0.4], [-0.8, 2.0], [-2.6, 3.8], [-2.2, 6.0], [-2.9, 8.4], [8.0, 8.4]];
    parts.push(&w ^ &plan(&shore, 0.0, 30.0));
    let pads = vec![[4.4, 0.8, 1.7, 30.0], [1.0, 4.0, 1.5, 200.0], [4.4, 5.2, 1.3, 100.0]];
    // lily pads
    for [x, y, r, a] in pads.iter().copied() {
        let pd = diff(
            &cyl(0.0, 0.0, -0.6, r, 0.6 + cfg.pick(0.5, 0.6), cfg.seg(28)),
            &[plan(&[[0.2, 0.0], [3.0, -0.9], [3.0, 0.9]], 0.0, 3.0)],
        );
        parts.push(pd.rotate(0.0, 0.0, a).translate(x, y, zw));
    }
    parts.extend([
        tuft(cfg, 2.6, 6.4, zw - 0.1, rng, 4.6, None),
        tuft(cfg, 6.4, 3.0, zw - 0.1, rng, 3.8, None),
        tuft(cfg, -0.8, 6.4, zw - 0.1, rng, 3.4, None),
    ]);
    let fr = union(
        &[
            vec![sphere(1.0, 18).scale(1.15, 0.9, 0.75).translate(0.0, 0.0, 0.5), sphere(0.65, 16).translate(0.95, 0.0, 0.8)],
            [-1.0, 1.0].into_iter().map(|s| sphere(0.34, 10).translate(1.05, s * 0.4, 1.35)).collect::<Vec<_>>(),
            [-1.0, 1.0]
                .into_iter()
                .map(|s| sphere(1.0, 12).scale(0.75, 0.4, 0.45).translate(-0.6, s * 0.95, 0.25))
                .collect::<Vec<_>>(),
        ]
        .concat(),
    );
    parts.push(fr.scale(1.15, 1.15, 1.15).rotate(0.0, 0.0, -120.0).translate(4.6, 0.6, zw + cfg.pick(0.4, 0.5)));
    union(&parts)
}

/// Brick pillars that carried the heated floor, and what is left of the floor on them.
fn hypocaust(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut parts = vec![bx(HX0 - 0.5, BX - T + 0.3, -BY + T - 0.3, HY1 + 0.5, PH - 0.5, PB)];
    let (a, cap) = (cfg.pick(1.15, 1.4), cfg.pick(1.65, 1.9));
    let zc = BF - 2.0;
    let edge = vec![
        [HX0 - 0.4, HY1 + 0.5],
        [BX - T + 0.3, HY1 + 0.5],
        [BX - T + 0.3, -12.4],
        [28.2, -11.4],
        [26.8, -7.4],
        [22.6, -6.2],
        [19.4, -7.6],
        [16.8, -5.0],
        [HX0 - 0.4, -5.8],
    ];
    parts.push(&flags(cfg, HX0 - 1.0, BX, -14.0, HY1 + 1.0, zc, BF, rng, 5.4, 0.12, 0.4, None) ^ &plan(&edge, 0.0, 60.0));
    for (i, x) in [15.6, 20.2, 24.8, 29.4].into_iter().enumerate() {
        for (j, y) in [-17.0, -12.6, -8.2, -3.8].into_iter().enumerate() {
            let under = j == 3 || (i == 3 && j == 2);
            let z1 = if under || (j == 2 && i != 1) {
                zc + 0.1
            } else {
                PB + rng.choice(if cfg.fdm { &[2.2, 3.2, 5.0] } else { &[1.7, 2.6, 3.4, 5.0][..] })
            };
            let mut pl = bx(-a, a, -a, a, PB - 0.3, z1);
            if !cfg.fdm {
                pl = diff(
                    &pl,
                    &arange(PB + 1.1, z1 - 0.7, 1.35)
                        .into_iter()
                        .map(|z| {
                            &bx(-3.0, 3.0, -3.0, 3.0, z, z + 0.25)
                                - &bx(-a + 0.25, a - 0.25, -a + 0.25, a - 0.25, z - 1.0, z + 1.0)
                        })
                        .collect::<Vec<_>>(),
                );
            }
            let pl = union(
                &[
                    vec![pl.clone(), bx(-cap, cap, -cap, cap, PB - 0.3, PB + cfg.pick(0.6, 0.9))],
                    if z1 > zc { vec![bx(-cap, cap, -cap, cap, zc - 0.8, zc + 0.1)] } else { Vec::new() },
                ]
                .concat(),
            );
            parts.push(pl.rotate(0.0, 0.0, if under { 0.0 } else { rng.uniform(-9.0, 9.0) }).translate(x, y, 0.0));
        }
    }
    // slabs of the floor that fell in between them
    for (x, y, s, r) in [
        (22.6, -14.8, 5.0, v(16.0, 10.0, 20.0)),
        (17.8, -10.4, 4.0, v(-14.0, 16.0, 60.0)),
        (27.2, -15.4, 4.2, v(12.0, -18.0, 5.0)),
    ] {
        parts.push(bx(-s / 2.0, s / 2.0, -s * 0.4, s * 0.4, -0.9, 0.9).rotate(r[0], r[1], r[2]).translate(x, y, PB + 1.7));
    }
    parts.extend(
        [v(18.0, -18.0, 2.2), v(30.4, -18.6, 2.6), v(25.0, -10.4, 2.0), v(14.4, -14.8, 1.9)]
            .into_iter()
            .map(|V3([x, y, s])| block(cfg, x, y, PB + 0.5, s, rng, 25.0)),
    );
    union(&parts)
}

/// The one whole arch of the colonnade, on two columns, with some of the wall it carried.
fn bath_arch(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (xa, xb, r) = (-24.0, -8.6, 1.8);
    let (u, zs) = ((xa + xb) / 2.0, BF + 20.0);
    let c = course(cfg);
    let w = xb - xa - 2.0 * r - 0.4;
    let t = 3.0;
    let n = cfg.choose(4, 3);
    let l = xb - xa + 4.6;
    let top = zs + n as f64 * c;
    let sp = wall(
        cfg,
        l,
        zs,
        n,
        rng,
        &[
            [-l / 2.0, zs + c],
            [-l / 2.0 + 3.0, top - c],
            [-l / 2.0 + 6.0, top],
            [3.0, top],
            [6.0, top - c],
            [l / 2.0, zs + 1.01 * c],
        ],
        &[],
        0,
        t,
        0.0,
        &[],
        false,
    );
    let hole = arch_shape(cfg, "round", 0.0, zs - 2.0, w, w / 2.0 + 2.0, -4.0, t + 4.0, 0.0, None);
    let v_ = voussoirs(cfg, "round", 0.0, zs - 0.8, w, w / 2.0 + 0.8, 2.4, -0.7, 0.4, None, true, false, None);
    let m = union(&[diff(&sp, &[hole]), v_.clone(), v_.mirror([0.0, 1.0, 0.0]).translate(0.0, t, 0.0)]);
    let m = m.translate(u, CY - t / 2.0, 0.0);
    let cols = [xa, xb].into_iter().map(|x| column(cfg, x, CY, BF - 0.05, zs + 0.05, r, 0.6)).collect::<Vec<_>>();
    union(&[vec![m], cols].concat())
}

/// Cracked round basin on a pedestal.
fn basin(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let s = cfg.seg(56);
    let m = union(&[
        cyl(0.0, 0.0, 0.0, 2.6, 1.0, s),
        cyl(0.0, 0.0, 0.9, 1.6, 3.0, s),
        cone(0.0, 0.0, 3.2, 1.6, 4.7, 3.0, s),
        cyl(0.0, 0.0, 6.19, 4.7, 1.2, s),
    ]);
    let bowl = sphere(1.0, s).scale(3.4, 3.4, 2.9).translate(0.0, 0.0, 7.6);
    let m = diff(
        &m,
        &[
            bowl,
            plan_crack(&[[-5.0, -0.6], [-3.2, 0.4], [-1.2, -0.5], [0.4, 0.3]], cfg.pick(0.45, 0.6), 5.8, 9.0),
            halfspace_cut(v(3.4, -2.4, 6.6), v(1.0, -0.7, 0.7), 20.0),
        ],
    );
    m.translate(x, y, z - 0.05)
}

fn bathhouse(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let c = course(cfg);
    let (hx, hy) = (1.5 * G, G);
    let n = cfg.choose(11, 9);
    let t = PH + n as f64 * c;
    let mut parts = vec![paving_plate(cfg, hx, hy, rng, 6.4)];
    // floor, cut out for the pool and the fallen-in corner; coping round the pool
    let fl = flags(cfg, -BX + 1.0, BX - 1.0, -BY + 1.0, BY - 1.0, PH - 0.5, BF, rng, 5.8, 0.12, 0.3, None);
    let cop = bx(PX0 - 1.6, PX1 + 1.6, PY0 - 1.3, PY1 + 1.6, BF - 1.0, BF + 0.5);
    let g = gap(cfg);
    let cop = diff(
        &cop,
        &[
            arange(PX0 + 2.0, PX1, cfg.pick(4.6, 6.4))
                .into_iter()
                .map(|x| bx(x - g / 2.0, x + g / 2.0, -40.0, 40.0, BF + 0.1, BF + 2.0))
                .collect::<Vec<_>>(),
            arange(PY0 + 3.0, PY1, cfg.pick(4.6, 6.4))
                .into_iter()
                .map(|y| bx(-40.0, 40.0, y - g / 2.0, y + g / 2.0, BF + 0.1, BF + 2.0))
                .collect::<Vec<_>>(),
            vec![
                &halfspace_cut(v(-3.0, PY0, BF + 0.2), v(0.3, 1.0, 1.0), 20.0) ^ &bx(-5.4, 0.2, -30.0, 0.0, 0.0, 40.0),
                &halfspace_cut(v(PX1 - 0.4, -2.0, BF), v(-1.0, 0.2, 1.0), 20.0) ^ &bx(0.0, 20.0, -4.6, 0.4, 0.0, 40.0),
            ],
        ]
        .concat(),
    );
    let hole = bx(PX0, PX1, PY0, PY1, PB - 0.2, 60.0);
    let mut side = if cfg.fdm {
        Vec::new()
    } else {
        [PB + 2.2, PB + 4.0]
            .into_iter()
            .map(|z| bx(PX0 - 0.25, PX1 + 0.25, PY0 - 0.25, PY1 + 0.25, z, z + 0.3))
            .collect::<Vec<_>>()
    };
    if !cfg.fdm {
        side.extend(
            arange(FX0 + 2.0, PX1 - 1.0, 3.4).into_iter().map(|x| bx(x, x + 0.3, PY0 - 0.25, PY1 + 0.25, PB + 0.2, PB + 4.0)),
        );
        side.extend(arange(PY0 + 2.6, PY1 - 1.0, 3.4).into_iter().map(|y| bx(FX0, PX1 + 0.25, y, y + 0.3, PB + 0.2, PB + 4.0)));
    }
    parts.push(diff(&union(&[fl, cop]), &[vec![hole, bx(HX0, BX - T, -BY + T, HY1, PB - 0.1, 60.0)], side].concat()));
    parts.extend([pool(cfg, rng), hypocaust(cfg, rng)]);
    // walls: back and left stand, the right one is broken down toward the front, the front to a stub
    let win = [-20.0, -4.0, 12.0]
        .into_iter()
        .map(|x| Hole { u: -x, z0: 24.9, w: 7.0, h: 11.4, arch: true, ..Default::default() })
        .collect::<Vec<_>>();
    let back = wall(
        cfg,
        2.0 * BX,
        PH,
        n,
        rng,
        &[[-34.0, 27.0], [-30.0, 31.0], [-24.0, 35.0], [-19.0, t], [-3.0, t], [0.0, t - c], [9.0, t - c], [12.0, t], [34.0, t]],
        &win,
        1,
        2.4,
        2.4,
        &[
            vec![[-4.4, 40.0], [-3.0, 33.0], [-5.0, 26.0], [-3.4, 19.0], [-4.8, 11.0], [-3.6, 4.0]],
            vec![[13.0, 41.0], [11.6, 36.0], [13.4, 30.0], [11.8, 22.0]],
        ],
        true,
    );
    let door = Hole { u: 5.0, z0: BF, w: 13.0, h: 30.0, arch: true, door: true };
    let left = wall(
        cfg,
        2.0 * BY,
        PH,
        n,
        rng,
        &[[-22.0, t], [13.4, t], [15.6, t - c], [18.0, 31.0], [22.0, 24.0]],
        &[door],
        2,
        2.4,
        2.4,
        &[vec![[-8.6, 40.0], [-7.0, 34.0], [-9.0, 27.0], [-7.4, 19.0]]],
        true,
    );
    let right = wall(
        cfg,
        2.0 * BY,
        PH,
        n,
        rng,
        &[
            [-22.0, 13.0],
            [-17.0, 10.0],
            [-11.0, 13.0],
            [-5.0, 17.0],
            [2.0, 21.0],
            [8.0, 27.0],
            [14.0, 33.0],
            [18.0, 31.0],
            [22.0, 27.0],
        ],
        &[
            Hole { u: -9.0, z0: PB, w: 6.4, h: 6.4, arch: true, door: true },
            Hole { u: 8.4, z0: 13.5, w: 6.0, h: 10.4, arch: true, ..Default::default() },
        ],
        0,
        2.4,
        2.4,
        &cfg.choose(vec![vec![[-1.0, 20.0], [0.8, 15.0], [-0.8, 10.0], [0.6, 4.0]]], Vec::new()),
        true,
    );
    let front = wall(
        cfg,
        2.0 * BX,
        PH,
        n,
        rng,
        &[
            [-34.0, 22.0],
            [-30.0, 17.0],
            [-26.0, 13.0],
            [-19.0, 11.0],
            [-8.0, 10.0],
            [0.0, 11.0],
            [6.0, 14.0],
            [12.0, 18.0],
            [16.0, 14.0],
            [21.0, 10.0],
            [28.0, 10.0],
            [31.0, 14.0],
            [34.0, 12.0],
        ],
        &[],
        0,
        2.4,
        2.4,
        &[],
        true,
    );
    // clothes niches in the inner face of the back wall
    let nic = union(
        &[-28.6, -22.8, -17.0, -11.2, -5.4, 0.4, 6.2]
            .into_iter()
            .map(|x| union(&[bx(x - 2.0, x + 2.0, -1.0, 1.0, 14.6, 18.6), cyl_y(x, 18.6, 2.0, -1.0, 1.0, cfg.seg(28))]))
            .collect::<Vec<_>>(),
    );
    let back = place(&back, "back", 0.0, BY);
    let back = diff(&back, &[nic.translate(0.0, BY - T, 0.0)]);
    parts.extend([back, place(&left, "left", -BX, 0.0), place(&right, "right", BX, 0.0), place(&front, "front", 0.0, -BY)]);
    // bench under the niches, on three brackets' worth of blocks
    let bn = union(&[
        bx(-BX + 1.0, 9.6, BY - T - 3.2, BY - T + 0.3, BF - 0.5, BF + 3.0),
        bx(-BX + 1.0, 10.0, BY - T - 3.7, BY - T + 0.3, BF + 3.0, BF + 4.2),
    ]);
    let bn = diff(
        &bn,
        &[
            arange(-26.0, 8.0, 5.8)
                .into_iter()
                .map(|x| bx(x - g / 2.0, x + g / 2.0, 0.0, BY - T - 2.8, BF, BF + 3.0))
                .collect::<Vec<_>>(),
            vec![halfspace_cut(v(7.6, BY - T - 3.0, BF + 3.8), v(1.0, -0.8, 0.9), 20.0)],
        ]
        .concat(),
    );
    parts.push(bn);
    // doorsteps
    parts.extend([
        bx(-hx + 0.2, -BX + 1.0, -5.0 - 7.6, -5.0 + 7.6, PH - 0.3, PH + 2.3),
        bx(-BX - 2.0, -BX + 1.0, -5.0 - 7.0, -5.0 + 7.0, PH - 0.3, PH + 4.6),
        bx(-BX - 0.3, -BX + T + 0.5, -5.0 - 6.4, -5.0 + 6.4, PH, BF),
    ]);
    // stoke-hole apron on the right
    parts.push(bx(BX - 0.5, hx - 0.6, -13.6, -4.4, PH - 0.3, PB));
    // colonnade: a whole arch, then stumps
    parts.extend([
        bath_arch(cfg, rng),
        column_stump(cfg, 7.4, CY + 0.4, BF, 13.0, 1.9, rng),
        column_stump(cfg, 22.6, CY, BF, 6.4, 1.9, rng),
        column_stump(cfg, 10.6, -17.0, BF, 9.0, 1.8, rng),
        drum(cfg, 11.0, 5.4, BF, 1.9, 6.0, 12.0),
        drum(cfg, 25.4, 7.6, BF, 1.9, 4.4, 70.0),
    ]);
    parts.push(basin(cfg, 15.4, 15.2, BF));
    // collapse in the back right corner, spill in front, camp ash
    parts.push(rubble(
        cfg,
        &mound(31.0, 19.0, 7.4, 7.6, 7.0),
        [22.6, 32.2, 11.6, 20.2],
        rng,
        cfg.choose(15, 8) as usize,
        [1.8, 3.2],
        BF,
        &[],
        0.2,
        &[],
    ));
    parts.push(rubble(
        cfg,
        &mound(31.0, -24.4, 8.0, 3.6, 3.4),
        [20.0, 37.6, -25.0, -20.4],
        rng,
        9,
        [1.6, 2.6],
        2.0,
        &[],
        0.35,
        &[],
    ));
    parts.push(rubble(cfg, &mound(37.0, 17.0, 4.0, 9.0, 4.4), [32.4, 37.6, 7.0, 24.6], rng, 10, [1.6, 2.8], 2.0, &[], 0.35, &[]));
    parts.extend(pebbles(
        cfg,
        &[
            [-30.0, -23.8],
            [-16.0, -23.8],
            [-4.0, -23.8],
            [9.0, -23.8],
            [-24.0, 23.8],
            [-2.0, 23.8],
            [16.0, 23.8],
            [36.2, -18.0],
            [-36.2, 14.0],
        ],
        rng,
        [1.4, 2.2],
        PH,
    ));
    parts.extend(pebbles(
        cfg,
        &[[-29.4, 10.4], [-3.0, 11.0], [1.8, 13.4], [18.6, 4.4], [10.6, -9.0], [-29.6, 16.0 - 2.4]],
        rng,
        [1.4, 2.4],
        BF,
    ));
    parts.extend(pebbles(cfg, &[[-16.8, -16.0], [-12.6, 5.8], [-15.0, 5.0], [4.6, -16.0]], rng, [1.6, 2.6], PB));
    // growth
    parts.extend([
        place(
            &creeper(cfg, &[[-21.0, 2.0], [-19.8, 8.0], [-21.6, 15.0], [-20.2, 21.0], [-21.4, 26.0]], rng, None, None, 1.7),
            "back",
            0.0,
            BY,
        ),
        place(
            &creeper(cfg, &[[27.0, 2.0], [28.4, 9.0], [26.6, 17.0], [28.2, 25.0], [27.0, 33.0]], rng, None, None, 1.7),
            "back",
            0.0,
            BY,
        ),
        place(&creeper(cfg, &[[3.0, 2.0], [4.2, 8.0], [2.6, 13.0]], rng, None, None, 1.7), "back", 0.0, BY),
        place(
            &creeper(cfg, &[[-15.0, 2.0], [-16.2, 10.0], [-14.6, 18.0], [-16.0, 27.0]], rng, None, None, 1.7),
            "left",
            -BX,
            0.0,
        ),
        place(&creeper(cfg, &[[4.0, 2.0], [3.0, 8.0], [4.6, 14.0]], rng, None, None, 1.7), "right", BX, 0.0),
        place(&creeper(cfg, &[[-22.0, 2.0], [-23.0, 6.0], [-21.8, 9.0]], rng, None, None, 1.7), "front", 0.0, -BY),
    ]);
    parts.extend(
        [[-34.6, -23.4], [-10.0, -23.8], [14.0, -23.8], [-14.0, 23.8], [8.0, 23.8], [36.2, 1.6], [-36.2, 19.4]]
            .into_iter()
            .map(|[x, y]| tuft(cfg, x, y, PH, rng, 2.8, None)),
    );
    parts.extend(
        [[-29.8, 5.0], [3.4, 10.0], [28.8, 4.4], [19.6, 18.0]].into_iter().map(|[x, y]| tuft(cfg, x, y, BF, rng, 2.4, None)),
    );
    &union(&parts) ^ &bx(-hx, hx, -hy, hy, 0.0, 120.0)
}

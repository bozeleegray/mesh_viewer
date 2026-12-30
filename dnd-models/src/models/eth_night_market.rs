//! Night Market (#1507), 3x2. One piece.
use crate::geom::{linspace, v};
use crate::kits::eth::{Drift, bank, curl, drift, mark, mist_plate, star, upright};
use crate::kits::eth_house::{constellation, fade, globe, lamp_post, star_disc, star_finial};
use crate::kits::infernal::bottle;
use crate::kits::underdark::{Area, PH, ball, chest, crescent, crystal, filled, frustum, lathe, stool};
use crate::kits::village::{bx, chain, cone, cyl, cyl_y, diff, hull, hull_points, relief_slab, rod, union};
use crate::kits::village_walls::{floor_flags, pointed_shape};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// Half sizes of the 3x2 plate, less a hair.
const LX: f64 = 38.0;
const LY: f64 = 25.3;
/// Half width of a stall, its front and its back.
const A: f64 = 9.6;
const Y0: f64 = 4.4;
const Y1: f64 = 24.4;
/// Floor of a stall and the height of the posts that carry its veil.
const FZ: f64 = PH + 1.0;
const ZT: f64 = PH + 26.0;
/// Half width of a veil, its front and rear edge.
const VX: f64 = A + 0.6;
const VY: [f64; 2] = [Y0 - 1.2, Y1 + 0.3];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1507;
    let mut rng = Rng::new(seed);
    let mut ops = Vec::new();
    for [x, y, q, h] in [
        [-11.2, 22.6, 2.8, 5.0],
        [11.2, 22.8, 2.8, 4.4],
        [-36.0, 22.0, 3.4, 5.2],
        [35.6, 15.0, 3.0, 3.6],
        [-35.8, 13.0, 2.6, 3.0],
        [34.0, 23.6, 3.6, 4.0],
    ] {
        ops.extend(bank(x, y, q, h, &mut rng, 6));
    }
    // the aisle in front of the stalls stays level: 27 mm wide
    let plate = mist_plate(
        cfg,
        3,
        2,
        seed,
        &[Area::Rect([-40.0, 40.0, -23.6, 3.6])],
        &[[-34.6, 18.0, 3.0, 1.0], [34.8, 19.6, 3.0, -1.0]],
        ops,
        0.32,
    )?;
    let paving = floor_flags(2.0 * LX, 26.4, PH, &mut rng, 0.0, 5.4).translate(0.0, -10.2, 0.0);
    let mut parts = vec![&plate - &paving];
    parts.extend([-22.6, 0.0, 22.6].map(|x| star_disc(cfg, x, -10.2, PH, 4.4, 0.35, true, 0.0)));
    for (k, x) in [-22.6, 0.0, 22.6].into_iter().enumerate() {
        let m = stall(cfg, k, &mut rng).translate(x, 0.0, 0.0);
        // it is nearly dawn: the last stall has begun to fade
        parts.push(if k < 2 {
            m
        } else {
            fade(
                &m,
                [x + A, Y1],
                [PH - 0.6, ZT + 12.0],
                &|z: f64| 3.6 + 0.3 * (z - PH).max(0.0),
                &mut rng,
                [4.2, 4.2, 3.6],
                0.0,
                2.0,
                [-1.0, -1.0],
                3.0,
            )
        });
    }
    parts.extend([
        lamp_post(cfg, 35.3, 3.4, 23.0, &[-90.0, 180.0]),
        lamp_post(cfg, -35.3, 3.4, 23.0, &[90.0, 180.0]),
        drift(
            cfg,
            &[v(28.4, 20.6, PH + 1.0), v(32.4, 22.4, 9.0), v(35.0, 20.6, 17.0), v(33.4, 16.6, 25.0)],
            &mut rng,
            Drift { n: 4, size: [4.2, 2.4], r: 1.0, end: 5.0, ang: 180.0 },
        ),
        drift(
            cfg,
            &[v(24.4, 23.4, PH + 6.0), v(28.6, 24.0, 15.0), v(31.0, 21.4, 23.0), v(27.0, 18.4, 29.0)],
            &mut rng,
            Drift { n: 3, size: [3.8, 2.4], r: 0.95, end: 4.4, ang: 90.0 },
        ),
        curl(cfg, v(-36.0, 21.0, PH + 1.4), 7.4, 90.0, 1.0),
        curl(cfg, v(-11.2, 23.2, PH + 1.6), 6.4, 180.0, 0.95),
        curl(cfg, v(11.2, 23.4, PH + 1.6), 5.8, 0.0, 0.9),
    ]);
    filled(vec![("market", &union(&parts) ^ &bx(-LX, LX, -LY, LY, 0.0, 120.0))])
}

/// Stall about x = 0 from its counter at Y0 to its rear wall at Y1. kind: 0 bottled dreams, 1 masks, 2 star charts.
fn stall(cfg: &Cfg, kind: usize, rng: &mut Rng) -> Manifold {
    let yb = Y1 - 2.4;
    let mut m = vec![
        frustum(&[-A - 0.6, A + 0.6, Y0 - 0.6, Y1 + 0.4], PH - 0.6, &[-A - 0.2, A + 0.2, Y0 - 0.2, Y1], FZ),
        rear(cfg, kind, yb),
        counter(cfg, kind),
        veil(cfg, kind),
    ];
    // four crystal stalks carry the veil, a star on each of the front ones
    for s in [-1.0, 1.0] {
        for (y, h) in [(Y0 + 1.6, ZT + 4.4), (yb + 0.6, ZT + 1.6)] {
            let x = s * (A - 1.2);
            m.extend([
                cone(x, y, FZ - 0.5, 1.9, 1.2, 2.4, 6),
                cyl(x, y, FZ, 1.2, h - FZ, 6),
                cone(x, y, h - 0.01, 1.2, 0.5, 1.6, 6),
            ]);
            if y < 9.0 {
                m.push(star_finial(cfg, x, y, h + 0.6, 2.0, 1.0));
            }
        }
        // the veil falls to the floor at both sides, gathered half way
        let folds = 7;
        for k in 0..folds {
            let q = k as f64 / (folds - 1) as f64;
            let wave = 0.35 * (PI * k as f64).cos();
            let (top, tie, hem) = (yb - 0.6 - 9.0 * q, yb - 0.9 - 3.6 * q, yb - 0.6 - 6.4 * q);
            let x = s * (A - 0.6);
            m.push(chain(
                &[
                    v(x, top, veil_top(kind, x, top) - 0.9),
                    v(x + s * wave * 0.5, top * 0.4 + tie * 0.6, ZT - 7.0),
                    v(x, tie, ZT - 12.0),
                    v(x + s * wave * 0.8, (tie + hem) / 2.0, ZT - 17.6),
                    v(x + s * wave, hem, FZ + 0.2),
                ],
                &[cfg.pick(0.75, 0.85)],
                12,
            ));
        }
        m.push(ball(cfg, s * (A - 0.6), yb - 2.7, ZT - 12.0, 1.2, [0.9, 2.0, 0.7], 20));
    }
    m.push(stool(cfg, if kind == 1 { -3.6 } else { 3.8 }, 15.0, FZ, 5.0, 1.9));
    m.push(chest(cfg, if kind == 1 { 4.0 } else { -4.2 }, yb - 2.4, FZ, 0.0, 6.0, 3.8, 2.6));
    // one more crystal grows beside the chest
    m.push(crystal(cfg, 0.2, yb - 1.4, FZ, 0.9, 6.0, rng.uniform(0.0, 6.0), rng.uniform(0.0, 360.0), 15.0));
    union(&m)
}

/// Upper side of the veil of a stall.
fn veil_top(kind: usize, x: f64, y: f64) -> f64 {
    let ripple = |a: f64| 0.22 * (2.0 * PI * a / 2.45).cos();
    let [u, w] = [x / VX, (2.0 * y - VY[0] - VY[1]) / (VY[1] - VY[0])].map(|a| a.clamp(-1.0, 1.0));
    match kind {
        0 => ZT + 0.6 + 5.2 * (PI * u / 2.0).cos() + ripple(y),
        1 => ZT + 0.9 + 11.0 * (1.0 - u.abs().max(w.abs())).powf(1.35),
        _ => ZT + 2.8 + 1.6 * w - 1.9 * (PI * u / 2.0).cos().powi(2) + ripple(x) * (0.4 + 0.3 * w),
    }
}

/// The cloth of the roof, `t` thick from top to bottom: a vault, a peaked tent, or a slope that sags between its posts.
fn veil(cfg: &Cfg, kind: usize) -> Manifold {
    let (y0, y1, xm) = (VY[0], VY[1], VX);
    let yc = (y0 + y1) / 2.0;
    let t = [cfg.pick(1.5, 1.8), cfg.pick(2.2, 2.6), cfg.pick(1.5, 1.8)][kind];
    let top = move |x: f64, y: f64| veil_top(kind, x, y);
    let n = cfg.seg(64);
    let grid = |a: f64, b: f64, n: usize, e: f64| {
        let mut g = linspace(a, b, n + 1).collect::<Vec<_>>();
        g[0] -= e;
        g[n] += e;
        g
    };
    let sheet = &relief_slab(&grid(-xm, xm, n, 0.0), &grid(y0, y1, n, 0.0), ZT - 9.0, top)
        - &relief_slab(&grid(-xm, xm, n, 1.0), &grid(y0, y1, n, 1.0), ZT - 12.0, move |x, y| top(x, y) - t);
    // valance along the front: pointed tongues, every second one with a star
    let mut m = vec![sheet];
    let (tongues, w) = (7, 2.0 * xm / 7.0);
    for k in 0..tongues {
        let x = -xm + w * (k as f64 + 0.5);
        let e = w / 2.0;
        let (za, zb) = (top(x - e, y0) - 0.4, top(x + e, y0) - 0.4);
        let zm = za.min(zb).min(top(x, y0) - 0.4);
        let th = cfg.pick(1.3, 1.5);
        m.push(hull_points(
            &[y0, y0 + th]
                .into_iter()
                .flat_map(|y| [v(x - e, y, za), v(x + e, y, zb), v(x - e, y, zm - 1.6), v(x + e, y, zm - 1.6), v(x - 0.35, y, zm - 3.8), v(x + 0.35, y, zm - 3.8)])
                .collect::<Vec<_>>(),
        ));
        if k % 2 == 0 {
            m.push(upright(&star(cfg, 1.0, 4, 0.4), y0 - 0.5, y0 + 0.4).translate(x, 0.0, zm - 1.6));
        }
    }
    if kind == 1 {
        m.push(star_finial(cfg, 0.0, yc, ZT + 10.6, 2.4, 1.4));
    }
    if kind == 0 {
        // ridge of small crystals on the vault
        m.extend([-5.0, 0.0, 5.0].map(|y| crystal(cfg, 0.0, yc + y, ZT + 5.2, 0.9, 4.4 - 0.3 * y.abs(), 0.0, 0.0, 15.0)));
    }
    union(&m)
}

/// Rear wall of pale boards of stone: pointed openings at the top, the stock inside, marks outside.
fn rear(cfg: &Cfg, kind: usize, yb: f64) -> Manifold {
    let h = ZT - 1.0;
    let mut cut = Vec::new();
    for x in [-4.6, 0.0, 4.6] {
        cut.push(pointed_shape(cfg, x, ZT - 8.4, 2.6, 5.6, yb - 1.0, Y1 + 1.0, 0.0, None));
    }
    // joints of the slabs on both faces
    let g = cfg.pick(0.18, 0.28);
    for z in [FZ + 4.4, FZ + 9.0, FZ + 13.4] {
        for (y0, y1) in [(yb - 1.0, yb + 0.32), (Y1 - 0.32, Y1 + 1.0)] {
            cut.push(bx(-A, A, y0, y1, z - g, z + g));
        }
    }
    let mut m = vec![diff(&bx(-A + 1.0, A - 1.0, yb, Y1, FZ - 0.4, h), &cut)];
    // outside: a sky and two marks
    let sky = [[-0.95, -0.4], [-0.35, 0.35], [0.2, -0.2], [0.9, 0.5], [0.1, 0.95]];
    let run = constellation(cfg, &sky, &[[0, 1], [1, 2], [2, 3], [1, 4]], 4.6, -0.8, 0.3, 1.2);
    m.push(run.rotate(0.0, 0.0, 180.0).translate(0.0, Y1, FZ + 11.0));
    for s in [-1.0, 1.0] {
        let k = kind + if s > 0.0 { 1 } else { 0 };
        m.push(mark(cfg, k, 1.9, -0.8, 0.3).rotate(0.0, 0.0, 180.0).translate(s * 4.6, Y1, FZ + 3.4));
    }
    let shelf = |z: f64, d: f64| {
        hull_points(
            &[-A + 1.0, A - 1.0]
                .into_iter()
                .flat_map(|x| [[yb + 0.4, z], [yb - d, z], [yb - d, z - 1.0], [yb + 0.4, z - 1.4 - d]].into_iter().map(move |[y, q]| v(x, y, q)))
                .collect::<Vec<_>>(),
        )
    };
    match kind {
        0 => {
            let z = FZ + 9.4;
            m.push(shelf(z, 2.8));
            for k in 0..5 {
                let h = 4.0 + 0.5 * ((k * 2) % 3) as f64;
                m.push(bottle(cfg, -5.6 + 2.8 * k as f64, yb - 1.45, z, 1.1, h, (k % 3) as f64));
            }
        }
        1 => {
            // masks on the wall
            for (k, x) in [-5.0, 0.0, 5.0].into_iter().enumerate() {
                m.push(mask(cfg, (k + 1) % 3, 0.82).translate(x, yb, FZ + 11.6));
            }
        }
        _ => {
            // rolled charts, end on
            let z = FZ + 9.4;
            m.push(shelf(z, 3.0));
            for (x, q) in [(-5.6, 0.0), (-3.8, 0.0), (-2.0, 0.0), (-4.7, 1.5), (-2.9, 1.5), (3.4, 0.0), (5.2, 0.0), (4.3, 1.5)] {
                let c = z + 0.75 + q;
                m.push(&cyl_y(x, c, 0.95, yb - 2.8, yb + 0.3, 18) - &cyl_y(x, c, 0.35, yb - 9.0, yb - 2.2, 12));
            }
        }
    }
    union(&m)
}

/// Counter with pointed panels and a moulded top, laden with the goods of the stall.
fn counter(cfg: &Cfg, kind: usize) -> Manifold {
    let (e, y, d, h) = (A - 2.0, Y0 + 0.4, 5.0, FZ + 8.4);
    let n = 4;
    let w = 2.0 * e / n as f64;
    let mut cut = Vec::new();
    let mut m = Vec::new();
    for k in 0..n {
        let u = -e + w * (k as f64 + 0.5);
        cut.push(pointed_shape(cfg, u, FZ + 1.2, w - 1.2, 5.2, y - 1.0, y + 0.6, 0.0, None));
        m.push(upright(&star(cfg, 0.95, 4, 0.4), y - 0.1, y + 0.8).translate(u, 0.0, FZ + 3.4));
    }
    m.push(diff(&bx(-e, e, y, y + d, FZ - 0.4, h - 1.0), &cut));
    m.push(hull_points(
        &[-1.0, 1.0]
            .into_iter()
            .flat_map(|s| {
                [[y + 0.1, h - 1.9, 0.0], [y - 0.7, h - 1.0, 0.7], [y - 0.7, h, 0.7], [y + d + 0.7, h, 0.7], [y + d + 0.7, h - 1.0, 0.7], [y + d - 0.1, h - 1.9, 0.0]]
                    .into_iter()
                    .map(move |[q, z, g]| v(s * (e + g), q, z))
            })
            .collect::<Vec<_>>(),
    ));
    let ym = y + d / 2.0;
    match kind {
        0 => {
            // dreams in bottles of all shapes; one is open, and its dream gets away
            for (k, [x, q, r, b]) in
                [[-6.2, 1.0, 1.25, 5.0], [-3.8, -1.0, 1.05, 3.8], [-2.0, 1.1, 1.35, 6.2], [4.4, 1.2, 1.2, 5.4], [6.4, -0.8, 1.1, 4.2]]
                    .into_iter()
                    .enumerate()
            {
                m.push(bottle(cfg, x, ym + q, h, r, b, (k % 3) as f64));
            }
            m.push(lathe(cfg, &[[0.0, -0.2], [1.6, -0.2], [1.9, 1.2], [1.9, 2.0], [0.9, 3.4], [0.9, 4.0], [1.2, 4.4], [0.0, 4.4]], 1.4, ym - 0.6, h, 24));
            m.push(curl(cfg, v(1.4, ym - 0.6, h + 4.2), 6.4, 180.0, 0.9));
        }
        1 => {
            // two masks on stands and one face down
            for (k, x) in [-4.6, 0.2].into_iter().enumerate() {
                let post = lathe(cfg, &[[0.0, -0.2], [1.6, -0.2], [1.6, 0.4], [0.8, 1.0], [0.8, 4.0], [0.0, 4.0]], x, ym + 0.7, h, 20);
                m.extend([post, mask(cfg, k, 1.0).rotate(-8.0, 0.0, 0.0).translate(x, ym + 0.2, h + 4.2)]);
            }
            m.push(mask(cfg, 2, 0.9).rotate(-90.0, 0.0, 0.0).translate(5.2, ym, h - 0.1));
        }
        _ => {
            // an unrolled chart, held down by a stone, rolls beside it and a globe of the planes
            let (x0, x1) = (-6.6, 1.4);
            m.push(bx(x0, x1, ym - 2.2, ym + 2.2, h - 0.3, h + 0.35));
            for x in [x0, x1] {
                m.push(cyl_y(x, h + 0.65, cfg.pick(0.75, 0.85), ym - 2.4, ym + 2.4, 18));
            }
            let sky = [[-0.9, -0.3], [-0.3, 0.45], [0.3, -0.35], [0.95, 0.3]];
            let chart = constellation(cfg, &sky, &[[0, 1], [1, 2], [2, 3]], 2.7, -0.4, 0.3, 0.8);
            m.push(chart.rotate(-90.0, 0.0, 0.0).translate(-2.6, ym, h + 0.35));
            m.push(globe(cfg, 5.0, ym + 0.4, h, 1.9));
        }
    }
    union(&m)
}

/// Mask in relief on a wall at the front, about 5 s high. kind: 0 sleeper under a crescent, 1 bird, 2 star face.
fn mask(cfg: &Cfg, kind: usize, s: f64) -> Manifold {
    let face = &ball(cfg, 0.0, 0.0, 0.0, 2.3, [0.85, 0.65, 1.15], 32) ^ &bx(-9.0, 9.0, -9.0, 0.35, -9.0, 9.0);
    let w = cfg.pick(0.35, 0.5);
    let mut m = vec![face];
    let mut cut = Vec::new();
    for q in [-1.0, 1.0] {
        if kind == 0 {
            // closed lids
            m.push(chain(&[v(q * 0.35, -1.42, 0.35), v(q * 0.8, -1.38, 0.05), v(q * 1.35, -1.1, 0.4)], &[w], 10));
        } else {
            cut.push(ball(cfg, q * 0.85, -1.5, 0.5, 0.52, [1.15, 1.3, 0.85], 14));
        }
    }
    match kind {
        0 => {
            m.push(crescent(cfg, 2.3, -0.75, 0.3, 90.0).translate(0.0, 0.0, 2.9));
            m.push(ball(cfg, 0.0, -1.35, -1.2, 0.5, [1.3, 0.8, 0.7], 14));
        }
        1 => {
            m.push(hull(&[ball(cfg, 0.0, -1.0, 0.0, 0.85, [1.0; 3], 16), ball(cfg, 0.0, -3.0, -1.5, w + 0.1, [1.0; 3], 12)]));
            for a in [-34.0, 0.0, 34.0] {
                let p = hull(&[ball(cfg, 0.0, -0.2, 1.6, 0.8, [1.0, 0.6, 1.0], 14), ball(cfg, 0.0, -0.1, 4.2, w + 0.15, [1.0, 1.0, 1.0], 12)]);
                m.push(&p.rotate(0.0, a, 0.0) ^ &bx(-9.0, 9.0, -9.0, 0.35, -9.0, 9.0));
            }
        }
        _ => {
            m.push(upright(&star(cfg, 3.5, 8, 0.62), -0.6, 0.35));
            m.push(rod(v(-0.5, -1.4, -1.1), v(0.5, -1.4, -1.1), w, 10));
        }
    }
    diff(&union(&m), &cut).scale(s, s, s)
}

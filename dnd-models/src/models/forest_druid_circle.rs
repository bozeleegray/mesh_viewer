//! Druid's Grove (3x3). Pieces: base (one print; solid scenery).
use crate::geom::{linspace, modulo, v, V3};
use crate::kits::forest::{grove_plate, offering_bowl, rock, standing_stone, toadstool, PH};
use crate::kits::village::{at, bx, chain, cyl, diff, hull, sphere, union, G};
use crate::kits::village_organic::{bark_trunk, buttress_roots, leaf};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(323);
    let hx = 1.5 * G - 0.2;
    // ancient tree at the back of the ring, its limbs spreading over the circle and out to the corners
    let (tx, ty) = (0.0, 27.0);
    let ancient = tree(
        cfg,
        tx,
        ty,
        &mut rng,
        7.0,
        30.0,
        &[
            vec![[-6.0, -2.0, 6.0], [-13.0, -4.0, 13.0], [-20.0, -8.0, 18.0], [-25.0, -12.0, 20.0]],
            vec![[6.0, -2.0, 6.0], [13.0, -3.0, 12.0], [21.0, -7.0, 17.0], [26.0, -10.0, 19.0]],
            vec![[-1.0, -5.0, 7.0], [-2.0, -11.0, 14.0], [-1.0, -17.0, 19.0], [1.0, -21.0, 22.0]],
            vec![[1.0, 3.0, 6.0], [3.0, 6.0, 13.0], [5.0, 7.0, 18.0]],
        ],
        18,
        5.0,
        Some([-90.0, PH + 11.0]),
    );
    let young = [-1.0, 1.0]
        .into_iter()
        .map(|sx| {
            tree(
                cfg,
                sx * 23.0,
                17.0,
                &mut rng,
                2.6,
                22.0,
                &[vec![[sx * 2.0, -1.0, 5.0], [sx * 5.0, -2.0, 9.0]], vec![[-sx * 2.0, 1.0, 6.0], [-sx * 3.0, 3.0, 10.0]]],
                12,
                3.4,
                None,
            )
        })
        .collect::<Vec<_>>();
    // standing stones completing the ring, an open entrance at the front
    let ring_r = 27.5;
    let stones_at = vec![
        [-62.0, 12.0, 4.6],
        [-118.0, 12.5, 4.6],
        [-22.0, 17.0, 5.6],
        [-158.0, 16.0, 5.6],
        [14.0, 18.5, 5.8],
        [166.0, 19.0, 5.8],
    ];
    let mut stones: Vec<Manifold> = Vec::new();
    for [a, h, wd] in stones_at.iter().copied() {
        let (x, y) = (ring_r * f64::to_radians(a).cos(), ring_r * f64::to_radians(a).sin());
        stones.push(standing_stone(cfg, x, y, h, wd, 3.6, &mut rng, (-y).atan2(-x).to_degrees()));
    }
    let altar_ = altar(cfg, &mut rng);
    // fairy ring of toadstools round the altar
    let mut shrooms: Vec<Manifold> = Vec::new();
    for k in 0..11 {
        let a = 2.0 * PI * (k as f64 + rng.uniform(-0.2, 0.2)) / 11.0;
        if (a.to_degrees() - 270.0).abs() < 18.0 {
            continue;
        }
        let r = 13.5 + rng.uniform(-0.6, 0.6);
        shrooms.push(toadstool(cfg, r * a.cos(), r * a.sin(), PH - 0.2, rng.uniform(1.4, 2.4), rng.uniform(1.0, 1.6)));
    }
    shrooms.extend([
        toadstool(cfg, -33.0, -33.0, PH - 0.2, 2.6, 1.8),
        toadstool(cfg, -30.5, -34.5, PH - 0.2, 1.6, 1.1),
        toadstool(cfg, 33.5, -31.0, PH - 0.2, 2.2, 1.5),
    ]);
    // stepping stones in through the entrance
    let path = [
        [0.6, -34.5, 2.8, 2.0, 12.0],
        [-0.8, -29.5, 2.6, 1.9, -18.0],
        [0.5, -24.5, 3.0, 1.8, 6.0],
        [-0.3, -19.5, 2.8, 1.9, -8.0],
    ]
    .into_iter()
    .map(|[x, y, rx, ry, yaw]| rock(cfg, x, y, PH - 0.3, rx, ry, 1.0, &mut rng, yaw))
    .collect::<Vec<_>>();
    // moss cushions on the plate inside the ring
    let mut keep = vec![[0.0, 0.0, 10.0], [tx, ty, 13.0], [-23.0, 17.0, 7.0], [23.0, 17.0, 7.0], [0.0, -27.0, 5.0]];
    for [a, _, wd] in stones_at.iter().copied() {
        keep.push([ring_r * a.to_radians().cos(), ring_r * a.to_radians().sin(), wd * 0.6 + 1.0]);
    }
    for k in 0..11 {
        keep.push([13.5 * (2.0 * PI * k as f64 / 11.0).cos(), 13.5 * (2.0 * PI * k as f64 / 11.0).sin(), 2.4]);
    }
    keep.extend([[-32.0, -34.0, 3.5], [33.5, -31.0, 2.5]]);
    let plate = grove_plate(cfg, hx, hx, &mut rng, &keep, 48.0, 34.0);
    let base =
        &union(&[vec![plate, ancient, altar_], young, stones, shrooms, path].concat()) ^ &bx(-hx, hx, -hx, hx, -1.0, 200.0);
    Ok(Built { pieces: vec![("base", base)], info: Vec::new() })
}

/// Ball of leaves round point c: leaves pitched up 25-40 degrees, radiating from c.
fn leaf_cluster(cfg: &Cfg, c: V3, rng: &mut Rng, n: i64, rad: f64, size: [f64; 2]) -> Manifold {
    let mut out = vec![at(&sphere(rad * 0.45, cfg.seg(16)), c)];
    for _ in 0..n {
        let yaw = rng.uniform(0.0, 360.0);
        let rr = rng.uniform(0.2, 0.6) * rad;
        let dz = rng.uniform(-0.3, 0.3) * rad;
        let p = c + v(rr * yaw.to_radians().cos() * 0.5, rr * yaw.to_radians().sin() * 0.5, dz);
        out.push(leaf(cfg, p, yaw, rng.uniform(25.0, 40.0), rng.uniform(size[0], size[1])));
    }
    union(&out)
}

/// Tree at (x, y): barked trunk of base radius r0 to height h with buttress roots, and limbs: list of
/// polylines (relative to the trunk top) each ending in a leaf cluster; leaf clusters also part-way along
/// longer limbs. hollow: (angle, z) of a knot hollow cut into the trunk.
fn tree(
    cfg: &Cfg,
    x: f64,
    y: f64,
    rng: &mut Rng,
    r0: f64,
    h: f64,
    limbs: &[Vec<[f64; 3]>],
    n_leaf: i64,
    rad: f64,
    hollow: Option<[f64; 2]>,
) -> Manifold {
    let rz = |z: f64| -> f64 {
        r0 * (0.72 + 0.28 * (-(z - PH) / 5.0).exp()) * (1.0 - 0.25 * (z - PH) / h) + 0.9 * (-(z - PH) / 2.0).exp()
    };
    let trunk = bark_trunk(cfg, x, y, PH - 0.2, PH + h, &rz, rng, ((r0 * 2.2) as i64).max(8), None);
    let roots_ = {
        let angles_a = (0..6).map(|k| k as f64 * 360.0 / 6.0 + rng.uniform(-18.0, 18.0)).collect::<Vec<_>>();
        buttress_roots(cfg, x, y, rz(PH + 2.0) - 0.4, &angles_a, rng, PH + 0.7 * r0 + 2.5, 0.9 * r0 + 2.0, 2.0)
    };
    let mut parts = vec![trunk, roots_];
    let top = v(x, y, PH + h);
    let rt = rz(PH + h);
    for path in limbs {
        let pts = [vec![top + v(0.0, 0.0, -2.0)], path.iter().copied().map(|p| top + V3(p)).collect::<Vec<_>>()].concat();
        let n = pts.len();
        let rs = (0..n).map(|k| rt * (1.0 - 0.62 * k as f64 / (n as f64 - 1.0))).collect::<Vec<_>>();
        parts.push(chain(&pts.iter().copied().map(|p| p).collect::<Vec<_>>(), &rs, cfg.seg(16)));
        parts.push(leaf_cluster(cfg, pts[pts.len() - 1] + v(0.0, 0.0, 0.8), rng, n_leaf, rad, [2.8, 3.8]));
        parts.push(leaf_cluster(
            cfg,
            (pts[pts.len() - 1] + pts[pts.len() - 2]) / 2.0 + v(0.0, 0.0, 1.2),
            rng,
            n_leaf * 2 / 3,
            rad * 0.8,
            [2.8, 3.8],
        ));
        if n > 3 {
            for q in 1..n - 2 {
                parts.push(leaf_cluster(
                    cfg,
                    (pts[q] + pts[q + 1]) / 2.0 + v(0.0, 0.0, 1.5),
                    rng,
                    n_leaf / 2,
                    rad * 0.7,
                    [2.8, 3.8],
                ));
            }
        }
    }
    let mut t = union(&parts);
    if let Some(hollow) = hollow {
        let [a, z] = hollow;
        let (c, s) = (a.to_radians().cos(), a.to_radians().sin());
        let rr = rz(z);
        let lip = sphere(1.0, cfg.seg(24)).scale(2.6, 2.6, 3.8).translate(x + (rr - 1.4) * c, y + (rr - 1.4) * s, z);
        let hole = sphere(1.0, cfg.seg(24)).scale(2.0, 2.0, 3.0).translate(x + (rr + 0.6) * c, y + (rr + 0.6) * s, z);
        let hole =
            &hole + &sphere(1.0, cfg.seg(24)).scale(1.9, 1.9, 2.8).translate(x + (rr - 1.6) * c, y + (rr - 1.6) * s, z - 0.3);
        t = diff(&union(&[t, lip]), &[hole]);
    }
    t
}

/// Altar stone at the center: a rough rectangular block (16 x 9, top flat at PH + 7.5) with a band of
/// cut runes on the front face, an offering bowl of fruit and two candles on top.
fn altar(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let zt = PH + 7.5;
    let j = |rng: &mut Rng| rng.uniform(-0.35, 0.35);
    let blk = hull(&[
        bx(-8.0 + j(rng), 8.0 + j(rng), -4.4 + j(rng), 4.4 + j(rng), PH - 0.4, PH + 0.8),
        bx(-7.6 + j(rng), 7.6 + j(rng), -3.9 + j(rng), 3.9 + j(rng), zt - 1.6, zt - 0.6),
        bx(-7.0, 7.0, -3.4, 3.4, zt - 0.01, zt),
    ]);
    // worn top rim
    let blk = diff(&blk, &[&bx(-9.0, 9.0, -6.0, 6.0, zt - 0.25, zt + 1.0) - &bx(-6.6, 6.6, -3.0, 3.0, zt - 1.0, zt + 2.0)]);
    // foot stones
    let feet = [[-1.0, -1.0], [1.0, 1.0], [1.0, -0.6], [-1.0, 0.8]]
        .into_iter()
        .map(|[sx, sy]| {
            let yaw_a = rng.uniform(0.0, 90.0);
            rock(cfg, sx * 7.2, sy * 3.6, PH - 0.4, 1.8, 1.4, 2.0, rng, yaw_a)
        })
        .collect::<Vec<_>>();
    // runes cut on the front (-Y) face: short vertical and slanted strokes
    let (gw, gd) = (cfg.pick(0.5, 0.9), cfg.fdm_min(0.5, 0.7));
    let yf = -4.15;
    let zr = PH + 4.0;
    let mut runes: Vec<Manifold> = Vec::new();
    for (k, xk) in linspace(-5.0, 5.0, 6).enumerate() {
        runes.push(bx(xk - gw / 2.0, xk + gw / 2.0, yf - 3.0, yf + gd, zr - 1.4, zr + 1.4));
        let sl = if k % 2 != 0 { 1 } else { -1 };
        runes.push(bx(-gw / 2.0, gw / 2.0, yf - 3.0, yf + gd, -0.8, 0.8).rotate(0.0, sl as f64 * 40.0, 0.0).translate(
            xk + 0.6 * sl as f64,
            0.0,
            zr + 0.5 - 0.6 * modulo(k as f64, 3.0),
        ));
    }
    let blk = diff(&blk, &runes);
    let bowl = offering_bowl(cfg, 1.5, 0.3).translate(0.0, 0.0, zt - PH);
    let mut candles: Vec<Manifold> = Vec::new();
    for [cx, cy] in [[-4.6, 1.2], [-5.4, -1.6]] {
        candles.push(cyl(cx, cy, zt - 0.2, 0.9, 3.4, cfg.seg(16)));
        candles.push(sphere(1.0, cfg.seg(12)).scale(0.6, 0.6, 1.0).translate(cx, cy, zt + 4.0));
        candles.push(cyl(cx, cy, zt - 0.2, 1.3, 0.8, cfg.seg(16)));
    }
    union(&[vec![blk, bowl], feet, candles].concat())
}

//! Salt works, 2x2. Six shallow clay-walled salt pans on a shingle plot, two holding brine, two
//! a crystal crust and two raked into conical salt heaps, with a salt rake left across one of
//! them. A wooden brine cistern on a stone footing feeds a trough to the pans. Behind them stands
//! the boiling shed: whitewashed rubble walls, a door to the pans and a side window; inside, a
//! stone firebox with its flue up the west wall carries a wide iron boiling pan crusted with salt,
//! with filled sacks and a shovel. Sacks of salt are stacked by the shed. Two pieces: works and a
//! removable 45-degree slate gable roof whose stone chimney rises over the flue.
use crate::geom::{V3, v};
use crate::kits::coast::{SH, rubble_walls, sack, shingle_plate};
use crate::kits::village::{FLOOR, G, Opening, T, bx, cone, cyl, cyl_x, diff, hull, rod, sphere, union};
use crate::kits::village_walls::gable_roof;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

const SW_CX: f64 = -9.0;
const SW_CY: f64 = 11.6;

/// Shallow clay-walled salt pan on the ground (top at SH): 1.4 mm walls 1.6 mm high. state is
/// 'brine' (a level brine surface), 'crust' (a crystal crust with crystals standing proud) or
/// 'heaps' (crust raked into conical salt heaps).
fn salt_pan(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, rng: &mut Rng, state: &'static str) -> Manifold {
    let (wt, wh) = (1.4, 1.6);
    let outer = bx(x0, x1, y0, y1, SH - 0.1, SH + wh);
    let inner = bx(x0 + wt, x1 - wt, y0 + wt, y1 - wt, SH + 0.2, SH + wh + 1.0);
    let mut parts = vec![&outer - &inner];
    if state == "brine" {
        parts.push(bx(x0 + wt - 0.05, x1 - wt + 0.05, y0 + wt - 0.05, y1 - wt + 0.05, SH + 0.1, SH + 0.9));
    } else {
        parts.push(bx(x0 + wt - 0.05, x1 - wt + 0.05, y0 + wt - 0.05, y1 - wt + 0.05, SH + 0.1, SH + 0.5));
        if !cfg.fdm {
            for _ in 0..((x1 - x0) * (y1 - y0) / 6.0) as i64 {
                let r = rng.uniform(0.35, 0.5);
                parts.push(bx(-r, r, -r, r, -r, r).rotate(0.0, 0.0, rng.uniform(0.0, 90.0)).translate(
                    rng.uniform(x0 + wt + 0.6, x1 - wt - 0.6),
                    rng.uniform(y0 + wt + 0.6, y1 - wt - 0.6),
                    SH + 0.55,
                ));
            }
        }
    }
    if state == "heaps" {
        for k in 0..2 {
            let cx = x0 + (x1 - x0) * (0.3 + 0.4 * k as f64) + rng.uniform(-0.6, 0.6);
            let cy = (y0 + y1) / 2.0 + rng.uniform(-0.8, 0.8);
            parts.push(cone(cx, cy, SH + 0.4, 2.3, 0.35, 2.2, cfg.seg(24)));
        }
    }
    union(&parts)
}

/// Wooden salt rake: a haft from a to b ending in a flat head board across it at b.
fn rake(cfg: &Cfg, a: V3, b: V3, head: f64) -> Manifold {
    let along = (b - a).with_z(0.0).unit();
    let across = v(-along[1], along[0], 0.0) * (head / 2.0);
    let hb = cfg.pick(0.8, 1.0);
    let end = |p: V3| bx(p[0] - hb / 2.0, p[0] + hb / 2.0, p[1] - hb / 2.0, p[1] + hb / 2.0, p[2] - 0.8, p[2] + 0.8);
    union(&[rod(a, b, cfg.r_haft(0.5), cfg.seg(12)), hull(&[end(b - across), end(b + across)])])
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(262);
    let hy = G - 0.2;
    let hx = G - 0.2;
    let (w, d, hw) = (28.0, 21.0, 36.0);
    let (cx, cy) = (SW_CX, SW_CY);
    let faces = [
        ("front", vec![Opening { kind: "door", u: 5.0, z0: FLOOR, w: 11.0, h: 31.0, ..Opening::default() }]),
        ("right", vec![Opening { kind: "window", u: 0.0, z0: 15.0, w: 6.0, h: 8.0, shutters: false, ..Opening::default() }]),
    ];
    let body = rubble_walls(cfg, w, d, hw, &faces, &mut rng, T, FLOOR);
    let (ix, iy) = (w / 2.0 - T, d / 2.0 - T);
    let f = FLOOR;
    let mut inside = Vec::new();
    // firebox along the west wall with its flue up the wall, and the boiling pan on it
    let fx1 = -ix + 11.0;
    let fire = bx(-ix - 0.1, fx1, -5.5, 5.5, f - 0.1, f + 6.0);
    let mouth = union(&[
        bx(fx1 - 4.0, fx1 + 0.1, -2.0, 2.0, f - 0.2, f + 2.6),
        cyl_x(0.0, f + 2.6, 2.0, fx1 - 4.0, fx1 + 0.1, cfg.seg(24)),
    ]);
    let joints = [f + 2.0, f + 4.0]
        .into_iter()
        .map(|z| {
            &bx(-ix - 1.0, fx1 + 1.0, -6.0, 6.0, z - 0.17, z + 0.17) - &bx(-ix + 0.3, fx1 - 0.3, -5.2, 5.2, z - 1.0, z + 1.0)
        })
        .collect::<Vec<_>>();
    inside.push(diff(&fire, &[vec![mouth], joints].concat()));
    // flue stack
    inside.push(bx(-ix - 0.1, -ix + 4.6, -2.8, 2.8, f + 5.9, hw - 4.0));
    if !cfg.fdm {
        inside.extend(
            (0..4)
                .into_iter()
                .map(|_| {
                    sphere(1.0, cfg.seg(12)).scale(0.8, 0.6, 0.5).translate(
                        fx1 - 1.8 + rng.uniform(-1.0, 1.0),
                        rng.uniform(-1.2, 1.2),
                        f + 0.2,
                    )
                })
                .collect::<Vec<_>>(),
        );
    }
    let pan = &bx(-ix + 4.6, fx1 + 0.4, -5.8, 5.8, f + 6.0, f + 7.6) - &bx(-ix + 5.4, fx1 - 0.4, -5.0, 5.0, f + 6.6, f + 9.0);
    let mut crust = vec![bx(-ix + 5.35, fx1 - 0.35, -5.05, 5.05, f + 6.5, f + 7.0)];
    for _ in 0..cfg.choose(7, 3) {
        crust.push(cone(
            rng.uniform(-ix + 7.0, fx1 - 2.0),
            rng.uniform(-3.5, 3.5),
            f + 6.9,
            rng.uniform(0.9, 1.4),
            0.3,
            0.8,
            cfg.seg(16),
        ));
    }
    inside.extend([pan]);
    inside.extend(crust.iter().cloned());
    // filled sacks and a shovel in the east half
    inside.extend([
        sack(cfg, ix - 3.5, -iy + 3.0, f, 90.0, 5.2, 3.4, 2.6),
        sack(cfg, ix - 7.2, -iy + 3.0, f, 95.0, 5.2, 3.4, 2.6),
        sack(cfg, ix - 5.3, -iy + 3.1, f + 2.4, 88.0, 5.2, 3.4, 2.6),
        sack(cfg, ix - 3.6, iy - 3.0, f, -80.0, 5.2, 3.4, 2.6),
    ]);
    let rh = cfg.r_haft(0.5);
    inside.push(rod(v(ix - 0.3 - rh, iy - 8.5, f + 20.0), v(ix - 2.5, iy - 7.0, f + 3.0), rh, cfg.seg(12)));
    inside.push(hull(&[
        bx(ix - 4.3, ix - 1.5, iy - 8.0, iy - 6.0, f - 0.05, f + 0.75),
        bx(ix - 3.0, ix - 2.2, iy - 7.3, iy - 6.7, f + 3.0, f + 3.4),
    ]));
    let shed = union(&[vec![body], inside].concat()).translate(cx, cy, 0.0);
    // salt pans in front of the shed: 3 x 2
    let mut pans = Vec::new();
    let states = ["brine", "crust", "heaps", "heaps", "brine", "crust"];
    for (j, [y0, y1]) in [[-24.4, -14.6], [-13.6, -3.8]].into_iter().enumerate() {
        for (i, [x0, x1]) in [[-24.4, -9.1], [-8.1, 7.2], [8.2, 23.4]].into_iter().enumerate() {
            pans.push(salt_pan(cfg, x0, x1, y0, y1, &mut rng, states[3 * j + i]));
        }
    }
    pans.push(rake(cfg, v(-5.9, -22.5, SH + 1.6), v(3.0, -18.5, SH + 1.5), 4.0));
    // rest block under the haft end
    pans.push(bx(-6.6, -5.2, -23.2, -21.8, SH - 0.1, SH + 1.65));
    // brine cistern on a stone footing and its trough down to the pans
    let (tx, ty) = (16.5, 15.0);
    let mut cis = vec![
        cyl(tx, ty, SH - 0.1, 5.4, 2.4, cfg.seg(40)),
        &cyl(tx, ty, SH + 2.2, 4.6, 7.6, cfg.seg(40)) - &cyl(tx, ty, SH + 3.4, 3.7, 9.0, cfg.seg(40)),
        cyl(tx, ty, SH + 3.3, 3.75, 6.0, cfg.seg(40)),
    ];
    for zh in [SH + 3.6, SH + 7.6] {
        cis.push(cyl(tx, ty, zh, 4.95, cfg.fdm_min(0.8, 1.0), cfg.seg(40)));
    }
    let tro =
        &bx(tx - 1.6, tx + 1.6, -2.6, ty - 4.4, SH - 0.1, SH + 2.6) - &bx(tx - 0.9, tx + 0.9, -3.0, ty - 4.0, SH + 1.6, SH + 4.0);
    // spout block at the cistern
    let tro = &tro + &bx(tx - 1.6, tx + 1.6, ty - 4.8, ty - 3.4, SH + 2.0, SH + 4.2);
    cis.push(tro);
    // sacks of salt stacked between the shed and the cistern
    let stack = vec![
        sack(cfg, 9.5, 21.0, SH, 0.0, 5.2, 3.4, 2.6),
        sack(cfg, 9.5, 17.4, SH, 5.0, 5.2, 3.4, 2.6),
        sack(cfg, 9.6, 19.2, SH + 2.4, -3.0, 5.2, 3.4, 2.6),
        sack(cfg, 22.5, 5.0, SH, 70.0, 5.2, 3.4, 2.6),
    ];
    let keep = union(&[
        bx(cx - w / 2.0 - 1.0, cx + w / 2.0 + 1.0, cy - d / 2.0 - 1.0, cy + d / 2.0 + 1.0, -1.0, 80.0),
        bx(-25.0, 25.0, -25.0, -3.0, -1.0, 20.0),
        bx(tx - 6.0, tx + 6.0, -3.5, ty + 6.0, -1.0, 30.0),
        bx(6.0, 13.0, 14.5, 24.0, -1.0, 30.0),
        bx(19.5, 25.5, 2.0, 8.0, -1.0, 30.0),
    ]);
    let ground = shingle_plate(cfg, hx, hy, &mut rng, &keep, Some(18));
    let works = union(&[vec![ground, shed], pans, cis, stack].concat());
    let (roof, _) = gable_roof(
        cfg,
        w,
        d,
        hw,
        &mut Rng::new(262 + 1),
        45.0,
        "slate",
        2.6,
        1.4,
        T,
        "stone",
        None,
        Some([-ix + 2.6, 0.0, 4.6]),
        3.0,
        None,
    );
    Ok(Built { pieces: vec![("works", works), ("roof", roof.translate(cx, cy, 0.0))], info: Vec::new() })
}

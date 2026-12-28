//! `general_store` (2x2): plank-built shop with a sloped awning over the shop window, a fitted interior and a shingled roof
//! whose front gable carries the sign.
use crate::kits::capital::{houses_jar, shelf};
use crate::kits::village::{FLOOR, G, T, arange, bx, cone, cyl, cyl_x, cyl_y, diff, on_face, prism, sphere, union};
use crate::kits::village_base::{door, wide, win};
use crate::kits::village_walls::{floorboards, gable_roof, walls};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Shop fittings: a counter with a balance scale and a ledger, two banks of shelves of goods on
/// the back wall either side of the window, barrels under the shop window, sacks by the west wall.
fn store_interior(cfg: &Cfg, w: f64, d: f64) -> Vec<Manifold> {
    // local: avoids an import cycle
    let (ix, iy) = (w / 2.0 - T, d / 2.0 - T);
    let z = FLOOR;
    // counter
    let mut parts = vec![bx(-6.0, 12.0, 1.4, 4.0, z - 0.1, z + 9.0), bx(-6.4, 12.4, 1.0, 4.4, z + 8.99, z + 10.0)];
    let zc = z + 10.0;
    let sp = cfg.pick(0.5, 0.65);
    // scale, ledger
    parts.extend([
        cyl(8.0, 2.7, zc - 0.01, 1.0, cfg.pick(0.4, 0.8), 20),
        cyl(8.0, 2.7, zc + 0.3, sp, 3.6, 12),
        bx(5.6, 10.4, 2.3 - cfg.pick(0.0, 0.15), 3.1 + cfg.pick(0.0, 0.15), zc + 3.8, zc + 3.8 + cfg.pick(0.6, 1.0)),
        cyl(6.0, 2.7, zc - 0.01, 1.1, cfg.pick(0.6, 0.9), 20),
        cyl(10.0, 2.7, zc - 0.01, 1.1, cfg.pick(0.6, 0.9), 20),
        bx(-3.0, 0.4, 1.6, 3.8, zc - 0.01, zc + 0.7),
    ]);
    for [x0, x1] in [[-ix, -6.0], [6.0, ix]] {
        for (k, zs) in [z + 11.0, z + 18.0, z + 25.0].into_iter().enumerate() {
            parts.push(shelf(x0, x1, iy, zs, 2.0, -1.0));
            for x in arange(x0 + 1.4, x1 - 1.0, 2.6) {
                if (k as i64 + x as i64).rem_euclid(3) == 0 {
                    // boxed goods
                    parts.push(bx(x - 1.0, x + 1.0, iy - 1.8, iy - 0.4, zs + 0.99, zs + 2.6));
                } else if (k as i64 + x as i64).rem_euclid(3) == 1 {
                    parts.push(houses_jar(cfg, x, iy - 1.1, zs + 1.0, 0.8, 2.0));
                } else {
                    // bolt of cloth (let in)
                    parts.push(cyl_x(iy - 1.1, zs + 1.75, 0.9, x - 1.1, x + 1.1, 16));
                }
            }
        }
    }
    for [x, y] in [[14.0, -iy + 3.0], [9.6, -iy + 3.4]] {
        let b = cone(x, y, z - 0.1, 1.8, 2.1, 3.0, 24);
        parts.push(union(&[b, cone(x, y, z + 2.89, 2.1, 1.8, 3.0, 24)]));
    }
    for [x, y, r] in [[-ix + 2.4, -3.0, 2.0], [-ix + 2.4, 1.4, 1.9], [-ix + 2.2, -0.8, 1.7]] {
        let zz = if r > 1.8 { z - 0.1 } else { z + 1.6 };
        parts.push(sphere(1.0, 20).scale(r * 0.85, r, r * 0.7).translate(x, y, zz + r * 0.62));
    }
    parts
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(3);
    // extra front inset leaves room for the awning
    let (w, d) = (wide(2.0), 2.0 * G - 14.0);
    let hw = 46.0;
    let faces = [
        ("front", vec![door(-9.0, 15.0, 31.0, "", "door"), win(10.0, 12.0, 13.0, 13.0, "window", false)]),
        ("right", vec![win(0.0, 14.0, 9.0, 11.0, "window", true), win(0.0, 34.0, 8.0, 8.0, "window", true)]),
        ("left", vec![win(0.0, 14.0, 9.0, 11.0, "window", true)]),
        ("back", vec![win(0.0, 14.0, 9.0, 11.0, "window", true), win(0.0, 34.0, 8.0, 8.0, "window", true)]),
    ];
    let body = walls(cfg, w, d, hw, &faces, "plank", &mut rng, 4.0, 0.0, T, FLOOR);
    let body = &body - &floorboards(w, d, FLOOR, T, 3.0);
    // awning: wedge on the front wall, underside at 45 degrees, plank grooves on top
    // (y, z) face-local; 45-degree underside
    let prof = vec![[0.3, 45.4], [-6.0, 41.0], [-6.0, 39.8], [0.3, 33.5]];
    let aw = prism(&prof, -19.5, 19.5);
    let grooves =
        arange(-19.5 + 2.6, 19.5, 2.6).into_iter().map(|x| bx(x - 0.17, x + 0.17, -7.0, 0.2, 40.6, 46.0)).collect::<Vec<_>>();
    let top_cut = prism(&[[0.4, 45.6], [-6.2, 40.9], [-6.2, 46.5], [0.4, 46.5]], -20.0, 20.0);
    let aw = diff(&aw, &[&union(&grooves) - &top_cut.translate(0.0, 0.0, -0.3)]);
    let brackets = [-18.0, 0.0, 18.0]
        .into_iter()
        .map(|x| prism(&[[0.3, 34.0], [0.3, 37.0], [-3.4, 37.0]], x - 0.6, x + 0.6))
        .collect::<Vec<_>>();
    let body = &body + &on_face(&union(&[vec![aw], brackets].concat()), "front", w, d);
    let body = union(&[vec![body.clone()], store_interior(cfg, w, d)].concat());
    // gable front faces -Y: build with the ridge along X (w' = d), then rotate 90 degrees
    let (roof, _) = gable_roof(cfg, d, w, hw, &mut rng, 45.0, "shingle", 2.6, 2.0, T, "plank", None, None, 3.0, None);
    let roof = roof.rotate(0.0, 0.0, 90.0);
    let zc = hw + 7.5;
    // front gable face
    let yg = -d / 2.0;
    let board = bx(-10.0, 10.0, yg - 0.9, yg + 0.1, zc - 3.0, zc + 3.0);
    // sign rim width
    let rb = cfg.pick(0.7, 1.1);
    let rim = &bx(-10.0, 10.0, yg - 1.3, yg - 0.8, zc - 3.0, zc + 3.0)
        - &bx(-10.0 + rb, 10.0 - rb, yg - 2.0, yg, zc - 3.0 + rb, zc + 3.0 - rb);
    let sack =
        &cyl_y(0.0, zc - 0.4, 1.6, yg - 1.4, yg - 0.8, cfg.seg(48)) + &cyl_y(0.0, zc + 1.4, 0.7, yg - 1.4, yg - 0.8, cfg.seg(48));
    let coins = [-5.5, 5.5].into_iter().map(|x| cyl_y(x, zc - 0.8, 1.0, yg - 1.3, yg - 0.8, cfg.seg(48))).collect::<Vec<_>>();
    let roof = &roof + &union(&[vec![board, rim, sack], coins].concat());
    Ok(Built { pieces: vec![("walls", body), ("roof", roof)], info: Vec::new() })
}

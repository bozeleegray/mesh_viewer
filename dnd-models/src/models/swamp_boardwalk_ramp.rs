//! Boardwalk, ramp (1x2): a plank ramp climbing along +Y from a mud bank at the water's edge to the
//! boardwalk deck height at the north tile edge. The planks lie on a packed-earth embankment that ends
//! in a crib of stacked logs, so the whole module is one print with no overhangs under the deck.
//! The planks rise in shallow steps that give footing; rope handrails on both sides. Pieces: ramp.
use crate::kits::swamp::{WALK_W, WATER, Z_P, reeds, rope_rail, water_plate};
use crate::kits::village::{G, arange, bx, cyl, cyl_x, hull, sphere, union};
use crate::kits::village_props::{PLANK, deck_h};
use crate::rng::Rng;
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(2963);
    let hw = WALK_W / 2.0;
    let z_hi = Z_P + deck_h(cfg);
    let (ya, yb) = (-20.5, G - 0.15);
    let za = WATER + 1.4;
    let k = (z_hi - za) / (yb - ya);
    let zs = |y: f64| za + (y - ya) * k;
    // plank thickness on the embankment
    let tk = 1.6;
    let plate = water_plate(cfg, 1.0, 2.0, &mut rng, &[], None, &[]);
    // mud bank at the low end (water_plate's bank adds footprint pocks that would sit under the
    // embankment's skin here, so the bank is built from plain lumps)
    let bank = [[0.0, -23.0, 12.0, 3.6, 2.4], [-7.0, -21.5, 5.0, 3.0, 2.0], [7.5, -22.0, 4.5, 3.0, 1.9]]
        .into_iter()
        .map(|[bx_, by, rx, ry, rz]| sphere(1.0, cfg.seg(32)).scale(rx, ry, rz).translate(bx_, by, WATER - 0.4))
        .collect::<Vec<_>>();
    let emb = hull(&[
        bx(-12.4, 12.4, -21.5, 23.2, 0.5, WATER + 0.2),
        bx(-hw - 0.7, hw + 0.7, 22.9, 23.2, 0.5, z_hi - tk + 0.2),
        bx(-hw - 0.7, hw + 0.7, -21.5, -21.2, 0.5, zs(-21.5) - tk + 0.2),
    ]);
    let mut lumps = Vec::new();
    for _ in 0..9 {
        let s = rng.choice(&[-1.0, 1.0]);
        let y = rng.uniform(-17.0, 19.0);
        let zt = WATER + (zs(y) - WATER) * 0.45;
        let lump = sphere(1.0, cfg.seg(24)).scale(rng.uniform(1.6, 2.4), rng.uniform(2.4, 3.6), zt - 0.8);
        lumps.push(lump.translate(s * 11.0, y, 0.8));
    }
    let mut crib = arange(z_hi - tk - 0.9, WATER, -2.2)
        .into_iter()
        .map(|zc| cyl_x(24.0, zc, 1.2, -11.6, 11.6, cfg.seg(20)))
        .collect::<Vec<_>>();
    // crib end posts
    crib.extend(
        [-1.0, 1.0].into_iter().map(|sx| cyl(sx * 11.0, 24.0, 0.6, 1.3, z_hi - tk - 0.6, cfg.seg(20))).collect::<Vec<_>>(),
    );
    // planks laid in shallow steps (each plank level, 0.5 mm above the one below it): the step risers
    // mark the planks and give footing; sawn seams would leave thin lips on the slope
    let edges = [arange(ya, yb - 0.5 * PLANK, PLANK), vec![yb]].concat();
    let slab = union(
        &edges.windows(2).map(|w| (w[0], w[1])).map(|(y0, y1)| bx(-hw, hw, y0, y1, zs(y0) - tk, zs(y1))).collect::<Vec<_>>(),
    );
    // -19.05 ... 19.05
    let ys = (0..4).into_iter().map(|j| -0.75 * G + j as f64 * G / 2.0).collect::<Vec<_>>();
    let rails = [-1.0, 1.0]
        .into_iter()
        .map(|s| rope_rail(cfg, &ys.iter().copied().map(|y| [s * (hw - 1.2), y, zs(y)]).collect::<Vec<_>>(), 7.5, 1.0))
        .collect::<Vec<_>>();
    let deco = vec![
        reeds(cfg, -8.0, -22.0, 5, &mut rng, WATER + 1.2, 1.2, [5.0, 8.0]),
        reeds(cfg, 8.5, -21.5, 4, &mut rng, WATER + 1.2, 1.2, [5.0, 8.0]),
    ];
    let (hx, hy) = (G / 2.0 - 0.05, G - 0.05);
    let ramp = &union(&[vec![plate, emb, slab], bank, lumps, crib, rails, deco].concat()) ^ &bx(-hx, hx, -hy, hy, 0.0, 100.0);
    Ok(Built { pieces: vec![("ramp", ramp)], info: Vec::new() })
}

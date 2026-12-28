//! Stilt Storehouse (1x1): a small wattle store raised on four tall log piles, each with an
//! inverted-cone rat guard under the platform. The platform (separate print) carries the store and a
//! narrow porch; a small hatch doorway gives onto stacked grain sacks and clay jars. The reed-thatch
//! roof lifts off. A pole ladder climbs from the water to the porch. Pieces: base, store, roof.
use crate::kits::swamp::{
    WATER, footing, handrail, jar, lily_pad, reeds, ridge_bands, round_pile, sack, water_plate, wattle_house,
};
use crate::kits::village::{G, T, bx, cone, cyl, make_room, union};
use crate::kits::village_props::{cross_brace, ladder, plank_platform};
use crate::kits::village_walls::gable_roof;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 301;
    let mut rng = Rng::new(seed as u64);
    let (pw, pd, pcy) = (18.0, 18.0, 0.0);
    let z_p = 22.0;
    let pr = 1.5;
    let pile_xy = [-5.5, 5.5].into_iter().flat_map(|y| [-5.5, 5.5].into_iter().map(move |x| [x, y])).collect::<Vec<_>>();
    // store walls y -3 .. 9: porch y -9 .. -3
    let (w, d, hcy) = (14.0, 12.0, 3.0);
    let hw = 14.0;
    let plate = water_plate(cfg, 1.0, 1.0, &mut rng, &pile_xy.iter().map(|&[x, y]| [x, y, pr]).collect::<Vec<_>>(), None, &[]);
    let piles = pile_xy.iter().copied().map(|[x, y]| round_pile(cfg, x, y, 0.6, z_p, pr, &mut rng, true)).collect::<Vec<_>>();
    let feet = pile_xy.iter().copied().map(|[x, y]| footing(cfg, x, y, WATER, pr, &mut rng, "mud")).collect::<Vec<_>>();
    let guards = pile_xy.iter().copied().map(|[x, y]| rat_guard(cfg, x, y, z_p - 3.0, pr)).collect::<Vec<_>>();
    let braces = vec![
        cross_brace(cfg, [-5.5, 5.5], [5.5, 5.5], 4.5, 14.0, pr, true),
        cross_brace(cfg, [-5.5, -5.5], [-5.5, 5.5], 4.5, 14.0, pr, false),
        cross_brace(cfg, [5.5, -5.5], [5.5, 5.5], 4.5, 14.0, pr, false),
    ];
    let y_front = pcy - pd / 2.0;
    let lad = ladder(cfg, [0.0, y_front - 3.0, WATER - 0.5], [0.0, y_front - 1.2, z_p + 4.6], 5.5, 8, 0.6, 0.45, 2.5);
    let deco = vec![
        reeds(cfg, 7.0, 8.0, 6, &mut rng, 2.4, 1.5, [6.0, 9.0]),
        reeds(cfg, -7.0, -1.0, 5, &mut rng, 2.4, 1.5, [6.0, 9.0]),
        lily_pad(cfg, 7.5, -9.0, 1.8, &mut rng),
        lily_pad(cfg, -8.5, -9.0, 1.6, &mut rng),
        lily_pad(cfg, 0.5, 9.0, 1.8, &mut rng),
    ];
    let hx = G / 2.0 - 0.05;
    let base = &union(&[vec![plate], piles, feet, guards, braces, vec![lad], deco].concat()) ^ &bx(-hx, hx, -hx, hx, -1.0, 100.0);
    let (plat, z_top) = plank_platform(cfg, pw, pd, z_p, &mut rng, &[-5.5, 5.5], &pile_xy, 2.6, 0.0, pcy);
    let walls = wattle_house(cfg, w, d, hw, &mut rng, [-1.5, 6.5, 10.0], &[("right", 0.0, 6.0, 4.0, 4.0)], 1.3, false);
    let (ix, iy) = (w / 2.0 - T, d / 2.0 - T);
    let inner = vec![
        sack(cfg, -ix + 2.0, iy - 2.0, -0.1, 1.8),
        sack(cfg, -ix + 2.2, iy - 5.6, -0.1, 1.7),
        sack(cfg, -ix + 2.0, iy - 2.2, 3.7, 1.5),
        jar(cfg, ix - 2.0, iy - 2.0, -0.1, 1.6, 4.6),
        jar(cfg, ix - 2.0, -iy + 2.2, -0.1, 1.5, 4.2),
        jar(cfg, ix - 5.2, iy - 1.9, -0.1, 1.4, 3.8),
    ];
    let store = union(&[vec![walls], inner].concat()).translate(0.0, hcy, z_top);
    let yv = y_front + 0.8;
    let rail = handrail(
        cfg,
        &[[pw / 2.0 - 0.8, hcy - d / 2.0 + 0.5], [pw / 2.0 - 0.8, yv], [3.4, yv]],
        z_top,
        6.0,
        0.7,
        0.55,
        5.0,
        true,
    );
    let store = union(&[plat, store, rail]);
    let mut rng_r = Rng::new((seed + 1) as u64);
    let (roof, info) = gable_roof(cfg, w, d, hw, &mut rng_r, 52.0, "thatch", 2.6, 1.8, 2.4, "plank", None, None, 3.0, None);
    let roof = union(&[roof, ridge_bands(cfg, info.ridge_top, &[-7.6, -3.8, 0.0, 3.8, 7.6], 3.4)]).translate(0.0, hcy, z_top);
    let mut pieces = vec![("base", base), ("store", store), ("roof", roof)];
    make_room(&mut pieces, "store", "roof", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

/// Inverted cone collar on a pile (rat guard) with its rim at height z; the underside slopes at
/// about 50 degrees, so it prints without supports.
fn rat_guard(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64) -> Manifold {
    let flare = 2.2;
    union(&[
        cone(x, y, z - 1.9, r, r + flare, 1.9, cfg.seg(32)),
        cyl(x, y, z - 0.01, r + flare, cfg.fdm_min(0.8, 1.1), cfg.seg(32)),
    ])
}

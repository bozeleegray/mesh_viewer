//! Boardwalk, straight (1x3): a plank walkway running along Y on six log piles in a water base. The
//! deck (separate print) seats on locating pins on the pile tops; rope handrails on both sides. Pieces:
//! base, deck.
use crate::kits::swamp::{WALK_W, WATER, Z_P, lily_pad, reeds, rope_rail, walk_base};
use crate::kits::village::{G, make_room, union};
use crate::kits::village_props::deck;
use crate::rng::Rng;
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(296);
    let l = 3.0 * G / 2.0 - 0.15;
    let hw = WALK_W / 2.0;
    let pile_xy = {
        let mut o = Vec::new();
        for y in [-G, 0.0, G] {
            for x in [-7.0, 7.0] {
                o.push([x, y]);
            }
        }
        o
    };
    let deco = vec![
        reeds(cfg, -8.5, -14.0, 5, &mut rng, WATER, 1.2, [5.0, 8.0]),
        reeds(cfg, 8.0, 13.0, 4, &mut rng, WATER, 1.2, [5.0, 8.0]),
        lily_pad(cfg, -9.5, 5.5, 1.8, &mut rng),
        lily_pad(cfg, 9.6, -30.0, 1.6, &mut rng),
        lily_pad(cfg, -9.8, 30.5, 1.6, &mut rng),
    ];
    let base = walk_base(
        cfg,
        1.0,
        3.0,
        &pile_xy,
        &mut rng,
        &[-G, 0.0, G].into_iter().map(|y| [[-7.0, y], [7.0, y]]).collect::<Vec<_>>(),
        &deco,
        None,
    );
    let (deck_, top) = deck(cfg, &[(-hw, hw, -l, l, "y", vec!["x0", "x1", "y0", "y1"])], &mut rng, Z_P, &pile_xy);
    // -31.75 ... 31.75
    let ys = (0..6).into_iter().map(|k| -1.25 * G + k as f64 * G / 2.0).collect::<Vec<_>>();
    let rails = [-1.0, 1.0]
        .into_iter()
        .map(|s| rope_rail(cfg, &ys.iter().copied().map(|y| [s * (hw - 1.2), y, top]).collect::<Vec<_>>(), 7.5, 1.0))
        .collect::<Vec<_>>();
    let mut pieces = vec![("base", base), ("deck", union(&[vec![deck_], rails].concat()))];
    make_room(&mut pieces, "deck", "base", 60.0, 1.0);
    Ok(Built { pieces, info: Vec::new() })
}

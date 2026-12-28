//! Boardwalk, T junction (1x1): a square landing on four piles with exits to the west, east and
//! south; rope handrail along the closed north side. Pieces: base, deck.
use crate::kits::swamp::{EDGE, WALK_W, Z_P, lily_pad, rope_rail, walk_base};
use crate::kits::village::{G, make_room, union};
use crate::kits::village_props::deck;
use crate::rng::Rng;
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(2962);
    let hw = WALK_W / 2.0;
    let pile_xy = {
        let mut o = Vec::new();
        for y in [-6.5, 6.5] {
            for x in [-6.5, 6.5] {
                o.push([x, y]);
            }
        }
        o
    };
    let deco = vec![lily_pad(cfg, -9.8, -9.8, 1.6, &mut rng)];
    let base = walk_base(
        cfg,
        1.0,
        1.0,
        &pile_xy,
        &mut rng,
        &[-6.5, 6.5].into_iter().map(|y| [[-6.5, y], [6.5, y]]).collect::<Vec<_>>(),
        &deco,
        None,
    );
    let rects = vec![
        (-EDGE, -hw, -hw, hw, "x", vec!["x0", "y0", "y1"]),
        (-hw, hw, -hw, hw, "x", vec!["y1"]),
        (hw, EDGE, -hw, hw, "x", vec!["x1", "y0", "y1"]),
        (-hw, hw, -EDGE, -hw, "y", vec!["x0", "x1", "y0"]),
    ];
    let (deck_, top) = deck(cfg, &rects, &mut rng, Z_P, &pile_xy);
    let c = hw - 1.2;
    let rail = rope_rail(cfg, &[[-G / 4.0, c, top], [G / 4.0, c, top]], 7.5, 1.0);
    let mut pieces = vec![("base", base), ("deck", union(&[deck_, rail]))];
    make_room(&mut pieces, "deck", "base", 60.0, 1.0);
    Ok(Built { pieces, info: Vec::new() })
}

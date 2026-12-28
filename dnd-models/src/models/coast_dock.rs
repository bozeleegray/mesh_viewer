//! Modular pile dock, 3x1 in three one-square modules, each a base print (water plate, four log
//! piles with locating pins, stone footings, X braces, mooring posts) and a removable plank deck
//! seated on the pins: a straight (exits west and east), a T junction (exits west, east and north)
//! and a corner (exits west and south). The deck top stands at the Stone Quay deck height, so the
//! modules join the quay as well as each other. The straight has a pole ladder down to the water;
//! coiled rope, crates, a barrel and a lobster pot stand on the decks. Pieces: straight,
//! straight_deck, t_junction, t_deck, corner, corner_deck.
use crate::geom::v;
use crate::kits::coast::lobster_pot;
use crate::kits::swamp::{EDGE, WATER, barrel, coil, crate_box, cross_brace, footing, mooring_post, round_pile, water_plate};
use crate::kits::village::{G, bx, rod, union};
use crate::kits::village_props::{deck, deck_h, ladder};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Half-width of the dock walkway.
const DHW: f64 = 8.5;
/// Deck height of the Stone Quay.
const QZ: f64 = 16.0;
/// Radius of the piles.
const DPR: f64 = 1.6;
const PILES: [[f64; 2]; 4] = [[-6.5, -6.0], [6.5, -6.0], [-6.5, 6.0], [6.5, 6.0]];

/// Pile-top height: the deck top lands at the Stone Quay deck height QZ.
fn dock_zp(cfg: &Cfg) -> f64 {
    QZ - deck_h(cfg)
}

/// One-square water base for a dock module: plate, four log piles to the deck underside with
/// locating pins and stone footings, X braces along both pile rows, and mooring posts at `posts`.
fn dock_base(cfg: &Cfg, rng: &mut Rng, posts: &[[f64; 2]], extra: &[Manifold]) -> Manifold {
    let zp = dock_zp(cfg);
    let holes = [PILES.map(|[x, y]| [x, y, DPR]).to_vec(), posts.iter().map(|&[x, y]| [x, y, 1.5]).collect()].concat();
    let mut parts = vec![water_plate(cfg, 1.0, 1.0, rng, &holes, None, &[])];
    parts.extend(PILES.map(|[x, y]| round_pile(cfg, x, y, 0.6, zp, DPR, rng, true)));
    parts.extend(PILES.map(|[x, y]| footing(cfg, x, y, WATER, DPR, rng, "stone")));
    parts.extend([-6.0, 6.0].map(|y| cross_brace(cfg, [-6.5, y], [6.5, y], 3.8, zp - cfg.pick(1.4, 1.7), DPR, true)));
    parts.extend(posts.iter().map(|&[x, y]| mooring_post(cfg, x, y, QZ + 5.5)));
    parts.extend(extra.iter().cloned());
    let h = G / 2.0 - 0.05;
    &union(&parts) ^ &bx(-h, h, -h, h, -1.0, 100.0)
}

/// Pole ladder up the front (-Y) edge of the deck from the water, tied back to the pile at x.
fn dock_ladder(cfg: &Cfg, x: f64) -> Manifold {
    let zp = dock_zp(cfg);
    let mut parts = vec![ladder(cfg, [x, -DHW - 2.4, WATER - 0.3], [x, -DHW - 0.95, QZ], 5.0, 5, 0.65, 0.5, 2.5)];
    parts.extend(
        [-1.0, 1.0].map(|s| rod(v(x + s * 2.5, -DHW - 1.2, zp - 2.0), v(x, -6.0, zp - 2.0), cfg.r_haft(0.5), cfg.seg(12))),
    );
    union(&parts)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let hw = DHW;
    let zp = dock_zp(cfg);
    // straight (x = -G)
    let mut rng = Rng::new(258);
    let straight = dock_base(cfg, &mut rng, &[[6.0, -11.0]], &[dock_ladder(cfg, -6.5)]);
    let rects = [(-EDGE, EDGE, -hw, hw, "x", vec!["x0", "x1", "y0", "y1"])];
    let (straight_deck, top) = deck(cfg, &rects, &mut rng, zp, &PILES);
    let zd = top - 0.1;
    let straight_deck = union(&[
        straight_deck,
        coil(cfg, -4.5, 3.6, zd, 3.0, 3),
        crate_box(cfg, 4.5, 3.4, zd + 0.05, 5.0, 6.0),
        crate_box(cfg, 4.7, 3.3, zd + 5.0 * 0.85 - 0.05, 3.8, -12.0),
        crate_box(cfg, -0.6, -4.6, zd + 0.05, 4.2, -4.0),
    ]);
    // T junction (x = 0): exits west, east and north
    let mut rng = Rng::new(259);
    let junction = dock_base(cfg, &mut rng, &[[-5.0, -11.0]], &[]);
    let rects = [
        (-EDGE, -hw, -hw, hw, "x", vec!["x0", "y0", "y1"]),
        (-hw, hw, -hw, hw, "x", vec!["y0"]),
        (hw, EDGE, -hw, hw, "x", vec!["x1", "y0", "y1"]),
        (-hw, hw, hw, EDGE, "y", vec!["x0", "x1", "y1"]),
    ];
    let (t_deck, top) = deck(cfg, &rects, &mut rng, zp, &PILES);
    let zd = top - 0.1;
    // FDM: a crate in place of the lobster pot, whose hoops and eyes sample thin at the 1.0 mm minimum
    let pot = if cfg.fdm {
        crate_box(cfg, -3.0, -4.6, zd + 0.05, 5.0, 8.0)
    } else {
        lobster_pot(cfg, 8.0, 5.6, 5.0).rotate(0.0, 0.0, 8.0).translate(-3.0, -4.6, zd)
    };
    let t_deck = union(&[t_deck, barrel(cfg, 5.0, -4.6, zd + 0.05, 2.2, 4.6), pot, coil(cfg, 4.2, 4.4, zd, 2.4, 2)]);
    // corner (x = +G): exits west and south
    let mut rng = Rng::new(260);
    let corner = dock_base(cfg, &mut rng, &[[11.0, 4.0], [4.0, 11.0]], &[]);
    let rects = [
        (-hw, hw, -hw, hw, "x", vec!["x1", "y1"]),
        (-EDGE, -hw, -hw, hw, "x", vec!["x0", "y0", "y1"]),
        (-hw, hw, -EDGE, -hw, "y", vec!["x0", "x1", "y0"]),
    ];
    let (corner_deck, top) = deck(cfg, &rects, &mut rng, zp, &PILES);
    let zd = top - 0.1;
    let corner_deck = union(&[
        corner_deck,
        coil(cfg, -3.8, 4.0, zd, 3.2, 3),
        crate_box(cfg, 4.2, 4.2, zd + 0.05, 5.0, -8.0),
        crate_box(cfg, 4.2, -3.2, zd + 0.05, 4.0, 14.0),
    ]);
    Ok(Built {
        pieces: vec![
            ("straight", straight.translate(-G, 0.0, 0.0)),
            ("straight_deck", straight_deck.translate(-G, 0.0, 0.0)),
            ("t_junction", junction),
            ("t_deck", t_deck),
            ("corner", corner.translate(G, 0.0, 0.0)),
            ("corner_deck", corner_deck.translate(G, 0.0, 0.0)),
        ],
        info: Vec::new(),
    })
}

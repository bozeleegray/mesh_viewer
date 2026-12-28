//! Punt Dock (3x1): a plank dock for flat-bottomed boats on twelve log piles along the back half of
//! a water strip. The deck is three removable one-square modules at boardwalk height, each on the pins
//! of its own four piles, with planks laid across the walk. In the open water at the front two punts
//! (raked ends, thwarts, ribs and a punting pole lying in each) are tied by sagging ropes to three
//! lashed mooring posts; a second punting pole stands upright in the mud beside each punt. On the
//! deck: two lashed bollards, a coiled rope, a basket of fish (a big jar in FDM builds, where the
//! 1.3 mm basket rim samples thin), a crate, a barrel, a jar and a spare pole.
//! Reeds and lily pads in the water. Pieces: base, deck_w, deck_m, deck_e.
use crate::geom::{V3, v};
use crate::kits::swamp::{WATER, Z_P, barrel, basket, bollard, coil, crate_box, dock_punt, jar, lily_pad, mooring_post, reeds, walk_base};
use crate::kits::village::{G, at, bx, make_room, rod, sphere, union};
use crate::kits::village_props::{deck, walks_rope};
use crate::rng::Rng;
use crate::{Built, Cfg, Result};

const PILE_DX: f64 = 7.5;
const Y0: f64 = -0.6;
const Y1: f64 = G / 2.0 - 0.15;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(300);
    let xcs = [-G, 0.0, G];
    let pile_xy = {
        let mut o = Vec::new();
        for xc in xcs {
            for s in [-1.0, 1.0] {
                for y in [2.4, 8.4] {
                    o.push([xc + s * PILE_DX, y]);
                }
            }
        }
        o
    };
    let braces = {
        let mut o = Vec::new();
        for xc in xcs {
            for y in [2.4, 8.4] {
                o.push([[xc - PILE_DX, y], [xc + PILE_DX, y]]);
            }
        }
        o
    };
    let deco = vec![
        reeds(cfg, -34.5, -10.0, 5, &mut rng, WATER, 1.1, [6.0, 9.5]),
        reeds(cfg, 35.0, -2.5, 4, &mut rng, WATER, 1.0, [6.0, 9.0]),
        reeds(cfg, -35.0, 10.5, 4, &mut rng, WATER, 1.0, [5.0, 7.5]),
        lily_pad(cfg, -2.0, -10.8, 1.6, &mut rng),
        lily_pad(cfg, 33.0, -10.5, 1.8, &mut rng),
        lily_pad(cfg, -35.5, -4.0, 1.5, &mut rng),
    ];
    let base = walk_base(cfg, 3.0, 1.0, &pile_xy, &mut rng, &braces, &deco, None);
    let zp = WATER - 0.9;
    let pa = dock_punt(cfg, -19.5, -6.6, zp, 24.0, 8.0, 2.0);
    let pb = dock_punt(cfg, 17.5, -6.8, zp, 22.0, 8.0, -3.0);
    let top = 8.0 + cfg.pick(4.2, 4.6);
    let zt = top + 4.0;
    let posts_xy = vec![[-35.2, -3.4], [-4.2, -3.4], [33.6, -3.6]];
    let posts = posts_xy.iter().copied().map(|[x, y]| mooring_post(cfg, x, y, zt)).collect::<Vec<_>>();
    let rr = cfg.r_haft(0.55);
    // gunwale height
    let z_gw = zp + 4.0;
    let ends = vec![[-30.8, -6.8], [-8.4, -6.3], [6.9, -6.2], [28.0, -7.6]];
    let knots = ends.iter().copied().map(|[x, y]| sphere(0.95, cfg.seg(16)).translate(x, y, z_gw + 0.2)).collect::<Vec<_>>();
    let ropes = [
        knots,
        vec![
            walks_rope(cfg, [-35.2, -4.5, zt - 3.4], [-30.8, -6.8, z_gw + 0.2], 1.2, rr, 2.5),
            walks_rope(cfg, [-4.2, -4.5, zt - 3.4], [-8.4, -6.3, z_gw + 0.2], 1.2, rr, 2.5),
            walks_rope(cfg, [-3.1, -4.4, zt - 3.4], [6.9, -6.2, z_gw + 0.2], 2.0, rr, 2.5),
            walks_rope(cfg, [33.6, -4.7, zt - 3.4], [28.0, -7.6, z_gw + 0.2], 1.0, rr, 2.5),
        ],
    ]
    .concat();
    let pr = cfg.r_haft(0.55);
    let mut poles = vec![
        rod(v(-34.0, -10.6, 0.6), v(-33.0, -8.9, 27.0), pr, cfg.seg(24)),
        rod(v(31.2, -10.9, 0.6), v(30.4, -9.4, 25.0), pr, cfg.seg(24)),
    ];
    poles.extend(
        [[-33.0, -8.9, 27.0], [30.4, -9.4, 25.0]]
            .into_iter()
            .map(|q| at(&sphere(pr + 0.25, cfg.seg(16)), V3(q)))
            .collect::<Vec<_>>(),
    );
    let (hx, hy) = (1.5 * G - 0.05, G / 2.0 - 0.05);
    let base = &union(&[vec![base.clone(), pa, pb], posts, ropes, poles].concat()) ^ &bx(-hx, hx, -hy, hy, -1.0, 100.0);
    let hx_m = G / 2.0 - 0.15;
    let mut decks = Vec::new();
    let mut top = 0.0;
    for xc in xcs {
        let socks = pile_xy.iter().copied().filter(|p| (p[0] - xc).abs() < G / 2.0).collect::<Vec<_>>();
        let rect = (xc - hx_m, xc + hx_m, Y0, Y1, "x", vec!["x0", "x1", "y0", "y1"]);
        let (d, z) = deck(cfg, &[rect], &mut rng, Z_P, &socks);
        decks.push(d);
        top = z;
    }
    let zd = top - 0.1;
    let west = [
        bollard(cfg, -G - 8.0, 1.2, zd, 1.4, 4.2),
        coil(cfg, -G + 2.5, 6.5, zd, 3.2, 3),
        rod(v(-G - 10.5, 10.6, zd + 0.5), v(-G + 9.5, 11.4, zd + 0.5), cfg.r_haft(0.55), cfg.seg(24)),
    ];
    let middle = [
        if cfg.fdm { jar(cfg, -3.5, 7.0, zd, 2.2, 5.2) } else { basket(cfg, -3.5, 7.0, zd, 2.4, 3.0, 3.4, 3, Some(&mut rng)) },
        crate_box(cfg, 4.5, 6.6, zd, 5.0, 8.0),
        jar(cfg, 0.8, 10.4, zd, 1.6, 4.4),
    ];
    let east =
        [bollard(cfg, G + 8.0, 1.2, zd, 1.4, 4.2), barrel(cfg, G - 4.0, 7.5, zd, 2.2, 4.6), coil(cfg, G + 4.5, 8.2, zd, 2.6, 2)];
    let mut pieces = vec![("base", base)];
    for ((name, deck), gear) in ["deck_w", "deck_m", "deck_e"].into_iter().zip(decks).zip([west, middle, east]) {
        pieces.push((name, union(&[vec![deck], gear.to_vec()].concat())));
    }
    for name in ["deck_w", "deck_m", "deck_e"] {
        make_room(&mut pieces, name, "base", 60.0, 1.0);
    }
    Ok(Built { pieces, info: Vec::new() })
}

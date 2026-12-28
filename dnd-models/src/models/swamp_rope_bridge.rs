//! Rope Bridge (3x1): a sagging plank span between two pile-borne landings, running along X. Each
//! landing stands on two braced piles and carries a pair of tall anchor posts; two foot ropes hang
//! between the landings and carry the loose planks, and two hand ropes hang from the anchor-post tops,
//! tied down to the foot ropes by suspender cords. The landings stop 0.15 mm short of the tile ends at
//! boardwalk deck height, so boardwalk segments butt straight onto them. One print. Pieces: bridge.
use crate::geom::{V3, linspace, v};
use crate::kits::swamp::{WATER, PR, Z_P, WALK_W, channel_outline, cross_brace, footing, lily_pad, reeds, round_pile, water_plate};
use crate::kits::village::{G, arange, at, bx, rod, sphere, union};
use crate::kits::village_props::{deck, deck_h, stilts_lashing, walks_rope};
use crate::rng::Rng;
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(297);
    let hw = WALK_W / 2.0;
    // landing outer end
    let xe = 1.5 * G - 0.15;
    // landing inner end
    let xl = 29.0;
    let dh = deck_h(cfg);
    let z_deck = Z_P + dh;
    let land_piles = {
        let mut o = Vec::new();
        for sx in [-1.0, 1.0] {
            for sy in [-1.0, 1.0] {
                o.push([sx * 34.0, sy * 6.5]);
            }
        }
        o
    };
    let anchors = {
        let mut o = Vec::new();
        for sx in [-1.0, 1.0] {
            for sy in [-1.0, 1.0] {
                o.push([sx * 30.2, sy * 8.6]);
            }
        }
        o
    };
    let ar = 1.4;
    let z_hand = z_deck + 9.5;
    // a channel 1 mm lower under the span
    let plate = water_plate(
        cfg,
        3.0,
        1.0,
        &mut rng,
        &[
            land_piles.iter().copied().map(|[x, y]| [x, y, PR]).collect::<Vec<_>>(),
            anchors.iter().copied().map(|[x, y]| [x, y, ar]).collect::<Vec<_>>(),
        ]
        .concat(),
        None,
        &[channel_outline(0.5, 17.0, -G, G, 2.5, 24)],
    );
    let piles =
        land_piles.iter().copied().map(|[x, y]| round_pile(cfg, x, y, 0.6, Z_P + 0.5, PR, &mut rng, false)).collect::<Vec<_>>();
    let posts =
        anchors.iter().copied().map(|[x, y]| round_pile(cfg, x, y, 0.6, z_hand + 1.6, ar, &mut rng, false)).collect::<Vec<_>>();
    let feet = [
        land_piles.iter().copied().map(|[x, y]| footing(cfg, x, y, WATER, PR, &mut rng, "mud")).collect::<Vec<_>>(),
        anchors.iter().copied().map(|[x, y]| footing(cfg, x, y, WATER, ar, &mut rng, "mud")).collect::<Vec<_>>(),
    ]
    .concat();
    let braces = [-1.0, 1.0]
        .into_iter()
        .map(|sx| cross_brace(cfg, [sx * 34.0, -6.5], [sx * 34.0, 6.5], 3.6, Z_P - cfg.pick(1.2, 1.6), PR, true))
        .collect::<Vec<_>>();
    let caps = anchors
        .iter()
        .copied()
        .map(|[x, y]| sphere(ar, cfg.seg(20)).scale(1.0, 1.0, 0.6).translate(x, y, z_hand + 1.6))
        .collect::<Vec<_>>();
    let land_rects = [[-xe, -xl], [xl, xe]]
        .into_iter()
        .map(|[sx0, sx1]| (sx0, sx1, -hw, hw, "x", vec!["x0", "x1", "y0", "y1"]))
        .collect::<Vec<_>>();
    let (landings, _) = deck(cfg, &land_rects, &mut rng, Z_P, &[]);
    // span: loose planks on two sagging foot ropes
    let tp = cfg.pick(1.0, 1.2);
    let s_deck = 2.6;
    let xs_end = 29.5;
    // plank top along the span
    let zt = |x: f64| z_deck - s_deck * (1.0 - (x / xs_end).powi(2));
    let rf = cfg.r_haft(0.55);
    let yf = 7.0;
    let mut planks = Vec::new();
    for x in arange(-27.55, 27.6, 2.9) {
        let slope = 2.0 * s_deck * x / xs_end.powi(2);
        let hl = 8.0 + rng.uniform(-0.4, 0.3);
        let dy = rng.uniform(-0.3, 0.3);
        let pl = bx(-1.15, 1.15, -hl + dy, hl + dy, -tp, 0.0).rotate(0.0, -slope.atan().to_degrees(), rng.uniform(-2.5, 2.5));
        planks.push(pl.translate(x, 0.0, zt(x)));
    }
    let zf = |x: f64| zt(x) - tp - rf + 0.3;
    let xs = linspace(-xs_end, xs_end, 25).collect::<Vec<_>>();
    let mut foot = Vec::new();
    for sy in [-1.0, 1.0] {
        let pts = xs.iter().copied().map(|x| [x, sy * yf, zf(x)]).collect::<Vec<_>>();
        foot.extend(pts.windows(2).map(|w| (w[0], w[1])).map(|(p, q)| rod(V3(p), V3(q), rf, cfg.seg(12))).collect::<Vec<_>>());
        foot.extend(
            pts[1..pts.len() - 1].iter().map(|p| at(&sphere(rf, cfg.seg(12)), V3(*p))).collect::<Vec<_>>(),
        );
    }
    // hand ropes from post top to post top, suspender cords down to the foot ropes
    let s_hand = 3.2;
    let zh = |x: f64| z_hand - s_hand * (1.0 - (x / 30.2).powi(2));
    let rh = cfg.r_haft(0.55);
    let hands = [-1.0, 1.0]
        .into_iter()
        .map(|sy| walks_rope(cfg, [-30.2, sy * 8.6, z_hand], [30.2, sy * 8.6, z_hand], s_hand, rh, 2.5))
        .collect::<Vec<_>>();
    let rs = cfg.r_haft(0.4);
    let susp = {
        let mut o = Vec::new();
        for x in arange(-24.0, 24.1, 6.0) {
            for sy in [-1.0, 1.0] {
                o.push(rod(v(x, sy * 8.6, zh(x)), v(x, sy * yf, zf(x)), rs, cfg.seg(12)));
            }
        }
        o
    };
    let mut ties = Vec::new();
    for [x, y] in anchors.iter().copied() {
        ties.push(stilts_lashing(cfg, x, y, z_hand - 0.8, ar, 2));
        ties.push(stilts_lashing(cfg, x, y, z_deck + 0.3, ar, 1));
    }
    let deco = vec![
        reeds(cfg, -12.0, 9.0, 4, &mut rng, WATER, 1.0, [4.0, 6.0]),
        reeds(cfg, 15.0, -9.5, 4, &mut rng, WATER, 1.0, [4.0, 6.0]),
        lily_pad(cfg, -15.5, -6.0, 2.0, &mut rng),
        lily_pad(cfg, 16.0, 6.0, 1.8, &mut rng),
        lily_pad(cfg, -20.0, 3.0, 1.6, &mut rng),
    ];
    let (hx, hy) = (1.5 * G - 0.05, G / 2.0 - 0.05);
    let bridge =
        &union(&[vec![plate, landings], piles, posts, feet, braces, caps, planks, foot, hands, susp, ties, deco].concat())
            ^ &bx(-hx, hx, -hy, hy, -1.0, 100.0);
    // the Python side engraves the key into the underside
    Ok(Built { pieces: vec![("bridge", bridge)], info: Vec::new() })
}

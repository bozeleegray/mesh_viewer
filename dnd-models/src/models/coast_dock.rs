//! Modular pile dock, 3x1 in three one-square modules, each a base print (water plate, four log
//! piles with locating pins, stone footings, X braces, mooring posts) and a removable plank deck
//! seated on the pins: a straight (exits west and east), a T junction (exits west, east and north)
//! and a corner (exits west and south). The deck top stands at the Stone Quay deck height, so the
//! modules join the quay as well as each other. The straight has a pole ladder down to the water;
//! coiled rope, crates, a barrel and a lobster pot stand on the decks. Pieces: straight,
//! straight_deck, t_junction, t_deck, corner, corner_deck.
//! Detail pass (#2489), on the decks only: the shellfish fight back. On the straight a crab sits on a pelican's bill and
//! holds it shut; on the T junction a lobster stands on its own pot, claws raised; on the corner a crab has a cat by the tail.
use crate::geom::{V3, rot, v};
use crate::kits::coast::lobster_pot;
use crate::kits::swamp::{EDGE, WATER, barrel, coil, crate_box, cross_brace, footing, mooring_post, round_pile, water_plate};
use crate::kits::place::Local;
use crate::kits::village::{G, bx, rod, solid, union};
use crate::kits::village_props::{deck, deck_h, ladder};
use crate::rng::Rng;
use crate::sdf::{Field, Op, Ring, add, sub};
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
        sculpted(cfg, &pelican(cfg, v(-0.6, -4.6, zd + 3.5))),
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
    // FDM: a crate as high as the pot in place of the lobster pot, whose hoops and eyes sample thin at the 1.0 mm minimum
    let pot = if cfg.fdm {
        crate_box(cfg, -3.0, -4.6, zd + 0.05, 5.8, 8.0)
    } else {
        lobster_pot(cfg, 8.0, 5.6, 5.0).rotate(0.0, 0.0, 8.0).translate(-3.0, -4.6, zd)
    };
    let rebel = sculpted(cfg, &lobster(cfg, v(-3.0, -4.6, zd + 4.95)));
    let t_deck = union(&[t_deck, barrel(cfg, 5.0, -4.6, zd + 0.05, 2.2, 4.6), pot, coil(cfg, 4.2, 4.4, zd, 2.4, 2), rebel]);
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
        coil(cfg, -9.0, 5.0, zd, 3.2, 3),
        crate_box(cfg, 4.2, 4.2, zd + 0.05, 5.0, -8.0),
        crate_box(cfg, 4.2, -3.2, zd + 0.05, 4.0, 14.0),
        sculpted(cfg, &cat(cfg, v(4.2, 4.2, zd + 4.25), zd)),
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

// ---------------------------------------------------------------- the shellfish fight back
// Each animal is modeled in its own frame: it faces -Y and stands on z = 0.

fn sculpted(cfg: &Cfg, ops: &[Op]) -> Manifold {
    solid(Field::from_ops(ops, cfg.vox(0.1), 0.6))
}

/// A pincer from `palm` to `tip`; its two fingers bow out to both sides along `side` and nearly meet at the tip.
fn pincer(cfg: &Cfg, k: &Local, palm: V3, tip: V3, side: V3, size: f64) -> Vec<Op> {
    let mid = palm.lerp(tip, 0.4);
    let mut o = vec![add(k.cone(palm.0, mid.0, 0.55 * size, 0.7 * size), 0.1)];
    for s in [-1.0, 1.0] {
        let bow = palm.lerp(tip, 0.7) + side * (0.7 * size * s);
        let end = tip + side * (0.3 * size * s);
        let r = [cfg.r_feature(0.45 * size), cfg.r_feature(0.42 * size), cfg.r_feature(0.3)];
        o.push(add(k.vine(&[(mid + side * (0.3 * size * s)).0, bow.0, end.0], &r), 0.05));
    }
    o
}

/// How a crab holds one arm: elbow, palm, tip of the pincer, and the direction in which the pincer opens.
struct Arm {
    elbow: V3,
    palm: V3,
    tip: V3,
    side: V3,
}

/// A crab with its feet at (+-foot_x, .., foot_z); `arms` are the left (x > 0) and the right one.
fn crab(cfg: &Cfg, k: &Local, [foot_x, foot_z]: [f64; 2], arms: [Arm; 2]) -> Vec<Op> {
    let leg = cfg.r_haft(0.4);
    let mut o = vec![
        add(k.ell([0.0, 0.0, 1.2], [1.8, 1.3, 0.85]), 0.0),
        // the brow of the shell
        add(k.ell([0.0, -0.6, 1.35], [1.45, 0.8, 0.6]), 0.2),
    ];
    for (s, a) in [1.0, -1.0].into_iter().zip(arms) {
        for (y0, y1) in [(-0.35, -1.0), (0.2, 0.45), (0.75, 1.9)] {
            let knee = [(foot_x + 0.1).max(2.2) * s, 0.5 * (y0 + y1), 1.5];
            o.push(add(k.vine(&[[1.2 * s, y0, 1.1], knee, [foot_x * s, y1, foot_z]], &[leg]), 0.08));
        }
        // eyes on short stalks
        o.push(add(k.cone([0.55 * s, -1.0, 1.6], [0.6 * s, -1.25, 2.3], cfg.r_feature(0.32), cfg.r_feature(0.42)), 0.05));
        o.push(add(k.vine(&[[1.1 * s, -0.8, 1.2], a.elbow.0, a.palm.0], &[cfg.r_haft(0.45)]), 0.08));
        o.extend(pincer(cfg, k, a.palm, a.tip, a.side, 1.0));
    }
    if !cfg.fdm {
        // the pattern on the shell
        for s in [-1.0, 1.0] {
            o.push(sub(k.vine(&[[0.35 * s, -0.2, 2.1], [0.6 * s, 0.35, 2.0], [0.3 * s, 0.8, 1.85]], &[0.14; 3]), 0.03));
        }
    }
    o
}

/// The pelican on the crate, wings half open in alarm. The crab astride its bill looks it in the eye and holds the bill
/// shut with both pincers; a second one is still in the pouch, which bulges.
fn pelican(cfg: &Cfg, feet: V3) -> Vec<Op> {
    let turn = rot(0.0, 0.0, -60.0);
    let k = Local::new(feet, turn, 1.0);
    let mut o = vec![
        add(k.ell_r([0.0, 0.6, 4.3], [2.1, 3.0, 2.2], rot(-25.0, 0.0, 0.0)), 0.0),
        add(k.cone([0.0, 2.9, 3.4], [0.0, 4.7, 2.7], 1.0, 0.55), 0.3),
        add(k.vine(&[[0.0, -1.3, 5.4], [0.0, -2.2, 7.1], [0.0, -1.4, 8.8], [0.0, -1.7, 10.3]], &[1.45, 1.05, 0.85, 0.95]), 0.4),
        add(k.ell([0.0, -1.9, 10.6], [1.15, 1.45, 1.1]), 0.2),
        // the crest, on end
        add(k.cone([0.0, -1.0, 11.2], [0.0, 0.3, 12.3], 0.55, cfg.r_feature(0.35)), 0.12),
        // bill with its hook, pouch
        add(k.cone([0.0, -2.8, 10.4], [0.0, -9.2, 9.3], 0.65, 0.5), 0.1),
        add(k.cone([0.0, -9.2, 9.3], [0.0, -9.5, 8.8], 0.5, cfg.r_feature(0.4)), 0.05),
        add(k.ell_r([0.0, -5.6, 8.7], [1.25, 3.1, 1.6], rot(10.0, 0.0, 0.0)), 0.05),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(k.cone([0.95 * s, 0.2, 0.3], [0.9 * s, 0.5, 2.8], 0.5, 0.65), 0.1));
        o.push(add(k.ell([0.95 * s, -0.5, 0.2], [0.8, 1.25, 0.45]), 0.1));
        o.push(add(k.sphere([0.95 * s, -2.5, 11.0], cfg.pick(0.38, 0.5)), 0.03));
        // what kicks in the pouch
        o.push(add(k.sphere([0.95 * s, -5.6 - 0.8 * s, 8.0 + 0.3 * s], 0.65), 0.15));
        // four flight feathers on each wing
        for tip in [[3.9, -0.6, 9.2], [4.5, 0.8, 8.5], [4.7, 2.2, 7.4], [4.2, 3.4, 6.0]] {
            let [x, y, z] = tip;
            o.push(add(k.cone([1.5 * s, 0.6, 5.2], [x * s, y, z], 0.95, 0.52), 0.06));
        }
    }
    let on_bill = Local::new(k.p(0.0, -6.2, 9.8), turn * rot(0.0, 0.0, 180.0), 1.0);
    let hold = |s: f64| Arm {
        elbow: v(1.7 * s, -1.9, 1.6),
        palm: v(1.35 * s, -2.5, 1.0),
        tip: v(0.8 * s, -2.7, -0.7),
        side: v(0.0, 1.0, 0.0),
    };
    o.extend(crab(cfg, &on_bill, [1.05, -1.0], [hold(1.0), hold(-1.0)]));
    o
}

/// The lobster on top of its pot (a crate on FDM), reared up with both claws in the air. It lies along the pot.
fn lobster(cfg: &Cfg, top: V3) -> Vec<Op> {
    let k = Local::new(top, rot(0.0, 0.0, -82.0), 1.0);
    let (leg, thin) = (cfg.r_haft(0.45), cfg.r_feature(0.35));
    let mut o = vec![
        // carapace with its spine, tail
        add(k.cone([0.0, 0.6, 1.4], [0.0, -1.4, 3.8], 1.2, 0.95), 0.0),
        add(k.cone([0.0, -1.6, 4.3], [0.0, -2.3, 5.3], 0.5, thin), 0.1),
        add(k.vine(&[[0.0, 0.6, 1.3], [0.0, 1.8, 0.85], [0.0, 2.8, 0.7], [0.0, 3.5, 0.6]], &[1.15, 1.1, 1.0, 0.8]), 0.1),
        // tail fan
        add(k.ell([0.0, 4.0, 0.5], [0.6, 0.95, 0.5]), 0.08),
    ];
    if !cfg.fdm {
        // joints of the tail, and the seam between head and back
        for (y, z, r) in [(1.2, 1.05, 1.2), (2.0, 0.8, 1.14), (2.8, 0.7, 1.03)] {
            o.push(sub(Ring(k.p(0.0, y, z), k.dir(0.0, 1.0, -0.25), r, 0.15), 0.04));
        }
        o.push(sub(Ring(k.p(0.0, -0.45, 2.65), k.dir(0.0, -2.0, 2.4), 1.12, 0.15), 0.04));
    }
    for s in [-1.0, 1.0] {
        o.push(add(k.ell_r([0.85 * s, 3.8, 0.5], [0.55, 1.0, 0.5], rot(0.0, 0.0, -35.0 * s)), 0.05));
        o.push(add(k.sphere([0.7 * s, -1.95, 4.2], cfg.pick(0.4, 0.5)), 0.03));
        // antennae, swept back
        o.push(add(k.vine(&[[0.4 * s, -1.8, 4.4], [1.1 * s, -1.4, 6.0], [1.5 * s, 0.4, 7.2]], &[leg]), 0.06));
        for (y0, z0, y1) in [(-0.7, 2.5, -1.5), (0.0, 1.8, 0.0), (0.7, 1.3, 1.5)] {
            o.push(add(k.vine(&[[0.8 * s, y0, z0], [2.0 * s, 0.5 * (y0 + y1), z0], [1.9 * s, y1, -0.6]], &[leg]), 0.08));
        }
        // one claw higher than the other
        let up = 0.35 * s;
        let palm = v(2.5 * s, -2.2, 5.6 + up);
        o.push(add(k.vine(&[[0.7 * s, -1.3, 3.3], [2.1 * s, -1.9, 4.0], palm.0], &[0.5, 0.5, 0.55]), 0.1));
        o.extend(pincer(cfg, &k, palm, v(2.7 * s, -2.5, 9.0 + up), v(1.0, 0.0, 0.0), 1.3));
    }
    o
}

/// The cat on the crate, back arched and hair on end, looks round at its tail: the crab on the deck (height `deck`) has it.
fn cat(cfg: &Cfg, feet: V3, deck: f64) -> Vec<Op> {
    let turn = rot(0.0, 0.0, 115.0);
    let k = Local::new(feet, turn, 1.0);
    let mut o = vec![
        add(
            k.vine(
                &[[0.0, -1.7, 3.4], [0.0, -0.9, 4.4], [0.0, 0.2, 4.8], [0.0, 1.1, 4.4], [0.0, 1.7, 3.4]],
                &[1.15, 1.2, 1.15, 1.2, 1.15],
            ),
            0.0,
        ),
        add(k.cone([0.0, -1.9, 3.9], [-0.6, -2.5, 5.2], 1.0, 0.9), 0.3),
        // the tail, as thick as a bottle brush, down the side of the crate
        add(
            k.vine(
                &[[0.0, 2.1, 3.6], [0.0, 3.6, 3.7], [0.0, 4.5, 1.8], [0.0, 4.55, -0.7], [0.0, 5.4, -2.7]],
                &[0.7, 0.85, 1.05, 1.0, 0.6],
            ),
            0.2,
        ),
    ];
    // hair on end along the back
    for (y, z, dy) in [(-1.6, 5.0, -0.5), (-0.5, 5.75, -0.2), (0.6, 5.7, 0.2), (1.7, 4.9, 0.55)] {
        o.push(add(k.cone([0.0, y, z - 0.4], [0.0, y + dy, z + 0.9], 0.6, cfg.r_feature(0.32)), 0.08));
    }
    for s in [-1.0, 1.0] {
        // on tiptoe
        for (y, hip) in [(-1.6, 0.75), (1.6, 0.95)] {
            o.push(add(k.cone([0.95 * s, y, 0.4], [0.7 * s, y * 0.95, 3.2], 0.5, hip), 0.15));
            o.push(add(k.ell([0.95 * s, y - 0.25, 0.25], [0.6, 0.85, 0.5]), 0.1));
        }
    }
    let h = Local::new(k.p(-0.7, -2.6, 5.9), turn * rot(0.0, 0.0, -120.0), 1.0);
    o.push(add(h.ell([0.0, 0.0, 0.0], [1.4, 1.25, 1.2]), 0.2));
    o.push(add(h.ell([0.0, -1.0, -0.35], [0.75, 0.6, 0.6]), 0.15));
    for s in [-1.0, 1.0] {
        o.push(add(h.cone([0.8 * s, 0.1, 0.7], [1.25 * s, 0.25, 2.0], 0.6, cfg.r_feature(0.32)), 0.08));
        o.push(add(h.sphere([0.62 * s, -0.95, 0.35], cfg.pick(0.38, 0.48)), 0.02));
    }
    // the yowl
    o.push(sub(h.ell([0.0, -1.6, -0.45], [0.38, 0.45, 0.35]), 0.04));
    let mut on_deck = k.p(0.0, 8.2, 0.0);
    on_deck.0[2] = deck;
    let k = Local::new(on_deck, turn, 1.0);
    // the left pincer round the tip of the tail, the right one ready for more
    let holds = Arm { elbow: v(1.9, -1.6, 1.6), palm: v(1.2, -2.2, 1.7), tip: v(-0.7, -3.2, 1.7), side: v(0.47, -0.88, 0.0) };
    let ready = Arm { elbow: v(-2.2, -1.2, 1.9), palm: v(-2.4, -1.6, 2.9), tip: v(-2.2, -2.1, 4.9), side: v(1.0, 0.0, 0.0) };
    o.extend(crab(cfg, &k, [2.8, 0.35], [holds, ready]));
    o
}

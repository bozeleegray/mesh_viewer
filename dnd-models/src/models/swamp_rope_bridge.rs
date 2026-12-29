//! Rope Bridge (3x1): a sagging plank span between two pile-borne landings, running along X. Each
//! landing stands on two braced piles and carries a pair of tall anchor posts; two foot ropes hang
//! between the landings and carry the loose planks, and two hand ropes hang from the anchor-post tops,
//! tied down to the foot ropes by suspender cords. The landings stop 0.15 mm short of the tile ends at
//! boardwalk deck height, so boardwalk segments butt straight onto them. One print. Pieces: bridge.
//! Right of way: two billy goats have met in the middle, forehead to forehead, and neither gives way. A kid behind them
//! eats the hand rope. A crocodile waits below with its mouth open, a frog watches from a lily pad.
use crate::geom::{V3, linspace, rot, v};
use crate::kits::limbs::FlatCone;
use crate::kits::place::Local;
use crate::kits::swamp::{WATER, PR, Z_P, WALK_W, channel_outline, cross_brace, footing, frog, lily_pad, reeds, round_pile, water_plate};
use crate::kits::village::{G, arange, at, bx, rod, solid, sphere, union};
use crate::kits::village_props::{deck, deck_h, stilts_lashing, walks_rope};
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Field, Op, Ring};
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
        lily_pad(cfg, -17.0, -10.2, 1.9, &mut rng),
        frog(cfg, -17.0, -10.2, WATER + cfg.fdm_min(0.6, 1.1) - 0.1, 80.0, 0.75),
    ];
    // the goats stand on the planks: heights of the plank tops over the lowest one, by the distance from the middle
    let rise = |d: f64| zt(d) - zt(0.0);
    let mid = v(0.0, 0.0, zt(0.0));
    let kid_x = 20.3;
    let kid_at = Local::new(v(kid_x, -4.0, zt(kid_x)), rot(0.0, 0.0, 0.0), 1.0);
    let scene = [
        billy(cfg, &Local::new(mid, rot(0.0, 0.0, 90.0), 1.0), &rise, false),
        billy(cfg, &Local::new(mid, rot(0.0, 0.0, -90.0), 1.0), &rise, true),
        kid(cfg, &kid_at, zh(kid_x) - zt(kid_x), [-1.45, 1.45].map(|x| zt(kid_x + x) - zt(kid_x))),
        [14.8, 23.0].iter().flat_map(|&x| fray(cfg, v(x, -8.6, zh(x)), rh)).collect(),
        // in the deep water, 1 mm below the rest
        crocodile(cfg, &Local::new(v(0.0, -9.5, WATER - 1.0), rot(0.0, 0.0, -90.0), 1.0)),
    ]
    .iter()
    .map(|ops| solid(Field::from_ops(ops, cfg.vox(0.1), 0.5)))
    .collect::<Vec<_>>();
    let (hx, hy) = (1.5 * G - 0.05, G / 2.0 - 0.05);
    let bridge =
        &union(&[vec![plate, landings], piles, posts, feet, braces, caps, planks, foot, hands, susp, ties, deco, scene].concat())
            ^ &bx(-hx, hx, -hy, hy, -1.0, 100.0);
    // the Python side engraves the key into the underside
    Ok(Built { pieces: vec![("bridge", bridge)], info: Vec::new() })
}

/// A billy goat that pushes with its forehead against y = 0, k at the middle of the span: the body lies along +y. The hooves
/// stand on the middles of planks, `rise` gives their height. `old`: with a bell, and one horn broken off.
fn billy(cfg: &Cfg, k: &Local, rise: &dyn Fn(f64) -> f64, old: bool) -> Vec<Op> {
    let mut o = vec![
        add(k.ell([0.0, 10.2, 7.0], [2.3, 3.7, 2.45]), 0.0), // barrel
        add(k.ell([0.0, 13.6, 7.4], [1.95, 2.4, 2.35]), 0.5),
        add(k.ell([0.0, 7.2, 7.3], [1.95, 2.3, 2.6]), 0.5), // chest
        add(k.ell([0.0, 7.1, 9.1], [1.0, 2.1, 1.0]), 0.6),  // withers
        add(k.cone([0.0, 6.2, 8.4], [0.0, 2.3, 9.7], 1.7, 1.2), 0.5),
        add(k.cone([0.0, 15.5, 8.7], [0.0, 16.6, 10.3], 0.65, cfg.r_haft(0.45)), 0.25), // tail
    ];
    // legs: one of each pair a plank ahead of the other, all of them braced
    let lead = if old { -1.0 } else { 1.0 };
    let shank = cfg.r_haft(0.5);
    let hoof = |o: &mut Vec<Op>, x: f64, y: f64| {
        let z = rise(y);
        o.push(add(k.cone([x, y + 0.05, z + 0.85], [x, y - 0.1, z + 0.35], 0.56, 0.66), 0.08));
        if !cfg.fdm {
            o.push(sub(k.cone([x, y - 0.8, z + 0.9], [x, y - 0.85, z + 0.1], 0.12, 0.14), 0.03)); // cloven
        }
    };
    for s in [-1.0, 1.0] {
        let x = 1.5 * s;
        let y = if s == lead { 4.35 } else { 7.25 };
        let knee = [x, y + 0.6, rise(y) + 3.4];
        o.push(add(k.cone([1.25 * s, 7.0, 6.7], knee, 1.15, 0.66), 0.35));
        o.push(add(k.cone(knee, [x, y, rise(y) + 0.8], 0.64, shank), 0.08));
        hoof(&mut o, x, y);
        let y = if s == lead { 13.05 } else { 15.95 };
        let (stifle, hock) = ([1.55 * s, 0.4 * y + 7.2, 5.0], [x, y + 0.8, rise(y) + 2.8]);
        o.push(add(k.cone([1.15 * s, 13.6, 7.0], stifle, 1.45, 1.05), 0.35));
        o.push(add(k.cone(stifle, hock, 0.95, 0.6), 0.2));
        o.push(add(k.cone(hock, [x, y, rise(y) + 0.8], 0.6, shank), 0.08));
        hoof(&mut o, x, y);
        // the coat hangs from the flank in locks
        let n = cfg.choose(6, 4);
        for (i, y) in linspace(8.3, 12.6, n).enumerate() {
            let low = 4.3 + if i % 2 == 0 { 0.0 } else { 0.45 };
            o.push(add(k.cone([1.75 * s, y, 6.3], [1.6 * s, y + 0.4, low], 0.7, cfg.r_feature(0.32)), 0.12));
        }
    }
    if !cfg.fdm {
        // parting along the back
        let line = [[0.0, 8.8, 9.75], [0.0, 10.4, 9.5], [0.0, 12.2, 9.6], [0.0, 13.8, 9.78]];
        o.push(sub(k.vine(&line, &[0.12, 0.16, 0.16, 0.12]), 0.05));
    }

    // head, the nose down: the forehead meets the other one, the noses do not touch
    let h = Local::new(k.p(0.0, 1.05, 9.6), k.r * rot(80.0, 0.0, 0.0), 1.0);
    o.push(add(h.ell([0.0, 0.0, 0.0], [1.15, 1.3, 1.17]), 0.25));
    o.push(add(h.cone([0.0, -0.7, -0.2], [0.0, -2.7, -0.45], 0.95, 0.68), 0.2));
    let eye = cfg.pick(0.38, 0.46);
    for s in [-1.0, 1.0] {
        o.push(add(h.sphere([0.93 * s, -0.6, 0.2], eye), 0.05));
        // ear, straight out to the side
        o.push(add(k.ell_r([1.95 * s, 2.0, 9.9], [1.15, cfg.pick(0.36, 0.52), 0.52], rot(0.0, 14.0 * s, 14.0 * s)), 0.1));
        if !cfg.fdm {
            // the slit of the pupil, nostril, lips
            o.push(sub(h.cone([1.3 * s, -0.78, 0.22], [1.3 * s, -0.42, 0.22], 0.1, 0.1), 0.02));
            o.push(sub(h.sphere([0.34 * s, -3.3, -0.2], 0.15), 0.03));
            o.push(sub(h.cone([0.0, -3.33, -0.7], [0.72 * s, -2.4, -0.75], 0.11, 0.1), 0.02));
        }
        // horn: up and back in an arc
        let arc = [[0.65, 1.1, 10.4], [1.15, 1.3, 12.0], [1.8, 2.7, 13.3], [2.3, 4.4, 13.3], [2.5, 5.6, 12.3]];
        let keep = if old && s > 0.0 { 2 } else { 5 };
        let path = arc[..keep].iter().map(|p| [p[0] * s, p[1], p[2]]).collect::<Vec<_>>();
        let rs = [0.62, 0.58, 0.52, 0.46, 0.34].map(|r| cfg.r_feature(r));
        o.push(add(k.vine(&path, &rs[..keep]), 0.1));
        if keep == 2 {
            // the broken end
            o.push(sub(k.sphere([1.35 * s, 1.0, 12.75], 0.42), 0.02));
        } else if !cfg.fdm {
            for i in 0..3 {
                let (a, b) = (V3(path[i]), V3(path[i + 1]));
                let d = b - a;
                o.push(add(Ring(k.at(a.lerp(b, 0.6)), k.dir(d[0], d[1], d[2]), rs[i] - 0.04, 0.17), 0.04));
            }
        }
    }
    // beard
    let tip = cfg.r_feature(0.32);
    let low = if old { 3.7 } else { 4.7 };
    for (x, l) in cfg.choose(vec![(-0.35, 0.8), (0.0, 0.0), (0.35, 0.6)], vec![(0.0, 0.0)]) {
        o.push(add(k.cone([0.6 * x, 1.7, 7.3], [x, 2.0, low + l], 0.55, tip), 0.08));
    }
    if old {
        // collar and bell
        let d = k.dir(0.0, -3.9, 1.3);
        o.push(add(Ring(k.p(0.0, 4.3, 9.03), d, 1.5, cfg.pick(0.34, 0.5)), 0.04));
        o.push(add(k.cone([0.0, 3.8, 7.3], [0.0, 3.75, 6.2], 0.5, 0.78), 0.06));
        o.push(add(k.sphere([0.0, 3.75, 5.45], cfg.pick(0.4, 0.5)), 0.03));
    }
    o
}

/// The kid on its hind legs, k on the planks between its hooves: forehooves and mouth on the hand rope at height `rope`,
/// 4.6 mm in front. `step`: heights of the two planks it stands on.
fn kid(cfg: &Cfg, k: &Local, rope: f64, step: [f64; 2]) -> Vec<Op> {
    let ry = -4.6;
    let mut o = vec![
        add(k.ell([0.0, 0.2, 3.7], [1.3, 1.35, 1.4]), 0.0),
        add(k.cone([0.0, 0.1, 3.8], [0.0, -1.7, 6.8], 1.3, 1.15), 0.3),
        add(k.cone([0.0, -1.7, 7.0], [0.0, -2.6, rope], 0.95, 0.72), 0.3),
        add(k.cone([0.0, 1.2, 4.5], [0.0, 1.9, 5.7], 0.5, cfg.r_haft(0.45)), 0.15), // tail
    ];
    let shank = cfg.r_haft(0.46);
    for (i, s) in [-1.0, 1.0].into_iter().enumerate() {
        let (x, z) = (1.45 * s, step[i]);
        let (stifle, hock) = ([1.1 * s, -0.75, 2.7], [1.4 * s, 0.75, z + 1.7]);
        o.push(add(k.cone([0.7 * s, 0.2, 3.5], stifle, 1.0, 0.7), 0.25));
        o.push(add(k.cone(stifle, hock, 0.65, shank), 0.12));
        o.push(add(k.cone(hock, [x, 0.0, z + 0.6], shank, shank), 0.06));
        o.push(add(k.cone([x, 0.0, z + 0.65], [x, -0.1, z + 0.25], 0.48, 0.54), 0.05));
        // foreleg, the hoof on top of the rope
        let knee = [1.4 * s, -3.0, rope - 0.9];
        o.push(add(k.cone([0.8 * s, -1.7, 6.7], knee, 0.75, 0.5), 0.25));
        o.push(add(k.cone(knee, [x, ry + 0.2, rope + 0.95], shank, shank), 0.06));
        o.push(add(k.cone([x, ry + 0.2, rope + 0.95], [x, ry - 0.05, rope + 0.6], 0.48, 0.54), 0.05));
    }
    // head: the rope between the jaws
    let h = Local::new(k.p(0.0, -2.7, rope + 0.35), k.r, 1.0);
    o.push(add(h.ell([0.0, 0.0, 0.1], [0.98, 1.05, 0.95]), 0.2));
    o.push(add(h.cone([0.0, -0.6, 0.2], [0.0, -2.1, 0.45], 0.72, 0.52), 0.15));
    o.push(add(h.cone([0.0, -0.5, -0.6], [0.0, -1.8, -1.1], 0.52, cfg.pick(0.4, 0.5)), 0.12));
    for s in [-1.0, 1.0] {
        o.push(add(h.ell_r([1.45 * s, 0.35, 0.35], [0.95, cfg.pick(0.34, 0.5), 0.5], rot(0.0, 10.0 * s, 20.0 * s)), 0.08));
        o.push(add(h.cone([0.42 * s, 0.1, 0.85], [0.5 * s, 0.3, 1.45], cfg.r_feature(0.36), cfg.r_feature(0.3)), 0.06));
        o.push(add(h.sphere([0.78 * s, -0.6, 0.35], cfg.pick(0.36, 0.44)), 0.04));
        if !cfg.fdm {
            o.push(sub(h.sphere([1.1 * s, -0.72, 0.38], 0.13), 0.02));
            o.push(sub(h.sphere([0.26 * s, -2.58, 0.6], 0.12), 0.02));
        }
    }
    o
}

/// Loose strands where the kid has already chewed on the hand rope, at p. The rope itself keeps its thickness.
fn fray(cfg: &Cfg, p: V3, r: f64) -> Vec<Op> {
    let t = cfg.r_feature(0.3);
    let mut o = vec![add(Cone(p - v(0.8, 0.0, 0.0), p + v(0.8, 0.0, 0.0), r + 0.12, r + 0.12), 0.0)];
    let strands = [(20.0, 1.0, 1.5), (95.0, -1.0, 1.3), (165.0, 1.0, 1.2), (235.0, -1.0, 1.5), (310.0, 1.0, 1.3)];
    for (a, d, l) in strands.into_iter().step_by(cfg.choose(1, 2)) {
        let (s, c) = f64::to_radians(a).sin_cos();
        let q = |x: f64, w: f64| p + v(x * d, w * c, w * s);
        let mid = q(0.5, r + 0.35);
        o.push(add(Cone(q(-0.3, r - 0.25), mid, t, t), 0.05));
        o.push(add(Cone(mid, q(0.7, r + l), t, t), 0.03));
    }
    o
}

/// The crocodile in the water, k at the surface below its shoulders, the snout toward -y: mouth wide open.
fn crocodile(cfg: &Cfg, k: &Local) -> Vec<Op> {
    let (c, e) = ([0.0, 2.0, 0.9], [2.5, 5.2, 1.9]);
    let mut o = vec![
        add(k.ell(c, e), 0.0),
        add(k.vine(&[[0.0, 5.0, 0.9], [0.2, 8.6, 1.1], [-0.5, 10.8, 1.4], [-1.6, 12.4, 1.5]], &[1.6, 1.15, 0.85, 0.6]), 0.4),
        add(k.cone([0.0, -1.6, 1.0], [0.0, -4.2, 1.5], 1.8, 1.45), 0.5),
        add(k.ell([0.0, -4.7, 1.7], [1.65, 1.6, 1.25]), 0.3),
    ];
    // jaws, t the half of their thickness, and the tongue in the lower one
    let x = k.dir(1.0, 0.0, 0.0);
    let t = cfg.pick(0.5, 0.6);
    let (a, b) = (v(0.0, -4.8, 1.0), v(0.0, -10.4, 1.35));
    let (c1, d1) = (v(0.0, -4.6, 2.3), v(0.0, -9.4, 5.1));
    let wide = (1.5, 0.85);
    o.push(add(FlatCone::new(k.at(a), k.at(b), wide.0, wide.1, 2.0 * t, x), 0.2));
    o.push(add(FlatCone::new(k.at(c1), k.at(d1), wide.0, wide.1, 2.0 * t, x), 0.2));
    o.push(add(k.ell([0.0, -7.0, 1.6], [0.75, 2.2, 0.4]), 0.1));
    o.push(add(k.ell([0.0, -9.2, 5.35], [0.75, 0.7, 0.45]), 0.15)); // nose
    let up = |d: V3| v(0.0, -d[2], d[1]).unit() * if d[1] < 0.0 { -1.0 } else { 1.0 };
    let n = up(d1 - c1);
    for s in [-1.0, 1.0] {
        for f in cfg.choose(vec![0.42, 0.6, 0.78, 0.94], vec![0.6, 0.92]) {
            // teeth, a little inside the edge
            let w = (wide.0 + f * (wide.1 - wide.0) - 0.3) * s;
            let (p, q) = (a.lerp(b, f), c1.lerp(d1, f - 0.06));
            let (r0, r1) = (cfg.pick(0.32, 0.5), cfg.tip(0.14));
            o.push(add(Cone(k.at(p + v(w, 0.0, t - 0.15)), k.at(p + v(1.1 * w, 0.0, t + 0.6)), r0, r1), 0.03));
            o.push(add(Cone(k.at(q + v(w, 0.0, 0.0) - n * (t - 0.15)), k.at(q + v(1.1 * w, 0.0, 0.0) - n * (t + 0.6)), r0, r1), 0.03));
        }
        // eyes on top of the skull, looking up at the goats
        o.push(add(k.sphere([0.85 * s, -4.5, 2.95], 0.6), 0.12));
        if !cfg.fdm {
            o.push(sub(k.cone([1.32 * s, -4.75, 2.95], [1.2 * s, -4.7, 3.4], 0.11, 0.11), 0.02));
            o.push(sub(k.sphere([0.35 * s, -9.35, 5.85], 0.15), 0.03));
        }
        // two rows of scutes on the back
        for y in linspace(-1.4, 5.8, cfg.choose(8, 5)) {
            let q: f64 = 1.0 - (0.85f64 / e[0]).powi(2) - ((y - c[1]) / e[1]).powi(2);
            let z = c[2] + e[2] * q.max(0.0).sqrt();
            o.push(add(k.cone([0.85 * s, y - 0.1, z - 0.1], [0.9 * s, y + 0.3, z + 0.45], 0.5, cfg.r_feature(0.3)), 0.08));
        }
    }
    // one row on the tail
    for (y, z) in [(7.4, 2.35), (8.6, 2.3), (9.7, 2.3), (10.8, 2.3)] {
        let x = if y < 9.0 { 0.15 } else { 0.15 - 0.36 * (y - 9.0) };
        o.push(add(k.cone([x, y - 0.1, z - 0.25], [x, y + 0.3, z + 0.35], 0.45, cfg.r_feature(0.3)), 0.08));
    }
    o
}

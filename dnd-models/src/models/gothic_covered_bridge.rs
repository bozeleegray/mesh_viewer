//! Haunted Gothic Town (#141), batch 6: Covered Bridge (#157), 3x2. A boarded timber bridge with a passage 26 mm wide and more
//! than 30 mm high over a dark stream; some boards of its sides and one of its deck are gone. Lanterns at both ends; a
//! hand comes up out of the water among the reeds. The sagging roof lifts off.
//!
//! Units mm, Z up, front = -Y. Modeled with the bridge along Y, then turned: local (x, y) is (y, -x). Prints: base, roof.
use crate::geom::v;
use crate::kits::capital::relief;
use crate::kits::forest::rock;
use crate::kits::gothic::{Roof, ZG, dead_ivy, stone, window};
use crate::kits::gothic_outskirts::{dead_hand, earth, hung_lantern, leaves, roof_patch};
use crate::kits::mountain::face_xf;
use crate::kits::ruin_props::plan;
use crate::kits::swamp::reeds;
use crate::kits::underdark::filled;
use crate::kits::village::{G, T, arange, bx, cyl, diff, prism, rod, union};
use crate::kits::village_walls::brace;
use crate::noise::Noise2;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Half sizes of the plate.
const HX: f64 = G;
const HY: f64 = 1.5 * G;
/// Outer half sizes of the bridge house; its side walls are T thick.
const W: f64 = 15.4;
const L: f64 = 25.4;
/// Deck and head of the walls.
const ZD: f64 = 8.0;
const ZH: f64 = 41.5;
/// Water, and half the width of the stream.
const WATER: f64 = 1.5;
const STREAM: f64 = 9.6;
/// Front of the abutments.
const YA: f64 = 13.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(157);
    let rng = &mut rng;
    let turned = |m: Manifold| m.rotate(0.0, 0.0, 90.0);
    let roof = Roof {
        r: [-W, W, -L, L],
        z: ZH,
        pitch: 50.0,
        sag: 2.6,
        over: [1.8, 1.4],
        gable: "plank",
        window: Some(window(0.0, ZH + 4.6, 4.6, 8.4)),
        stack: None,
        lost: &[[1.0, -14.0, 4.0, 5.0], [1.0, 3.0, 2.0, 4.0], [1.0, 17.0, 6.0, 4.6], [-1.0, -7.0, 5.0, 5.4], [-1.0, 12.0, 3.0, 4.2]],
    };
    let patch = roof_patch(cfg, &roof, [-1.0, -18.0, 11.0], [6.4, 7.0], 6.0);
    let mut base = vec![bed(cfg), deck(cfg), abutment(cfg, rng), abutment(cfg, rng).rotate(0.0, 0.0, 180.0)];
    // jagged gaps where boards have rotted away
    let wide = [
        [2.0, 14.5], [4.6, 12.4], [4.8, 15.6], [7.4, 13.2], [7.6, 16.4], [10.2, 14.8],
        [10.2, 31.0], [7.4, 33.6], [7.2, 30.4], [4.8, 32.6], [4.6, 29.6], [2.0, 31.4],
    ];
    let narrow = |u: f64, z: f64| [[u, z], [u + 2.7, z + 1.8], [u + 2.7, z + 17.0], [u, z + 14.4]];
    let ivy = [[-22.0, 9.0], [-20.4, 15.0], [-22.2, 21.0], [-20.6, 28.0], [-21.6, 35.0]];
    let right = side(cfg, &[wide.to_vec(), narrow(-18.6, 14.0).to_vec()]);
    let left = union(&[side(cfg, &[wide.map(|[u, z]| [-u, z]).to_vec(), narrow(15.6, 13.0).to_vec()]), dead_ivy(cfg, &ivy, rng)]);
    base.push(face_xf(&right, "right", -W, W, -L, L));
    base.push(face_xf(&left, "left", -W, W, -L, L));
    base.push(portal(cfg));
    base.push(portal(cfg).rotate(0.0, 0.0, 180.0));
    base.push(banks(cfg, rng));
    filled(vec![("base", turned(union(&base))), ("roof", turned(union(&[roof.build(cfg, rng), patch])))])
}

/// The stream and its banks.
fn bed(cfg: &Cfg) -> Manifold {
    let waves = Noise2::new(2.6, 1572);
    earth(cfg, HX, HY, 1570, |x, y, ground| {
        let d = (y - 1.4 * (0.13 * x).sin()).abs() - STREAM;
        // long ripples along the current
        let water = WATER + 0.14 * waves.at(x * 0.35, y * 1.2);
        let t = (d / 3.0).clamp(0.0, 1.0);
        water + (ground + 0.9 - water) * t * t * (3.0 - 2.0 * t)
    })
}

/// Planked deck on two beams with a trestle in the middle of the stream; through a broken plank one sees the water.
fn deck(cfg: &Cfg) -> Manifold {
    let g = cfg.pick(0.2, 0.32);
    let mut cuts: Vec<Manifold> = arange(3.0 - L, L - 1.0, cfg.pick(3.0, 3.8)).into_iter().map(|y| bx(-13.0, 13.0, y - g, y + g, ZD - 0.4, ZD + 1.0)).collect();
    cuts.push(plan(&[[1.4, -6.4], [11.4, -6.0], [11.4, -3.2], [3.4, -3.4], [4.6, -4.8]], 0.5, ZD + 1.0).translate(0.0, 0.0, 3.0));
    let beam = |x: f64| bx(x - 1.2, x + 1.2, -YA - 0.5, YA + 0.5, 4.2, 6.2);
    let mut trestle = vec![bx(1.0 - W, W - 1.0, 0.0, 2.6, 3.4, 6.2)];
    trestle.extend([-11.0, 0.0, 11.0].map(|x| cyl(x, 1.3, 0.8, 1.3, 3.4, cfg.seg(20))));
    union(&[vec![diff(&union(&[bx(-W, W, -L, L, 6.0, ZD), beam(-12.4), beam(12.4)]), &cuts)], trestle].concat())
}

/// Stone abutment at +Y with the ramp up to the deck.
fn abutment(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (x, y1) = (W + 0.4, L);
    let mut parts = vec![bx(-x, x, YA, y1, 0.6, ZD - 0.4)];
    for (face, l) in [("front", 2.0 * x), ("left", y1 - YA), ("right", y1 - YA)] {
        let skin = stone(cfg, l, 1.2, ZD - 0.4, rng, (face == "front") as i64);
        parts.push(face_xf(&skin, face, -x, x, YA, y1));
    }
    // earth ramp between curbs, with battens for the hooves
    let (foot, low) = (HY - 0.9, ZG);
    let ramp = |lift: f64| [[y1 - 0.4, 0.6], [foot, 0.6], [foot, low - 0.3 + lift], [y1, ZD + lift], [y1 - 0.4, ZD + lift]];
    parts.push(prism(&ramp(0.0), -13.4, 13.4));
    parts.extend([-1.0, 1.0].map(|s| prism(&ramp(0.9), s * 14.2 - 1.2, s * 14.2 + 1.2)));
    let slope = (ZD - low + 0.3) / (foot - y1);
    parts.extend([1.6, 4.2, 6.8, 9.4].map(|d| {
        let z = ZD - slope * d;
        let y = y1 + d;
        prism(&[[y - 0.6, z - 0.6], [y + 0.6, z - 0.6], [y + 0.6, z - 0.6 * slope + 0.5], [y - 0.6, z + 0.6 * slope + 0.5]], -13.4, 13.4)
    }));
    union(&parts)
}

/// Side wall in the frame of its face: upright boards between posts, beams and braces, with holes [u, z].
fn side(cfg: &Cfg, holes: &[Vec<[f64; 2]>]) -> Manifold {
    let (pitch, g) = (cfg.pick(2.6, 3.4), cfg.pick(0.2, 0.32));
    let mut cuts = Vec::new();
    for u in arange(pitch - L, L - 1.0, pitch) {
        cuts.push(bx(u - g, u + g, -1.0, 0.35, ZD, ZH));
        cuts.push(bx(u - g, u + g, 1.65, 4.0, ZD, ZH));
    }
    cuts.extend(holes.iter().map(|h| relief(h, 3.0, 6.0)));
    let mut parts = vec![diff(&bx(-L, L, 0.0, 2.0, 6.0, ZH), &cuts)];
    // posts, sill, rail across the gaps, head
    parts.extend([-24.0, -12.0, 0.0, 12.0, 24.0].map(|u: f64| bx((u - 1.3).max(-L), (u + 1.3).min(L), -0.7, T, 6.0, ZH)));
    parts.extend([[6.0, 10.4], [22.4, 24.6], [ZH - 2.6, ZH]].map(|[a, b]| bx(-L, L, -0.6, T, a, b)));
    for (a, b) in [(-12.6, -23.4), (12.6, 23.4)] {
        parts.push(brace(a, 9.6, b, 23.0, 1.8));
        parts.push(brace(b, 24.0, a, ZH - 1.4, 1.8));
    }
    // one of the boards hangs by its last nail
    parts.push(bx(-1.2, 1.2, -1.7, 0.4, -9.0, 0.8).rotate(0.0, 14.0, 0.0).translate(-6.0, 0.0, 34.0));
    union(&parts)
}

/// Frame of the end at -Y: beam 30.8 mm over the deck, a lantern on a bracket.
fn portal(cfg: &Cfg) -> Manifold {
    let mut parts = vec![bx(-W, W, -L, 2.6 - L, ZD + 30.8, ZH)];
    let (x, z, r) = (14.0, 34.0, cfg.pick(0.65, 0.8));
    parts.push(rod(v(x, 0.6 - L, z), v(x, -L - 5.0, z), r, 14));
    parts.push(rod(v(x, 0.6 - L, z - 4.6), v(x, -L - 3.4, z), r, 14));
    parts.push(hung_lantern(cfg, v(x, -L - 4.4, z - 0.4)));
    union(&parts)
}

/// Rocks, reeds and a drowned hand along the stream on both sides of the bridge.
fn banks(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut parts = Vec::new();
    for [x, y, r, h] in [
        [-20.6, -7.4, 2.2, 2.8], [-22.4, 5.0, 1.7, 2.0], [19.6, 8.8, 2.4, 3.0], [21.8, -8.8, 1.6, 2.2],
        [-19.4, 18.6, 2.0, 3.4], [20.4, -20.6, 2.2, 3.6], [6.0, -9.4, 1.8, 2.0], [-7.0, 9.4, 1.7, 1.9],
    ] {
        let yaw = rng.uniform(0.0, 180.0);
        parts.push(rock(cfg, x, y, 1.0, r, r * 0.8, h, rng, yaw));
    }
    for [x, y] in [[-19.2, 10.8], [19.2, -12.0], [-19.2, -12.4]] {
        parts.push(reeds(cfg, x, y, 7, rng, 1.8, 1.7, [6.0, 11.0]));
    }
    parts.push(dead_hand(cfg).rotate(0.0, 0.0, 60.0).translate(20.4, 0.6, WATER));
    parts.push(leaves(cfg, 14, [HX, HY, ZG + 0.9], rng, |x, y| y.abs() > STREAM + 5.0 && x.abs() > W + 3.0));
    union(&parts)
}

//! Haunted Gothic Town (#141), batch 6: Covered Bridge (#157), 3x2. A boarded timber bridge with a passage 26 mm wide and more
//! than 30 mm high over a dark stream; some boards of its sides and one of its deck are gone. Lanterns at both ends. The
//! sagging roof lifts off.
//!
//! Detail pass (#2574): somebody drowned lies under the bridge, and both hands are busy. In front an angler has hooked one of
//! them: it has closed on the line and pulls. The angler leans back with both heels dug in, the terrier hangs on to the coat
//! tail. Behind the bridge the other hand scratches a cat behind the ears.
//!
//! Units mm, Z up, front = -Y. Modeled with the bridge along Y, then turned: local (x, y) is (y, -x). Prints: base, roof.
use crate::geom::{M3, V3, rot, v};
use crate::kits::capital::relief;
use crate::kits::folk::{Mouth, face, grip, shoe};
use crate::kits::forest::rock;
use crate::kits::gothic::{Roof, ZG, dead_ivy, stone, window};
use crate::kits::gothic_outskirts::{earth, hung_lantern, leaves, roof_patch};
use crate::kits::limbs::{FlatCone, chain};
use crate::kits::mountain::face_xf;
use crate::kits::place::{Local, two_bone};
use crate::kits::ruin_props::plan;
use crate::kits::sculpt::vine;
use crate::kits::swamp::reeds;
use crate::kits::underdark::filled;
use crate::kits::village::{G, T, arange, bounds, bx, cyl, diff, prism, rod, solid, union};
use crate::kits::village_walls::brace;
use crate::noise::Noise2;
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Op, Ring, Sphere, add, sub};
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
/// Rock in the stream behind the bridge.
const CAT_ROCK: [f64; 2] = [19.6, 8.8];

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
    let (banks, seat) = banks(cfg, rng);
    base.push(banks);
    // the figures stand in the frame of the finished piece
    let mut scene = angler(cfg);
    scene.extend(terrier(cfg));
    scene.extend(hooked_hand(cfg));
    let mut petting = cat(cfg, seat);
    petting.extend(petting_hand(cfg, seat));
    let base = union(&[turned(union(&base)), sculpted(cfg, &scene), sculpted(cfg, &petting)]);
    filled(vec![("base", base), ("roof", turned(union(&[roof.build(cfg, rng), patch])))])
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

/// Rocks, reeds and leaves along the stream on both sides of the bridge, and the top of the rock that the cat sits on.
fn banks(cfg: &Cfg, rng: &mut Rng) -> (Manifold, f64) {
    let mut parts = Vec::new();
    let mut seat = 0.0;
    for [x, y, r, h] in [
        [-20.6, -7.4, 2.2, 2.8], [-22.4, 5.0, 1.7, 2.0], [CAT_ROCK[0], CAT_ROCK[1], 2.4, 3.0], [21.8, -8.8, 1.6, 2.2],
        [-19.4, 18.6, 2.0, 3.4], [20.4, -20.6, 2.2, 3.6], [6.0, -9.4, 1.8, 2.0], [-7.0, 9.4, 1.7, 1.9],
    ] {
        let yaw = rng.uniform(0.0, 180.0);
        let stone = rock(cfg, x, y, 1.0, r, r * 0.8, h, rng, yaw);
        if [x, y] == CAT_ROCK {
            seat = bounds(&stone)[5];
        }
        parts.push(stone);
    }
    for [x, y] in [[-19.2, 10.8], [19.2, -12.0], [-19.2, -12.4]] {
        parts.push(reeds(cfg, x, y, 7, rng, 1.8, 1.7, [6.0, 11.0]));
    }
    parts.push(leaves(cfg, 14, [HX, HY, ZG + 0.9], rng, |x, y| y.abs() > STREAM + 5.0 && x.abs() > W + 3.0));
    (union(&parts), seat)
}

// ---------------------------------------------------------------- the drowned, the angler, the terrier and the cat
// All of these in the frame of the finished piece: front = -Y, the stream runs along y at x = 0.

fn sculpted(cfg: &Cfg, ops: &[Op]) -> Manifold {
    solid(Field::from_ops(ops, cfg.vox(0.1), 0.6))
}

/// The angler on the right bank, facing the stream: x of the frame points to the viewer.
fn angler_frame() -> Local {
    Local::new(v(21.5, -21.0, 2.8), rot(0.0, 0.0, -90.0), 1.0)
}

/// The angler's trunk, leaning back: origin at the hips, z along the spine.
fn trunk() -> Local {
    let a = angler_frame();
    Local::new(a.p(0.0, 1.0, 10.0), a.r * rot(-26.6, 0.0, 0.0), 1.0)
}

/// Tip of the rod.
fn rod_tip() -> V3 {
    angler_frame().p(0.0, -16.6, 16.0)
}

/// Feet against the bank, seat low, the rod bent double.
fn angler(cfg: &Cfg) -> Vec<Op> {
    let (a, t) = (angler_frame(), trunk());
    let ahead = a.dir(0.0, -1.0, 0.0);
    let mut o = vec![
        add(t.ell([0.0, 0.0, 0.4], [2.6, 2.0, 2.2]), 0.0),
        add(t.ell([0.0, -0.5, 2.8], [2.7, 2.1, 2.6]), 0.6),
        add(t.ell([0.0, -0.1, 5.6], [3.0, 2.1, 3.3]), 0.8),
        add(t.cone([-2.4, 0.1, 7.6], [2.4, 0.1, 7.6], 1.35, 1.35), 0.5),
        add(t.cone([0.0, 0.0, 8.2], [0.0, -0.6, 10.2], 1.15, 1.1), 0.3),
        // scarf
        add(Ring(t.p(0.0, -0.2, 9.0), t.dir(0.0, -0.25, 1.0), 1.25, cfg.pick(0.5, 0.6)), 0.1),
    ];
    for (y, z) in [(-2.55, 2.4), (-2.45, 4.2), (-1.95, 6.6)] {
        o.push(add(t.sphere([0.0, y, z], cfg.pick(0.34, 0.5)), 0.03)); // button
    }
    // strap of the creel over the right shoulder, the creel on the left hip
    let strap = [[-2.0, -0.9, 8.4], [-1.3, -1.75, 6.8], [0.4, -2.2, 4.8], [1.9, -1.75, 2.9], [2.6, -0.4, 1.6]];
    o.push(add(t.vine(&strap, &[cfg.pick(0.38, 0.5); 5]), 0.05));
    let c = Local::new(t.p(2.7, 0.6, 0.6), a.r, 1.0);
    o.push(add(c.ell([0.0, 0.0, -0.3], [1.15, 1.7, 1.45]), 0.08));
    o.push(add(c.cuboid([0.0, 0.0, 1.0], [1.05, 1.5, cfg.pick(0.35, 0.5)], 0.15), 0.05));
    if !cfg.fdm {
        for z in [-1.0, -0.3, 0.4] {
            // wicker
            let w = 1.0 - ((z + 0.3) / 1.45_f64).powi(2);
            let half = w.sqrt();
            let round = [[0.2, -1.7 * half, z], [1.05 * half, -0.8 * half, z], [1.15 * half, 0.0, z], [1.05 * half, 0.8 * half, z], [0.2, 1.7 * half, z]];
            o.push(add(c.vine(&round, &[0.2; 5]), 0.04));
        }
    }

    for (s, y) in [(-1.0, -4.2), (1.0, -5.8)] {
        // leg in breeches down to the calf, then a boot
        let (hip, ankle) = (a.p(1.4 * s, 0.8, 9.6), a.p(1.9 * s, y, 1.25));
        let (knee, ankle) = two_bone(hip, ankle, 5.9, 5.9, a.dir(0.25 * s, -1.0, 0.8));
        o.push(add(Cone(hip, knee, 1.75, 1.3), 0.4));
        o.push(add(Cone(knee, knee.lerp(ankle, 0.5), 1.3, 1.25), 0.2));
        o.push(add(Cone(knee.lerp(ankle, 0.45), ankle, 1.2, 0.95), 0.08));
        o.push(add(Ring(knee.lerp(ankle, 0.47), (ankle - knee).unit(), 1.1, cfg.pick(0.38, 0.5)), 0.05));
        o.extend(shoe(ankle, ahead, 1.0));
        // the earth pushed up before the boot
        o.push(add(Ellipsoid(a.p(1.9 * s, y - 3.0, 0.1), v(0.9, 1.3, 0.85), M3::ID), 0.1));
        // skirt of the coat over the hip
        o.push(add(FlatCone::new(a.p(2.0 * s, 1.0, 10.4), a.p(2.5 * s, 0.8, 6.4), 1.6, 1.9, cfg.pick(0.9, 1.1), a.dir(0.0, 1.0, 0.0)), 0.25));
    }
    // the tail of the coat, drawn out to the terrier's teeth
    let (cloth, across) = (cfg.pick(0.9, 1.1), a.dir(1.0, 0.0, 0.0));
    o.push(add(FlatCone::new(a.p(0.0, 2.2, 9.8), a.p(0.0, 4.4, 5.7), 2.0, 1.4, cloth, across), 0.35));
    o.push(add(FlatCone::new(a.p(0.0, 4.4, 5.7), a.p(0.0, 6.4, 4.75), 1.4, 0.8, cloth, across), 0.15));
    for s in [-1.0, 1.0] {
        let r = cfg.pick(0.3, 0.5);
        o.push(add(Cone(a.p(1.2 * s, 2.6, 9.8), a.p(0.5 * s, 4.7, 5.9), r, r), 0.12)); // fold under strain
    }

    // rod: the butt against the belly, the left hand above the right one
    let line = [[0.3, 1.0, 11.9], [0.2, -0.4, 13.0], [0.0, -4.6, 16.2], [0.0, -8.8, 18.7], [0.0, -12.6, 19.5], [0.0, -15.4, 18.4]];
    let mut line: Vec<V3> = line.map(|[x, y, z]| a.p(x, y, z)).to_vec();
    line.push(rod_tip());
    let thin = cfg.r_haft(0.45);
    o.push(add(vine(&line, &[0.7, 0.68, 0.62, 0.55, thin, thin, thin]), 0.03));
    for (s, at, rh) in [(-1.0, 1, 0.66), (1.0, 2, 0.6)] {
        let hand = line[at];
        let axis = (line[at + 1] - line[at]).unit();
        let shoulder = t.p(2.8 * s, 0.0, 7.6);
        // the back of the hand toward the elbow side
        let out = a.dir(0.8 * s, 0.35, -0.3);
        let (elbow, wrist) = two_bone(shoulder, hand + out * 1.35 + a.dir(0.0, 1.0, 0.1) * 0.7, 4.7, 4.5, a.dir(0.0, 0.2, -1.0));
        o.push(add(Cone(shoulder, elbow, 1.3, 1.05), 0.3));
        o.push(add(Cone(elbow, elbow.lerp(wrist, 0.75), 1.05, 0.95), 0.2));
        o.push(add(Cone(elbow.lerp(wrist, 0.7), wrist, 0.7, 0.62), 0.08));
        o.push(add(Cone(wrist, hand + out * 1.0, 0.62, 0.6), 0.12));
        o.extend(grip(cfg, hand, axis, out, rh, 1.0, 1.0));
    }

    // head, turned a little to the viewer, teeth clenched; the eyes on the water
    let h = Local::new(t.p(0.0, -0.9, 11.3), a.r * rot(10.0, 0.0, 25.0), 0.95);
    o.extend(face(cfg, &h, Mouth::Grit, (-0.15, -0.12), (0.7, 0.45), 0.3));
    // whiskers and hair under the hat
    o.push(add(h.ell([0.0, 0.9, -0.2], [1.8, 1.5, 1.7]), 0.2));
    for s in [-1.0, 1.0] {
        o.push(add(h.cone([1.65 * s, -0.55, -0.4], [1.3 * s, -1.0, -1.6], 0.42, cfg.r_feature(0.35)), 0.12));
        o.push(add(h.cone([0.35 * s, -1.95, 0.82], [1.25 * s, -1.7, 0.62], cfg.r_feature(0.24), cfg.r_feature(0.22)), 0.06)); // brow
    }
    // hat: brim bent up in front, dented crown, band
    let hat = Local::new(h.p(0.0, 0.2, 1.45), h.r * rot(-10.0, 4.0, 0.0), 0.95);
    o.push(add(hat.disc([0.0, 0.0, 0.0], [0.0, 0.0, cfg.pick(0.75, 1.05)], 3.0, 3.1, 0.2), 0.05));
    o.push(add(hat.disc([0.0, 0.1, 0.2], [0.0, 0.2, 3.0], 2.1, 1.55, 0.45), 0.12));
    o.push(sub(hat.ell([0.0, 0.2, 3.5], [0.6, 1.7, 0.85]), 0.3));
    o.push(add(Ring(hat.p(0.0, 0.1, 1.05), hat.dir(0.0, 0.0, 1.0), 1.75, cfg.pick(0.36, 0.5)), 0.05));
    o
}

/// The terrier behind the angler, forelegs braced, the tail of the coat between its teeth.
fn terrier(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(32.6, -21.0, 2.8), rot(0.0, 0.0, -90.0), 1.0);
    let paw = cfg.r_haft(0.5);
    let mut o = vec![
        add(k.ell([0.0, -1.2, 3.6], [1.5, 1.8, 1.65]), 0.0),
        add(k.ell([0.0, 1.8, 4.1], [1.4, 1.9, 1.5]), 0.6),
        add(k.cone([0.0, -1.8, 4.2], [0.0, -2.9, 5.1], 1.2, 1.05), 0.3),
        // tail, stiff with effort
        add(k.vine(&[[0.0, 3.3, 4.9], [0.0, 4.0, 5.9], [0.0, 4.2, 7.2]], &[0.65, 0.5, paw]), 0.2),
        // collar
        add(Ring(k.p(0.0, -2.25, 4.55), k.dir(0.0, -1.1, 0.9), 1.05, cfg.pick(0.35, 0.5)), 0.04),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(k.cone([0.95 * s, -1.4, 3.0], [1.15 * s, -2.6, 1.5], 0.8, 0.58), 0.25));
        o.push(add(k.cone([1.15 * s, -2.6, 1.5], [1.2 * s, -3.5, 0.55], 0.58, paw), 0.1));
        o.push(add(k.ell([1.2 * s, -3.75, 0.42], [0.6, 0.75, 0.48]), 0.1));
        o.push(add(k.ell([1.0 * s, 2.0, 3.2], [0.75, 1.15, 1.35]), 0.25));
        o.push(add(k.cone([1.15 * s, 1.4, 2.5], [1.2 * s, 2.7, 1.6], 0.7, 0.55), 0.15));
        o.push(add(k.cone([1.2 * s, 2.7, 1.6], [1.2 * s, 1.9, 0.5], 0.55, paw), 0.1));
        o.push(add(k.ell([1.2 * s, 1.6, 0.42], [0.6, 0.8, 0.48]), 0.1));
    }
    // head, the cloth between the jaws
    let h = Local::new(k.p(0.0, -3.1, 5.5), k.r * rot(-6.0, 0.0, 6.0), 1.0);
    o.push(add(h.ell([0.0, 0.0, 0.0], [1.2, 1.2, 1.1]), 0.2));
    o.push(add(h.cuboid([0.0, -1.35, -0.2], [0.62, 0.8, 0.34], 0.25), 0.15));
    o.push(add(h.cuboid([0.0, -1.15, -0.85], [0.52, 0.7, 0.28], 0.2), 0.12)); // lower jaw
    o.push(add(h.cone([0.0, -1.3, -1.0], [0.0, -1.35, -1.6], 0.42, cfg.r_feature(0.32)), 0.12)); // beard
    o.push(add(h.sphere([0.0, -2.15, 0.05], cfg.pick(0.32, 0.45)), 0.04));
    for s in [-1.0, 1.0] {
        o.push(add(h.cone([0.85 * s, 0.3, 0.75], [1.2 * s, 1.35, 0.7], 0.45, cfg.r_feature(0.35)), 0.08)); // ear, laid back
        o.push(add(h.sphere([0.52 * s, -0.92, 0.4], cfg.pick(0.27, 0.36)), 0.02));
        let r = cfg.r_feature(0.3);
        o.push(add(h.cone([0.3 * s, -1.0, 0.85], [0.85 * s, -0.8, 0.7], r, r), 0.05)); // bushy brow
    }
    o
}

/// Bare, bony forearm from the elbow to the wrist, and the torn sleeve that comes up out of the water at `foot` and ends in
/// rags at the elbow.
fn drowned_arm(cfg: &Cfg, foot: V3, elbow: V3, wrist: V3) -> Vec<Op> {
    let mut o = vec![
        add(Cone(foot, elbow, 1.35, 1.2), 0.0),
        add(Sphere(elbow, 1.0), 0.15),
        add(Cone(elbow, wrist, 0.9, 0.62), 0.1),
        add(Sphere(wrist, 0.74), 0.15),
        // ripples round it
        add(Ring(v(foot[0], foot[1], WATER + 0.05), v(0.0, 0.0, 1.0), 2.1, 0.4), 0.05),
    ];
    // the rags lie along the forearm
    let d = (wrist - elbow).unit();
    let side = d.cross(v(0.0, 1.0, 0.0)).unit();
    let across = d.cross(side);
    for (k, l) in [1.9, 1.2, 2.2, 1.4, 1.7].into_iter().enumerate() {
        let (sn, cs) = (72.0 * k as f64 + 20.0).to_radians().sin_cos();
        let n = side * cs + across * sn;
        o.push(add(Cone(elbow + n * 0.75, elbow + n * 0.85 + d * l, 0.5, cfg.r_feature(0.35)), 0.1));
    }
    o
}

/// The hand on the hook: a fist round the line, leaning away from the angler.
fn hooked_hand(cfg: &Cfg) -> Vec<Op> {
    let c = v(0.3, -21.0, 8.4);
    let axis = (rod_tip() - c).unit();
    let out = v(-axis[2], 0.0, axis[0]);
    let wrist = v(0.0, -21.0, 6.9);
    let mut o = drowned_arm(cfg, v(3.6, -21.0, 1.7), v(2.7, -21.0, 3.2), wrist);
    let r = cfg.r_haft(0.45);
    o.extend(grip(cfg, c, axis, out, r, 1.1, 1.0));
    o.push(add(Cone(wrist, c + out * 0.7 - axis * 0.5, 0.68, 0.62), 0.15));
    o.push(add(Cone(c - axis * 1.2, rod_tip(), r, r), 0.03));
    // the loose end, a float on it
    let end = [c - axis * 1.2, v(-0.5, -22.4, 6.2), v(-1.0, -23.2, 4.0), v(-1.2, -23.3, 1.5)];
    o.push(add(vine(&end, &[r; 4]), 0.03));
    o.push(add(Ellipsoid(v(-1.2, -23.3, 2.0), v(0.85, 0.85, 1.1), M3::ID), 0.05));
    o
}

/// The cat on its rock, whose top is at `seat`: it faces away from the bridge and leans into the hand, eyes shut.
fn cat(cfg: &Cfg, seat: f64) -> Vec<Op> {
    // the rock is given in the frame of the bridge
    let k = Local::new(v(-CAT_ROCK[1], CAT_ROCK[0] - 0.3, seat - 0.4), rot(0.0, 0.0, 180.0), 1.0);
    let r = cfg.r_haft(0.45);
    let mut o = vec![
        // reaches into the rock, so that nothing is hollow under it
        add(k.cone([0.0, 0.1, -0.6], [0.0, 0.3, 1.0], 1.1, 1.3), 0.0),
        add(k.ell([0.0, 0.6, 1.8], [1.4, 1.4, 1.8]), 0.2),
        add(k.cone([0.0, 0.3, 2.6], [-0.2, -0.4, 4.5], 1.15, 0.85), 0.4),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(k.ell([0.95 * s, 0.5, 1.0], [0.7, 1.15, 1.05]), 0.15));
        o.push(add(k.ell([1.0 * s, -0.6, 0.35], [0.42, 0.7, 0.42]), 0.08));
        o.push(add(k.cone([0.5 * s, -0.5, 3.0], [0.45 * s, -1.05, 0.4], 0.6, r), 0.15));
        o.push(add(k.ell([0.45 * s, -1.25, 0.35], [0.46, 0.6, 0.4]), 0.08));
    }
    // the tail hangs down the stone, its tip curled up
    let tail = [[0.4, 1.7, 0.7], [1.5, 1.6, 0.4], [2.3, 0.6, -0.5], [2.3, -0.3, -1.5], [2.5, -1.0, -1.2]];
    o.push(add(k.vine(&tail, &[0.6, 0.52, r, r, r]), 0.15));

    let h = Local::new(k.p(-0.35, -0.8, 5.5), k.r * rot(-16.0, -14.0, 0.0), 1.0);
    o.push(add(h.ell([0.0, 0.0, 0.0], [1.15, 1.02, 0.98]), 0.2));
    o.push(add(h.ell([0.0, -0.85, -0.28], [0.58, 0.42, 0.4]), 0.12));
    o.push(add(h.sphere([0.0, -1.25, -0.12], cfg.pick(0.17, 0.3)), 0.04));
    for s in [-1.0, 1.0] {
        o.push(add(h.cone([0.75 * s, 0.1, 0.5], [1.5 * s, 0.15, 0.85], 0.45, cfg.r_feature(0.32)), 0.06)); // ear, pressed aside
        if !cfg.fdm {
            let eye = [[0.2 * s, -0.96, 0.2], [0.48 * s, -0.92, 0.36], [0.76 * s, -0.74, 0.18]];
            o.push(sub(h.vine(&eye, &[0.13; 3]), 0.03));
        }
    }
    o
}

/// The other hand: out of the water beside the rock, bent at the elbow, the fingers on the cat's head.
fn petting_hand(cfg: &Cfg, seat: f64) -> Vec<Op> {
    let z = seat - 0.75;
    let y = CAT_ROCK[0] + 0.4;
    let wrist = v(-5.9, y, z + 7.35);
    let mut o = drowned_arm(cfg, v(-1.0, y + 0.3, 1.7), v(-1.5, y + 0.2, z + 4.7), wrist);
    let palm = v(-7.2, y, z + 6.95);
    o.push(add(Cone(wrist, palm, 0.66, 0.6), 0.15));
    o.push(add(Ellipsoid(palm, v(1.1, 1.15, 0.5), rot(0.0, -14.0, 0.0)), 0.2));
    let f = cfg.pick(0.32, 0.5);
    for (k, w) in cfg.choose(vec![-0.95, -0.32, 0.32, 0.95], vec![-0.95, 0.0, 0.95]).into_iter().enumerate() {
        // each at another moment of the scratching
        let bend = if k % 2 == 0 { 0.0 } else { 0.3 };
        let pts = [v(-7.9, y + w, z + 6.85), v(-9.0, y + 1.1 * w, z + 6.8 + bend), v(-9.9, y + 1.15 * w, z + 5.85 + bend)];
        o.extend(chain(&pts, &[f + 0.06, f + 0.03, f], 0.06));
    }
    // the thumb on the brow
    o.extend(chain(&[v(-6.7, y + 0.6, z + 6.8), v(-7.0, y + 1.2, z + 6.5), v(-7.7, y + 1.3, z + 5.9)], &[f + 0.06, f, f], 0.06));
    o
}

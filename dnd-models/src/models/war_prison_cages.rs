//! Goblinoid War Camp (#189), batch 5: Prisoner Cages (#202), 2x1. A row of three pole cages: one stands open, one is under
//! a hide with a captive in it, and in the last one sits a skeleton. A round cage hangs from the arm of a gibbet beside
//! them; the jailer's stool, whip and keys are in front. The cages are 20 mm high, so captives cannot stand up. One piece, `base`.
//!
//! Detail pass (#2652): the goblin jailer was after the captive's soup. Its head went in between the bars of the middle cage and
//! does not come out again, because of the ears. It pulls with both hands and a foot against the bars; the captive holds the
//! bowl up out of reach and has the goblin by the nose. Its spoon lies in the mud.
//!
//! Units mm, Z up, front = -Y.
use crate::geom::{V3, linspace, rot, v};
use crate::kits::goblin::{self, Mood};
use crate::kits::infernal::bone;
use crate::kits::place::Local;
use crate::kits::steppe_camp::rock;
use crate::kits::underdark::filled;
use crate::kits::village::{G, at, bx, chain, cone, cyl, cyl_y, diff, hull, relief_slab, section, solid, sphere, torus, union};
use crate::kits::village_props::{crow, skull};
use crate::kits::war::{DEEP, Mud, PH, along, clan_mark, iron_plate, log, mud, put, stake, tie, tusk};
use crate::rng::Rng;
use crate::sdf::{Field, Op, Ring, add};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// Half sides of the plate.
const CX: f64 = G;
const CY: f64 = 0.5 * G;
/// Height at which things are set down.
const Z: f64 = PH - 0.3;
/// The corner posts: x of the four pairs, y of the front and back row.
const XS: [f64; 4] = [-23.2, -11.4, 0.4, 12.2];
const Y0: f64 = -2.2;
const Y1: f64 = 10.8;
/// Axis of the logs along the top.
const TOP: f64 = Z + 19.0;
/// Gibbet: x, y of its post, and the middle of the hanging cage.
const GX: f64 = 19.8;
const GY: f64 = 9.0;
const HY: f64 = -3.6;
/// Axis of its arm.
const ARM: f64 = 39.0;
/// Middle of the captive's cage, and where he sits in it.
const MID: f64 = 0.5 * (XS[1] + XS[2]);
const SEAT: V3 = V3([MID, 6.3, PH + 0.3]);

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(202);
    let rng = &mut rng;
    let ground = Mud {
        level: &[[XS[0], XS[3], Y0, Y1], [2.0, 14.0, -12.0, -4.0]],
        ruts: &[],
        prints: &[[-15.0, -8.4, 92.0, 5.4], [-7.6, -8.8, 170.0, 5.4], [-1.0, -7.6, 176.0, 5.4], [19.4, -10.0, 20.0, 5.0]],
        pits: &[],
    };
    let mut parts = vec![mud(cfg, CX, CY, rng, &ground)];
    parts.extend(cages(cfg, rng));
    parts.push(door(cfg, rng));
    parts.extend(inmates(cfg, rng));
    parts.push(stuck_jailer(cfg));
    parts.push(spoon(cfg));
    parts.extend(gibbet(cfg, rng));
    parts.extend(jailer(cfg, rng));
    parts.extend(litter(cfg, rng));
    let m = &union(&parts) ^ &bx(-CX, CX, -CY, CY, 0.0, 70.0);
    filled(vec![("base", m)])
}

/// Radius of a bar: 1.8 mm thick on FDM, twice the limit of the thin-feature audit.
fn bar_r(cfg: &Cfg) -> f64 {
    cfg.pick(0.62, 0.9)
}

/// Panel of n upright bars from p to q (plan) between the heights z0 and z1, with a rail across at each height of `rails`.
fn grille(cfg: &Cfg, p: [f64; 2], q: [f64; 2], n: usize, [z0, z1]: [f64; 2], rails: &[f64], rng: &mut Rng) -> Manifold {
    let on = |t: f64, z: f64| v(p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t, z);
    let mut out = Vec::new();
    for i in 1..=n {
        let t = i as f64 / (n + 1) as f64;
        let bend = v(rng.uniform(-0.25, 0.25), rng.uniform(-0.25, 0.25), 0.0);
        out.push(chain(&[on(t, z0), on(t, 0.5 * (z0 + z1)) + bend, on(t, z1)], &[bar_r(cfg)], 14));
    }
    for &z in rails {
        out.push(log(cfg, on(0.0, z), on(1.0, z + rng.uniform(-0.3, 0.3)), 0.95, rng));
    }
    union(&out)
}

/// The row: posts, logs along the top, bars on all sides and over the top, scrap iron, a hide over the middle cage.
fn cages(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let mut out = Vec::new();
    for x in XS {
        for y in [Y0, Y1] {
            out.push(log(cfg, v(x, y, DEEP), v(x, y, TOP + 0.6), 1.35, rng));
            out.push(tie(cfg, v(x, y, TOP - 2.0), v(0.0, 0.0, 1.0), 1.28));
            // the posts end in points
            out.push(cone(x, y, TOP + 0.4, 1.2, cfg.pick(0.4, 0.55), 3.4, 14));
        }
        // over the partitions
        out.push(log(cfg, v(x, Y0 - 1.4, TOP), v(x, Y1 + 1.2, TOP), 1.05, rng));
        out.push(grille(cfg, [x, Y0], [x, Y1], 3, [DEEP, TOP], &[Z + 0.8, Z + 9.4], rng));
    }
    for y in [Y0, Y1] {
        out.push(log(cfg, v(XS[0] - 1.6, y, TOP - 0.3), v(XS[3] + 1.6, y, TOP - 0.1), 1.15, rng));
    }
    for i in 0..3 {
        let (a, b) = (XS[i], XS[i + 1]);
        out.push(grille(cfg, [a, Y1], [b, Y1], 2, [DEEP, TOP], &[Z + 0.8, Z + 9.4], rng));
        if i > 0 {
            // front of a closed cage: its door has a frame of its own and a lock
            out.push(grille(cfg, [a, Y0], [b, Y0], 2, [DEEP, TOP], &[Z + 0.8, Z + 9.8, Z + 16.0], rng));
            out.push(lock(cfg).translate(b - 2.0, Y0 - 0.9, Z + 9.8));
        }
        for k in 1..=2 {
            let x = a + (b - a) * k as f64 / 3.0;
            out.push(chain(&[v(x, Y0, TOP), v(x, Y1, TOP)], &[bar_r(cfg)], 14));
        }
    }
    out.push(cover(cfg, rng));
    // back: scrap iron over the bars, and the mark of the clan on a board
    let mut back = |m: Manifold, x: f64, z: f64| out.push(m.rotate(0.0, 0.0, 180.0).translate(x, Y1 + 1.0, z));
    back(iron_plate(cfg, 8.4, 5.0, rng), -17.3, Z + 9.6);
    back(iron_plate(cfg, 7.6, 4.4, rng), 6.3, Z + 9.2);
    let board = bx(-3.6, 3.6, -0.8, 0.9, -3.4, 3.4).rotate(0.0, 4.0, 0.0);
    back(union(&[board, clan_mark(cfg, 0, 2.7).translate(0.0, -0.9, 0.0)]).translate(0.0, 0.7, 0.0), -5.5, Z + 9.6);
    out
}

/// Padlock, about 2.8 mm wide, facing -Y; its back is at y = 1.
fn lock(cfg: &Cfg) -> Manifold {
    let body = hull(&[cyl_y(-0.6, -0.4, 0.9, -1.0, 1.0, 14), cyl_y(0.6, -0.4, 0.9, -1.0, 1.0, 14), cyl_y(0.0, -1.2, 0.8, -1.0, 1.0, 14)]);
    let hole = union(&[cyl_y(0.0, -0.4, 0.38, -2.0, -0.6, 10), bx(-0.2, 0.2, -2.0, -0.6, -1.4, -0.4)]);
    let bow = torus(0.9, cfg.pick(0.4, 0.55), 8, 18).rotate(90.0, 0.0, 0.0).translate(0.0, 0.0, 0.7);
    union(&[if cfg.fdm { body } else { diff(&body, &[hole]) }, bow])
}

/// Torn hide thrown over the middle cage.
fn cover(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (a, b) = (XS[1] - 1.0, XS[2] + 1.0);
    let k = rng.uniform(0.0, 6.0);
    let line = |a: f64, b: f64| linspace(a, b, cfg.choose(34, 22)).collect::<Vec<f64>>();
    // it lies on the bars and logs, whose axes are at TOP
    let sheet = relief_slab(&line(a, b), &line(-1.6, Y1 + 1.4), TOP, |x, y| {
        TOP + 1.75 + 0.22 * (0.9 * x + k).sin() + 0.2 * (0.8 * y + 0.5 * x + k).sin()
    });
    let edge = [
        [a + 0.4, 0.4], [a + 2.6, -1.0], [a + 5.0, 0.6], [a + 7.6, -1.4], [a + 10.2, 0.2], [b - 0.4, -0.6], [b - 1.2, 3.6], [b - 0.2, 6.8], [b - 1.4, 9.8],
        [b - 0.4, 12.0], [a + 8.4, 11.2], [a + 5.4, 12.1], [a + 2.4, 11.0], [a + 0.2, 11.8], [a + 1.0, 8.0], [a + 0.1, 4.6],
    ];
    let mut out = vec![&sheet ^ &Manifold::extrude(&section(&edge), 60.0)];
    // a seam across it
    let bar = sphere(1.0, 10).scale(cfg.pick(0.36, 0.55), cfg.pick(1.0, 1.3), 0.5);
    for i in 0..5 {
        out.push(bar.translate(a + 2.4 + 2.1 * i as f64, 5.6, TOP + 1.75));
    }
    // stones keep it down
    for (x, y) in [(a + 2.8, 9.4), (b - 3.0, 2.2)] {
        out.push(rock(cfg, x, y, TOP + 2.3, 1.7, rng, 0.8, 0.12));
    }
    union(&out)
}

/// The door of the left cage, swung out: hinged on the outer front post, its foot drags in the mud.
fn door(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let l = 9.0;
    let (z0, z1) = (Z + 1.4, TOP - 2.4);
    let mut out = vec![
        log(cfg, v(1.6, 0.0, z0 - 1.0), v(1.6, 0.0, z1 + 0.8), 0.95, rng),
        log(cfg, v(l - 0.4, 0.0, DEEP), v(l - 0.4, 0.0, z1 + 0.8), 1.0, rng),
    ];
    for z in [z0 + 0.4, 0.52 * (z0 + z1), z1 - 0.4] {
        out.push(log(cfg, v(0.8, 0.0, z), v(l + 0.3, 0.0, z), 0.9, rng));
    }
    for x in [3.8, 6.2] {
        out.push(chain(&[v(x, 0.0, z0), v(x, 0.0, z1)], &[bar_r(cfg)], 14));
    }
    // iron straps round post and frame
    for z in [z0 + 1.6, z1 - 1.8] {
        out.push(hull(&[cyl(0.0, 0.0, z - 0.7, 1.75, 1.4, 20), cyl(2.0, 0.0, z - 0.7, 1.3, 1.4, 20)]));
    }
    // the open lock hangs on the free side
    out.push(lock(cfg).translate(l - 0.4, -1.1, 0.52 * (z0 + z1) - 0.4));
    union(&out).rotate(0.0, 0.0, -84.0).translate(XS[0], Y0, 0.0)
}

/// Chains and straw in the open cage, a captive in the middle one, a skeleton in the right one.
fn inmates(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let mut out = Vec::new();
    let mid = |i: usize| (XS[i] + XS[i + 1]) / 2.0;
    // straw on every floor
    let straw = cfg.pick(0.38, 0.52);
    for i in 0..3 {
        out.push(sphere(1.0, cfg.seg(24)).scale(4.6, 4.8, 0.9).translate(mid(i), 4.6, PH - 0.1));
        for _ in 0..cfg.choose(14, 8) {
            let (x, y, a) = (mid(i) + rng.uniform(-3.4, 3.4), 4.4 + rng.uniform(-3.6, 3.6), rng.uniform(0.0, PI));
            let d = v(a.cos(), a.sin(), 0.0) * 1.4;
            let q = ((x - mid(i)) / 4.6).powi(2) + ((y - 4.6) / 4.8).powi(2);
            let c = v(x, y, PH - 0.1 + 0.9 * (1.0 - q).max(0.0).sqrt());
            out.push(chain(&[c - d - v(0.0, 0.0, 0.3), c + d], &[straw], 8));
        }
    }
    // shackles on the back wall of the empty cage: a chain down to the ground with an open cuff
    let x = mid(0) - 0.2;
    let link = cfg.pick(0.45, 0.6);
    out.push(chain(&[v(x, Y1 - 0.5, Z + 9.2), v(x, Y1 - 1.7, Z + 6.0), v(x + 0.3, Y1 - 2.2, Z + 2.6), v(x + 0.8, Y1 - 3.8, PH + 0.8), v(x + 0.2, 4.2, PH + 1.0)], &[link], 10));
    for k in 0..4 {
        // thicker links along it
        let z = Z + 8.0 - 1.6 * k as f64;
        out.push(sphere(link + 0.3, 12).translate(x, Y1 - 0.95 - 0.4 * k as f64, z));
    }
    out.push(torus(1.2, link + 0.05, 8, 20).translate(x, 3.0, PH + 1.1));
    out.push(at(&captive(cfg), SEAT));
    out.push(remains(cfg).translate(mid(2), Y1 - 2.6, PH + 0.3));
    out
}

/// The goblin's head in the cage, 0.78 of the size of `goblin::head`: 3.3 mm wide where the bars leave 2.7 (2.1 on FDM). The
/// back of the skull is wedged between the two bars and the ears lie against them from inside.
fn stuck_head() -> Local {
    Local::new(v(MID, -0.85, 8.9), rot(-6.0, 0.0, 180.0), 0.78)
}

/// Man who sits with his knees up, facing -Y, about 11 mm high to the crown. His right hand has the goblin by the nose over his
/// knees, the left one holds his bowl up behind him, out of its reach.
fn captive(cfg: &Cfg) -> Manifold {
    let s = cfg.seg(18);
    let e = |p: [f64; 3], r: [f64; 3]| sphere(1.0, cfg.seg(24)).scale(r[0], r[1], r[2]).translate(p[0], p[1], p[2]);
    let mut out = vec![
        chain(&[v(0.0, 1.2, 1.3), v(0.0, 1.5, 3.6), v(0.0, 0.7, 6.0)], &[1.75, 1.6, 1.55], s),
        hull(&[e([-1.4, 0.7, 6.3], [0.9, 0.9, 0.8]), e([1.4, 0.7, 6.3], [0.9, 0.9, 0.8])]),
        // neck, head, nose, brow, hair and beard
        chain(&[v(0.0, 0.5, 6.6), v(0.0, 0.0, 8.0)], &[0.8], s),
        e([0.0, -0.2, 9.1], [1.25, 1.4, 1.55]),
        e([0.0, -1.6, 8.9], [0.4, 0.5, 0.5]),
        chain(&[v(-0.75, -1.3, 9.5), v(0.75, -1.3, 9.5)], &[0.38], 10),
        hull(&[e([0.0, 0.3, 9.5], [1.45, 1.4, 1.35]), e([0.0, 0.9, 7.4], [1.1, 0.7, 0.7])]),
        hull(&[e([0.0, -1.0, 8.0], [0.95, 0.7, 0.6]), e([0.0, -1.3, 6.7], [0.45, 0.45, 0.45])]),
    ];
    // right arm: thumb and finger on both sides of the tip of the nose
    let nose = stuck_head().p(0.0, -3.3, -0.1) - SEAT;
    let fist = nose + v(-0.1, 1.55, 0.15);
    let mut arm = |shoulder: V3, elbow: V3, hand: V3| {
        out.push(chain(&[shoulder, elbow, hand], &[0.8, 0.7, 0.6], s));
        // cuff
        out.push(along(&torus(0.7, cfg.pick(0.35, 0.5), 8, 16), elbow.lerp(hand, 0.66), hand));
    };
    arm(v(-1.9, 0.6, 6.2), v(-2.6, -1.2, 6.3), fist);
    // left arm: straight up, the bowl on the hand
    let palm = v(3.0, -0.2, 10.3);
    arm(v(1.9, 0.6, 6.2), v(3.7, 0.4, 7.7), palm);
    for q in [-1.0, 1.0] {
        let tip = nose + v(q * cfg.pick(0.55, 0.62), 0.1, 0.0);
        out.push(chain(&[fist + v(q * 0.3, -0.3, 0.0), fist + v(q * 0.75, -0.8, 0.0), tip], &[cfg.pick(0.35, 0.5)], 12));
    }
    let bowl = diff(&cone(0.0, 0.0, -0.4, 0.9, 1.5, 1.5, 20), &[cone(0.0, 0.0, 0.4, cfg.pick(0.5, 0.3), cfg.pick(1.0, 0.7), 1.0, 16)]);
    out.push(at(&bowl, palm + v(0.0, 0.0, 0.75)));
    for q in [-1.0, 1.0] {
        out.push(chain(&[v(q * 0.9, 0.9, 1.1), v(q * 1.15, -2.0, 5.0), v(q * 0.95, -2.3, 0.6)], &[1.1, 0.9, 0.7], s));
        out.push(hull(&[e([q * 0.95, -2.3, 0.4], [0.65, 0.7, 0.6]), e([q * 1.05, -3.6, 0.3], [0.65, 0.7, 0.45])]));
    }
    union(&out)
}

/// The goblin jailer in front of the middle cage, bent forward, its head inside. It stands on its right leg; both fists and
/// the left foot push against the bars. In its frame -Y points into the cage and +X to the left of the row.
fn stuck_jailer(cfg: &Cfg) -> Manifold {
    let k = Local::new(v(MID, -8.0, PH - 0.1), rot(0.0, 0.0, 180.0), 1.0);
    // x of the two bars and y of their axes in this frame
    let (bar, axis) = ((XS[2] - XS[1]) / 6.0, -8.0 - Y0);
    let mut o: Vec<Op> = vec![
        add(k.ell([0.0, 0.2, 4.4], [1.55, 1.4, 1.35]), 0.0),
        add(k.ell([0.0, -1.3, 5.0], [1.65, 1.6, 1.35]), 0.5),
        add(k.ell([0.0, -2.7, 5.8], [1.85, 1.6, 1.4]), 0.5),
        // the neck, between the bars
        add(k.cone([0.0, -3.7, 6.1], [0.0, -6.2, 6.7], 0.95, 0.85), 0.3),
        // belt, and a patch on the seat of its breeches
        add(Ring(k.p(0.0, -0.6, 4.65), k.dir(0.0, -0.93, 0.37), 1.55, cfg.pick(0.32, 0.5)), 0.06),
        add(k.cuboid_r([0.35, 1.4, 4.7], [0.62, 0.35, 0.6], 0.15, rot(12.0, 0.0, 14.0)), 0.04),
        // the leg it stands on
        add(k.cone([-0.75, 0.3, 4.0], [-1.05, -0.8, 2.2], 1.1, 0.82), 0.3),
        add(k.cone([-1.05, -0.8, 2.2], [-0.85, 0.5, 0.6], 0.8, 0.64), 0.15),
        // the leg it pushes with: heel on the bottom rail, sole against the bar
        add(k.cone([0.85, -0.2, 4.3], [2.2, -2.6, 4.4], 1.1, 0.82), 0.3),
        add(k.cone([2.2, -2.6, 4.4], [bar, -4.1, 2.5], 0.8, 0.64), 0.15),
    ];
    // braces that cross on its back
    for s in [-1.0, 1.0] {
        let strap = [[0.95 * s, -0.4, 5.75], [0.0, -1.95, 7.0], [-0.95 * s, -3.0, 7.0], [-1.1 * s, -3.7, 6.4]];
        o.push(add(k.vine(&strap, &[cfg.pick(0.32, 0.5)]), 0.05));
    }
    let toe_r = cfg.r_feature(0.34);
    // heel, ball, and the direction of the toes
    let sole = axis + bar_r(cfg) + 0.42;
    let feet = [([-0.85, 0.6, 0.42], [-0.95, -0.8, 0.35], [0.0, -1.0, -0.05]), ([bar, sole + 0.1, 2.05], [bar, sole, 3.35], [0.0, -0.1, 1.0])];
    for (heel, ball, d) in feet {
        o.push(add(k.cone(heel, ball, 0.66, 0.58), 0.15));
        for t in cfg.choose(vec![-0.5, 0.0, 0.5], vec![-0.5, 0.5]) {
            let toe = |f: f64, l: f64| [ball[0] + f * t, ball[1] + l * d[1], ball[2] + l * d[2]];
            o.push(add(k.cone(toe(0.7, 0.0), toe(1.25, 0.95), 0.4, toe_r), 0.06));
        }
    }
    for s in [-1.0, 1.0] {
        let (elbow, fist) = ([2.85 * s, -3.5, 5.35], [bar * s, axis + 0.25, 5.95]);
        o.push(add(k.cone([1.55 * s, -2.9, 6.3], elbow, 0.92, 0.68), 0.25));
        o.push(add(k.cone(elbow, fist, 0.66, 0.56), 0.12));
        o.push(add(k.sphere(fist, 0.86), 0.12));
        // knuckles
        for z in cfg.choose(vec![-0.5, 0.0, 0.5], vec![]) {
            o.push(add(k.sphere([fist[0] + 0.45 * s, fist[1] + 0.55, fist[2] + z], 0.34), 0.08));
        }
    }
    o.extend(goblin::head(cfg, &stuck_head(), Mood::Wince, [4.8, 0.45, 0.9]));
    solid(Field::from_ops(&o, cfg.vox(0.1), 0.6))
}

/// The jailer's spoon, dropped in the mud beside its foot.
fn spoon(cfg: &Cfg) -> Manifold {
    let (a, b) = (v(-1.9, -8.3, PH + 0.15), v(1.8, -9.6, PH + 0.2));
    let bowl = diff(&sphere(1.0, 20).scale(1.35, 1.0, 0.6), &[sphere(1.0, 16).scale(0.9, 0.6, 0.45).translate(0.0, 0.0, 0.55)]);
    let turn = (b[1] - a[1]).atan2(b[0] - a[0]).to_degrees();
    union(&[chain(&[a, b], &[cfg.pick(0.42, 0.55)], 12), put(&bowl, a[0], a[1], a[2] + 0.1, turn)])
}

/// Skeleton slumped against the back wall, facing -Y.
fn remains(cfg: &Cfg) -> Manifold {
    let mut out = vec![
        chain(&[v(0.0, 0.8, 0.6), v(0.0, 1.5, 3.4), v(0.2, 1.3, 6.4)], &[0.8, 0.7, 0.65], 12),
        sphere(1.0, 16).scale(1.8, 1.0, 0.9).translate(0.0, 0.6, 0.7),
        skull(cfg, 0.5, 0.6, 7.9, 3.0, 14.0),
        bone(cfg, v(-1.9, 1.0, 5.9), v(1.9, 1.0, 5.7), 0.5),
    ];
    for q in [-1.0, 1.0] {
        for z in [3.0, 4.3, 5.5] {
            out.push(tusk(cfg, &[v(0.0, 1.5, z), v(q * 1.6, 1.0, z - 0.1), v(q * 1.7, -0.3, z - 0.5), v(q * 0.5, -0.9, z - 0.8)], 0.5));
        }
        out.push(bone(cfg, v(q * 1.9, 0.9, 5.7), v(q * 2.7, 0.2, 2.6), 0.5));
        out.push(bone(cfg, v(q * 2.7, 0.2, 2.6), v(q * 2.3, -2.2, 0.7), 0.5));
        out.push(bone(cfg, v(q * 1.0, 0.0, 0.8), v(q * 1.7, -3.6, 1.6), 0.55));
        out.push(bone(cfg, v(q * 1.7, -3.6, 1.6), v(q * 1.5, -7.0, 0.5), 0.5));
    }
    union(&out)
}

/// The gibbet: a post with a braced arm and a round cage on a chain, bones on its floor, and a crow that waits.
fn gibbet(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let mut out = vec![
        log(cfg, v(GX, GY, DEEP), v(GX, GY, ARM + 3.0), 1.9, rng),
        log(cfg, v(GX, GY + 2.0, ARM), v(GX, HY - 4.0, ARM + 0.2), 1.5, rng),
        log(cfg, v(GX, GY - 0.6, ARM - 10.4), v(GX, HY + 4.2, ARM - 0.6), 1.15, rng),
        tie(cfg, v(GX, GY, ARM - 2.4), v(0.0, 0.0, 1.0), 1.75),
        tie(cfg, v(GX, GY, ARM + 1.9), v(0.0, 0.0, 1.0), 1.7),
        tie(cfg, v(GX, HY, ARM + 0.1), v(0.0, 1.0, 0.0), 1.36),
        tusk(cfg, &[v(GX, HY - 3.4, ARM), v(GX, HY - 5.4, ARM + 0.6), v(GX, HY - 6.2, ARM + 3.2)], 1.1),
        crow(cfg, GX, 3.4, ARM + 1.35, 200.0),
    ];
    // struts at the foot
    for (dx, dy) in [(-4.0, 0.0), (4.0, 0.4), (0.0, -5.4)] {
        out.push(log(cfg, v(GX + dx, GY + dy, DEEP), v(GX + 0.1 * dx, GY + 0.1 * dy, 9.0), 1.0, rng));
    }
    let c = v(GX, HY, 0.0);
    let on = |x: f64, y: f64, z: f64| c + v(x, y, z);
    let (z0, r, s) = (16.5, bar_r(cfg), cfg.seg(40));
    out.push(cyl(GX, HY, z0, 4.4, 1.3, s));
    out.push(torus(4.4, 0.75, 10, s).translate(GX, HY, z0 + 0.65));
    let n = cfg.choose(8, 7);
    for k in 0..n {
        let (sa, ca) = (2.0 * PI * (k as f64 + 0.5) / n as f64).sin_cos();
        let prof = [[4.1, 0.6], [4.6, 5.4], [4.1, 10.0], [2.4, 13.4], [0.5, 15.0]];
        out.push(chain(&prof.map(|[d, z]| on(d * ca, d * sa, z0 + z)), &[r], 12));
    }
    out.push(torus(4.6, cfg.pick(0.65, 0.85), 10, s).translate(GX, HY, z0 + 5.4));
    out.push(at(&sphere(1.5, 16), on(0.0, 0.0, z0 + 15.0)));
    // chain up to the arm, each link a quarter turn from the next
    let (lr, lt, step) = (1.05, cfg.pick(0.45, 0.6), 1.65);
    let mut z = z0 + 17.0;
    let mut k = 0;
    while z < ARM - 0.9 {
        let ring = torus(lr, lt, 8, 18).rotate(90.0, 0.0, 0.0).rotate(0.0, 0.0, if k % 2 == 0 { 0.0 } else { 90.0 });
        out.push(at(&ring, on(0.0, 0.0, z)));
        z += step;
        k += 1;
    }
    // what is left of the last guest
    let f = z0 + 1.3;
    out.push(at(&skull(cfg, 0.0, 0.0, 0.0, 3.2, 0.0), on(-0.3, -1.6, f + 1.2)));
    out.push(bone(cfg, on(-2.4, 0.6, f + 0.3), on(1.8, 1.6, f + 0.4), 0.55));
    out.push(bone(cfg, on(1.6, -1.6, f + 0.3), on(2.4, 1.6, f + 0.4), 0.55));
    out
}

/// The jailer's place: a stool with a mug, the whip and the keys, each on a hook on a board nailed to a post.
fn jailer(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let mut out = Vec::new();
    // three-legged stool
    let (h, s) = (5.6, cfg.seg(32));
    let mut stool = vec![cyl(0.0, 0.0, h - 1.2, 2.6, 1.2, s)];
    for k in 0..3 {
        let a = 2.0 * PI * k as f64 / 3.0 + 0.5;
        stool.push(log(cfg, v(1.2 * a.cos(), 1.2 * a.sin(), h - 0.9), v(2.3 * a.cos(), 2.3 * a.sin(), -0.5), 0.85, rng));
    }
    stool.push(cone(-0.6, 0.4, h - 0.3, 1.1, 0.95, 2.6, 20));
    stool.push(torus(0.85, cfg.pick(0.35, 0.5), 8, 16).rotate(90.0, 0.0, 0.0).translate(0.5, 0.4, h + 1.0));
    out.push(put(&union(&stool), 8.4, -8.4, Z, 20.0));
    // boards on the posts, their front at y = 0
    let board = |w: f64, z0: f64, z1: f64, a: f64| {
        let m = bx(-w, w, 0.0, 1.6, z0, z1);
        let nails = [[-w + 0.7, z1 - 0.7], [w - 0.7, z1 - 0.7], [-w + 0.7, z0 + 0.7], [w - 0.7, z0 + 0.7]];
        let nails = nails.map(|[x, z]| sphere(cfg.pick(0.42, 0.55), 10).translate(x, 0.0, z));
        let mid = (z0 + z1) / 2.0;
        union(&[vec![m], nails.to_vec()].concat()).translate(0.0, 0.0, -mid).rotate(0.0, a, 0.0).translate(0.0, 0.0, mid)
    };
    let hook = |z: f64| {
        let r = cfg.pick(0.5, 0.65);
        chain(&[v(0.0, 0.6, z), v(0.0, -1.3, z - 0.1), v(0.0, -1.5, z + 0.9)], &[r], 10)
    };
    // whip: three coils over the hook, a plaited grip and a tail with a knot
    let wr = cfg.pick(0.42, 0.55);
    let coil = |r: f64, y: f64, z: f64| torus(r, wr, 8, cfg.seg(28)).rotate(90.0, 0.0, 0.0).translate(0.0, y, z);
    let whip = union(&[
        board(2.9, 6.6, 14.6, 3.0),
        hook(13.0),
        coil(2.3, -0.3, 10.8),
        coil(1.95, -0.7, 11.1),
        coil(1.6, -0.4, 11.5),
        chain(&[v(1.6, -0.3, 9.2), v(2.2, -0.4, 7.0), v(2.0, -0.5, 4.4)], &[0.62, 0.8, 0.85], 12),
        chain(&[v(-1.4, -0.3, 9.0), v(-1.8, -0.3, 7.6), v(-1.0, -0.2, 6.9)], &[wr, wr, wr + 0.15], 10),
    ]);
    out.push(whip.translate(XS[2], Y0 - 2.4, Z));
    // keys on a ring
    let kt = cfg.pick(0.42, 0.55);
    let key = |a: f64| {
        let shaft = union(&[
            torus(0.75, kt, 8, 16).rotate(90.0, 0.0, 0.0).translate(0.0, 0.0, -0.8),
            chain(&[v(0.0, 0.0, -1.5), v(0.0, 0.0, -4.8)], &[kt], 10),
            bx(0.0, 1.35, -kt, kt, -5.0, -4.2),
            bx(0.0, 1.15, -kt, kt, -3.8, -3.1),
        ]);
        shaft.rotate(0.0, a, 0.0)
    };
    let keys = union(&[
        board(2.6, 7.0, 15.4, -4.0),
        hook(14.0),
        torus(1.35, kt, 8, 24).rotate(90.0, 0.0, 0.0).translate(0.0, -0.5, 12.9),
        key(20.0).translate(-0.5, -0.3, 11.9),
        key(-16.0).translate(0.6, -0.3, 11.9),
    ]);
    // lower than the floor of the hanging cage beside it
    out.push(keys.translate(XS[3], Y0 - 2.4, Z - 1.2));
    out
}

/// Bones and stones, a skull on a stake at the left front corner.
fn litter(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let mut out = Vec::new();
    for (x, y, a) in [(-4.6, -10.6, 25.0), (14.6, -10.8, -40.0), (17.4, 1.6, 70.0)] {
        let d = v(f64::to_radians(a).cos(), f64::to_radians(a).sin(), 0.0) * 1.7;
        out.push(bone(cfg, v(x, y, PH + 0.2) - d, v(x, y, PH + 0.2) + d, 0.55));
    }
    for (x, y, r) in [(-18.4, -11.2, 1.4), (24.2, -11.4, 1.4), (24.2, 2.6, 1.4), (3.0, -11.4, 1.3)] {
        out.push(rock(cfg, x, y, PH + 0.2, r, rng, 0.9, 0.2));
    }
    let p: V3 = v(-9.6, -10.2, 0.0);
    out.push(stake(cfg, p.with_z(DEEP), p.with_z(14.0), 0.95));
    out.push(skull(cfg, p[0], p[1] - 0.2, 12.4, 3.0, 8.0));
    out.push(tie(cfg, p.with_z(9.8), v(0.0, 0.0, 1.0), 0.98));
    out
}

//! Goblinoid War Camp (#189), batch 2: Wolf and Worg Pens (#195), 3x2. Three pens in a row behind spiked gates: a wolf
//! sleeps in the first, one howls in the second, and the third is open and has room for a 25 mm base. In the yard in front
//! are a rail with goblin saddles, a feeding post and gnawed bones. It is feeding time: a goblin and a wolf pup pull at
//! the same bone in front of the open pen, and another pup sleeps on the back of the sleeping wolf. Pieces: `base`; `roof`,
//! a lean-to of planks and scrap iron over the back of the pens, which lifts off.
//!
//! Units mm, Z up, front = -Y.
use crate::geom::v;
use crate::kits::infernal::{bone, horned_skull};
use crate::kits::steppe_camp::{rack_saddle, rock};
use crate::kits::underdark::filled;
use crate::kits::village::{G, T, bx, chain, diff, hull, make_room, on_face, prism, sphere, torus, union};
use crate::kits::village_props::skull;
use crate::kits::war::{
    DEEP, Gap, LIP, LIP_T, Mud, PH, along, boards, bone_heap, clan_mark, iron_plate, log, mud, put, round_shield, stake, tie, timber_face, tusk,
};
use crate::kits::war_goblin::{Hound, gate, hound, pen_wall};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Half sides of the plate.
const CX: f64 = 1.5 * G;
const CY: f64 = G;
/// Height at which things are set down.
const Z: f64 = PH - 0.3;
/// Outer faces of the pens: half width, back, front line (axis of the gates).
const W: f64 = 36.8;
const BACK: f64 = 23.4;
const FRONT: f64 = -5.5;
/// Walls between the pens (axes): the pens are 18, 18 and 27 mm wide.
const WALLS: [f64; 2] = [-14.7, 5.9];
/// Beam under the front of the roof: y of its axis.
const BEAM: f64 = 4.0;
/// Front end of the high side walls.
const SIDE: f64 = 2.6;
/// Height of the walls between the pens.
const LOW: f64 = 13.0;

/// Height of the inside of the roof at y: 26 mm over the beam, rising by 30 degrees to the back.
fn under(y: f64) -> f64 {
    26.0 + (y - BEAM) * 0.5774
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(195);
    let base = base(cfg, &mut rng);
    let mut pieces = vec![("base", base), ("roof", roof(cfg, &mut rng))];
    make_room(&mut pieces, "roof", "base", 40.0, 60.0);
    filled(pieces)
}

fn base(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let ground = Mud {
        level: &[[8.0, 34.0, FRONT, 21.0]],
        ruts: &[],
        // paws and small boots
        prints: &[
            [15.0, -20.0, 90.0, 2.6], [18.4, -17.0, 94.0, 2.6], [15.6, -13.0, 86.0, 2.6], [19.0, -10.0, 92.0, 2.6], [18.0, 2.0, 88.0, 2.6],
            [24.0, 6.0, 60.0, 2.6], [21.0, 13.0, 140.0, 2.6], [-8.0, -22.0, 10.0, 3.4], [-4.4, -20.0, 20.0, 3.4], [-34.0, -10.0, 30.0, 3.4],
            [9.0, -21.0, 60.0, 3.4], [27.0, -22.0, 170.0, 3.4],
        ],
        pits: &[],
    };
    let mut parts = vec![mud(cfg, CX, CY, rng, &ground), shed(cfg, rng)];
    parts.extend(fronts(cfg, rng));
    // the beasts
    parts.push(put(&hound(cfg, Hound::Lying), -25.2, 8.2, Z, 0.0));
    parts.push(put(&hound(cfg, Hound::Howling), -4.4, 4.4, Z, -6.0));
    parts.push(sleeping_pup(cfg).translate(-25.2, 11.4, Z + 6.7));
    parts.extend(tug_of_war(cfg));
    // straw for the third one and a bone it left, in the corner, clear of a 25 mm base
    let nest = sphere(1.0, cfg.seg(28)).scale(2.5, 2.3, 1.5).translate(31.0, 17.9, PH - 0.4);
    parts.push(nest);
    parts.push(bone(cfg, v(29.6, 17.4, PH + 1.0), v(32.4, 18.4, PH + 1.0), 0.6));
    parts.push(put(&saddle_rail(cfg, rng), -24.0, -14.6, 0.0, 4.0));
    parts.push(put(&feeding_post(cfg, rng), -1.6, -14.8, 0.0, 0.0));
    parts.extend(litter(cfg, rng));
    &union(&parts) ^ &bx(-CX, CX, -CY, CY, 0.0, 90.0)
}

/// Back wall, side walls and the beam on its posts, cut off along the plane of the roof; the low walls between the pens.
fn shed(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    // u = -x on the back wall, -y on the left one, y on the right one
    let slits = [Gap::slit(25.0, 19.0), Gap::slit(4.0, 21.0), Gap::slit(-21.0, 18.0)];
    let mut high = vec![on_face(&timber_face(cfg, 2.0 * W, 40.0, rng, &slits, &[15.0]), "back", 2.0 * W, 2.0 * BACK)];
    let (c, l) = (0.5 * (SIDE + BACK), BACK - SIDE);
    for (face, q) in [("left", -1.0), ("right", 1.0)] {
        let m = timber_face(cfg, l, 40.0, rng, &[Gap::slit(1.0 * q, 17.0)], &[13.0]);
        high.push(on_face(&m.translate(q * c, 0.0, 0.0), face, 2.0 * W, 2.0 * BACK));
        high.push(log(cfg, v(q * (W - 0.4), BACK - 0.4, DEEP), v(q * (W - 0.4), BACK - 0.4, 39.0), 1.9, rng));
    }
    let top = under(BEAM) - 0.8;
    high.push(log(cfg, v(-CX, BEAM, top), v(CX, BEAM, top), 1.5, rng));
    let posts = [-W + 1.2, WALLS[0], WALLS[1], W - 1.2];
    for x in posts {
        high.push(log(cfg, v(x, BEAM, DEEP), v(x, BEAM, top), 1.5, rng));
    }
    let roofline = [[-9.0, under(-9.0)], [30.0, under(30.0)], [30.0, 60.0], [-9.0, 60.0]];
    let mut out = vec![diff(&union(&high), &[prism(&roofline, -50.0, 50.0)])];
    out.extend(posts.map(|x| tie(cfg, v(x, BEAM, top - 2.6), v(0.0, 0.0, 1.0), 1.5)));
    // low walls: between the pens as far as the back wall, and in front of the side walls
    for x in WALLS {
        let l = BACK - T + 0.4 - FRONT;
        out.push(put(&pen_wall(cfg, l, LOW, rng), x, FRONT + l / 2.0, 0.0, 90.0));
    }
    for q in [-1.0, 1.0] {
        let l = SIDE + 0.6 - FRONT;
        out.push(put(&pen_wall(cfg, l, LOW, rng), q * (W - 1.2), FRONT + l / 2.0, 0.0, 90.0));
    }
    let mut hang = |m: Manifold, face: &str, u: f64, z: f64| {
        out.push(on_face(&m.translate(u, -0.9, z), face, 2.0 * W, 2.0 * BACK));
    };
    for (u, z) in [(-29.0, 27.6), (13.0, 25.0), (-10.6, 6.6), (30.0, 7.4)] {
        hang(iron_plate(cfg, 6.4, 4.8, rng), "back", u, z);
    }
    hang(clan_mark(cfg, 2, 4.4), "back", -8.6, 25.4);
    hang(clan_mark(cfg, 0, 4.0), "back", 16.0, 7.6);
    hang(round_shield(cfg, 3.0), "back", -25.4, 7.4);
    hang(clan_mark(cfg, 1, 3.8), "left", -17.6, 24.0);
    hang(iron_plate(cfg, 6.0, 4.6, rng), "left", -10.0, 6.8);
    hang(iron_plate(cfg, 5.6, 5.0, rng), "right", 17.4, 24.6);
    hang(round_shield(cfg, 2.9), "right", 9.6, 7.0);
    // inside the back wall: a ring with a chain for each beast; u = x
    let mut inside = |m: Manifold, u: f64, z: f64| {
        let m = m.translate(u, -0.4, z).rotate(0.0, 0.0, 180.0).translate(0.0, T, 0.0);
        out.push(on_face(&m, "back", 2.0 * W, 2.0 * BACK));
    };
    for u in [-25.0, -4.4, 16.0] {
        inside(tether(cfg), u, 10.0);
    }
    inside(horned_skull(cfg, 0.0, -1.2, 0.0, 1.7, 0.0, true), 25.0, 23.0);
    union(&out)
}

/// Face-local iron plate with a ring, from which a chain hangs down to z = -9.
fn tether(cfg: &Cfg) -> Manifold {
    let (r, wire) = cfg.choose((0.75, 0.42), (0.85, 0.55));
    let mut out = vec![bx(-1.4, 1.4, -0.7, 1.0, -1.4, 1.4)];
    let link = torus(r, wire, 8, 14).scale(1.0, 1.5, 1.0).rotate(90.0, 0.0, 0.0);
    // links turned by 90 degrees by turns, each holding on to the next
    let n = 6;
    for k in 0..n {
        let turn = if k % 2 == 0 { 90.0 } else { 0.0 };
        out.push(link.rotate(0.0, 0.0, turn).translate(0.0, -1.3, -0.4 - 1.6 * k as f64));
    }
    union(&out)
}

/// Front line of the pens: gates between posts, with boards beside those of the two closed pens.
fn fronts(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let mut out = Vec::new();
    let ends = [-W + 1.2, WALLS[0], WALLS[1], W - 1.2];
    for x in ends {
        out.push(log(cfg, v(x, FRONT, DEEP), v(x, FRONT, PH + 17.0), 1.6, rng));
        out.push(skull(cfg, x, FRONT - 0.2, PH + 17.8, 2.8, rng.uniform(-20.0, 20.0)));
    }
    for i in 0..2 {
        let (a, b) = (ends[i], ends[i + 1]);
        let (w, c) = (11.6, 0.5 * (a + b));
        for (p, q) in [(a, c - w / 2.0 - 0.9), (c + w / 2.0 + 0.9, b)] {
            out.push(pen_wall(cfg, q - p, LOW - 1.0, rng).translate(0.5 * (p + q), FRONT, 0.0));
        }
        for x in [c - w / 2.0 - 0.9, c + w / 2.0 + 0.9] {
            out.push(log(cfg, v(x, FRONT, DEEP), v(x, FRONT, PH + 14.4), 1.2, rng));
        }
        out.push(put(&gate(cfg, w, 13.0, true, rng), c - w / 2.0, FRONT, Z, 0.0));
        // a thigh bone as the bolt
        let x = c + w / 2.0;
        out.push(bone(cfg, v(x - 2.8, FRONT - 1.3, PH + 7.4), v(x + 2.6, FRONT - 1.5, PH + 7.8), 0.7));
    }
    // the third pen has two leaves, both open; the spikes of the left one point at whoever comes for the other pens
    out.push(put(&gate(cfg, 12.4, 13.0, true, rng), ends[2] - 0.9, FRONT - 1.0, Z, -91.0));
    let right = gate(cfg, 12.4, 13.0, false, rng).mirror([1.0, 0.0, 0.0]);
    out.push(put(&right, ends[3] + 0.5, FRONT - 1.0, Z, 91.0));
    out
}

/// A goblin leans back and a pup, its rump in the air, pulls the other way, with one bone between them. Along X in the
/// yard in front of the open pen, clear of both leaves of its gate.
fn tug_of_war(cfg: &Cfg) -> Vec<Manifold> {
    let (pup, gob, y) = (20.5, 24.6, -15.5);
    vec![
        put(&bowing_pup(cfg).scale(1.2, 1.2, 1.2), pup, y, Z, 90.0),
        put(&tugging_goblin(cfg).scale(1.3, 1.3, 1.3), gob, y, Z, -90.0),
        // from inside the muzzle to behind the fists
        bone(cfg, v(pup - 0.7, y, Z + 4.55), v(gob + 1.3, y, Z + 5.25), 0.6),
    ]
}

/// Wolf pup in a play bow, facing -Y: forelegs stretched out, rump and tail up. Its jaws close round (0, 0.3, 3.8).
fn bowing_pup(cfg: &Cfg) -> Manifold {
    let s = cfg.seg(16);
    let e = |p: [f64; 3], r: [f64; 3]| sphere(1.0, cfg.seg(20)).scale(r[0], r[1], r[2]).translate(p[0], p[1], p[2]);
    let mut out = vec![
        e([0.0, 1.7, 4.0], [1.5, 1.5, 1.35]),
        chain(&[v(0.0, 1.4, 3.8), v(0.0, 0.1, 3.8)], &[0.85, 0.65], s),
        sphere(cfg.pick(0.45, 0.55), 12).translate(0.0, -0.2, 4.25),
        // neck, chest, back and the raised rump
        chain(&[v(0.0, 2.1, 3.7), v(0.0, 3.8, 3.1)], &[1.25, 1.35], s),
        e([0.0, 4.3, 2.7], [1.8, 1.9, 1.7]),
        chain(&[v(0.0, 4.3, 3.0), v(0.0, 7.4, 3.9)], &[1.55, 1.6], s),
        e([0.0, 7.5, 3.9], [1.9, 1.8, 1.9]),
        // the tail wags up high
        chain(&[v(0.0, 8.5, 4.6), v(0.0, 9.6, 6.2), v(0.0, 9.3, 7.8)], &[0.85, 0.75, cfg.pick(0.5, 0.65)], s),
    ];
    for q in [-1.0, 1.0] {
        out.push(chain(&[v(q * 0.85, 2.0, 4.8), v(q * 1.45, 2.5, 6.5)], &[0.7, cfg.pick(0.35, 0.55)], 12));
        out.push(e([q * 0.65, 0.55, 4.55], [0.35, 0.35, 0.35]));
        out.push(chain(&[v(q * 1.1, 4.0, 2.4), v(q * 1.4, 2.4, 0.5), v(q * 1.4, 1.2, 0.35)], &[0.8, 0.72, 0.7], s));
        out.push(e([q * 1.4, 0.8, 0.4], [0.8, 1.0, 0.65]));
        out.push(chain(&[v(q * 1.3, 7.5, 3.2), v(q * 1.6, 8.6, 1.7), v(q * 1.6, 7.7, 0.3)], &[1.1, 0.8, 0.75], s));
        out.push(e([q * 1.6, 7.2, 0.3], [0.8, 1.1, 0.65]));
    }
    union(&out)
}

/// Goblin that leans back on its heels, facing -Y, both fists round the end of a bone at (0, 0.3, 4).
fn tugging_goblin(cfg: &Cfg) -> Manifold {
    let s = cfg.seg(16);
    let e = |p: [f64; 3], r: [f64; 3]| sphere(1.0, cfg.seg(20)).scale(r[0], r[1], r[2]).translate(p[0], p[1], p[2]);
    let mut out = vec![
        e([0.0, 4.8, 3.2], [1.6, 1.3, 1.3]),
        chain(&[v(0.0, 4.8, 3.4), v(0.0, 5.4, 5.0), v(0.0, 5.7, 6.4)], &[1.4, 1.35, 1.2], s),
        // the flap of the loincloth drags on the ground and props the back
        hull(&[e([0.0, 5.0, 3.0], [1.2, 0.6, 0.6]), e([0.0, 6.0, 0.1], [1.3, 0.6, 0.5])]),
        // head, chin and long nose
        e([0.0, 5.3, 8.3], [1.7, 1.6, 1.55]),
        e([0.0, 4.5, 7.4], [0.95, 0.8, 0.65]),
        chain(&[v(0.0, 4.1, 8.4), v(0.0, 2.9, 7.9)], &[0.55, cfg.pick(0.42, 0.5)], 12),
    ];
    for q in [-1.0, 1.0] {
        // big ears, a heavy brow
        out.push(chain(&[v(q * 1.4, 5.5, 8.4), v(q * 2.5, 5.9, 9.3), v(q * 3.3, 6.2, 10.3)], &[0.85, 0.65, cfg.pick(0.35, 0.55)], 12));
        out.push(chain(&[v(q * 0.2, 3.95, 9.0), v(q * 1.15, 4.15, 9.35)], &[cfg.pick(0.35, 0.55)], 10));
        out.push(chain(&[v(q * 1.3, 5.6, 6.3), v(q * 1.7, 3.3, 4.9), v(q * 0.55, 0.9, 4.1)], &[0.7, 0.58, 0.55], s));
        // one fist in front of the other
        out.push(e([q * 0.4, 0.3 + 0.35 * q, 4.0], [0.75, 0.75, 0.7]));
        // braced legs, heels dug in
        out.push(chain(&[v(q * 0.9, 4.6, 3.0), v(q * 1.6, 2.6, 2.9), v(q * 1.4, 1.5, 0.5)], &[0.9, 0.78, 0.65], s));
        out.push(e([q * 1.4, 0.9, 0.3], [0.75, 1.35, 0.65]));
    }
    // eyes screwed up and teeth clenched
    let mut cut = Vec::new();
    for q in [-1.0, 1.0] {
        cut.push(chain(&[v(q * 0.35, 3.75, 8.6), v(q * 1.0, 3.9, 8.75)], &[cfg.pick(0.18, 0.28)], 8));
    }
    cut.push(chain(&[v(-0.75, 3.75, 7.45), v(0.0, 3.6, 7.3), v(0.75, 3.75, 7.45)], &[cfg.pick(0.2, 0.3)], 8));
    diff(&union(&out), &cut)
}

/// Pup curled up asleep, its chin on its paws and its tail round to its nose. The origin is the middle of its body.
fn sleeping_pup(cfg: &Cfg) -> Manifold {
    let s = cfg.seg(16);
    let e = |p: [f64; 3], r: [f64; 3]| sphere(1.0, cfg.seg(20)).scale(r[0], r[1], r[2]).translate(p[0], p[1], p[2]);
    let mut out = vec![
        e([0.0, 0.6, 1.0], [2.5, 2.3, 1.7]),
        e([-1.1, -1.4, 1.5], [1.4, 1.35, 1.2]),
        chain(&[v(-0.9, -2.1, 1.3), v(0.3, -2.7, 0.9)], &[0.7, 0.55], s),
        chain(&[v(1.9, 1.6, 0.8), v(2.4, -0.6, 0.7), v(1.2, -2.3, 0.7), v(0.1, -2.6, 0.7)], &[0.85, 0.75, 0.65, 0.55], s),
        e([-0.2, -1.9, 0.5], [1.3, 0.8, 0.55]),
    ];
    for q in [-1.0, 1.0] {
        let x = -1.1 + q * 0.85;
        out.push(chain(&[v(x, -1.1, 2.3), v(x + q * 0.5, -0.8, 3.4)], &[0.6, cfg.pick(0.35, 0.55)], 12));
    }
    union(&out)
}

/// Three saddles for goblins on a rail along X, with stirrups that hang down beside it.
fn saddle_rail(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (e, z, r) = (11.0, 11.4, 1.0);
    let mut out = vec![log(cfg, v(-e - 1.2, 0.0, z), v(e + 1.2, 0.0, z), r, rng)];
    for x in [-e, e] {
        for q in [-1.0, 1.0] {
            out.push(log(cfg, v(x, q * 3.4, DEEP), v(x, -q * 0.7, z + 2.6), 1.05, rng));
        }
        out.push(tie(cfg, v(x, 0.0, z), v(1.0, 0.0, 0.0), 1.2));
    }
    let saddle = rack_saddle(cfg, 0.0, 0.0, 0.0, 0.0, 3.8).scale(0.85, 0.85, 0.85);
    for (x, a) in [(-6.6, 3.0), (0.0, 178.0), (6.6, -4.0)] {
        out.push(put(&saddle, x, 0.0, z + r - 0.45, a));
    }
    union(&out)
}

/// Post with a crossbar, meat on its hooks, spikes against climbers and a heap of gnawed bones round its foot.
fn feeding_post(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let h = 25.0;
    let mut out = vec![log(cfg, v(0.0, 0.0, DEEP), v(0.0, 0.0, h), 1.4, rng)];
    out.push(put(&bone_heap(cfg, 4.2, rng), 0.0, 0.0, Z, 40.0));
    out.push(log(cfg, v(-6.4, -1.4, h - 3.4), v(6.4, -1.4, h - 2.8), 1.0, rng));
    out.push(tie(cfg, v(0.0, 0.0, h - 3.0), v(0.0, 0.0, 1.0), 1.4));
    out.push(horned_skull(cfg, 0.0, 0.2, h - 0.8, 1.6, 0.0, true));
    let cord = cfg.pick(0.5, 0.6);
    // a leg of meat and a rack of ribs
    let leg = union(&[
        hull(&[sphere(1.0, 16).scale(1.8, 1.4, 2.1), sphere(0.8, 12).translate(0.0, 0.0, 3.6)]),
        bone(cfg, v(0.0, 0.0, 3.0), v(0.0, 0.0, 5.4), 0.55),
        chain(&[v(0.0, 0.0, 5.2), v(0.0, 0.0, 8.4)], &[cord], 10),
    ]);
    out.push(leg.translate(-4.8, -1.4, h - 11.2));
    let mut ribs = vec![hull(&[sphere(0.9, 14).translate(0.0, 0.0, 0.8), sphere(0.9, 14).translate(0.0, 0.0, 5.4)])];
    for k in 0..4 {
        let z = 1.2 + 1.35 * k as f64;
        for q in [-1.0, 1.0] {
            ribs.push(tusk(cfg, &[v(0.0, 0.0, z), v(q * 1.7, -0.7, z - 0.2), v(q * 2.1, -2.0, z - 1.0)], 0.55));
        }
    }
    ribs.push(chain(&[v(0.0, 0.0, 5.2), v(0.0, 0.0, 8.0)], &[cord], 10));
    out.push(union(&ribs).translate(4.6, -1.4, h - 10.8));
    for k in 0..6 {
        let (a, z) = (1.05 * k as f64 + 0.4, 9.0 + 0.9 * k as f64);
        out.push(stake(cfg, v(0.8 * a.cos(), 0.8 * a.sin(), z), v(3.4 * a.cos(), 3.4 * a.sin(), z + 0.8), 0.6));
    }
    union(&out)
}

fn litter(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let mut out = Vec::new();
    let bones = [
        (-12.4, -20.6, 30.0), (7.6, -23.4, -20.0), (-36.0, -19.6, 80.0), (22.6, -23.4, 8.0), (-10.4, -11.6, 100.0),
        (-33.0, -23.4, 20.0),
    ];
    for (x, y, a) in bones {
        let d = v(f64::to_radians(a).cos(), f64::to_radians(a).sin(), 0.0) * 1.8;
        out.push(bone(cfg, v(x, y, PH + 0.2) - d, v(x, y, PH + 0.2) + d, 0.55));
    }
    for (x, y, r) in [(-36.4, -14.0, 1.7), (36.4, -23.0, 1.9), (30.4, -22.0, 1.4), (-15.0, -23.8, 1.5)] {
        out.push(rock(cfg, x, y, PH + 0.2, r, rng, 0.9, 0.18));
    }
    out.push(skull(cfg, 3.0, -23.2, PH + 0.8, 2.6, 30.0));
    // water trough: a hollowed trunk
    let trunk = log(cfg, v(-29.4, -22.6, PH + 1.3), v(-20.6, -22.6, PH + 1.3), 2.2, rng);
    out.push(diff(&trunk, &[bx(-27.8, -22.2, -23.8, -21.4, PH + 2.0, PH + 9.0)]));
    out
}

fn roof(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    // from the plane of the roof (x along it, y up the slope from its front edge, z out) to its place
    let (y0, y1, e) = (0.6, BACK + 1.2, CX - 0.6);
    let pitch = 0.5774f64.atan();
    let len = (y1 - y0) / pitch.cos();
    let slope = |m: &Manifold| m.rotate(pitch.to_degrees(), 0.0, 0.0).translate(0.0, y0, under(y0));
    let mut out = vec![slope(&bx(-e, e, 0.0, len, 0.0, 1.7))];
    let mut cover = vec![boards(cfg, [-e, e], [-0.9, len + 0.5], rng, [0.5, 1.2], true).rotate(-90.0, 0.0, 0.0)];
    for (x, s, w, h) in [(-27.0, 8.0, 8.0, 6.4), (-3.0, 17.0, 7.6, 6.0), (12.0, 6.4, 7.0, 7.4), (29.0, 15.0, 8.0, 6.6), (-15.0, 21.0, 6.0, 4.6)] {
        cover.push(iron_plate(cfg, w, h, rng).rotate(-90.0, 0.0, 0.0).translate(x, s, 0.8));
    }
    // two poles tied across the planks, stones on them, and the owner's mark
    for f in [0.3, 0.76] {
        cover.push(log(cfg, v(-e - 0.3, f * len, 1.6), v(e + 0.3, f * len + 0.6, 1.6), 1.0, rng));
        cover.extend([-30.0, -18.0, -6.0, 6.0, 18.0, 30.0].map(|x| tie(cfg, v(x, f * len + 0.3, 1.6), v(1.0, 0.0, 0.0), 1.0)));
    }
    for (x, s, r) in [(-20.0, 12.6, 1.9), (4.0, 11.6, 2.1), (21.0, 12.4, 1.8), (-33.0, 14.0, 1.7), (34.0, 5.0, 1.7)] {
        cover.push(rock(cfg, x, s, 1.3, r, rng, 0.85, 0.14));
    }
    cover.push(clan_mark(cfg, 1, 4.6).rotate(-90.0, 0.0, 0.0).translate(-12.0, 12.6, 1.0));
    out.push(slope(&union(&cover).translate(0.0, 0.0, 1.7)));
    // rafters between the beam and the back wall
    for x in [-29.0, -18.0, -7.0, 3.0, 13.0, 23.0] {
        let p = |y: f64| v(x, y, under(y) - 0.2);
        out.push(log(cfg, p(BEAM + 2.6), p(BACK - T - 1.2), 0.95, rng));
    }
    // lips: behind the beam, inside the side walls, and inside the back wall. The boards of the walls stand out by 0.7 mm
    let gap = 1.1;
    let (yb, xs) = (BACK - T - gap, W - T - gap);
    let lip = |a: f64, b: f64, x0: f64, x1: f64| {
        let p = [[a, under(a) - LIP], [b, under(b) - LIP], [b, under(b) + 0.6], [a, under(a) + 0.6]];
        prism(&p, x0, x1)
    };
    let front = BEAM + 2.1;
    out.push(lip(front, front + LIP_T, -xs, xs));
    out.push(lip(yb - LIP_T, yb, -xs, xs));
    for q in [-1.0, 1.0] {
        let (a, b) = (q * xs, q * (xs - LIP_T));
        out.push(lip(front, yb, a.min(b), a.max(b)));
    }
    // over the front edge: tusks at the corners, a skull over the open pen
    for q in [-1.0, 1.0] {
        let (x, y, z) = (q * (e - 2.0), y0, under(y0) + 1.4);
        out.push(tusk(cfg, &[v(x, y + 1.0, z), v(x, y - 2.4, z + 0.6), v(x - q * 0.4, y - 4.0, z + 3.4), v(x - q, y - 3.6, z + 6.4)], 0.95));
    }
    let head = horned_skull(cfg, 0.0, -0.9, 0.0, 1.9, 0.0, true);
    let peg = along(&bx(-0.9, 0.9, -0.9, 0.9, -1.0, 3.0), v(0.0, 0.0, 2.0), v(0.0, 3.0, 2.6));
    out.push(union(&[head, peg]).translate(20.6, y0 - 0.2, under(y0) - 0.8));
    &union(&out) ^ &bx(-CX, CX, -CY, CY, 10.0, 90.0)
}

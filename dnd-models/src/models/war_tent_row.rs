//! Goblinoid War Camp (#189), batch 3: Barracks Tent Row (#197), 3x1. Three matching ridge tents in line. Pieces: `base`,
//! with a trodden floor in each tent, two beds and a pack on it, the drainage ditch, tent pegs, a row of shields, a stack of
//! weapons and the standard of the company; `tent_left`, `tent_middle` and `tent_right`, which lift off. One, two and three
//! strokes on their roofs number them.
//!
//! A bear has gone to bed in the third tent. Its feet stick out of the door, and it hugs one of the two goblins who live
//! there; the other one sits outside on its pack, in a nightcap and a blanket.
//!
//! Units mm, Z up, front = -Y.
use crate::geom::{linspace, v};
use crate::kits::infernal::{bone, horned_skull};
use crate::kits::underdark::filled;
use crate::kits::village::{G, bx, chain, diff, hull, make_room, relief_slab, sphere, union};
use crate::kits::village_base::barrel;
use crate::kits::war::{DEEP, Mud, PH, along, axe, banner, log, mud, put, round_shield, sleeping_place, spear, tie};
use crate::kits::war_yard::{ROPES, STAGGER, TENT_GABLE, TENT_L, pack, soldier_tent, tent_room};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Half sides of the plate.
const CX: f64 = 1.5 * G;
const CY: f64 = 0.5 * G;
/// Distance between two tents, and how far they stand behind the middle of the plate.
const STEP: f64 = 24.6;
const Y: f64 = 3.5;
const TENTS: [(&str, f64); 3] = [("tent_left", -STEP), ("tent_middle", 0.0), ("tent_right", STEP)];
/// The ditch in front of the tents.
const DITCH: f64 = -7.7;
/// Top of the floors in the tents: they stand up inside the hides and keep them in place.
const PAD: f64 = PH + 1.2;
/// Height at which things are set down in front.
const Z: f64 = PH - 0.3;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(197);
    let mut pieces = vec![("base", base(cfg, &mut rng))];
    for (i, (name, x)) in TENTS.into_iter().enumerate() {
        pieces.push((name, soldier_tent(cfg, &mut rng, i + 1, i).translate(x, Y, PH)));
    }
    for (name, _) in TENTS {
        make_room(&mut pieces, name, "base", 40.0, 60.0);
    }
    filled(pieces)
}

fn base(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    // the tents stand on level ground
    let stands = TENTS.map(|(_, x)| [x - 10.9, x + 10.9, Y - 10.2, Y + 9.0, PH]);
    let front = [-38.0, DITCH, 38.0, DITCH];
    let side = |q: f64| [q * STEP / 2.0, 12.4, q * STEP / 2.0, DITCH];
    let ground = Mud {
        level: &[],
        // each is dug twice, down to the bottom of the mud
        ruts: &[front, front, side(-1.0), side(-1.0), side(1.0), side(1.0)],
        prints: &[[-28.6, -10.8, 60.0, 3.8], [4.6, -11.0, 15.0, 3.8], [20.0, -10.8, 165.0, 3.8], [31.0, -10.4, 95.0, 3.6]],
        pits: &stands,
    };
    let mut parts = vec![mud(cfg, CX, CY, rng, &ground)];
    for (_, x) in TENTS {
        parts.extend(quarters(cfg, x, rng));
        // planks over the ditch
        for k in [-1.0, 0.0, 1.0] {
            let (a, b) = (rng.uniform(0.0, 0.6), rng.uniform(0.0, 0.5));
            let plank = bx(-1.12, 1.12, DITCH - 2.6 - a, DITCH + 1.1, 1.4, PH + 0.6 + 0.4 * b);
            parts.push(plank.translate(x + 2.55 * k, 0.0, 0.0));
        }
        // pegs beside the ropes of the tent
        for q in [-1.0, 1.0] {
            for p in ROPES {
                let (px, py) = (x + q * 11.5, Y - p + q * STAGGER);
                parts.push(chain(&[v(px, py, DEEP), v(px + 0.9 * q, py, PH + 2.5)], &[0.65, 0.75], 12));
                parts.push(sphere(0.95, 12).translate(px + 0.9 * q, py, PH + 2.5));
            }
        }
    }
    // the third tent has a guest
    parts.push(bear(cfg).translate(STEP, Y, PAD - 0.1));
    parts.push(hugged_goblin(cfg).translate(STEP, Y, PAD - 0.1));
    parts.push(evicted_goblin(cfg).translate(17.7, -9.3, Z));
    parts.extend(shields(cfg, rng));
    parts.extend(weapons(cfg, STEP / 2.0, -10.0, rng));
    parts.extend(standard(cfg, -33.4, rng));
    parts.push(barrel(cfg, 33.8, -9.9, Z, 2.3, 6.2));
    parts.push(barrel(cfg, 30.1, -10.9, Z, 1.5, 3.8));
    for (x, y, a) in [(8.2, -11.6, 12.0), (-1.5, -11.7, 170.0)] {
        let d = v(f64::to_radians(a).cos(), f64::to_radians(a).sin(), 0.0) * 1.5;
        parts.push(bone(cfg, v(x, y, PH + 0.2) - d, v(x, y, PH + 0.2) + d, 0.5));
    }
    &union(&parts) ^ &bx(-CX, CX, -CY, CY, 0.0, 90.0)
}

/// Floor of trodden earth of the tent at x with a bed on each side and a pack between them, all in the same order.
fn quarters(cfg: &Cfg, x: f64, rng: &mut Rng) -> Vec<Manifold> {
    let (hx, hy) = (tent_room() - 0.35, TENT_L - TENT_GABLE - 0.35);
    let k = rng.uniform(0.0, 6.0);
    let line = |h: f64| linspace(-h, h, cfg.choose(26, 18)).collect::<Vec<f64>>();
    let floor = relief_slab(&line(hx), &line(hy), DEEP, |x, y| PAD + 0.1 * (1.1 * x + k).sin() * (0.9 * y - k).cos());
    let mut out = vec![floor.translate(x, Y, 0.0)];
    for q in [-1.0, 1.0] {
        out.push(put(&sleeping_place(cfg, 5.4, 10.6, rng), x + 4.6 * q, Y, PAD - 0.2, 0.0));
    }
    // in the third tent the bear's head lies where the pack stood
    if x < STEP {
        out.push(put(&pack(cfg), x, Y + 3.8, PAD - 0.3, 0.0));
    }
    out
}

/// Bear asleep on its back across both beds, its snout up and its mouth open, both arms round what lies on its chest. Its
/// feet stick out of the door. The origin is the middle of the tent, on its floor; the door is at -Y. It keeps 0.4 mm away
/// from the hides: 7.1 mm to the sides, 6 mm to the gables, 4.1 mm between the rolled flaps.
fn bear(cfg: &Cfg) -> Manifold {
    let s = cfg.seg(20);
    let e = |p: [f64; 3], r: [f64; 3]| sphere(1.0, cfg.seg(28)).scale(r[0], r[1], r[2]).translate(p[0], p[1], p[2]);
    let mut out = vec![
        // hips, paunch and chest
        e([0.0, -2.2, 3.6], [4.4, 3.2, 3.8]),
        e([0.0, -0.6, 4.2], [4.6, 3.4, 4.3]),
        e([0.0, 1.6, 3.8], [4.2, 2.6, 3.6]),
        // a rolled blanket under the head
        chain(&[v(-3.4, 4.0, 1.5), v(3.4, 4.0, 1.5)], &[1.55], s),
        e([0.0, 3.4, 5.2], [2.5, 2.1, 2.1]),
        // snout with its nose, and the lower jaw, which has dropped
        chain(&[v(0.0, 3.2, 6.4), v(0.0, 3.2, 8.5)], &[1.3, 0.95], s),
        e([0.0, 3.6, 9.2], [0.65, 0.55, 0.5]),
        chain(&[v(0.0, 2.0, 6.4), v(0.0, 1.0, 7.9)], &[0.95, 0.6], s),
        // the tongue hangs out over the jaw to one side
        chain(&[v(0.0, 1.9, 7.3), v(0.5, 1.2, 8.3), v(1.2, 0.8, 7.5)], &[cfg.pick(0.42, 0.5)], 12),
    ];
    for q in [-1.0, 1.0] {
        out.push(e([q * 2.2, 4.4, 6.0], [0.85, 0.6, 0.85]));
        // legs, and the feet on the planks in front of the door
        out.push(chain(&[v(q * 2.1, -3.0, 3.2), v(q * 2.1, -10.4, 1.8)], &[1.7, 1.2], s));
        out.push(e([q * 2.1, -10.6, 2.2], [1.55, 1.0, 2.6]));
        // pads of the sole
        out.push(e([q * 2.1, -11.4, 1.6], [0.95, 0.45, 1.0]));
        let toes: &[[f64; 2]] = cfg.choose(&[[-0.96, 3.3], [-0.34, 3.9], [0.34, 3.9], [0.96, 3.3]], &[[-0.8, 3.4], [0.0, 4.0], [0.8, 3.4]]);
        out.extend(toes.iter().map(|&[x, z]| e([q * 2.1 + x, -11.2, z], [cfg.pick(0.3, 0.36), 0.45, 0.4])));
        // arms, one paw above the other
        let paw = v(-0.3 * q, -4.0, 10.15 + 0.7 * q);
        out.push(chain(&[v(q * 3.4, 1.2, 5.6), v(q * 4.3, -1.6, 8.6), paw], &[1.5, 1.2, 1.05], s));
        for k in [-1.0, 0.0, 1.0] {
            let claw = [paw + v(-0.5 * q, -0.7, 0.55 * k), paw + v(-1.2 * q, -0.85, 0.6 * k)];
            out.push(chain(&claw, &[cfg.pick(0.4, 0.5), cfg.pick(0.28, 0.45)], 10));
        }
    }
    // closed eyes
    let lid = cfg.pick(0.2, 0.3);
    let lids = [-1.0, 1.0].map(|q| chain(&[v(q * 0.75, 4.5, 6.9), v(q * 1.2, 4.3, 6.85), v(q * 1.65, 4.5, 6.4)], &[lid], 8));
    diff(&union(&out), &lids)
}

/// Goblin in the bear's arms like a stuffed toy: it sits on the paunch, looks out of the door with wide eyes and stretches
/// one hand out for help. Same origin as `bear`.
fn hugged_goblin(cfg: &Cfg) -> Manifold {
    let s = cfg.seg(16);
    let e = |p: [f64; 3], r: [f64; 3]| sphere(1.0, cfg.seg(20)).scale(r[0], r[1], r[2]).translate(p[0], p[1], p[2]);
    let mut out = vec![
        chain(&[v(0.0, -2.6, 8.4), v(0.0, -2.2, 11.6)], &[1.35, 1.15], s),
        e([0.0, -2.4, 13.2], [1.65, 1.5, 1.5]),
        e([0.0, -3.1, 12.3], [0.95, 0.8, 0.75]),
        chain(&[v(0.0, -3.7, 13.1), v(0.0, -4.7, 12.8)], &[0.5, cfg.pick(0.4, 0.5)], 12),
    ];
    let mut cut = vec![sphere(cfg.pick(0.38, 0.45), 12).translate(0.0, -3.95, 12.15)];
    for q in [-1.0, 1.0] {
        out.push(chain(&[v(q * 1.4, -2.2, 13.3), v(q * 2.5, -1.9, 14.1), v(q * 3.3, -1.7, 15.0)], &[0.85, 0.65, cfg.pick(0.35, 0.55)], 12));
        out.push(sphere(0.52, 14).translate(q * 0.7, -3.6, 13.75));
        cut.push(sphere(cfg.pick(0.22, 0.3), 10).translate(q * 0.7, -4.12, 13.75));
        // bare legs over the paunch
        out.push(chain(&[v(q * 0.8, -3.0, 8.4), v(q * 1.2, -4.5, 7.5), v(q * 1.3, -4.8, 6.0)], &[0.8, 0.7, 0.6], s));
        out.push(e([q * 1.3, -4.9, 5.7], [0.65, 0.7, 0.6]));
    }
    let hand = v(2.8, -4.5, 13.0);
    out.push(chain(&[v(0.9, -2.5, 11.6), v(2.2, -3.4, 12.0), hand], &[0.65, 0.58, 0.55], s));
    let fingers = cfg.choose(&[-0.45, 0.0, 0.45][..], &[-0.4, 0.4][..]);
    out.extend(fingers.iter().map(|&d| chain(&[hand, hand + v(0.2 + d, -0.35, 0.95)], &[cfg.pick(0.3, 0.45)], 10)));
    diff(&union(&out), &cut)
}

/// Goblin turned out of its bed, 14 mm high with its seat: it sits on its pack in a nightcap, a blanket round its shoulders,
/// its chin on its fists and its bare feet off the ground. Faces -Y; the origin is under the middle of the pack.
fn evicted_goblin(cfg: &Cfg) -> Manifold {
    let s = cfg.seg(16);
    let e = |p: [f64; 3], r: [f64; 3]| sphere(1.0, cfg.seg(20)).scale(r[0], r[1], r[2]).translate(p[0], p[1], p[2]);
    let mut out = vec![
        // the pack stands on the edge of the ditch: a clod of earth under it
        pack(cfg),
        bx(-1.5, 1.5, -1.1, 1.2, DEEP - Z, 0.8),
        e([0.0, 0.0, 6.6], [1.7, 1.4, 1.2]),
        chain(&[v(0.0, 0.0, 6.8), v(0.0, -0.2, 9.4)], &[1.35, 1.1], s),
        // head, chin and long nose
        e([0.0, -0.5, 11.3], [1.7, 1.55, 1.55]),
        e([0.0, -1.2, 10.4], [0.95, 0.8, 0.7]),
        chain(&[v(0.0, -1.8, 11.3), v(0.0, -2.8, 10.8)], &[0.52, cfg.pick(0.42, 0.5)], 12),
        // nightcap: a rolled brim, and its tip with a bobble hangs down to the right
        e([0.0, -0.3, 12.4], [1.7, 1.55, 0.5]),
        chain(&[v(0.0, -0.2, 12.5), v(0.6, 0.1, 13.6), v(1.7, 0.3, 13.6), v(2.4, 0.4, 12.8)], &[1.3, 0.95, 0.65, cfg.pick(0.45, 0.55)], s),
        sphere(0.75, 14).translate(2.6, 0.4, 12.3),
        // blanket over the shoulders and the back
        hull(&[
            sphere(0.8, 14).translate(-1.6, 0.4, 9.3),
            sphere(0.8, 14).translate(1.6, 0.4, 9.3),
            sphere(0.7, 14).translate(-2.2, 0.4, 5.9),
            sphere(0.7, 14).translate(2.2, 0.4, 5.9),
            sphere(0.8, 14).translate(0.0, 0.8, 9.1),
            sphere(0.8, 14).translate(0.0, 1.0, 6.0),
        ]),
    ];
    let mut cut = Vec::new();
    for q in [-1.0, 1.0] {
        // the ears hang down on the blanket
        out.push(chain(&[v(q * 1.4, -0.3, 11.3), v(q * 2.3, -0.1, 10.8), v(q * 2.7, 0.1, 9.8)], &[0.8, 0.65, cfg.pick(0.4, 0.55)], 12));
        // edge of the blanket
        out.push(chain(&[v(q * 1.6, -0.5, 9.2), v(q * 2.1, -0.7, 6.2)], &[0.6, 0.65], 12));
        // elbows on the knees, fists under the chin
        out.push(chain(&[v(q * 1.4, -0.5, 8.9), v(q * 1.3, -2.0, 7.2), v(q * 0.65, -1.8, 9.6)], &[0.6, 0.55, 0.52], s));
        out.push(e([q * 0.65, -1.8, 9.7], [0.62, 0.62, 0.6]));
        // bare legs against the pack
        out.push(chain(&[v(q * 0.9, -0.5, 6.4), v(q * 1.1, -1.9, 6.2), v(q * 1.1, -1.9, 2.8)], &[0.85, 0.72, 0.55], s));
        out.push(e([q * 1.1, -2.2, 2.4], [0.65, 1.0, 0.55]));
        // brows that rise towards the middle, tired eyes
        out.push(chain(&[v(q * 0.35, -1.95, 12.05), v(q * 1.15, -1.75, 11.7)], &[cfg.pick(0.3, 0.45)], 10));
        cut.push(chain(&[v(q * 0.55, -2.0, 11.4), v(q * 1.1, -1.8, 11.25)], &[cfg.pick(0.18, 0.28)], 8));
    }
    // the corners of the mouth point down
    cut.push(chain(&[v(-0.6, -1.85, 10.3), v(0.0, -2.05, 10.65), v(0.6, -1.85, 10.3)], &[cfg.pick(0.18, 0.28)], 8));
    diff(&union(&out), &cut)
}

/// Three shields in a row against a rail, between the first two tents.
fn shields(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let y = -8.7;
    let mut out = vec![log(cfg, v(-20.2, y, 4.5), v(-4.4, y, 4.7), 0.8, rng)];
    for x in [-19.5, -5.1] {
        out.push(log(cfg, v(x, y, DEEP), v(x, y, 6.2), 0.85, rng));
        out.push(tie(cfg, v(x, y, 4.6), v(1.0, 0.0, 0.0), 0.85));
    }
    for x in [-17.1, -12.3, -7.5] {
        out.push(round_shield(cfg, 2.35).scale(1.0, 0.8, 1.0).translate(x, -9.75, 4.1));
    }
    out
}

/// Spears and axes that lean together, tied where they cross.
fn weapons(cfg: &Cfg, x: f64, y: f64, rng: &mut Rng) -> Vec<Manifold> {
    let top = v(x, y, 11.6);
    let foot = |deg: f64| v(x + 2.0 * f64::to_radians(deg).cos(), y + 2.0 * f64::to_radians(deg).sin(), DEEP);
    let mut out = vec![tie(cfg, top, v(0.0, 0.0, 1.0), 1.25)];
    for a in [90.0, 214.0, 326.0] {
        out.push(along(&spear(cfg, 23.0 + rng.uniform(-0.6, 0.6)), foot(a), top));
    }
    // their blades point along the row
    for a in [0.0, 180.0] {
        out.push(along(&axe(cfg, 18.0), foot(a), top));
    }
    out
}

/// Standard of the company: a banner on a pole with a horned skull.
fn standard(cfg: &Cfg, x: f64, rng: &mut Rng) -> Vec<Manifold> {
    let y = -9.8;
    vec![
        log(cfg, v(x, y, DEEP), v(x, y, 31.0), 1.0, rng),
        banner(cfg, 5.2, 12.0, 0, rng).translate(x, y - 1.2, 28.0),
        horned_skull(cfg, x, y, 30.2, 1.5, 0.0, true),
        tie(cfg, v(x, y, 26.0), v(0.0, 0.0, 1.0), 1.0),
    ]
}

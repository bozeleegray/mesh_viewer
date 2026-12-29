//! Goblinoid War Camp (#189), batch 3: Barracks Tent Row (#197), 3x1. Three matching ridge tents in line. Pieces: `base`,
//! with a trodden floor in each tent, two beds and a pack on it, the drainage ditch, tent pegs, a row of shields, a stack of
//! weapons and the standard of the company; `tent_left`, `tent_middle` and `tent_right`, which lift off. One, two and three
//! strokes on their roofs number them.
//!
//! Units mm, Z up, front = -Y.
use crate::geom::{linspace, v};
use crate::kits::infernal::{bone, horned_skull};
use crate::kits::underdark::filled;
use crate::kits::village::{G, bx, chain, make_room, relief_slab, sphere, union};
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
    parts.extend(shields(cfg, rng));
    parts.extend(weapons(cfg, STEP / 2.0, -10.0, rng));
    parts.extend(standard(cfg, -33.4, rng));
    parts.push(barrel(cfg, 33.8, -9.9, Z, 2.3, 6.2));
    parts.push(barrel(cfg, 30.1, -10.9, Z, 1.5, 3.8));
    for (x, y, a) in [(8.2, -11.6, 12.0), (17.4, -11.4, 160.0)] {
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
    out.push(put(&pack(cfg), x, Y + 3.8, PAD - 0.3, 0.0));
    out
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

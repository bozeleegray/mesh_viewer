//! Stockade Gate and Walls (#1539), 3x1 in three one-square modules: a straight wall, a gate and an outer corner, on the land side of
//! the post. Pointed logs stand in front; behind them a fire-step of planks runs on at one height, 47 mm, also over the gate and round
//! the corner. The clips of the wharf join it. The gate is 36 mm high and 16 mm wide, one leaf stands open; over it hang the scales
//! of the trading house between two lanterns. A woodpecker has found the straight wall. A hen broods in the corner. Pieces:
//! straight, gate, corner, clip, clip_2.
use crate::geom::{M3, linspace, v};
use crate::kits::cog::hen;
use crate::kits::place::Local;
use crate::kits::river::*;
use crate::kits::swamp::{barrel, basket, coil, crate_box};
use crate::kits::underdark::filled;
use crate::kits::village::{G, arange, bx, cone, cyl, cyl_x, diff, hull, prism, sphere, torus, union};
use crate::kits::village_join::{dogbone_clip, dogbone_socket};
use crate::kits::village_props::ladder;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Level of the ground, as in the Auction Yard.
const LAND: f64 = 6.0;
/// Beams of the fire-step, and its top.
const BEAM: f64 = LAND + 36.0;
const STEP: f64 = 47.0;
/// Line of the logs, their radius and the distance between them; what stands behind them starts at `BACK`.
const LINE: f64 = -11.15;
const R: f64 = 1.3;
const PITCH: f64 = 2.25;
const BACK: f64 = -9.9;
/// Rear edge of the fire-step and of its beam, and the front of that beam.
const REAR: f64 = 12.5;
const RB: [f64; 2] = [9.2, 11.5];
/// Middle of the posts under it, to either side.
const POST: f64 = 10.9;

const EAST: [f64; 3] = [G / 2.0, MID, 0.0];
const WEST: [f64; 3] = [-G / 2.0, MID, 180.0];
/// End of the corner toward the land: that of a module turned a quarter to the left.
const NORTH: [f64; 3] = [-MID, G / 2.0, 90.0];

/// Pointed log at x on the line y = 0, its shoulder at the height z.
fn stake(cfg: &Cfg, x: f64, z: f64, r: f64, rng: &mut Rng) -> Manifold {
    let s = cfg.seg(20);
    let mut log = &cyl(x, 0.0, 0.5, r, z - 0.5, s) + &cone(x, 0.0, z - 0.05, r, cfg.pick(0.4, 0.55), 3.0, s);
    if !cfg.fdm {
        // cracks in the bark, in front and behind
        for side in [-1.0, 1.0] {
            let (a, l) = (LAND + rng.uniform(2.0, 20.0), rng.uniform(8.0, 18.0));
            let u = x + rng.uniform(-0.4, 0.4);
            log = &log - &bx(u - 0.16, u + 0.16, (side * 0.95 * r).min(side * 2.0 * r), (side * 0.95 * r).max(side * 2.0 * r), a, a + l);
        }
    }
    log
}

/// Logs at the places xs along the front, and the two rails behind them, from x0 to x1. `low`: the logs cut short there.
fn palisade(cfg: &Cfg, xs: &[f64], [x0, x1]: [f64; 2], low: &[usize], rng: &mut Rng) -> Manifold {
    let mut parts: Vec<Manifold> = xs
        .iter()
        .enumerate()
        .map(|(i, &x)| {
            let shoulder = STEP + rng.uniform(6.2, 7.6);
            if low.contains(&i) { &stake(cfg, x, STEP + 6.0, R, rng) ^ &bx(-20.0, 20.0, -5.0, 5.0, 0.0, STEP + 2.6) } else { stake(cfg, x, shoulder, R, rng) }
        })
        .collect();
    // half-logs, spiked to every third one
    for z in [LAND + 11.0, LAND + 26.0] {
        let y = R - 0.5;
        parts.push(prism(&[[y, z - 1.3], [y + 1.3, z], [y + 1.3, z + 0.7], [y + 0.7, z + 1.3], [y, z + 1.3]], x0, x1));
        parts.extend(xs.iter().step_by(3).filter(|x| **x > x0 + 0.8 && **x < x1 - 0.8).map(|&x| sphere(0.55, 12).translate(x, y + 1.25, z + 0.3)));
    }
    union(&parts).translate(0.0, LINE, 0.0)
}

/// Places of the logs of a whole square.
fn row() -> Vec<f64> {
    linspace(-5.0 * PITCH, 5.0 * PITCH, 11).collect()
}

/// Post under the rear beam at (x, y) with a brace that rises at 45 degrees toward `d` (level, along one axis).
fn post(cfg: &Cfg, x: f64, y: f64, d: [f64; 2]) -> Manifold {
    let h = 1.2;
    let l = 9.0;
    let brace = |t: f64, z: f64| bx(-0.8, 0.8, -0.8, 0.8, z, z + 1.4).translate(x + d[0] * t, y + d[1] * t, 0.0);
    let mut parts = vec![bx(x - h, x + h, y - h, y + h, 0.5, BEAM + 0.2), hull(&[brace(0.0, BEAM - l - 1.2), brace(l, BEAM - 1.2)])];
    if !cfg.fdm {
        parts.push(crate::kits::village::lashing(cfg, x, y, LAND + 14.0, 1.35));
    }
    union(&parts)
}

/// The fire-step from the front to the rear, for x0 to x1: planks on three beams along X.
fn step(cfg: &Cfg, x1: f64, rng: &mut Rng) -> Manifold {
    union(&[
        planks(cfg, -END, x1, BACK, REAR, [false, false], rng).translate(0.0, 0.0, STEP - DECK),
        bx(-END, x1, BACK, BACK + 2.4, BEAM, STEP - 1.9),
        bx(-END, x1, MID - 3.7, MID + 3.7, BEAM, STEP - 1.9),
        bx(-END, x1, RB[0], RB[1], BEAM, STEP - 1.9),
    ])
}

fn with_sockets(cfg: &Cfg, m: &Manifold, ends: &[[f64; 3]]) -> Manifold {
    let [depth, bar, r, reach] = JOINT;
    diff(m, &ends.iter().map(|&e| dogbone_socket(cfg, e, STEP, depth, bar, r, reach)).collect::<Vec<_>>())
}

fn straight(cfg: &Cfg) -> Manifold {
    let mut rng = Rng::new(1539);
    let rng = &mut rng;
    let xs = row();
    // the woodpecker works on the side of a log, in the gap that two short ones leave
    let (tree, hole) = (xs[6], STEP + 5.4);
    let bird = Local::new(v(tree - R + 0.1, LINE, hole - 3.35), M3::ID, 1.0);
    let wall = palisade(cfg, &xs, [-END, END], &[4, 5], rng);
    // and has been at the front before
    let r = cfg.pick(0.5, 0.65);
    let holes: Vec<Manifold> = [(6, 44.0), (6, 40.4), (6, 36.8), (7, 42.2), (7, 38.6), (8, 45.8), (3, 41.0), (3, 37.4), (2, 43.6)]
        .map(|(i, z)| sphere(r, 12).scale(1.0, 1.6, 1.0).translate(xs[i], LINE - R, z))
        .to_vec();
    let frame = union(&[step(cfg, END, rng), post(cfg, -POST, 10.35, [0.0, -1.0]), post(cfg, POST, 10.35, [0.0, -1.0])]);
    let spare = |x0: f64, x1: f64, y: f64, z: f64| {
        let s = cfg.seg(20);
        &cyl_x(y, z, 1.2, x0, x1, s) + &cone(0.0, 0.0, 0.0, 1.2, 0.5, 2.6, s).rotate(0.0, 90.0, 0.0).translate(x1 - 0.05, y, z)
    };
    union(&[
        trodden(cfg, [-12.5, 12.5, -12.5, 12.5], LAND, &[], 1539),
        diff(&wall, &holes),
        woodpecker(cfg, &bird),
        with_sockets(cfg, &frame, &[EAST, WEST]),
        // up to the step, on the outside of its beam
        ladder(cfg, [4.4, 11.9, LAND - 1.0], [4.4, 11.9, STEP - 1.0], 6.0, 9, 0.5, 0.5, 0.0),
        // spare logs, already pointed, a cask of water and a rope
        spare(-9.6, 5.4, -7.2, LAND + 0.9),
        spare(-8.4, 6.8, -4.9, LAND + 0.9),
        spare(-9.0, 6.0, -6.0, LAND + 2.8),
        barrel(cfg, -5.0, 6.4, LAND - 0.5, 2.6, 6.4),
        coil(cfg, 8.2, 2.4, LAND - 0.4, 2.6, 3),
    ])
}

/// Leaf of the gate, open: it stands in the plane x = `x`, behind the post, with its boards along Z and its ledges toward -X.
fn leaf(cfg: &Cfg, x: f64) -> Manifold {
    let (y0, y1, z0, z1) = (-8.2, 7.4, LAND + 0.2, BEAM - 0.5);
    let g = cfg.pick(0.17, 0.24);
    let gaps: Vec<Manifold> = arange(y0 + 2.6, y1 - 1.0, 2.6)
        .into_iter()
        .flat_map(|y| [bx(x + 0.45, x + 3.0, y - g, y + g, LAND + 0.9, 60.0), bx(x - 3.0, x - 0.45, y - g, y + g, LAND + 0.9, 60.0)])
        .collect();
    let ledge = |ya: f64, yb: f64, z: f64| bx(x - 1.7, x - 0.6, ya, yb, z, z + 2.0);
    let mut parts = vec![diff(&bx(x - 0.8, x + 0.8, y0, y1, z0, z1), &gaps)];
    parts.extend([LAND + 5.0, LAND + 29.0].map(|z| ledge(y0, y1 - 0.8, z)));
    parts.push(hull(&[ledge(y0 + 0.4, y0 + 2.4, LAND + 6.0), ledge(y1 - 3.4, y1 - 1.4, LAND + 28.4)]));
    // iron straps and a ring on the side toward the passage
    for z in [LAND + 6.0, LAND + 30.0] {
        parts.push(bx(x + 0.6, x + 0.8 + cfg.pick(0.35, 0.5), y0, y1 - 1.6, z - 0.7, z + 0.7));
    }
    parts.push(torus(1.3, cfg.pick(0.45, 0.6), 12, cfg.seg(28)).rotate(0.0, 90.0, 0.0).translate(x + 1.0, y1 - 2.4, LAND + 17.0));
    union(&parts)
}

fn gate(cfg: &Cfg) -> Manifold {
    let mut rng = Rng::new(1540);
    let rng = &mut rng;
    let (inner, top) = (8.0f64, STEP + 8.6);
    let mut parts = vec![trodden(cfg, [-12.5, 12.5, -12.5, 12.5], LAND, &[-4.4, 4.4], 1541)];
    for s in [-1.0f64, 1.0] {
        // the gatepost: a hewn baulk with a cap for its lantern
        let (a, b) = ((s * inner).min(s * END), (s * inner).max(s * END));
        let mut baulk = bx(a, b, -12.45, -7.9, 0.5, top);
        if !cfg.fdm {
            let marks: Vec<Manifold> = arange(LAND + 4.0, top - 3.0, 5.0)
                .into_iter()
                .map(|z| bx(-0.17, 0.17, -1.0, 0.25, -1.2, 1.2).rotate(0.0, rng.uniform(18.0, 40.0), 0.0).translate(0.5 * (a + b), -12.45, z))
                .collect();
            baulk = diff(&baulk, &marks);
        }
        parts.push(baulk);
        let m = [0.5 * (a + b), -10.17];
        parts.push(hull(&[bx(a, b, -12.45, -7.9, top - 0.1, top + 0.1), bx(m[0] - 2.0, m[0] + 2.0, m[1] - 2.0, m[1] + 2.0, top + 1.0, top + 1.2)]));
        parts.push(standing_lantern(cfg).translate(m[0], m[1], top + 1.1));
        parts.push(post(cfg, s * POST, 10.35, [0.0, -1.0]));
    }
    // lintel, and the breastwork over it with the sign
    let g = cfg.pick(0.17, 0.24);
    let high = STEP + 6.6;
    let seams: Vec<Manifold> = arange(-inner + 2.6, inner - 1.0, 2.6)
        .into_iter()
        .flat_map(|x| [bx(x - g, x + g, -12.0, -10.25, STEP - 1.0, high - 1.6), bx(x - g, x + g, -9.75, -9.0, STEP + 0.4, high - 1.6)])
        .collect();
    let breast = diff(&bx(-inner - 0.2, inner + 0.2, -10.6, -9.4, BEAM, high), &seams);
    parts.extend([
        bx(-inner - 0.2, inner + 0.2, -12.0, -8.4, BEAM, BEAM + 3.4),
        breast,
        bx(-inner - 0.2, inner + 0.2, -11.2, -8.9, high - 1.2, high + 0.6),
        trade_sign(cfg, 13.6, 7.4, Emblem::Scales).translate(0.0, -10.5, BEAM + 3.3),
        with_sockets(cfg, &step(cfg, END, rng), &[EAST, WEST]),
        leaf(cfg, -8.8),
        // the bar of the gate leans on the other post
        hull(&[bx(8.4, 10.2, -3.4, -1.6, LAND - 0.4, LAND), bx(8.4, 10.2, -8.0, -7.0, LAND + 22.0, LAND + 23.0)]),
    ]);
    union(&parts)
}

/// Outer corner: the wall comes from the left and turns toward the land; outside is in front and on the right.
fn corner(cfg: &Cfg) -> Manifold {
    let mut rng = Rng::new(1542);
    let rng = &mut rng;
    let xs: Vec<f64> = row().into_iter().take(10).collect();
    let front = palisade(cfg, &xs, [-END, -LINE], &[], rng);
    let side: Vec<f64> = row().into_iter().skip(1).collect();
    let right = palisade(cfg, &side, [LINE, END], &[], rng).rotate(0.0, 0.0, 90.0);
    let inner = -BACK;
    let frame = union(&[
        step(cfg, inner, rng),
        // the beams of the other wall, let into those of the first
        bx(inner - 2.4, inner, BACK, END, BEAM, STEP - 1.9),
        bx(-MID - 3.7, -MID + 3.7, BACK, END, BEAM, STEP - 1.9),
        bx(-RB[1], -RB[0], BACK, END, BEAM, STEP - 1.9),
        post(cfg, -10.35, 10.35, [1.0, 0.0]),
        post(cfg, -10.35, 10.35, [0.0, -1.0]),
    ]);
    // a hen has made her nest in a basket on the crates
    let nest = [4.6, 4.4];
    let z = LAND - 0.4;
    union(&[
        trodden(cfg, [-12.5, 12.5, -12.5, 12.5], LAND, &[], 1543),
        front,
        right,
        // the corner post is thicker and higher
        stake(cfg, 0.0, STEP + 9.0, 1.9, rng).translate(10.6, -10.6, 0.0),
        with_sockets(cfg, &frame, &[WEST, NORTH]),
        crate_box(cfg, nest[0], nest[1], z, 6.4, 8.0),
        basket(cfg, nest[0], nest[1], z + 6.2, 2.4, 3.2, 2.2, 0, None),
        cyl(nest[0], nest[1], z + 6.4, 2.3, 1.2, cfg.seg(24)),
        hen(cfg, &Local::new(v(nest[0], nest[1], z + 7.4), crate::geom::rot(0.0, 0.0, -50.0), 0.95)),
        barrel(cfg, 5.6, -4.8, z, 2.6, 6.4),
        crate_box(cfg, -4.4, -6.0, z, 4.8, -12.0),
        coil(cfg, -4.6, 1.6, z, 2.6, 3),
    ])
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let [depth, bar, r, reach] = JOINT;
    // the clip ends 0.2 mm under the planks
    let clip = |x: f64| dogbone_clip(cfg, x, MID, STEP - depth + 0.01, 0.0, depth, bar, r, reach);
    filled(vec![
        ("straight", straight(cfg).translate(-G, 0.0, 0.0)),
        ("gate", gate(cfg)),
        ("corner", corner(cfg).translate(G, 0.0, 0.0)),
        ("clip", clip(-G / 2.0)),
        ("clip_2", clip(G / 2.0)),
    ])
}

#[cfg(test)]
mod tests {
    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_are_whole_and_fit() {
        crate::kits::river::whole_and_fit(super::build);
    }
}

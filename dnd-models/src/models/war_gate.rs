//! Goblinoid War Camp (#189), batch 7: Spiked War Gate (#207), 3x1. Between two crooked plank towers with archers' decks at
//! 28 and 36 mm an opening 26 mm wide, under a log with a giant horned skull. Its two leaves of pointed poles with iron
//! spikes are pieces of their own: each turns on a pin in a stone and in a ring of the gate post, and stands ajar. Behind
//! the towers' fronts the fire-step of the spike wall goes on, with its sockets at both ends.
//! Pieces: `gate`, `leaf_left`, `leaf_right`.
//!
//! Detail pass (#2659): a stork has built its nest between the horns of the giant skull. The goblin sentry who went up to throw it
//! out now sits in the nest between two chicks, and the stork feeds it too: a frog.
//!
//! Units mm, Z up, front = -Y (the outer side).
use crate::geom::{V3, v};
use crate::kits::infernal::horned_skull;
use crate::kits::steppe_camp::sack;
use crate::kits::underdark::{filled, lathe};
use crate::kits::village::{G, bx, chain, cyl, diff, hull, sphere, torus, union};
use crate::kits::village_base::barrel;
use crate::kits::village_props::ladder;
use crate::kits::war::{
    DEEP, Mood, banner, beast_skull, boards, clan_mark, goblin_head, iron_plate, log, put, round_shield, stake, tie,
};
use crate::kits::war_defense::{
    BACK, HALF, JOINT_Y, PLANK_Y, STEP_Z, decking, ditch, earth, low_stakes, pickets, plank_wall, revetment, sockets, within,
};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Half length of the module.
const HX: f64 = 1.5 * G;
/// Ground in the passage.
const LOW: f64 = 2.3;
/// Inner side of the towers, and where their bank begins.
const TX: f64 = 17.0;
const BX: f64 = 17.4;
/// Gate post, and the axis on which a leaf turns.
const POST: [f64; 2] = [16.6, -9.8];
const PIVOT: [f64; 2] = [14.8, -5.0];
/// Stone with the lower socket: its radius, its top and the floor of the socket.
const STONE_R: f64 = 2.2;
const STONE: f64 = 4.6;
const SOCKET: f64 = 1.7;
/// Ring that holds the leaf above: lower and upper side.
const RING: [f64; 2] = [24.6, 26.4];
/// Radius of the pole of a leaf, and room round it and its pin.
const POLE: f64 = 1.35;
const ROOM: f64 = 0.4;
/// Decks of the left and the right tower.
const DECKS: [f64; 2] = [28.0, 36.0];
/// Middle of the stork's nest, on the crown of the skull, and the floor inside it.
const NEST: V3 = v(0.0, -6.0, 45.2);
const FLOOR: f64 = NEST.0[2] + 2.0;
/// The goblin in it: place and turn (degrees).
const SENTRY: [f64; 3] = [-2.9, -6.2, 50.0];
/// How far the leaves stand open (degrees).
const AJAR: [f64; 2] = [38.0, 64.0];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let rng = &mut Rng::new(207);
    let gate = gate(cfg, rng);
    let left = leaf(cfg, rng).rotate(0.0, 0.0, AJAR[0]).translate(-PIVOT[0], PIVOT[1], 0.0);
    let right = leaf(cfg, rng).mirror([1.0, 0.0, 0.0]).rotate(0.0, 0.0, -AJAR[1]).translate(PIVOT[0], PIVOT[1], 0.0);
    filled(vec![("gate", gate), ("leaf_left", left), ("leaf_right", right)])
}

fn gate(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let prints = [
        [-1.6, -9.6, 86.0, 3.8], [1.8, -5.2, 95.0, 3.8], [-1.4, -0.6, 84.0, 3.8], [1.6, 4.0, 93.0, 3.8], [-1.8, 8.4, 88.0, 3.8],
        [9.4, 6.4, 60.0, 3.4], [-9.8, 3.8, 110.0, 3.4], [24.0, 2.4, 10.0, 3.4], [-25.0, 2.0, 172.0, 3.4], [33.0, 9.0, 200.0, 3.4],
    ];
    let ground = |x: f64, y: f64| {
        let t = ((x.abs() - BX) / 0.6).clamp(0.0, 1.0);
        let rut = 0.6 * (-((x.abs() - 5.4) / 0.9).powi(2)).exp();
        (LOW - rut) * (1.0 - t) + ditch(y) * t
    };
    let mut parts = vec![
        earth(cfg, [-HX, HX], [-HALF, BACK], rng, &prints, ground),
        bx(-HX, HX, BACK - 0.6, HALF - 0.1, 0.0, 1.8),
        tower(cfg, DECKS[0], 0, rng).mirror([1.0, 0.0, 0.0]),
        tower(cfg, DECKS[1], 1, rng),
    ];
    // the log over the opening, its underside more than 30 mm above the ground
    let (a, b) = (v(-18.4, POST[1], 35.8), v(18.4, POST[1], 37.0));
    parts.push(log(cfg, a, b, 1.8, rng));
    for x in [-14.0, -5.6, 5.8, 13.8] {
        parts.push(tie(cfg, a.lerp(b, (x + 18.4) / 36.8), v(1.0, 0.0, 0.0), 1.8));
    }
    // the skull bites on the log; a stump of a pole inside it carries it
    parts.push(beast_skull(cfg, 4.4).translate(0.0, -5.4, 38.5));
    parts.push(log(cfg, v(0.0, -7.6, 36.6), v(0.0, -7.2, 44.0), 1.5, rng));
    parts.push(nest(cfg, &mut Rng::new(2659)));
    parts.push(put(&adopted_sentry(cfg), SENTRY[0], SENTRY[1], FLOOR + 0.1, SENTRY[2]));
    parts.push(stork(cfg));
    parts.extend(CHICKS.map(|[x, y, a]| put(&chick(cfg), x, y, FLOOR, a)));
    let mut cuts = vec![sockets(cfg, &[[HX, JOINT_Y, 0.0], [-HX, JOINT_Y, 180.0]])];
    for x in [-PIVOT[0], PIVOT[0]] {
        cuts.push(cyl(x, PIVOT[1], SOCKET, 1.0 + ROOM, STONE - SOCKET + 1.0, cfg.seg(24)));
        cuts.push(cyl(x, PIVOT[1], RING[0] - 1.0, POLE + ROOM, RING[1] - RING[0] + 2.0, cfg.seg(28)));
    }
    within(&union(&parts), HX, HALF, &cuts)
}

/// The right tower with its gate post, the stone and the ring for a leaf.
fn tower(cfg: &Cfg, deck: f64, k: usize, rng: &mut Rng) -> Manifold {
    let s = cfg.seg(28);
    let (px, py) = (POST[0], POST[1]);
    let mut out = vec![
        log(cfg, v(px, py, DEEP), v(px, py, 41.0), 2.0, rng),
        horned_skull(cfg, px, py, 40.6, 1.6, 0.0, true),
        cyl(PIVOT[0], PIVOT[1], DEEP, STONE_R, STONE - DEEP, s),
        hull(&[cyl(px, py, RING[0], 1.5, RING[1] - RING[0], s), cyl(PIVOT[0], PIVOT[1], RING[0], 3.0, RING[1] - RING[0], s)]),
        revetment(cfg, BX, HX, &[21.0, 33.0]),
        // planks that hold the bank toward the passage
        boards(cfg, [-BACK - 0.6, 8.4], [DEEP, STEP_Z], rng, [0.4, 0.7], false).rotate(0.0, 0.0, -90.0).translate(BX, 0.0, 0.0),
    ];
    // front, with an arrow slit under the deck and a gap in the breastwork
    let top = deck + 9.5;
    let front = plank_wall(cfg, [TX + 0.2, HX], [1.5, top], rng).translate(0.0, PLANK_Y, 0.0);
    let gaps = [bx(26.4, 28.6, -14.0, -5.0, 13.6, 20.0), bx(24.6, 30.4, -14.0, -5.0, deck + 5.0, top + 1.0)];
    out.push(diff(&front, &gaps));
    for ends in [[TX + 0.8, 24.2], [30.8, HX - 0.4]] {
        out.push(pickets(cfg, ends, top, rng).translate(0.0, PLANK_Y, 0.0));
    }
    // deck on two joists and two rear posts, with a notch for the ladder
    let (xa, xb, yb) = (18.7, 36.4, 11.0);
    let mut floor = vec![decking(cfg, [TX, HX], [-8.6, HALF - 0.1], deck, rng)];
    for x in [xa, xb] {
        floor.push(log(cfg, v(x, -9.0, deck - 2.5), v(x, 12.4, deck - 2.5), 1.3, rng));
    }
    floor.push(log(cfg, v(xa, yb, deck - 2.6), v(xb, yb, deck - 2.6), 1.2, rng));
    out.push(diff(&union(&floor), &[bx(24.6, 30.6, 9.4, 14.0, deck - 6.0, deck + 1.0)]));
    for (x, d) in [(xa, 1.0), (xb, -1.0)] {
        out.push(log(cfg, v(x, yb, STEP_Z - 2.0), v(x, yb, deck - 1.2), 1.35, rng));
        out.push(log(cfg, v(x, yb, deck - 8.0), v(x + d * 5.0, yb, deck - 2.6), 0.9, rng));
        out.push(tie(cfg, v(x, yb, deck - 4.6), v(0.0, 0.0, 1.0), 1.4));
    }
    let rungs = ((deck - STEP_Z) / 3.4) as i64;
    out.push(ladder(cfg, [27.6, 6.6, STEP_Z - 0.6], [27.6, 11.0, deck], 6.0, rungs, 0.65, 0.6, 3.4));
    // stores under the deck
    out.push(barrel(cfg, 21.6, -4.4, STEP_Z - 0.5, 2.3, 6.2));
    out.push(sack(cfg, 34.0, -5.0, STEP_Z - 0.5, 170.0, 0.9));
    // outside
    let hang = |m: Manifold, x: f64, z: f64| m.translate(x, PLANK_Y - 0.8, z);
    out.push(hang(banner(cfg, 6.4, 15.0, k, rng), 33.4, deck - 0.6));
    out.push(hang(round_shield(cfg, 3.0), 22.0, deck - 1.4));
    out.push(hang(clan_mark(cfg, 2 - k, 2.7), 22.0, deck - 9.0));
    out.push(hang(iron_plate(cfg, 6.0, 5.0, rng), 22.4, 14.2));
    out.push(hang(iron_plate(cfg, 5.4, 4.0, rng), 27.5, 24.0));
    out.push(low_stakes(cfg, &[19.6, 24.0, 28.4, 32.6, 36.4], rng));
    union(&out)
}

/// A leaf as it hangs on the left, closed: its axis at the origin, 14.3 mm wide toward +X, its outer side to the front.
fn leaf(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let s = cfg.seg(28);
    let mut out = vec![
        cyl(0.0, 0.0, STONE + 0.15, POLE, 27.4 - STONE - 0.15, s),
        cyl(0.0, 0.0, SOCKET + 0.2, 1.0, STONE - SOCKET + 0.2, s),
    ];
    // the first pole stays over the stone and under the ring
    for i in 0..6 {
        let x = 2.5 + 2.13 * i as f64;
        let (lo, hi) = if i == 0 { (STONE + 0.3, 23.8) } else { (LOW + 0.6, rng.uniform(22.6, 26.2)) };
        out.push(stake(cfg, v(x, -0.6, lo), v(x, -0.6, hi), 1.08));
    }
    for z in [8.4, 19.0] {
        out.push(log(cfg, v(-1.0, 0.6, z), v(13.6, 0.6, z + rng.uniform(-0.4, 0.4)), 0.9, rng));
    }
    out.push(log(cfg, v(1.0, 0.6, 8.4), v(12.8, 0.6, 19.0), 0.8, rng));
    out.push(iron_plate(cfg, 10.6, 2.6, rng).translate(8.2, -1.7, 14.2));
    out.push(iron_plate(cfg, 4.4, 3.0, rng).translate(5.2, -1.7, 20.6));
    // iron spikes, above the bases of the figures
    for (x, z) in [(4.6, 10.4), (8.9, 10.8), (13.1, 10.2), (6.7, 17.4), (11.0, 17.8)] {
        out.push(stake(cfg, v(x, -0.4, z), v(x, -5.2, z + 1.4), 0.75));
    }
    union(&out)
}

/// Chicks in the nest: place and turn.
const CHICKS: [[f64; 3]; 2] = [[2.5, -9.6, -60.0], [-0.9, -2.5, 20.0]];

/// The nest: a bowl of mud and sticks that widens at 45 degrees from the crown of the skull to the horns.
fn nest(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let bowl = [[0.0, 0.0], [2.8, 0.0], [6.0, 3.3], [6.0, 4.1], [5.0, 4.2], [4.2, 2.6], [0.0, 2.0]];
    let mut out = vec![lathe(cfg, &bowl, NEST[0], NEST[1], NEST[2], 40)];
    let r = cfg.pick(0.45, 0.6);
    for (ring, n) in [(0, 9), (1, 11), (2, 12)] {
        // sticks laid round the bowl, each a little askew
        let (d, z) = [(4.5, 1.7), (5.6, 2.9), (5.6, 4.0)][ring];
        for k in 0..n {
            let a = std::f64::consts::TAU * (k as f64 + 0.4 * ring as f64) / n as f64 + rng.uniform(-0.15, 0.15);
            let (c, t) = (v(d * a.cos(), d * a.sin(), z), v(-a.sin(), a.cos(), 0.0));
            let (l, up) = (rng.uniform(2.0, 2.9), rng.uniform(-0.35, 0.35));
            out.push(chain(&[NEST + c - t * l - v(0.0, 0.0, up), NEST + c + t * l + v(0.0, 0.0, up)], &[r, 0.8 * r], 8));
        }
    }
    union(&out)
}

/// The goblin sentry among the chicks, facing -Y, sitting on the origin: it squeezes its eyes shut, presses its teeth together and
/// holds up both hands, but the frog has reached its nose.
fn adopted_sentry(cfg: &Cfg) -> Manifold {
    let s = cfg.seg(16);
    let e = |p: [f64; 3], r: [f64; 3]| sphere(1.0, cfg.seg(20)).scale(r[0], r[1], r[2]).translate(p[0], p[1], p[2]);
    let mut out = vec![
        chain(&[v(0.0, 0.0, 1.1), v(0.0, 0.0, 4.0)], &[1.4, 1.2], s),
        // belt
        torus(1.35, cfg.pick(0.35, 0.5), 8, 24).translate(0.0, 0.0, 1.9),
        goblin_head(cfg, Mood::Winces, [v(2.4, 0.4, 0.4), v(3.3, 0.7, 0.9)]).translate(0.0, -0.3, 6.1),
        frog(cfg).translate(0.0, -3.5, 5.6),
    ];
    for q in [-1.0, 1.0] {
        out.push(chain(&[v(q * 0.8, -0.1, 1.0), v(q * 1.4, -2.2, 2.6), v(q * 1.2, -2.9, 0.7)], &[0.88, 0.7, 0.58], s));
        out.push(e([q * 1.25, -3.4, 0.4], [0.7, 1.05, 0.55]));
        let hand = v(q * 2.4, -2.2, 5.1);
        out.push(chain(&[v(q * 1.2, 0.0, 3.9), v(q * 2.6, -0.8, 3.5), hand], &[0.66, 0.58, 0.55], s));
        out.push(e([hand[0], hand[1], hand[2] + 0.2], [0.75, 0.5, 0.75]));
        for t in cfg.choose(vec![-0.7, 0.0, 0.7], vec![-0.55, 0.55]) {
            out.push(chain(&[hand + v(0.7 * t, 0.0, 0.5), hand + v(1.3 * t, -0.2, 1.6)], &[cfg.pick(0.34, 0.5)], 10));
        }
    }
    union(&out)
}

/// Frog that hangs by its back, its belly to +Y; the origin is its middle.
fn frog(cfg: &Cfg) -> Manifold {
    let e = |p: [f64; 3], r: [f64; 3]| sphere(1.0, 18).scale(r[0], r[1], r[2]).translate(p[0], p[1], p[2]);
    let r = cfg.pick(0.36, 0.5);
    let mut out = vec![e([0.0, 0.0, 0.0], [0.9, 0.75, 1.15])];
    for q in [-1.0, 1.0] {
        out.push(sphere(cfg.pick(0.36, 0.45), 10).translate(q * 0.5, -0.4, 0.95));
        out.push(chain(&[v(q * 0.6, 0.0, -0.8), v(q * 1.5, -0.2, -1.4), v(q * 0.9, -0.2, -2.6), v(q * 1.4, -0.5, -3.0)], &[0.48, 0.4, r, r], 10));
        out.push(chain(&[v(q * 0.7, -0.1, 0.4), v(q * 1.5, -0.3, 0.0), v(q * 1.6, -0.4, -0.7)], &[0.4, r], 10));
    }
    union(&out)
}

/// The stork, both feet in the nest, at the goblin's left. Its neck comes round in an S and its bill holds the frog.
fn stork(cfg: &Cfg) -> Manifold {
    let s = cfg.seg(20);
    let e = |p: [f64; 3], r: [f64; 3], a: f64| sphere(1.0, cfg.seg(24)).scale(r[0], r[1], r[2]).rotate(0.0, a, 0.0).translate(p[0], p[1], p[2]);
    let mut out = vec![
        e([5.2, -5.0, 54.8], [3.2, 1.9, 2.1], 14.0),
        // tail
        hull(&[e([6.6, -5.0, 54.5], [1.0, 1.2, 1.0], 0.0), e([9.6, -5.0, 53.2], [0.6, 0.9, 0.45], 20.0)]),
        chain(
            &[v(3.6, -5.1, 55.4), v(2.3, -5.2, 57.0), v(2.5, -5.5, 58.8), v(2.9, -6.4, 60.0), v(2.4, -7.3, 60.0)],
            &[1.45, 1.0, 0.85, 0.85, 0.95],
            s,
        ),
        e([2.2, -7.4, 59.9], [1.2, 1.05, 1.05], 30.0),
    ];
    for q in [-1.0, 1.0] {
        // wings: three rows of feathers, the last ones long
        for (x, z, l) in [(4.4, 55.5, 2.2), (5.6, 54.9, 2.4), (7.0, 54.2, 2.4)] {
            out.push(e([x, -5.0 + 1.65 * q, z], [l, 0.6, 1.15], 22.0));
        }
        // legs with thick knees
        let y = -5.0 + 0.95 * q;
        let leg = cfg.pick(0.55, 0.68);
        out.push(chain(&[v(4.5, y, 53.6), v(4.5, y, 51.0), v(4.2, y, FLOOR + 0.7)], &[0.85, leg, leg], 12));
        out.push(sphere(leg + 0.22, 12).translate(4.5, y, 51.0));
        out.push(chain(&[v(4.2, y, FLOOR + 1.0), v(3.0, y + 0.3 * q, FLOOR + 0.5)], &[leg, 0.8 * leg], 10));
        // eye
        out.push(sphere(cfg.pick(0.36, 0.45), 10).translate(2.15 + 0.47 * q, -7.45 - 0.83 * q, 60.25));
    }
    // the bill: its halves close on the back of the frog
    let (c, back) = (v(1.9, -7.7, 59.4), frog_back());
    let side = v(0.2, -0.36, 0.0);
    for q in [-1.0, 1.0] {
        out.push(chain(&[c + side * q, back + side * q], &[0.7, cfg.pick(0.38, 0.5)], 12));
    }
    union(&out)
}

/// Upper back of the frog in the frame of the gate.
fn frog_back() -> V3 {
    let (s, c) = SENTRY[2].to_radians().sin_cos();
    let (x, y) = (0.0, -3.8);
    v(SENTRY[0] + x * c - y * s, SENTRY[1] + x * s + y * c, FLOOR + 0.1 + 6.2)
}

/// Chick in its down with its bill wide open to the sky, facing -Y; the origin is under it.
fn chick(cfg: &Cfg) -> Manifold {
    let e = |p: [f64; 3], r: [f64; 3]| sphere(1.0, 20).scale(r[0], r[1], r[2]).translate(p[0], p[1], p[2]);
    let tip = cfg.pick(0.34, 0.5);
    let mut out = vec![
        e([0.0, 0.2, 1.2], [1.4, 1.55, 1.4]),
        chain(&[v(0.0, -0.2, 2.0), v(0.0, -0.5, 3.4)], &[0.95, 0.95], 16),
        // two halves of the bill
        chain(&[v(0.0, -0.3, 3.9), v(0.0, -0.1, 5.7)], &[0.62, tip], 12),
        chain(&[v(0.0, -0.9, 3.7), v(0.0, -2.0, 4.9)], &[0.55, tip], 12),
        chain(&[v(0.0, 1.4, 1.4), v(0.0, 2.2, 1.9)], &[0.6, tip], 10),
    ];
    for q in [-1.0, 1.0] {
        // stubs of wings, and an eye
        out.push(chain(&[v(q * 1.2, 0.0, 1.8), v(q * 1.9, 0.5, 1.3)], &[0.55, tip], 10));
        out.push(sphere(cfg.pick(0.32, 0.42), 10).translate(q * 0.85, -0.6, 3.7));
    }
    union(&out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A leaf is one body, and turns from shut to open between the stone, the ring and the bank.
    #[test]
    fn leaf_is_one_body() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let m = leaf(cfg, &mut Rng::new(1));
            m.status().unwrap();
            assert_eq!(m.decompose().iter().filter(|b| b.volume() > 0.01).count(), 1, "fdm {fdm}");
            let hole = |r: f64, z0: f64, z1: f64| cyl(0.0, 0.0, z0, r, z1 - z0, 28);
            let stone = &hole(STONE_R, DEEP, STONE) - &hole(1.0 + ROOM, SOCKET, STONE + 1.0);
            let ring = &hole(3.0, RING[0], RING[1]) - &hole(POLE + ROOM, RING[0] - 1.0, RING[1] + 1.0);
            // planks of the bank, seen from the axis of the open leaf, and the heads of their nails
            let side = BX - PIVOT[0] - 0.7;
            let bank = &bx(0.0, 20.0, side, 9.0, 0.0, STEP_Z + 3.0) + &bx(0.0, 20.0, side - 0.55, 9.0, 0.0, STEP_Z - 0.7);
            for other in [stone, ring, bank] {
                assert!((&m ^ &other).volume() < 1e-6, "fdm {fdm}");
            }
        }
    }

    /// Everybody in the nest is one body, and stands or sits in it; the nest holds on to the skull.
    #[test]
    fn the_nest_is_one_family() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let bodies = |m: &Manifold| {
                m.status().unwrap();
                m.decompose().iter().filter(|b| b.volume() > 0.01).count()
            };
            let nest = nest(cfg, &mut Rng::new(2659));
            assert_eq!(bodies(&nest), 1, "nest, fdm {fdm}");
            let skull = beast_skull(cfg, 4.4).translate(0.0, -5.4, 38.5);
            assert!((&nest ^ &skull).volume() > 5.0, "fdm {fdm}");
            let goblin = put(&adopted_sentry(cfg), SENTRY[0], SENTRY[1], FLOOR + 0.1, SENTRY[2]);
            let stork = stork(cfg);
            assert!((&stork ^ &goblin).volume() > 0.05, "the bill does not reach the frog, fdm {fdm}");
            let chicks = CHICKS.map(|[x, y, a]| put(&chick(cfg), x, y, FLOOR, a));
            for (name, m) in [("goblin", &goblin), ("stork", &stork), ("chick", &chicks[0]), ("chick", &chicks[1])] {
                assert_eq!(bodies(m), 1, "{name}, fdm {fdm}");
                assert_eq!(bodies(&(m + &nest)), 1, "{name} in the nest, fdm {fdm}");
            }
        }
    }
}

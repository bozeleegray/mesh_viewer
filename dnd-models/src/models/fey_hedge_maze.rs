//! Hedge Maze (#1602), 3x3: four rooms round a fountain. Between the rooms and in the two ways out are six gaps of the same length,
//! and three hedges on pegs fit into any of them, so the way through changes from night to night. By day they sleep: each has a
//! face in its leaves and toes at its foot, and the ground shows where one was dragged. Clipped beasts sit on the corners.
//! Pieces: maze, hedge_1, hedge_2, hedge_3.
use crate::geom::{rot, v};
use crate::kits::capital::ripples;
use crate::kits::fey::{meadow, petals, stem, GROUND};
use crate::kits::fey_garden::{beast, clipped_hedge, topiary, LEAFAGE};
use crate::kits::folk::Local;
use crate::kits::underdark::{ball, filled, lathe, polar};
use crate::kits::village::{bx, chain, cyl, diff, hull, union, CLEAR};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Half the plate.
const LIM: f64 = 37.9;
/// Half the core of a hedge, and half the hedge with its leaves.
const CORE: f64 = 1.5;
const HALF: f64 = CORE + LEAFAGE;
/// Height of the hedges.
const HIGH: f64 = 23.0;
/// Middle line of the hedge round the maze, and its inner face.
const WALL: f64 = LIM - 0.1 - HALF;
const INNER: f64 = WALL - HALF;
/// Half the plinth of the fountain.
const PLINTH: f64 = 6.9;
/// Length of a gap: from the plinth to the hedge round the maze.
const GAP: f64 = INNER - PLINTH;
/// A hedge on pegs is this much shorter.
const PLAY: f64 = 0.7;
/// The gaps toward the outside begin here and lie on opposite sides: at the front to the left, at the back to the right.
const OUT: f64 = 3.6;
/// Pegs: distance from the middle of the hedge, radius, length. Their holes go through the plate.
const PEG: [f64; 3] = [8.6, 1.4, 1.6];
/// Half the block under a beast in a corner.
const BLOCK: f64 = 3.9;

/// The six gaps: middle x, y and direction of the hedge. The first three are shut when the maze is put together.
const GAPS: [[f64; 3]; 6] = [
    [0.0, -PLINTH - GAP / 2.0, 90.0],
    [PLINTH + GAP / 2.0, 0.0, 0.0],
    [OUT + GAP / 2.0, WALL, 0.0],
    [0.0, PLINTH + GAP / 2.0, 90.0],
    [-PLINTH - GAP / 2.0, 0.0, 0.0],
    [-OUT - GAP / 2.0, -WALL, 0.0],
];

/// From the frame of a hedge (along X, on z = 0) into a gap.
fn into(m: &Manifold, [x, y, a]: [f64; 3]) -> Manifold {
    m.rotate(0.0, 0.0, a).translate(x, y, GROUND)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1602);
    let maze = diff(&union(&[ground(cfg, &mut rng), walls(cfg, &mut rng), corners(cfg), fountain(cfg)]), &holes(cfg));
    let maze = &maze ^ &bx(-LIM, LIM, -LIM, LIM, 0.0, 60.0);
    let names = ["hedge_1", "hedge_2", "hedge_3"];
    let mut pieces = vec![("maze", maze)];
    pieces.extend(names.into_iter().zip(GAPS).enumerate().map(|(k, (name, gap))| (name, into(&sleeper(cfg, k, &mut rng), gap))));
    filled(pieces)
}

fn holes(cfg: &Cfg) -> Vec<Manifold> {
    let [d, r, _] = PEG;
    let pair = union(&[-d, d].map(|x| cyl(x, 0.0, -GROUND - 1.0, r + CLEAR, GROUND + 3.0, cfg.seg(32))));
    GAPS.iter().map(|&g| into(&pair, g)).collect()
}

/// Meadow, clear where a hedge can stand, with the tracks of one that was dragged from one gap to the next.
fn ground(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut keep = vec![[0.0, 0.0, 1.45 * PLINTH]];
    for [x, y, a] in GAPS {
        let (s, c) = a.to_radians().sin_cos();
        keep.extend((0..=9).map(|k| (f64::from(k) / 9.0 - 0.5) * GAP).map(|t| [x + t * c, y + t * s, HALF + 1.4]));
    }
    let plate = meadow(cfg, 3.0, 3.0, rng, &keep, &[], 12);
    let g = cfg.pick(0.5, 0.7);
    let track = |r: f64| &cyl(0.0, 0.0, GROUND - 0.35, r + g, 3.0, cfg.seg(128)) - &cyl(0.0, 0.0, 0.0, r - g, 9.0, cfg.seg(128));
    let middle = PLINTH + GAP / 2.0;
    let arcs = union(&[middle - PEG[0], middle, middle + PEG[0]].map(track));
    // a quarter of a turn at the back left, from the gap on the left to the one behind
    diff(&plate, &[&arcs ^ &bx(-40.0, -HALF - 0.6, HALF + 0.6, 40.0, 0.0, 9.0)])
}

/// The hedge round the maze: whole on the left and on the right, with a gap at the front and at the back.
fn walls(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let long = 2.0 * (WALL + HALF);
    let mut out: Vec<Manifold> = [-1.0, 1.0].iter().map(|s| into(&clipped_hedge(cfg, long, CORE, HIGH, rng), [s * WALL, 0.0, 90.0])).collect();
    // s: the front (-1) has its gap to the left, the back (1) to the right
    for s in [-1.0, 1.0] {
        let [a, b] = [OUT, -WALL - HALF];
        out.push(into(&clipped_hedge(cfg, a - b, CORE, HIGH, rng), [s * (a + b) / 2.0, s * WALL, 0.0]));
        let [a, b] = [OUT + GAP, WALL + HALF];
        out.push(into(&clipped_hedge(cfg, b - a, CORE, HIGH, rng), [s * (a + b) / 2.0, s * WALL, 0.0]));
    }
    union(&out)
}

/// Blocks in the corners with a clipped beast on each; they look into the maze.
fn corners(cfg: &Cfg) -> Manifold {
    let mut out = Vec::new();
    for (k, [sx, sy]) in [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]].into_iter().enumerate() {
        let c = LIM - 0.2 - BLOCK;
        let (x, y) = (sx * c, sy * c);
        let top = GROUND + HIGH + 0.6;
        let body = |g: f64, z0: f64, z1: f64| bx(x - BLOCK + g, x + BLOCK - g, y - BLOCK + g, y + BLOCK - g, z0, z1);
        out.push(hull(&[body(0.4, GROUND - 0.3, top - 0.4), body(0.8, GROUND, top)]));
        // -Y turned toward the middle
        let turn = [135.0, -135.0, -45.0, 45.0][k];
        let l = Local(v(x, y, top - 0.5), rot(0.0, 0.0, turn), 0.95);
        out.push(topiary(cfg, &beast(k, &l), 1602 + k as u64));
    }
    union(&out)
}

/// Fountain on a square plinth: a round basin, from which a stem carries a blossom that runs over.
fn fountain(cfg: &Cfg) -> Manifold {
    let slab = |q: f64, z0: f64, z1: f64| bx(-q, q, -q, q, z0, z1);
    let z = GROUND + 1.6;
    let basin = [[0.0, -0.3], [4.6, -0.3], [4.6, 0.8], [6.0, 2.2], [6.4, 2.2], [6.4, 3.6], [5.2, 3.6], [5.2, 2.7], [0.0, 2.7]];
    let water = ripples(cfg, 0.0, 0.0, z + 2.7, 2.4, 5.4, Some(cfg.pick(1.1, 1.5)), &[]);
    let cup = petals(cfg, &[[0.0, 1.8, 0.0], [2.6, 4.2, 0.4], [3.6, 4.5, 0.6]], 6, 0.5);
    let bowl = lathe(cfg, &[[0.0, 2.2], [2.0, 2.2], [3.4, 3.2], [3.4, 6.0], [0.0, 6.0]], 0.0, 0.0, 0.0, 40);
    let head = z + 12.0;
    let mut out = vec![
        hull(&[slab(PLINTH, GROUND - 0.3, z - 0.4), slab(PLINTH - 0.4, GROUND, z)]),
        diff(&lathe(cfg, &basin, 0.0, 0.0, z, 64), &[water]),
        stem(cfg, 0.0, 0.0, z + 2.4, head, 1.5),
        diff(&cup, &[bowl]).translate(0.0, 0.0, head - 0.2),
        // the jet, and drops that run over the rim
        chain(&[v(0.0, 0.0, head + 1.6), v(0.0, 0.0, head + 5.0)], &[1.0, 0.6], cfg.seg(16)),
        ball(cfg, 0.0, 0.0, head + 6.0, 1.3, [1.0, 1.0, 1.15], 18),
    ];
    for k in 0..6 {
        let [x, y] = polar(0.0, 0.0, 4.5, 60.0 * f64::from(k) + 30.0);
        out.push(ball(cfg, x, y, head + 2.7, 0.8, [1.0, 1.0, 1.3], 14));
    }
    union(&out)
}

/// Hedge number k on its pegs, asleep: shut eyes and a mouth on its front, toes on either side at the foot.
fn sleeper(cfg: &Cfg, k: usize, rng: &mut Rng) -> Manifold {
    let l = GAP - PLAY;
    let [d, r, h] = PEG;
    let y = -HALF + 0.25;
    let t = cfg.pick(0.45, 0.6);
    let line = |p: &[[f64; 2]]| chain(&p.iter().map(|&[x, z]| v(x, y, z)).collect::<Vec<_>>(), &[t], cfg.seg(12));
    // the face lies on a smooth field
    let mut out = vec![clipped_hedge(cfg, l, CORE, HIGH, rng), hull(&[bx(-4.6, 4.6, -HALF + 0.2, 0.0, 11.6, 17.6), bx(-3.4, 3.4, -HALF + 0.2, 0.0, 10.6, 18.6)])];
    for s in [-1.0, 1.0] {
        out.push(line(&[[s * 1.2, 16.0], [s * 1.7, 15.3], [s * 2.6, 15.1], [s * 3.4, 15.7]]));
        out.push(cyl(s * d, 0.0, -h, r, h + 0.2, cfg.seg(32)));
        for side in [-1.0, 1.0] {
            out.extend([-1.3, 0.0, 1.3].map(|q| ball(cfg, s * d + q, side * 1.7, 0.55, 0.75, [0.85, 0.9, 0.8], 14)));
        }
    }
    out.push(ball(cfg, 0.0, y + 0.1, 14.0, 0.85, [1.0, 0.8, 1.1], 16));
    // one smiles, one snores, one frowns
    out.push(match k {
        0 => line(&[[-1.5, 12.4], [-0.6, 11.8], [0.6, 11.8], [1.5, 12.4]]),
        1 => ball(cfg, 0.0, y + 0.1, 12.0, 0.8, [1.0, 0.7, 1.0], 16),
        _ => line(&[[-1.4, 11.8], [-0.5, 12.3], [0.5, 12.3], [1.4, 11.8]]),
    });
    let whole = union(&out);
    // nothing but the pegs goes under the ground, and nothing stands out into the way
    let mut room = vec![bx(-l / 2.0, l / 2.0, -HALF - 0.4, HALF, 0.0, 40.0)];
    room.extend([-d, d].map(|x| cyl(x, 0.0, -h, r, h + 0.1, cfg.seg(32))));
    &whole ^ &union(&room)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_are_whole_and_fit() {
        crate::kits::river::whole_and_fit(build);
    }

    /// Every way is wide enough for a 25.4 mm square: the gaps, and the rooms past the plinth and the block in the corner.
    #[test]
    fn the_ways_are_wide() {
        const WAY: f64 = 25.4;
        assert!(GAP >= WAY, "{GAP}");
        // a room lies between two gaps and the hedge round the maze; the middle of the way through it
        assert!(INNER - HALF >= WAY);
        let [r, inner] = [WAY / 2.0, LIM - 0.2 - 2.0 * BLOCK + 0.4];
        let free = |c: f64| (inner - c).hypot(inner - c) >= r && (c - PLINTH).hypot(c - PLINTH) >= r && c + r <= INNER && c - r >= HALF;
        assert!((150..250).any(|c| free(f64::from(c) / 10.0)), "no room for a base of 25.4 mm between the plinth and the corner");
        // the gaps to the outside end before the blocks in the corners
        assert!(OUT > HALF + 0.4 && OUT + GAP < inner + 0.8, "{} {inner}", OUT + GAP);
    }
}

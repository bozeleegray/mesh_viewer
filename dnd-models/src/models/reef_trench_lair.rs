//! Trench Lair (#1581), 2x2. Piece: lair.
//!
//! A wave of rock at the edge of the deep. It rises from the rear at 45 degrees over a floor with room for a 50 mm base, whose front
//! edge stands 3.6 mm over the edge of the plate. Rings of suckers on the rock, crushed shells, bones and treasure tell of the
//! owner.
use crate::geom::{linspace, v, UP, V3};
use crate::kits::fey::Round;
use crate::kits::infernal::bone;
use crate::kits::reef_growth::*;
use crate::kits::ruin_props::skull;
use crate::kits::underdark::{ball, filled, polar, turn};
use crate::kits::village::{at, bx, chain, cone, cyl, cyl_y, diff, place, relief_slab, sphere, torus, union};
use crate::noise::Noise2;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

const LIM: f64 = 25.2;
/// Outline and top of the rock.
const HALF: [f64; 2] = [25.0, 25.0];
const N: f64 = 5.0;
const TOP: f64 = 58.0;
/// Free floor: y of its middle and its radius.
const FLOOR: [f64; 2] = [-3.8, 25.5];
/// Height of the ceiling at the rear wall, and y of that wall.
const REAR: [f64; 2] = [15.0, 21.7];
/// The rock reaches forward to this y at its top.
const LIP: f64 = -13.0;
/// Thickness of the roof, measured upright.
const ROOF: f64 = 9.0;

/// Height of the ceiling at y.
fn ceiling(y: f64) -> f64 {
    REAR[0] + 1.02 * (REAR[1] - y)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1581);
    let rng = &mut rng;
    let mut out = vec![seabed(cfg, [LIM, LIM], &[[0.0, FLOOR[0], 25.0]], 1581), rock(cfg)];
    out.extend(growth(cfg, rng));
    out.extend(remains(cfg, rng));
    let lair = &union(&out) ^ &bx(-LIM, LIM, -LIM, LIM, 0.0, 80.0);
    // the tracks of the tentacles go into rock and sand
    let lair = diff(&lair, &tracks(cfg));
    filled(vec![("lair", lair)])
}

/// Solid between z = `low` and a field over the plate.
fn under(cfg: &Cfg, low: f64, f: impl Fn(f64, f64) -> f64) -> Manifold {
    let grid: Vec<f64> = linspace(-30.0, 30.0, (60.0 / cfg.vox(0.5)).ceil() as usize + 1).collect();
    relief_slab(&grid, &grid, low, f)
}

/// The rock: a block with a cave under a ceiling that rises to the front, and a back that slopes with it.
fn rock(cfg: &Cfg) -> Manifold {
    let block = squarish_column(cfg, [0.0, 0.0], HALF, N, [1.0, TOP], 0.5, 1581);
    let (fine, broad) = (Noise2::new(4.0, 7), Noise2::new(11.0, 8));
    // the ceiling: ledges and hollows, no flatter than 45 degrees on the whole
    let hollow = under(cfg, 1.5, |x, y| (ceiling(y) + 0.5 * fine.at(x, y) + 1.2 * broad.at(x, y)).max(2.0));
    let plan = Round { x: 0.0, y: FLOOR[0], prof: vec![[1.0, FLOOR[1]], [TOP + 9.0, FLOOR[1]]] };
    let inside = union(&[
        brain_column(cfg, &plan, 1.4, TOP + 9.0, 0.35, 44),
        // the sides are open in front of this line
        bx(-40.0, 40.0, -40.0, 8.0, 1.4, TOP + 9.0),
    ]);
    // the back of the rock
    let back = under(cfg, 0.5, |x, y| {
        let slope = ceiling(y) + ROOF + 1.6 * broad.at(x + 40.0, y) + 0.8 * fine.at(x, y + 30.0);
        // rounded off at the sides
        (slope - 3.0 * (x.abs() / 25.0).powi(4)).clamp(2.0, TOP - 1.0)
    });
    let front = Noise2::new(6.0, 9);
    // the lip is torn: the rock ends at an uneven line
    let grid: Vec<f64> = linspace(-30.0, 30.0, (60.0 / cfg.vox(0.5)).ceil() as usize + 1).collect();
    let heights: Vec<f64> = linspace(0.0, 70.0, (70.0 / cfg.vox(0.5)).ceil() as usize + 1).collect();
    // (x, z) with the thickness toward -Y
    let mask = relief_slab(&grid, &heights, -40.0, |x, z| -LIP - 4.0 * (x / 25.0).powi(2) + 1.6 * front.at(x, z)).rotate(90.0, 0.0, 0.0);
    let body = &(&(&block ^ &back) ^ &mask) - &(&hollow ^ &inside);
    // the wall at the rear has a hole through which something looked
    diff(&body, &[cyl_y(-9.0, 9.0, 3.4, 12.0, 40.0, cfg.seg(40))])
}

/// Rows of rings where suckers held on.
fn tracks(cfg: &Cfg) -> Vec<Manifold> {
    let t = cfg.pick(0.35, 0.5);
    let mut out = Vec::new();
    let ring = |r: f64| union(&[torus(r, t, 10, cfg.seg(28)), sphere(1.4 * t, 10)]);
    // two tracks in the sand, each of two rows that become smaller
    for (a0, side) in [(24.0, 1.0), (-38.0, -1.0)] {
        for k in 0..8 {
            let q = f64::from(k) / 7.0;
            let r = 1.5 - 0.6 * q;
            let [x, y] = polar(0.0, FLOOR[0], 20.5 - 17.0 * q, a0 + side * 60.0 * q);
            for d in [-1.0, 1.0] {
                let [dx, dy] = polar(0.0, 0.0, 1.35 * r * d, a0 + side * 60.0 * q + 90.0);
                out.push(at(&ring(r), v(x + dx, y + dy, GROUND)));
            }
        }
    }
    // tracks on the outer faces of the rock
    for (a, side) in [(112.0, 1.0), (-118.0, -1.0), (166.0, -1.0)] {
        for k in 0..7 {
            let q = f64::from(k) / 6.0;
            let r = 1.6 - 0.6 * q;
            let (p, n) = on_squarish([0.0, 0.0], HALF, N, a + side * 14.0 * q, 6.0 + 15.0 * q);
            for d in [-1.2, 1.2] {
                let across = UP.cross(n).unit();
                out.push(place(&ring(r), facing(n), p + across * (d * r) - n * 0.6));
            }
        }
    }
    out
}

/// Corals of the deep on the back of the rock, sponges and anemones along its foot.
fn growth(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let g = GROUND;
    let mut out = Vec::new();
    let top = |x: f64, y: f64| (ceiling(y) + ROOF - 3.0 * (x.abs() / 25.0).powi(4)).min(TOP - 1.0);
    for [x, y, h] in [[-15.0, 9.0, 9.0], [12.0, 3.0, 10.0], [3.0, 15.0, 8.0], [-7.0, -2.0, 8.5]] {
        let z = top(x, y) - 1.6;
        out.push(ball(cfg, x, y, z + 0.4, 2.6, [1.0, 1.0, 0.9], 18));
        out.push(branch_coral(cfg, v(x, y, z), v(0.0, 0.25, 1.0), h + 1.6, 1.4, rng));
    }
    for [x, y, r, h] in [[-4.0, 11.0, 1.7, 7.0], [17.0, 12.0, 1.6, 6.0], [4.0, -3.0, 1.6, 6.5]] {
        let z = top(x, y) - 2.4;
        out.push(ball(cfg, x, y, z + 0.6, 3.0, [1.0, 1.0, 0.9], 18));
        out.push(sponges(cfg, x, y, z + 2.0, r, h, 4, rng));
    }
    let on = |a: f64, z: f64| {
        let (p, n) = on_squarish([0.0, 0.0], HALF, N, a, z);
        (p - n * 0.55, n)
    };
    for (a, z, n) in [(100.0, 8.0, 7), (-100.0, 12.0, 6), (140.0, 6.0, 7), (-146.0, 18.0, 6), (180.0, 9.0, 5)] {
        out.push(barnacles(cfg, &on, a, z, 2.2, n, rng));
    }
    // corners in front
    out.push(anemone(cfg, -22.4, -22.8, g, 1.9, rng));
    out.push(sea_grass(cfg, 23.4, -18.6, g, 5.0, 5, rng));
    out
}

/// A heap of bones and treasure on a ledge in the rear corner and in the front corner; crushed shells at the mouth.
fn remains(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let g = GROUND;
    let mut out = Vec::new();
    // the heap in the front corner, outside the free floor
    let c = v(21.6, -23.2, g);
    out.push(cone(c[0], c[1], g - 0.4, 3.9, 1.2, 3.0, cfg.seg(28)));
    for i in 0..cfg.choose(16, 11) {
        let (s, co) = (2.39996 * i as f64).sin_cos();
        let q = 0.95 * (i as f64 + 0.2).sqrt();
        let p = c + v(q * co, 0.7 * q * s, (2.6 - 0.62 * q).max(0.2));
        out.push(match i % 3 {
            0 => ball(cfg, p[0], p[1], p[2], rng.uniform(0.75, 1.0), [1.0; 3], 18),
            1 => at(&cyl(0.0, 0.0, -0.4, 1.1, cfg.pick(0.7, 0.9), cfg.seg(20)).rotate(rng.uniform(-25.0, 25.0), rng.uniform(-25.0, 25.0), 0.0), p),
            _ => bone(cfg, p, p + v(1.6 * s, -1.6 * co, 0.5), cfg.pick(0.5, 0.6)),
        });
    }
    out.push(skull(c[0] - 0.2, c[1] + 0.2, g + 2.0, 1.7, 20.0));
    out.push(chain(&[c + UP * 1.0, c + v(2.6, 1.8, 7.4)], &[cfg.pick(0.8, 0.95)], cfg.seg(14)));
    // ledges on the inner wall of the rock with more of it
    for (a, z) in [(128.0, 9.0), (-122.0, 12.0)] {
        // a ledge that grows out of the wall, flat enough to leave the floor free above a base 3 mm high
        let ledge = perch(cfg, v(0.0, -FLOOR[1] - 0.4, z), 4.6);
        let mut heap = vec![ledge, cone(0.0, -FLOOR[1] + 1.6, z - 0.2, 2.4, 0.8, 1.6, cfg.seg(24))];
        for i in 0..7 {
            let (s, co) = (2.39996 * f64::from(i)).sin_cos();
            let q = 0.75 * f64::from(i).sqrt();
            let p = v(q * co, -FLOOR[1] + 1.8 + 0.9 * q * s, z + 1.5 - 0.5 * q);
            heap.push(if i % 2 == 0 { ball(cfg, p[0], p[1], p[2], 0.85, [1.0; 3], 18) } else { cyl(p[0], p[1], p[2] - 0.4, 1.1, cfg.pick(0.7, 0.9), cfg.seg(20)) });
        }
        out.push(turn(&union(&heap), 0.0, FLOOR[0], a));
    }
    // crushed shells: halves of scallops and clams at odd angles, pressed into the sand of the corner on the left
    for [x, y, r, spin] in [[-19.6, -21.4, 1.6, 30.0], [-16.0, -24.0, 1.3, 200.0], [15.4, -23.4, 1.4, 110.0], [-24.0, -17.4, 1.3, 70.0]] {
        let shell = scallop(cfg, V3::splat(0.0), UP, r, spin);
        // broken off along a jagged line
        let bite = union(&[-1.0, 0.0, 1.0].map(|k| cyl(1.1 * r * k, 1.15 * r, -3.0, 0.75 * r, 6.0, 5).rotate(0.0, 0.0, spin)));
        out.push(diff(&shell, &[bite]).rotate(rng.uniform(-14.0, 14.0), rng.uniform(-14.0, 14.0), 0.0).translate(x, y, g + 0.1));
    }
    for _ in 0..cfg.choose(12, 8) {
        let a = rng.uniform(-44.0, 44.0);
        let [x, y] = polar(0.0, FLOOR[0], rng.uniform(17.0, 21.0), a);
        out.push(ball(cfg, x, y, g - 0.1, 0.9, [1.2, 0.8, 0.45], 6));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each piece is one body, and none cuts into another.
    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_fit() {
        for fdm in [false, true] {
            let built = build(&Cfg { draft: true, fdm, ..Cfg::default() }).unwrap();
            for (name, m) in &built.pieces {
                let bodies = m.decompose().iter().filter(|b| b.volume() > 0.01).count();
                assert_eq!(bodies, 1, "{name}, fdm {fdm}: loose parts");
            }
            let pieces: Vec<_> = built.pieces.iter().map(|(name, m)| (*name, m)).collect();
            let shared = crate::check::overlaps(&pieces);
            assert!(shared.is_empty(), "fdm {fdm}: {shared:?}");
        }
    }
}

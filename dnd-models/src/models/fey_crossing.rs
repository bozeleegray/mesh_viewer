//! Fey Crossing (#1590), 2x1: two leaning trees that meet in an arch, the door into the Feywild. Seen from the front it is summer,
//! with leaves, a flowering creeper and a meadow; seen from behind it is winter, with snow and icicles. Charms hang from the boughs
//! on solid stems, and three marks glow in the threshold. A snail has just come through, with snow still on its house.
//! One piece: crossing.
use crate::geom::{linspace, rot, v, V3};
use crate::kits::arctic_village::{icicle, snow_cap};
use crate::kits::eth::{mark, smooth, star, upright};
use crate::kits::fey::{branch, creeper, daisy, flower, rose, snail, GROUND};
use crate::kits::folk::Local;
use crate::kits::underdark::{ball, bracket, crescent, crystals, filled, lathe, rock};
use crate::kits::village::{bx, chain, clean, diff, hull, sphere, torus, union};
use crate::kits::village_organic::leaf_spray;
use crate::kits::village_terrain::moss_plate;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Half the plate.
const HALF: [f64; 2] = [25.2, 12.5];
/// Axis of the tree on the right from the ground up; the one on the left is its mirror image.
const TREE: [[f64; 3]; 7] = [[18.6, 0.0, 1.7], [19.4, 0.0, 12.0], [17.8, 0.0, 24.0], [14.2, -0.4, 35.0], [5.0, -1.2, 44.0], [-4.0, -1.4, 48.5], [-11.0, -1.0, 53.0]];
/// Radius of a trunk at the foot and of its bough at the tip.
const THICK: [f64; 2] = [3.7, 1.3];
/// Top of the threshold.
const SILL: f64 = GROUND + 0.7;
/// The snail: it is on the summer side already, only the end of its tail still lies on the threshold.
const SNAIL: [f64; 2] = [-9.4, -5.8];

/// The axis of a tree in short steps, with its radius: on the right (s = 1) or on the left (-1), where it passes behind.
fn trunk(s: f64) -> Vec<(V3, f64)> {
    let c = smooth(&TREE.map(|[x, y, z]| v(s * x, s * y, z)), 5);
    let r: Vec<f64> = linspace(THICK[0], THICK[1], c.len()).collect();
    c.into_iter().zip(r).collect()
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1590);
    let mut parts = ground(cfg, &mut rng);
    for s in [-1.0, 1.0] {
        parts.extend(tree(cfg, s, &mut rng));
        parts.extend(summer(cfg, s, &mut rng));
        parts.extend(winter(cfg, s));
        parts.extend(charms(cfg, s, &mut rng));
    }
    let l = Local(v(SNAIL[0], SNAIL[1], GROUND + 0.3), rot(0.0, 0.0, 10.0), 1.3);
    let top = l.p(0.0, 0.3, 3.1);
    parts.push(rock(cfg, &snail(cfg, &l), 0.14));
    parts.push(snow_cap(cfg, top[0], top[1], top[2], 1.1, 1.5, 0.8));
    let m = &union(&parts) ^ &bx(-HALF[0], HALF[0], -HALF[1], HALF[1], 0.0, 80.0);
    // a leaf that the edge of the plate cuts off its bough is left out
    filled(vec![("crossing", clean(&m, 15.0))])
}

/// Meadow in front, snow behind, the threshold with its marks between them.
fn ground(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let keep = [[18.6, 0.0, 8.4], [-18.6, 0.0, 8.4], [-21.6, -10.0, 2.4], [21.6, -10.0, 2.4], [SNAIL[0], SNAIL[1], 4.2]];
    let mut out = vec![moss_plate(cfg, HALF[0], HALF[1], rng, &keep, &[[-15.0, 15.0, -3.6, 3.6], [-26.0, 26.0, 0.0, 13.0]], 12.0, 6.0, [300.0, 200.0], 1.8, 1.8, [1.7, 0.85])];
    for [x, y, r] in [[-14.6, -9.6, 1.9], [-2.6, -6.2, 1.5], [3.0, -9.4, 2.0], [9.4, -7.0, 1.7]] {
        out.push(daisy(cfg, v(x, y, GROUND + 0.15), v(0.0, 0.0, 1.0), r, 6, 0.0));
    }
    // drifts that run into each other
    for [x, y, a, b, h] in [[-20.0, 8.6, 7.0, 4.4, 1.0], [-10.0, 8.4, 7.6, 4.6, 0.9], [0.0, 8.8, 7.4, 4.8, 1.2], [10.0, 8.2, 7.6, 4.8, 0.9], [20.0, 8.6, 7.0, 4.4, 1.1]] {
        out.push(&sphere(1.0, cfg.seg(40)).scale(a, b, h).translate(x, y, GROUND - 0.1) ^ &bx(-26.0, 26.0, 0.0, 13.0, 1.0, 9.0));
    }
    let slab = |g: f64, z0: f64, z1: f64| bx(-15.0 - g, 15.0 + g, -3.2 - g, 3.2 + g, z0, z1);
    let sill = hull(&[slab(0.5, GROUND - 0.3, GROUND + 0.1), slab(0.0, GROUND, SILL)]);
    let mut cuts: Vec<Manifold> = (0..3).map(|k| mark(cfg, k, 2.0, -0.35, 0.45).rotate(-90.0, 0.0, 0.0).translate(9.0 * k as f64 - 9.0, 0.0, SILL)).collect();
    // rays between the marks
    let g = cfg.pick(0.25, 0.4);
    for x in [-4.5, 4.5] {
        for [dx, h] in [[-1.2, 1.4], [0.0, 2.4], [1.2, 1.4]] {
            cuts.push(bx(x + dx - g, x + dx + g, -h, h, SILL - 0.4, SILL + 1.0));
        }
    }
    out.push(diff(&sill, &cuts));
    out.push(flower(cfg, -21.6, -10.0, GROUND, 13.0, 3.0, [0.3, 0.6], rng));
    out.push(flower(cfg, 21.6, -10.0, GROUND, 9.0, 2.6, [-0.3, 0.4], rng));
    for s in [-1.0, 1.0] {
        out.push(crystals(cfg, s * 21.8, 9.4, GROUND, 5, 7.0 - s, rng, 1.2, 2.2, 22.0));
    }
    out
}

/// Trunk with its bough, roots and bracket fungi.
fn tree(cfg: &Cfg, s: f64, rng: &mut Rng) -> Vec<Manifold> {
    let axis: Vec<V3> = TREE.map(|[x, y, z]| v(s * x, s * y, z)).to_vec();
    let mut out = vec![branch(cfg, &axis, THICK, 6, 6.0, rng)];
    let foot = axis[0];
    for a in [20.0, 95.0, 160.0, 215.0, 290.0f64] {
        let (y, x) = a.to_radians().sin_cos();
        let q = foot + v(s * 5.6 * x, 6.4 * y, 0.3);
        out.push(chain(&[foot + v(0.0, 0.0, 4.6), foot.lerp(q, 0.6) + v(0.0, 0.0, 1.0), q], &[2.0, 1.3, 0.7], cfg.seg(14)));
    }
    // on the outside
    out.push(bracket(cfg, s * 22.6, 0.6, 14.0, 2.0, 90.0 * s));
    out.push(bracket(cfg, s * 22.0, -0.8, 18.0, 1.6, 90.0 * s));
    out
}

/// Front: a creeper up the trunk with roses, and leaves on the bough.
fn summer(cfg: &Cfg, s: f64, rng: &mut Rng) -> Vec<Manifold> {
    let axis = trunk(s);
    let n = v(0.0, -1.0, 0.0);
    // it winds from side to side
    let line: Vec<(V3, V3)> = axis[1..24]
        .iter()
        .enumerate()
        .map(|(i, (p, r))| {
            let m = v(0.55 * (0.8 * i as f64).sin(), -1.0, 0.0).unit();
            (*p + m * *r, m)
        })
        .collect();
    let mut out = vec![creeper(cfg, &line, rng, 2, 3.2)];
    for (i, r) in [(4, 2.0), (10, 2.4), (15, 2.1), (20, 2.3)] {
        out.push(rose(cfg, line[i].0 + n * 0.5, n + v(0.0, 0.0, 0.35), r));
    }
    for (p, r) in axis[17..].iter().step_by(2) {
        out.push(leaf_spray(cfg, *p + v(0.0, -0.6 * r, 0.3 * r), -90.0, rng, 6, 2.7));
        out.push(leaf_spray(cfg, *p + v(0.0, -0.2 * r, 0.7 * r), -90.0 + 60.0 * s, rng, 3, 2.5));
    }
    out
}

/// Back: snow on the trunk and the bough, icicles under it.
fn winter(cfg: &Cfg, s: f64) -> Vec<Manifold> {
    let axis = trunk(s);
    let mut out = Vec::new();
    for (i, (p, r)) in axis.iter().enumerate().skip(12).step_by(2) {
        // on the steep part it clings to the back
        let q = *p + v(0.0, 0.75 * r, if i > 16 { 0.6 * r } else { 0.0 });
        out.push(ball(cfg, q[0], q[1], q[2], 1.0, [0.95 * r + 0.6, 0.8 * r, 0.6 * r], 20));
    }
    for (i, l) in [(18, 3.0), (21, 4.2), (23, 3.4), (28, 4.0)] {
        let (p, r) = axis[i];
        out.push(icicle(cfg, p[0], p[1] + 0.45 * r, p[2] - 0.5 * r, l));
    }
    out
}

/// Charms on their stems: one before and one behind each tree, a drop of dew under the top of the arch.
fn charms(cfg: &Cfg, s: f64, rng: &mut Rng) -> Vec<Manifold> {
    let r = cfg.pick(0.65, 0.8);
    let mut out = Vec::new();
    for (k, side) in [-1.0, 1.0].into_iter().enumerate() {
        let (a, b) = (v(s * 18.2, 0.0, 22.0), v(s * 21.6, side * 7.2, 32.0));
        out.push(branch(cfg, &[a, v(s * 20.4, side * 3.6, 28.0), b], [1.4, 0.9], 0, 0.0, rng));
        let low = b - v(0.0, 0.0, 4.4);
        out.push(chain(&[b, low], &[r], cfg.seg(12)));
        let kind = if s > 0.0 { k } else { 2 + k };
        out.push(charm(cfg, kind).translate(low[0], low[1], low[2] + 0.3));
    }
    let (p, q) = trunk(s)[21];
    let end = v(p[0], p[1], p[2] - q - 1.4);
    out.push(chain(&[p, end], &[r], cfg.seg(12)));
    out.push(ball(cfg, end[0], end[1], end[2] - 0.4, 1.1, [1.0, 1.0, 1.25], 16));
    out
}

/// Charm that hangs from the origin, about 5 high: 0 sun, 1 bell, 2 moon, 3 hoop with a cross.
fn charm(cfg: &Cfg, kind: usize) -> Manifold {
    let t = cfg.pick(0.7, 0.8);
    match kind {
        0 => union(&[upright(&star(cfg, 2.6, 8, 0.6), -t, t), sphere(1.3, cfg.seg(20))]).translate(0.0, 0.0, -2.2),
        1 => lathe(cfg, &[[0.0, -4.6], [0.7, -4.6], [0.7, -3.9], [2.2, -3.9], [2.2, -3.4], [1.5, -2.2], [1.3, -1.0], [0.7, 0.0], [0.0, 0.0]], 0.0, 0.0, 0.0, 28),
        2 => crescent(cfg, 2.6, -t, t, 0.0).translate(0.0, 0.0, -2.5),
        _ => {
            let c = cfg.pick(0.5, 0.65);
            let ring = torus(2.1, 1.1 * c, 12, cfg.seg(36)).rotate(90.0, 0.0, 0.0);
            let arms = [0.0, 60.0, 120.0].map(|a| bx(-2.1, 2.1, -c, c, -c, c).rotate(0.0, a, 0.0));
            union(&[vec![ring], arms.to_vec()].concat()).translate(0.0, 0.0, -2.4)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn piece_is_whole() {
        crate::kits::river::whole_and_fit(build);
    }

    /// The way through is 36 mm high in the middle, and 25.4 mm wide up to a height of 29 mm.
    #[test]
    fn the_arch_is_open() {
        for (p, r) in trunk(1.0) {
            assert!(p[0].abs() > 8.0 || p[2] - r > 36.0 + SILL, "{p:?} {r}");
            assert!(p[2] > 32.0 || p[0] - r > 12.7, "{p:?} {r}");
        }
        // the drop of dew
        let (p, r) = trunk(1.0)[21];
        assert!(p[2] - r - 1.4 - 0.4 - 1.1 * 1.25 > 36.0 + SILL, "{p:?} {r}");
    }

    /// The snail has come through: it is on the summer side, and its tail still reaches the threshold.
    #[test]
    fn the_snail_is_in_summer() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let l = Local(v(SNAIL[0], SNAIL[1], GROUND + 0.3), rot(0.0, 0.0, 10.0), 1.3);
            let b = crate::kits::village::bounds(&rock(cfg, &snail(cfg, &l), 0.14));
            assert!(b[1] > -HALF[1] && b[4] > -3.2 && b[4] < 0.0, "fdm {fdm}: {b:?}");
        }
    }
}

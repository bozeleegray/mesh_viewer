//! Outlying Sea Stack (#1560), 1x1. Piece: stack.
//!
//! A lone pillar in front of the harbor, undercut by the waves and as wide as its square at the top. Iron rungs lead up a cleft in
//! front to the post: a stone hut across the rear right corner. A 25 mm base stands before the hut, its middle
//! 2.8 mm to the left and to the front, so that it stands out over the edge by about as much. Sea birds nest on the ledges. The sentry has been relieved by a gull.
use crate::geom::{interp, linspace, smoothstep, v, M3, V3};
use crate::kits::capital::xz_prism;
use crate::kits::coast::gull;
use crate::kits::isle::*;
use crate::kits::isle_life::flagstones;
use crate::kits::isle_yard::{kettle_hat, opening};
use crate::kits::place::Local;
use crate::kits::reef_growth::squarish;
use crate::kits::river::sculpted;
use crate::kits::swamp::{water_plate, WATER};
use crate::kits::underdark::{ball, filled, lathe, polar, up};
use crate::kits::village::{at, bx, diff, hull, hull_points, sphere, torus, union, warped_column};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Half the width of the plate and of the top.
const R: f64 = 0.5 * crate::kits::village::G - EDGE;
/// The post lies as high as the wall-walks.
const TOP: f64 = Z_WALK;
/// Cleft with the rungs: half its width and its depth.
const CLEFT: [f64; 2] = [3.4, 2.9];
/// Hut: distance of its walls from the middle line, inner corner, and the sum x + y on its slanted front; thickness of the walls.
const HUT: [f64; 3] = [2.9, 12.4, 13.0];
const T: f64 = 1.5;
/// Top of its walls, and its doorway.
const EAVES: f64 = TOP + 28.0;
const DOOR: [f64; 2] = [6.2, 25.0];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1560);
    filled(vec![("stack", stack(cfg, &mut rng))])
}

/// Radius of the pillar without its grain in a direction of `polar`: round at the notch of the waves, square at the top.
fn smooth(ang: f64, z: f64) -> f64 {
    let half = interp(z, &[1.0, 3.0, 8.0, 13.0, 26.0, 42.0, TOP], &[9.6, 9.0, 7.4, 7.6, 9.8, 12.9, 13.1]);
    squarish([half, half], interp(z, &[14.0, 40.0], &[2.3, 12.0]), ang)
}

/// How deep the cleft is there.
fn cleft(ang: f64, x: f64) -> f64 {
    if ang.to_radians().cos() < 0.0 { 0.0 } else { CLEFT[1] * (1.0 - smoothstep(CLEFT[0], CLEFT[0] + 0.9, x.abs())) }
}

/// Point and normal on the pillar.
fn face(ang: f64, z: f64) -> (V3, V3) {
    let r = smooth(ang, z);
    let x = r * ang.to_radians().sin();
    (up(polar(0.0, 0.0, r - cleft(ang, x), ang), z), up(polar(0.0, 0.0, 1.0, ang), 0.0))
}

fn pillar(cfg: &Cfg) -> Manifold {
    let (lumps, grain) = (Noise3::new(5.5, 1560), Noise3::new(1.7, 1561));
    let step = cfg.vox(0.3);
    let r = |a: f64, z: f64| {
        // `warped_column` counts from +X
        let ang = a + 90.0;
        let r = smooth(ang, z);
        let [x, y] = polar(0.0, 0.0, r, ang);
        let c = cleft(ang, x);
        // strata: each juts out a little over the one below, under 45 degrees
        let bed = (z / 4.6 + 0.35 * lumps.at(v(x, y, 0.0))).rem_euclid(1.0);
        let rough = 0.9 * lumps.at(v(x, y, 1.5 * z)) + cfg.pick(0.28, 0.2) * grain.at(v(x, y, z)) + 0.7 * smoothstep(0.0, 0.8, bed) * (1.0 - smoothstep(0.8, 1.0, bed));
        let calm = (1.0 - c / CLEFT[1]) * (1.0 - smoothstep(TOP - 5.0, TOP - 2.0, z));
        r - c + rough * calm
    };
    let nz = ((TOP - 0.5) / step).ceil() as usize + 1;
    warped_column(r, 0.5, TOP, nz, (2.0 * std::f64::consts::PI * R / step).ceil() as usize)
}

fn stack(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let rock = &pillar(cfg) - &flagstones(cfg, [-R, R, -R, R], TOP, rng, &[]);
    let mut out = vec![rock, water_plate(cfg, 1.0, 1.0, rng, &[[0.0, 0.0, 9.0]], None, &[]), hut(cfg)];
    // rungs in the cleft
    let n = 13;
    out.extend(linspace(5.0, TOP - 2.2, n).map(|z| rung(cfg, face(0.0, z).0, v(0.0, -1.0, 0.0), 4.4)));
    out.extend(sea(cfg, rng));
    out.extend(birds(cfg));
    &union(&out) ^ &bx(-R, R, -R, R, 0.0, 100.0)
}

/// Plan of the hut, `d` inside its outer faces, as points at the height z; `k`: drawn in toward its middle.
fn plan(d: f64, k: f64, z: f64) -> Vec<V3> {
    let (a, b) = (HUT[0] + d, HUT[1] - d);
    let s = HUT[2] + d * 2f64.sqrt();
    let c = 8.9;
    [[a, b], [b, b], [b, a], [s - a, a], [a, s - a]].map(|p| v(c + (p[0] - c) * k, c + (p[1] - c) * k, z)).to_vec()
}

fn prism(d: f64, k: f64, z0: f64, z1: f64) -> Manifold {
    hull_points(&[plan(d, k, z0), plan(d, k, z1)].concat())
}

/// From a wall that looks to -Y at y = 0 to the slanted front of the hut.
fn on_front(m: &Manifold) -> Manifold {
    m.rotate(0.0, 0.0, -45.0).translate(0.5 * HUT[2], 0.5 * HUT[2], TOP)
}

/// Stone hut with a doorway in its slanted front, slits to the sea on both outer sides and a stepped roof of slabs.
fn hut(cfg: &Cfg) -> Manifold {
    let [w, h] = DOOR;
    let mut solid = vec![prism(0.0, 1.0, TOP - 0.3, EAVES)];
    for i in 0..5 {
        let z = EAVES + 1.9 * f64::from(i);
        solid.push(prism(0.0, 1.0 - 0.19 * f64::from(i), z - 0.1, z + 1.9));
    }
    let g = cfg.pick(0.35, 0.6);
    let mut cuts = vec![
        // the room closes at 45 degrees or steeper
        hull_points(&[plan(T, 1.0, TOP), plan(T, 1.0, EAVES - 1.5), vec![v(8.9, 8.9, EAVES + 4.4)]].concat()),
        on_front(&xz_prism(&opening(w, h), -3.0, T + 1.4)),
    ];
    // courses on the outer faces
    for i in 1..7 {
        let z = TOP + COURSE * f64::from(i);
        cuts.push(&prism(-1.0, 1.0, z - 0.5 * g, z + 0.5 * g) - &prism(0.3, 1.0, z - 1.0, z + 1.0));
    }
    // slits to the right and to the rear
    let z = TOP + 13.0;
    cuts.extend([bx(9.0, 14.0, 7.2, 8.6, z, z + 8.0), bx(7.2, 8.6, 9.0, 14.0, z, z + 8.0)]);
    let shell = diff(&union(&solid), &cuts);
    let frame = &xz_prism(&opening(w + 2.2, h + 1.1), -0.55, 0.3) - &xz_prism(&opening(w, h), -2.0, 1.0);
    let top = EAVES + 9.5;
    // the sentry's spear stands in the corner of the hut, a ball ends the roof
    let spear = crate::kits::war::spear(cfg, 23.0).translate(10.0, 10.0, TOP - 0.1);
    union(&[shell, on_front(&frame), spear, ball(cfg, 8.9, 8.9, top + 0.7, 1.2, [1.0; 3], 24)])
}

/// Surf, rocks, weed and barnacles at the foot.
fn sea(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let ring = |a: f64, b: f64, n: usize| linspace(a, b, n).map(|a| polar(0.0, 0.0, smooth(a, WATER) + 0.7, a)).collect::<Vec<_>>();
    let mut out = vec![
        sea_rock(cfg, &[(v(9.4, -9.6, 2.0), v(3.0, 2.8, 4.4)), (v(11.0, -5.4, 1.8), v(1.8, 2.2, 2.8))], 31),
        sea_rock(cfg, &[(v(-10.2, 8.8, 2.0), v(2.6, 3.2, 3.6)), (v(-6.4, 11.2, 1.8), v(2.4, 1.6, 2.4))], 32),
        foam(cfg, &ring(-170.0, 170.0, 28), 0.7, 33),
        splash(cfg, &face, -48.0, 26.0, 10.0),
        barnacles(cfg, &face, [40.0, 150.0], 9.0, cfg.choose(12, 6), rng),
        barnacles(cfg, &face, [-150.0, -90.0], 9.0, cfg.choose(8, 4), rng),
    ];
    for [a, b] in [[34.0, 172.0], [-172.0, -84.0]] {
        out.push(weed(cfg, &face, [a, b], 11.0, rng));
    }
    let (p, n) = face(92.0, 15.0);
    out.push(mooring_ring(cfg, p, n));
    out
}

/// Nest on a ledge at an angle and a height: the ledge rises at 45 degrees from the rock. Gives its middle.
fn nest(cfg: &Cfg, ang: f64, z: f64, out: &mut Vec<Manifold>) -> V3 {
    let r = 2.9;
    let c = up(polar(0.0, 0.0, smooth(ang, z) + 0.2, ang), z);
    out.push(lathe(cfg, &[[0.0, -r - 0.8], [0.3, -r - 0.8], [r, -1.1], [r, -0.2], [0.0, -0.2]], c[0], c[1], c[2], 40));
    for (q, h) in [(2.1, 0.1), (1.9, 0.8)] {
        out.push(at(&torus(q, cfg.pick(0.6, 0.7), 10, cfg.seg(28)), c + v(0.0, 0.0, h)));
    }
    c
}

/// Three nests, and the gull that has taken over the watch with the sentry's hat.
fn birds(cfg: &Cfg) -> Vec<Manifold> {
    let mut out = Vec::new();
    let small = gull(cfg).scale(0.72, 0.72, 0.72);
    // two birds sit on their eggs, looking out to sea
    for (ang, z, turn) in [(-46.0, 25.0, 40.0), (134.0, 21.0, 220.0)] {
        let c = nest(cfg, ang, z, &mut out);
        out.push(at(&small.translate(-0.9, 0.0, 0.0).rotate(0.0, 0.0, turn), c + v(0.0, 0.0, 0.2)));
    }
    // the third nest: two eggs and a chick that calls for more
    let c = nest(cfg, 46.0, 29.0, &mut out);
    let tip = cfg.pick(0.35, 0.5);
    let e = |x: f64, y: f64, z: f64, r: f64, s: [f64; 3]| ball(cfg, c[0] + x, c[1] + y, c[2] + z, r, s, 20);
    out.extend([e(0.9, -0.5, 0.7, 0.85, [1.0, 0.85, 1.2]), e(0.5, 0.9, 0.7, 0.85, [0.85, 1.0, 1.2]), e(-0.8, 0.1, 1.0, 1.05, [1.0, 1.0, 1.1]), e(-0.8, -0.1, 2.3, 0.75, [1.0; 3])]);
    for q in [-0.3, 0.3] {
        out.push(hull(&[at(&sphere(cfg.pick(0.4, 0.5), 12), c + v(-0.8, -0.5, 2.6)), at(&sphere(tip, 12), c + v(-0.8 + q, -1.2, 3.4))]));
    }
    // on the roof of the hut
    let k = 0.86;
    let feet = v(7.6, 8.9, EAVES + 9.5 + 2.0);
    out.push(at(&gull(cfg).scale(k, k, k), feet));
    let hat = Local::new(feet + v(-1.63, 0.0, 2.5), M3::ID, 0.66);
    out.push(sculpted(cfg, &kettle_hat(&hat)));
    out
}

#[cfg(test)]
mod tests {
    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_fit() {
        crate::kits::river::whole_and_fit(super::build);
    }
}

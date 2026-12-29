//! Adult Bronze Dragon (#1036), Huge, on the 50 mm base: `kits::great_dragon` with the bronze dragon's head. It stands on a beach in what
//! the storm has left of a ship: a forefoot on the capstan, the anchor before it, the ribs of the hull behind it.
use crate::bases::Style;
use crate::geom::{rot, v, M3, UP, V3};
use crate::kits::dragon_heads::Color;
use crate::kits::dragon_lairs::{barnacle, cask, sand, starfish, surf};
use crate::kits::folk::{curve, hoop};
use crate::kits::great_dragon::{adult_pose, build as dragon, up, ADULT};
use crate::kits::place::{Disc, Local};
use crate::sdf::{add, rod, sub, Cone, Cuboid, Op};
use crate::{Built, Cfg, Result};
use std::f64::consts::TAU;

const CAPSTAN: V3 = v(-5.4, -8.3, 0.0);

/// Capstan on a torn piece of deck, a hawser round it, one bar left in its head.
fn capstan(cfg: &Cfg) -> Vec<Op> {
    let c = |z: f64| up(CAPSTAN[0], CAPSTAN[1], z);
    let mut o = Vec::new();
    for (i, (a, b)) in [(-10.2, -1.6), (-11.4, -2.4), (-9.6, -1.0), (-10.8, -2.0)].into_iter().enumerate() {
        let y = -11.6 + 2.1 * i as f64;
        o.push(add(Cuboid(up(0.5 * (a + b), y, 0.35), v(0.5 * (b - a), 0.95, 0.45), 0.1, rot(0.0, 0.0, 0.8 * (i as f64 - 1.5))), 0.03));
    }
    o.push(add(Disc { a: c(0.4), b: c(1.4), ra: 2.7, rb: 2.5, ease: 0.12 }, 0.05));
    o.push(add(Disc { a: c(1.0), b: c(4.0), ra: 1.8, rb: 1.6, ease: 0.1 }, 0.1));
    o.push(add(Disc { a: c(3.9), b: c(5.6), ra: 2.6, rb: 2.6, ease: 0.15 }, 0.08));
    for i in 0..8 {
        let (s, k) = (TAU * (i as f64 + 0.5) / 8.0).sin_cos();
        let d = v(k, s, 0.0);
        o.push(add(Cone(c(1.3) + d * 1.9, c(3.9) + d * 1.7, 0.42, 0.42), 0.08));
        // holes for the bars, below the foot
        o.push(sub(Cuboid(c(4.35) + d * 2.6, v(0.45, 0.36, 0.36), 0.05, rot(0.0, 0.0, s.atan2(k).to_degrees())), 0.03));
    }
    for z in [1.95, 2.65, 3.3] {
        o.push(add(hoop(c(z), UP, 2.25, 0.4), 0.06));
    }
    let d = v(-0.9239, -0.3827, 0.0);
    o.push(add(rod(c(4.35) + d * 1.8, c(4.35) + d * 6.2, cfg.r_haft(0.45)), 0.05));
    o
}

/// The anchor lies on its side; the hawser runs from its ring to the capstan.
fn anchor(cfg: &Cfg) -> Vec<Op> {
    let l = Local::new(up(5.4, -14.0, 0.95), rot(0.0, 0.0, 74.0), 1.0);
    let mut o = vec![
        add(l.cone([0.0, 4.6, 0.0], [0.0, -4.2, 0.0], 0.62, 0.8), 0.05),
        add(l.tube(&[[-3.6, -1.4, 0.0], [-2.5, -3.6, 0.0], [0.0, -4.7, 0.0], [2.5, -3.6, 0.0], [3.6, -1.4, 0.0]], &[0.5, 0.75, 0.9, 0.75, 0.5]), 0.15),
        // wooden stock and ring
        add(l.cuboid_r([0.0, 3.5, 0.15], [2.9, 0.5, 0.5], 0.15, rot(0.0, 9.0, 0.0)), 0.05),
        add(hoop(l.p(0.0, 5.5, 0.1), v(0.0, 0.0, 1.0), 0.95, 0.36), 0.08),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.cuboid_r([3.35 * s, -1.9, 0.05], [0.95, 1.15, 0.45], 0.15, rot(0.0, 0.0, 28.0 * s)), 0.12));
        o.push(add(hoop(l.p(1.6 * s, 3.5, 0.15), l.dir(1.0, 0.0, 0.0), 0.62, 0.26), 0.05));
    }
    let r = cfg.r_haft(0.42);
    let ring = l.p(0.0, 6.3, 0.0);
    let start = up(CAPSTAN[0] + 0.6, CAPSTAN[1] - 2.2, 1.9);
    o.push(add(curve(&[start, up(-3.2, -11.9, 1.1), up(-3.6, -14.4, 0.7), up(-1.8, -16.6, 0.7), ring], &[r]), 0.06));
    o
}

/// Three ribs of the hull with two strakes still nailed to them.
fn hull(cfg: &Cfg) -> Vec<Op> {
    let rib = |i: usize, z: f64| {
        let t = i as f64;
        up(-10.2 - 1.9 * t - 1.6 * (z / 11.0).powi(2), 12.6 - 4.4 * t + 0.5 * (z / 11.0), z)
    };
    let mut o = Vec::new();
    for (i, h) in [10.4, 11.6, 7.4].into_iter().enumerate() {
        let p: Vec<V3> = [-0.3, 0.33 * h, 0.66 * h, h].map(|z| rib(i, z)).to_vec();
        o.push(add(curve(&p, &[1.0, 0.85, 0.72, cfg.r_haft(0.5)]), 0.05));
    }
    for (z, from, to) in [(2.0, -0.35, 2.3), (5.0, -0.2, 2.2)] {
        let q = |t: f64| rib(0, z).lerp(rib(2, z), 0.5 * t) + v(-0.75, -0.3, 0.0);
        let (a, b) = (q(from), q(to));
        let x = (b - a).unit();
        let y = x.cross(UP).unit();
        o.push(add(Cuboid(a.lerp(b, 0.5), v(0.5 * (b - a).len(), cfg.pick(0.36, 0.45), 1.05), 0.08, M3([x, -y, UP])), 0.04));
    }
    o
}

fn beach(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![sand(ADULT, 70.0)];
    o.extend(cask(up(-14.8, -5.6, 1.4), up(-11.8, -1.8, 1.7), 1.6));
    o.extend(starfish(cfg, up(-6.8, -15.6, 0.75), UP, 1.7, 0.4));
    o.extend(starfish(cfg, up(10.6, -7.0, 0.75), UP, 1.4, 1.0));
    for (x, y, r) in [(-10.4, -13.6, 0.75), (-11.6, -12.8, 0.6), (-10.0, -15.0, 0.55), (12.4, -11.2, 0.6)] {
        o.extend(barnacle(up(x, y, 0.5), UP, r));
    }
    o.extend(surf(&[[-3.6, -18.8], [1.6, -19.0], [7.0, -17.8], [11.6, -15.2]], 0.7, 10362));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut scene = beach(cfg);
    scene.extend(capstan(cfg));
    scene.extend(anchor(cfg));
    scene.extend(hull(cfg));
    let mut pose = adult_pose();
    pose.head.1 = [14.0, -18.0];
    pose.head.2 = 24.0;
    dragon(cfg, Color::Bronze, 10361, &pose, Style::Earth, &scene, &[])
}

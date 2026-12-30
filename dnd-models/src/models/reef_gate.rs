//! Whalebone Gate (#1574), 3x1. Pieces: gate, net.
//!
//! The jaws of a whale stand between two pillars of coral on which the guards rest. The net hangs in a frame of driftwood behind the
//! jaws, its feet in two sockets; it lifts out upward. Both ends have the section and the joint of the reef wall (`reef_wall`).
use crate::geom::{linspace, v, UP, V3};
use crate::kits::coast::glass_float;
use crate::kits::fey::Round;
use crate::kits::reef_growth::*;
use crate::kits::underdark::{ball, filled, lathe};
use crate::kits::village::{at, bx, chain, cyl, diff, rod, sphere, union, G};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::FRAC_PI_2;

const HX: f64 = 1.5 * G - EDGE;
const HY: f64 = G / 2.0 - EDGE;
/// Arch of the jaws: half the distance of their feet and the height of the crown over the ground, both in the middle of the bone.
const ARCH: [f64; 2] = [17.4, 39.5];
/// Pillars: distance from the middle, y of the axis, radius, height.
const PILLAR: [f64; 4] = [26.4, -1.5, 6.7, 40.0];
/// Net: distance of its posts from the middle, y, foot and top of the posts.
const NET: [f64; 4] = [15.6, 5.3, 2.4, 31.5];
/// Radius of a post.
const POST: f64 = 1.2;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1574);
    filled(vec![("gate", gate(cfg, &mut rng)), ("net", net(cfg))])
}

/// Middle of the right jawbone and its radius, t from 0 at the foot to 1 at the crown.
fn bone(t: f64) -> (V3, f64) {
    let (s, c) = (FRAC_PI_2 * t).sin_cos();
    (v(ARCH[0] * c.max(0.0).powf(0.8), 0.0, GROUND + ARCH[1] * s), 3.5 - 1.1 * t)
}

/// The front of the right jawbone: u mm across it, at the height z.
fn on_bone(u: f64, z: f64) -> (V3, V3) {
    let t = ((z - GROUND) / ARCH[1]).clamp(0.0, 1.0).asin() / FRAC_PI_2;
    let (c, r) = bone(t);
    let q = (u / r).clamp(-0.9, 0.9);
    let n = v(q, -(1.0 - q * q).sqrt(), 0.0);
    (c + n * r, n)
}

fn jaw(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (pts, rs): (Vec<V3>, Vec<f64>) = linspace(0.0, 1.0, 15).map(bone).unzip();
    let mut out = vec![
        chain(&pts, &rs, cfg.seg(32)),
        // the joint of the jaw stands in the sand
        ball(cfg, ARCH[0] + 0.6, 0.0, GROUND + 0.8, 4.2, [1.0, 0.9, 0.75], 32),
    ];
    // teeth along the front, toward the opening
    for t in linspace(0.2, 0.86, 9) {
        let (c, r) = bone(t);
        let inward = (v(0.0, 0.0, GROUND + 14.0) - c).unit();
        let d = (inward * 0.55 + v(0.0, -1.0, 0.0)).unit();
        let l = 3.4 - 1.0 * t;
        let tip = cfg.pick(0.45, 0.6);
        out.push(chain(&[c + d * (r - 0.6), c + d * (r + 0.5 * l) + UP * 0.2, c + d * (r + l) + UP * 0.7], &[1.15, 0.9, tip], cfg.seg(16)));
    }
    out.push(barnacles(cfg, &on_bone, 0.8, 5.5, 1.0, 6, rng));
    out.push(barnacles(cfg, &on_bone, 1.6, 24.0, 1.0, 4, rng));
    union(&out)
}

/// Pillar on the right with a perch in front, one on top, and lamps for the guards.
fn pillar(cfg: &Cfg, rng: &mut Rng, seed: u64) -> Manifold {
    let [x, y, r, h] = PILLAR;
    let body = Round { x, y, prof: vec![[1.0, r], [6.0, r - 0.2], [22.0, r - 0.9], [34.0, r - 0.7], [h - 1.0, r + 0.4], [h, r + 0.2]] };
    let on = |a: f64, z: f64| body.on(a, z);
    let du = (1.0 / r).to_degrees();
    let mut out = vec![brain_column(cfg, &body, 1.0, h, 0.5, seed)];
    let p = body.on(0.0, 22.0).0;
    out.push(perch(cfg, p, 4.3));
    // a rail of coral on the outer half of the top, open toward the gate
    for a in [60.0, 100.0, 140.0, -170.0] {
        let q = body.on(a, h - 0.5).0;
        let c = v(x + (q[0] - x) * 0.8, y + (q[1] - y) * 0.8, h - 0.3);
        out.push(branch_coral(cfg, c, UP, rng.uniform(6.0, 8.0), cfg.pick(1.0, 1.2), rng));
    }
    let (p, n) = on(-42.0, 30.0);
    out.push(pearl_lamp(cfg, p, n));
    for (a, top) in [(35.0, 36.0), (-150.0, 36.0), (165.0, 35.0)] {
        out.push(climbing(cfg, &on, a, [1.6, top], du, cfg.pick(1.05, 1.2), rng));
    }
    let (p, n) = on(-15.0, 11.0);
    out.push(starfish(cfg, p, n, 2.4, 8.0));
    out.push(barnacles(cfg, &on, 20.0, 31.0, du, 5, rng));
    union(&out)
}

fn gate(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut out = vec![seabed(cfg, [HX, HY], &[[0.0, 0.0, 13.2]], 1574)];
    for (side, x0, x1) in [(1.0, 24.0, HX), (-1.0, -HX, -24.0)] {
        let place = |m: Manifold| if side < 0.0 { m.mirror([1.0, 0.0, 0.0]) } else { m };
        out.push(place(jaw(cfg, rng)));
        out.push(place(pillar(cfg, rng, if side > 0.0 { 40 } else { 41 })));
        let reef = Reef::new(cfg, x0, x1, if side > 0.0 { 742 } else { 744 });
        out.extend([reef.solid(cfg, &[]), reef.crest(cfg, rng), reef.foot(cfg, [side * 27.0 - 6.0, side * 27.0 + 6.0], rng)]);
        // plants at the feet
        out.push(sea_grass(cfg, side * 20.6, -9.6, GROUND, 8.0, 6, rng));
        out.push(anemone(cfg, side * 16.6, -9.4, GROUND, 1.8, rng));
        out.push(sea_grass(cfg, side * 20.4, 9.6, GROUND, 7.0, 6, rng));
        // socket for a post of the net
        let ring = lathe(cfg, &[[0.0, -0.4], [2.5, -0.4], [2.5, 2.2], [2.2, 3.0], [0.0, 3.0]], side * NET[0], NET[1], GROUND, 32);
        out.push(ring);
    }
    // the crown is bound with weed, a scallop hangs on it as the arms of the town
    let (crown, r) = bone(1.0);
    for k in [-1.0, 0.0, 1.0] {
        let cr = cfg.pick(0.7, 0.85);
        out.push(at(&crate::kits::village::torus(r + 0.1, cr, cfg.seg(14), cfg.seg(40)).rotate(0.0, 90.0, 0.0), crown + v(1.5 * k, 0.0, 0.0)));
    }
    out.push(scallop(cfg, crown + v(0.0, -r - 0.3, 0.0), v(0.0, -1.0, 0.0), 3.0, 0.0));
    let m = &union(&out) ^ &bx(-HX, HX, -HY, HY, 0.0, 80.0);
    let hole = |s: f64| cyl(s * NET[0], NET[1], NET[2] - 0.1, POST + cfg.pick(0.3, 0.4), 6.0, cfg.seg(32));
    diff(&m, &[joint(cfg, HX, 0.0), joint(cfg, -HX, 180.0), hole(1.0), hole(-1.0)])
}

/// Net of rope in a frame of driftwood, with floats on its head.
fn net(cfg: &Cfg) -> Manifold {
    let [x, y, z0, z1] = NET;
    let s = cfg.seg(24);
    let (low, high) = (8.4, z1 - 1.6);
    let r = cfg.pick(0.5, 0.65);
    let mut out = Vec::new();
    for side in [-1.0, 1.0] {
        out.push(cyl(side * x, y, z0, POST, z1 - z0, s));
        out.push(at(&sphere(1.35 * POST, s), v(side * x, y, z1)));
        for z in [low, high] {
            out.push(at(&crate::kits::village::torus(POST + 0.15, r, 12, s), v(side * x, y, z + 1.0)));
        }
    }
    // beams, a little crooked
    for (z, sag) in [(low, 0.3), (high, -0.4)] {
        out.push(chain(&[v(-x - 1.0, y, z), v(-0.3 * x, y, z + sag), v(0.4 * x, y, z - 0.5 * sag), v(x + 1.0, y, z)], &[1.05, 1.0, 1.05, 1.0], s));
    }
    // meshes: two sets of strands at 50 degrees
    let (sn, c) = 50f64.to_radians().sin_cos();
    let window = bx(-x, x, y - 3.0, y + 3.0, low, high);
    let mid = 0.5 * (low + high);
    let mut strands = Vec::new();
    for k in -10..=10 {
        for d in [v(c, 0.0, sn), v(-c, 0.0, sn)] {
            let m = v(4.0 * f64::from(k), y, mid);
            strands.push(rod(m - d * 20.0, m + d * 20.0, r, 12));
        }
    }
    out.push(&union(&strands) ^ &window);
    for q in [-9.0, 0.0, 9.0] {
        out.push(glass_float(cfg, q, y, high + 0.6, 1.5));
    }
    // a starfish that got caught
    out.push(starfish(cfg, v(4.4, y - 0.3, 18.0), v(0.0, -1.0, 0.0), 2.8, 15.0));
    union(&out)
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

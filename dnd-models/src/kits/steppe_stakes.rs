//! Stake wall of the Steppe Nomad Camp (#187): an earth bank with a step behind it, leaning stakes lashed to two rails,
//! hides stretched over them and the joint between the modules.
//!
//! A module runs along X, front (outer side) = -Y, and is one square deep. The step is `STEP_Z` high and runs from
//! y = -3.3 to the back; each end has a half dog-bone socket in it at y = `STAKE_JOINT_Y`.
use crate::geom::{V3, interp, v};
use crate::kits::steppe::{Frame, GP, frame, grass_tuft, hoof_print};
use crate::kits::steppe_camp::{cross_lash, rock};
use crate::kits::village::{G, at, bx, ccw, cyl, cyl_x, hull, prism, rod, section, sphere, union};
use crate::kits::village_join::{dogbone_clip, dogbone_socket};
use crate::rng::Rng;
use crate::{Cfg, Manifold};
use manifold_csg::JoinType;

/// Top of the step behind the stakes.
pub const STEP_Z: f64 = 7.0;
/// Top of the bank that the stakes stand in.
pub const CREST_Z: f64 = 10.0;
/// Socket line of the step.
pub const STAKE_JOINT_Y: f64 = 3.4;
/// Distance between two stakes: six to a square, the first half a pitch from the joint.
pub const PITCH: f64 = G / 6.0;
/// Heights of the two rails.
pub const RAILS: [f64; 2] = [13.0, 24.0];
/// Radius of a stake.
pub const STAKE_R: f64 = 1.35;
const RAIL_R: f64 = 0.85;
/// Lean of the stakes: how far they go outward for 1 mm of height.
const LEAN: f64 = 0.26;
/// Surface of the bank [y, z] from the front edge to the back edge.
const SURFACE: [[f64; 2]; 7] =
    [[-12.6, 1.4], [-12.0, GP], [-7.0, CREST_Z], [-4.8, CREST_Z], [-4.2, STEP_Z], [11.4, STEP_Z], [11.41, GP]];

/// Axis of the stakes at the height z.
pub fn stake_y(z: f64) -> f64 {
    -3.6 - LEAN * (z - 6.0)
}

/// Height of the bank at y.
pub fn bank_z(y: f64) -> f64 {
    let (ys, zs): (Vec<f64>, Vec<f64>) = SURFACE.iter().map(|p| (p[0], p[1])).unzip();
    interp(y, &ys, &zs)
}

/// The bank with its ground plate from x0 to x1.
pub fn bank(x0: f64, x1: f64) -> Manifold {
    let mut poly = vec![[-12.6, 0.0]];
    poly.extend(SURFACE);
    poly.extend([[12.0, GP], [12.6, 1.4], [12.6, 0.0]]);
    prism(&poly, x0, x1)
}

/// Logs that hold the step at the back and the edge of the crest, from x0 to x1, with pegs at the given places.
pub fn bank_logs(cfg: &Cfg, x0: f64, x1: f64, pegs: &[f64]) -> Manifold {
    let s = cfg.seg(20);
    let mut out = vec![
        cyl_x(11.35, 3.2, 1.15, x0, x1, s),
        cyl_x(11.35, 5.5, 1.15, x0, x1, s),
        cyl_x(-4.5, CREST_Z - 1.6, 1.2, x0, x1, s),
    ];
    out.extend(pegs.iter().map(|&x| cyl(x, 11.85, GP - 0.5, 0.75, STEP_Z - GP + 0.4, cfg.seg(16))));
    union(&out)
}

/// Pole from a to its point at b.
pub fn pointed(cfg: &Cfg, a: V3, b: V3, r: f64) -> Manifold {
    let d = (b - a).unit();
    let s = cfg.seg(16);
    hull(&[rod(a, b - d * (3.4 * r), r, s), at(&sphere(cfg.pick(0.35, 0.55), 10), b)])
}

/// Stake of the wall: foot in the bank at xf, point at xt and the height z.
pub fn stake(cfg: &Cfg, xf: f64, xt: f64, z: f64) -> Manifold {
    pointed(cfg, v(xf, stake_y(6.0), 6.0), v(xt, stake_y(z), z), STAKE_R)
}

/// Upright stakes at the places xs, long and short by turns, lashed to both rails.
pub fn stakes(cfg: &Cfg, xs: &[f64], rng: &mut Rng) -> Manifold {
    stakes_without(cfg, xs, &[], rng)
}

/// `stakes` with gaps at the numbers `gaps`; the others stand as they do without gaps.
pub fn stakes_without(cfg: &Cfg, xs: &[f64], gaps: &[usize], rng: &mut Rng) -> Manifold {
    let mut out = Vec::new();
    for (i, &x) in xs.iter().enumerate() {
        let z = if i % 2 == 0 { 33.4 } else { 29.8 } + rng.uniform(-0.9, 0.9);
        let xt = x + rng.uniform(-0.5, 0.5);
        if gaps.contains(&i) {
            continue;
        }
        out.push(stake(cfg, x, xt, z));
        out.extend(RAILS.map(|h| rail_lash(cfg, x, h)));
    }
    union(&out)
}

/// Lashing of a stake to the rail at the height h.
pub fn rail_lash(cfg: &Cfg, x: f64, h: f64) -> Manifold {
    let c = v(x, (stake_y(h) + rail_y(h)) / 2.0, h);
    cross_lash(cfg, c, v(1.0, 0.0, 0.0), v(0.0, -LEAN, 1.0), 1.55)
}

/// Axis of the rail at the height h, behind the stakes.
pub fn rail_y(h: f64) -> f64 {
    stake_y(h) + STAKE_R + RAIL_R - 0.35
}

/// The rail at the height h from x0 to x1.
pub fn rail(cfg: &Cfg, h: f64, x0: f64, x1: f64) -> Manifold {
    cyl_x(rail_y(h), h, RAIL_R, x0, x1, cfg.seg(16))
}

/// Radius of a short stake.
pub const LOW_R: f64 = 0.95;

/// Foot and point of the short stakes at the places xs.
pub fn low_lines(xs: &[f64], rng: &mut Rng) -> Vec<[V3; 2]> {
    let one = |&x: &f64| {
        let d = rng.uniform(-0.7, 0.7);
        [v(x, -8.0, 6.3), v(x + d, -11.9, rng.uniform(12.4, 13.8))]
    };
    xs.iter().map(one).collect()
}

/// Short stakes at the places xs that stick out of the outer slope at a man's knee height.
pub fn low_stakes(cfg: &Cfg, xs: &[f64], rng: &mut Rng) -> Manifold {
    union(&low_lines(xs, rng).iter().map(|&[a, b]| pointed(cfg, a, b, LOW_R)).collect::<Vec<_>>())
}

/// Face of the stakes at x and the height z, from outside.
pub fn outside(x: f64, z: f64) -> Frame {
    frame(v(x, stake_y(z), z), v(1.0, 0.0, 0.0), v(0.0, -LEAN, 1.0))
}

/// Face of the stakes at x and the height z, from the step.
pub fn inside(x: f64, z: f64) -> Frame {
    frame(v(x, stake_y(z), z), v(-1.0, 0.0, 0.0), v(0.0, -LEAN, 1.0))
}

/// Height of the outer side of a hide above the axes of the stakes.
pub fn hide_top(cfg: &Cfg) -> f64 {
    0.95 + cfg.pick(1.2, 1.6)
}

/// Hide w wide and h high on the face `fr`: legs at the corners, held by pegs, with a seam of stitches down one side.
pub fn hide(cfg: &Cfg, fr: &Frame, w: f64, h: f64) -> Manifold {
    let shape = [
        [-0.5, 0.5], [-0.42, 0.18], [-0.36, -0.08], [-0.42, -0.26], [-0.5, -0.5], [-0.26, -0.4], [0.0, -0.46], [0.26, -0.4],
        [0.5, -0.5], [0.42, -0.26], [0.36, -0.08], [0.42, 0.18], [0.5, 0.5], [0.24, 0.41], [0.0, 0.46], [-0.24, 0.41],
    ];
    let poly = shape.map(|[a, b]| [a * w, b * h]);
    let cs = section(&ccw(&poly)).offset(-0.4, JoinType::Round, 2.0, 12).offset(0.9, JoinType::Round, 2.0, 12);
    let top = hide_top(cfg);
    let mut out = vec![Manifold::extrude(&cs, top - 0.95).translate(0.0, 0.0, 0.95)];
    let (pr, k) = (cfg.pick(0.55, 0.75), 0.42);
    for (a, b) in [(-k, k), (k, k), (-k, -k), (k, -k)] {
        out.push(sphere(pr, 12).translate(a * w, b * h, top));
    }
    if !cfg.fdm {
        let n = (h * 0.6 / 1.5) as i64;
        for i in 0..n {
            let b = -0.3 * h + (i as f64 + 0.5) * 0.6 * h / n as f64;
            out.push(bx(-0.62, 0.62, -0.32, 0.32, top - 0.3, top + 0.3).rotate(0.0, 0.0, 20.0).translate(0.3 * w, b, 0.0));
        }
    }
    fr.on(&union(&out))
}

/// Round shield of radius r hung on the inner side of the stakes, with a rim, a boss and four studs.
pub fn shield(cfg: &Cfg, fr: &Frame, r: f64) -> Manifold {
    let s = cfg.seg(40);
    let rim = &cyl(0.0, 0.0, 1.0, r, 1.75, s) - &cyl(0.0, 0.0, 2.3, r - cfg.pick(0.8, 1.1), 2.0, s);
    let mut out = vec![rim, sphere(1.0, cfg.seg(24)).scale(r * 0.32, r * 0.32, 1.1).translate(0.0, 0.0, 2.2)];
    out.extend((0..4).map(|k| {
        let a = (45.0 + 90.0 * k as f64).to_radians();
        sphere(cfg.pick(0.45, 0.6), 10).translate(r * 0.56 * a.cos(), r * 0.56 * a.sin(), 2.3)
    }));
    fr.on(&union(&out))
}

/// Grass and stones of the bank at the places [x, y]; every fourth is a stone.
pub fn sod(cfg: &Cfg, pts: &[[f64; 2]], rng: &mut Rng) -> Manifold {
    let one = |(i, &[x, y]): (usize, &[f64; 2])| {
        let z = bank_z(y);
        if i % 4 == 3 { rock(cfg, x, y, z, rng.uniform(1.0, 1.5), rng, 0.8, 0.25) } else { grass_tuft(cfg, x, y, z - 0.1, rng) }
    };
    union(&pts.iter().enumerate().map(one).collect::<Vec<_>>())
}

/// Hoof prints [x, y, angle] in the top of the step.
pub fn step_prints(pts: &[[f64; 3]]) -> Manifold {
    union(&pts.iter().map(|&[x, y, a]| hoof_print(x, y, a, 0.35).translate(0.0, 0.0, STEP_Z - GP)).collect::<Vec<_>>())
}

/// Sockets of the joints at the ends [x, y, angle].
pub fn stake_sockets(cfg: &Cfg, ends: &[[f64; 3]]) -> Manifold {
    union(&ends.iter().map(|&e| dogbone_socket(cfg, e, STEP_Z, 3.0, 2.4, 2.2, 4.0)).collect::<Vec<_>>())
}

/// The clip for a joint, laid on the step at (x, y).
pub fn stake_clip(cfg: &Cfg, x: f64, y: f64, ang: f64) -> Manifold {
    dogbone_clip(cfg, x, y, STEP_Z + 0.01, ang, 3.0, 2.4, 2.2, 4.0)
}

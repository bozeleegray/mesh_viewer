//! Nautilus Villa (#1564), 3x2. Pieces: villa, side.
//!
//! A merchant's home in the shell of a giant nautilus that stands on its keel. The spiral lies in the plane of X and Z; its mouth,
//! at the bottom, looks to +X and is the door. Walls of the shell divide it into a hall and two rooms above. The front of the shell
//! is a piece of its own: two pins hold it, it slides off to the front and shows the rooms and the small chambers of the coil.
//!
//! The spiral: at t degrees back from the bottom (90 = left, 180 = top, 270 = right) the outer edge has the radius `radius(t)`, a
//! quarter of it one turn later. Everything about the shell follows from that and from `half_width`.
use crate::geom::{linspace, smoothstep, v, UP, V3};
use crate::kits::reef_growth::*;
use crate::kits::underdark::{ball, filled, lathe, polar, stool, table, urn};
use crate::kits::village::{bevel_plate, bx, cyl_y, diff, solid, sphere, union, G};
use crate::rng::Rng;
use crate::sdf::Field;
use crate::{Built, Cfg, Manifold, Result};

const LX: f64 = 1.5 * G - EDGE;
const LY: f64 = G - EDGE;
/// Middle of the spiral, in x and z.
const C: [f64; 2] = [-2.4, 48.0];
/// Radius of the outer edge at the bottom.
const R0: f64 = 48.0;
/// The mouth ends this many degrees before the bottom.
const MOUTH: f64 = 12.0;
/// Thickness of the shell and of the walls in it.
const WALL: f64 = 2.6;
/// The front of the shell, up to this y, lifts off.
const CUT: f64 = -5.0;
/// Exponent of the cross-section: between an ellipse (2) and a box.
const N: f64 = 3.5;
/// Floors of the hall [up to x from the middle of the spiral, height], from the left.
const STEPS: [[f64; 2]; 3] = [[-17.5, 21.0], [-8.0, 12.0], [99.0, 5.5]];
/// Ceiling of the hall, floor of the bedroom, floor of the study.
const LEVELS: [f64; 3] = [40.5, 43.1, 50.4];
/// Top of the terrace, a step below the hall.
const TERRACE: f64 = 4.0;
/// Angle of the wall between the bedroom and the study.
const DIVIDER: f64 = 150.0;
/// Pins in the cut: x from the middle of the spiral, z, radius.
const PINS: [[f64; 3]; 2] = [[0.0, 48.0, 1.4], [-12.0, 8.8, 1.2]];

fn radius(t: f64) -> f64 {
    R0 * 4f64.powf(-t / 360.0)
}

/// Distance from the middle of the spiral and angle t of a point, from -MOUTH to 360 - MOUTH.
fn spiral(x: f64, z: f64) -> (f64, f64) {
    let (dx, dz) = (x - C[0], z - C[1]);
    let t = (-dx).atan2(-dz).to_degrees();
    (dx.hypot(dz), (t + MOUTH).rem_euclid(360.0) - MOUTH)
}

/// Half axis across the shell at a distance q from the middle, for an outer edge at r: it is widest halfway out.
fn half_width(q: f64, r: f64) -> f64 {
    0.48 * r * (0.55 + 0.45 * (q / (0.45 * r)).min(1.0))
}

/// About the distance to the surface of the whorl with the outer edge r, `inset` inside it.
fn whorl(q: f64, y: f64, r: f64, inset: f64) -> f64 {
    let (a, b) = (0.55 * r - inset, half_width(q, r) - inset);
    let (u, w) = ((q - 0.45 * r).max(0.0) / a, y.abs() / b);
    ((u.powf(N) + w.powf(N)).powf(1.0 / N) - 1.0) * a.min(b)
}

/// The whole shell without its rooms.
fn outside(p: V3) -> f64 {
    let (q, t) = spiral(p[0], p[2]);
    let one = |t: f64| {
        let r = radius(t);
        // growth lines, coarser toward the mouth
        let line = (0.5 + 0.5 * (t * 80f64.to_radians()).cos()).powi(3);
        let mut d = whorl(q, p[1], r, 0.0) + 0.42 * (r / R0).powf(0.5) * line;
        if t < 90.0 {
            d = d.max(-q * (t + MOUTH).to_radians().sin());
        }
        d
    };
    // beside the mouth the last whorl is seen from outside
    let d = if t > 270.0 { one(t).min(one(t - 360.0)) } else { one(t) };
    // a groove follows the coil on both flanks
    let edge = q - radius(t + 360.0);
    if d.abs() < 1.5 { d + 0.6 * (1.0 - smoothstep(0.25, 0.75, edge.abs())) } else { d }
}

/// The rooms: negative inside.
fn rooms(p: V3) -> f64 {
    let (q, t) = spiral(p[0], p[2]);
    if t > 264.0 {
        return 5.0;
    }
    let r = radius(t);
    let dx = p[0] - C[0];
    let floor = STEPS.iter().find(|s| dx < s[0]).map_or(0.0, |s| s[1]);
    let s = q * (t - DIVIDER).to_radians().sin();
    let hall = if t < 120.0 { (p[2] - LEVELS[0]).max(floor - p[2]) } else { 5.0 };
    let bedroom = if t < DIVIDER { (LEVELS[1] - p[2]).max(s + 0.5 * WALL) } else { 5.0 };
    let study = if t > DIVIDER { (LEVELS[2] - p[2]).max(0.5 * WALL - s) } else { 5.0 };
    whorl(q, p[1], r, WALL).max(0.25 * r - q).max(hall.min(bedroom).min(study))
}

/// The small chambers of the coil, cut into the face behind the front piece.
fn chambers(p: V3) -> f64 {
    let (q, t) = spiral(p[0], p[2]);
    let s = if t < 264.0 { t + 360.0 } else { t };
    let r = radius(s);
    let k = s / 36.0;
    let wall = q * (36.0 * (0.5 - (k - k.floor() - 0.5).abs())).to_radians().sin();
    let across = (p[1] - (CUT + 1.6)).max(CUT - 0.8 - p[1]);
    across.max(q - r + 1.3).max(0.25 * r + 1.1 - q).max(0.5 - wall)
}

/// Point and outward normal of the flank at (x, z), at the rear (`side` 1) or in front (-1).
fn flank(side: f64, x: f64, z: f64) -> (V3, V3) {
    let y = |x: f64, z: f64| {
        let (q, t) = spiral(x, z);
        let r = radius(t);
        let u = ((q - 0.45 * r).max(0.0) / (0.55 * r)).min(0.99);
        half_width(q, r) * (1.0 - u.powf(N)).powf(1.0 / N)
    };
    let slope = |a: f64, b: f64| (a - b) / 1.2;
    let (sx, sz) = (slope(y(x + 0.6, z), y(x - 0.6, z)), slope(y(x, z + 0.6), y(x, z - 0.6)));
    (v(x, side * y(x, z), z), v(-sx, side, -sz).unit())
}

/// Point and outward normal of the outer edge at t degrees, y mm from the middle.
fn keel(t: f64, y: f64) -> (V3, V3) {
    let (s, c) = t.to_radians().sin_cos();
    let (n, r) = (v(-s, 0.0, -c), radius(t));
    let (a, b) = (0.55 * r, half_width(r, r));
    let w = y.abs() / b;
    let u = (1.0 - w.powf(N)).powf(1.0 / N);
    let across = v(0.0, y.signum() * w.powf(N - 1.0) / b, 0.0);
    (v(C[0], y, C[1]) + n * (0.45 * r + a * u), (n * (u.powf(N - 1.0) / a) + across).unit())
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let rng = &mut Rng::new(1564);
    let mut f = Field::new(v(C[0] - 35.5, -24.8, 0.6), v(C[0] + 18.5, 24.8, C[1] + 26.0), cfg.vox(0.25));
    f.map(|p, _| outside(p).max(-rooms(p)).max(-chambers(p)));
    let shell = solid(f);
    let mut f = Field::new(v(C[0] - 35.5, CUT - 1.0, 0.6), v(C[0] + 18.5, 24.8, C[1] + 26.0), cfg.vox(0.5));
    f.map(|p, _| outside(p) + 1.0);
    let within = solid(f);

    // each half keeps its own growth
    let front = bx(-LX, LX, -LY, CUT - 0.1, 0.0, 90.0);
    let behind = bx(-LX, LX, CUT, LY, 0.0, 90.0);
    let grown = [&growth(cfg, 1.0, rng) ^ &behind, &growth(cfg, -1.0, rng) ^ &front];
    let windows = [[-15.0, 29.0, 3.8], [-18.0, 55.0, 3.0], [8.0, 57.4, 2.2]].map(|[x, z, r]| [C[0] + x, z, r]);
    let holes: Vec<Manifold> = windows.iter().map(|&[x, z, r]| cyl_y(x, z, r, 2.0, 40.0, cfg.seg(40))).collect();
    // swimmers go from room to room through round openings
    let (s, c) = (180.0 - DIVIDER).to_radians().sin_cos();
    let mid = v(C[0] - 15.5 * s, 4.0, C[1] + 15.5 * c);
    let across = v(c, 0.0, s);
    let mut doors = holes;
    doors.push(crate::kits::village::rod(mid - across * 2.6, mid + across * 2.6, 3.4, cfg.seg(40)));
    doors.push(crate::kits::village::cyl(C[0] - 27.0, 3.0, LEVELS[0] - 0.8, 3.0, 4.2, cfg.seg(40)));

    let frames = windows.map(|[x, z, r]| {
        let r1 = cfg.pick(0.9, 1.05);
        let ring: Vec<[f64; 2]> = linspace(0.0, 2.0 * std::f64::consts::PI, 25).map(|a| [x + (r + 0.6 * r1) * a.cos(), z + (r + 0.6 * r1) * a.sin()]).collect();
        let ledge = perch(cfg, flank(1.0, x, z - r - 0.6).0, 2.7);
        union(&[bead(cfg, &|x, z| flank(1.0, x, z), &ring, r1), ledge])
    });
    let hull = diff(&union(&[vec![shell], frames.to_vec(), grown.to_vec()].concat()), &doors);

    let room = &union(&furniture(cfg, rng)) ^ &within;
    let pin = |k: usize, grow: f64, l: f64| {
        let [x, z, r] = PINS[k];
        cyl_y(C[0] + x, z, r + grow, CUT - l, CUT + 0.5, cfg.seg(32))
    };
    let mut villa = vec![&union(&[hull.clone(), room]) ^ &behind, pin(0, 0.0, 2.0), pin(1, 0.0, 2.0)];
    villa.extend(ground(cfg, rng));
    let villa = &union(&villa) ^ &bx(-LX, LX, -LY, LY, 0.0, 90.0);

    let side = &(&hull ^ &front) ^ &bx(-LX, LX, -LY, LY, GROUND, 90.0);
    let slack = cfg.pick(0.3, 0.4);
    let side = diff(&side, &[pin(0, slack, 2.5), pin(1, slack, 2.5)]);
    // slivers of the relief that the cuts leave behind
    let side = crate::kits::village::clean(&side, 0.5);
    filled(vec![("villa", villa), ("side", side)])
}

/// What grows on a flank: climbing coral, starfish, barnacles along the keel.
fn growth(cfg: &Cfg, side: f64, rng: &mut Rng) -> Manifold {
    let on = |x: f64, z: f64| flank(side, x, z);
    let x = |d: f64| C[0] + d;
    let mut out = vec![
        climbing(cfg, &on, x(-3.0), [9.0, 27.0], 1.0, cfg.pick(1.1, 1.25), rng),
        climbing(cfg, &on, x(-22.0), [27.0, 47.0], 1.0, cfg.pick(1.05, 1.2), rng),
        barnacles(cfg, &on, x(-9.0), 14.0, 1.0, 9, rng),
        barnacles(cfg, &on, x(-25.0), 51.0, 1.0, 7, rng),
        barnacles(cfg, &on, x(3.0), 64.0, 1.0, 6, rng),
    ];
    for [a, z, r, spin] in [[-13.0, 41.0, 3.0, 10.0], [4.0, 23.0, 2.8, 35.0], [-9.0, 62.0, 2.4, 50.0]] {
        let (p, n) = on(x(a), z);
        out.push(starfish(cfg, p, n, r, spin));
    }
    // both halves of the keel carry something, clear of the cut
    for (t, y, k) in [(100.0, 4.5, 0), (128.0, 3.0, 1), (172.0, 4.6, 2), (205.0, 3.0, 1)] {
        let (p, n) = keel(t, if side > 0.0 { y - 2.0 } else { CUT - y });
        let p = p - n * 0.3;
        out.push(match k {
            0 => urchin(cfg, p, n, 2.3),
            1 => union(&[-0.9, 0.9].map(|d| barnacle(cfg, p + v(0.0, 0.8 * d, 0.0), n, 1.3 + 0.2 * d))),
            _ => branch_coral(cfg, p, UP, 5.5, cfg.pick(1.1, 1.25), rng),
        });
    }
    union(&out)
}

/// Furniture of the three rooms, all behind the cut.
fn furniture(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let x = |d: f64| C[0] + d;
    let [low, mid, high] = [STEPS[2][1], STEPS[1][1], STEPS[0][1]];
    let [_, bed, study] = LEVELS;
    let mut out = vec![
        // hall: counting table with a stool and a clam full of pearls, jars on the steps
        table(cfg, x(-3.4), 8.0, low, 3.7, 7.4),
        stool(cfg, x(2.6), 10.2, low, 4.6, 1.9),
        clam_chest(cfg, x(-13.4), 1.0, mid, 3.2, 0.0),
        urn(cfg, x(-13.0), 8.4, mid, 1.9, 6.0),
        urn(cfg, x(-20.0), -1.4, high, 1.7, 5.4),
        urn(cfg, x(-20.6), 3.0, high, 1.5, 4.4),
        sponges(cfg, x(-20.4), 7.4, high, 1.4, 6.4, 3, rng),
        // bedroom: a sponge for a bed, a bolster, a chest
        ball(cfg, x(-15.6), 6.2, bed + 1.2, 5.6, [1.0, 0.9, 0.5], 40),
        ball(cfg, x(-19.4), 6.2, bed + 3.8, 2.2, [0.8, 1.5, 0.8], 24),
        clam_chest(cfg, x(-16.4), -1.6, bed, 2.4, 0.0),
        urn(cfg, x(-24.0), -1.0, bed, 1.5, 5.0),
        // study: a desk with a scallop on it, a jar
        lathe(cfg, &[[0.0, -0.3], [2.2, -0.3], [1.3, 1.0], [1.3, 2.4], [3.1, 4.2], [3.1, 5.0], [0.0, 5.0]], x(9.6), 1.4, study, 36),
        scallop(cfg, v(x(9.6), 1.4, study + 4.9), UP, 1.3, 20.0),
        urn(cfg, x(12.4), -3.0, study, 1.1, 3.6),
    ];
    // pearl lamps on brackets: beside the mouth, over the bed, over the desk
    for [d, z] in [[-4.0, 22.0], [-14.0, 62.0], [3.4, 60.0]] {
        let (p, n) = flank(1.0, x(d), z);
        out.push(pearl_lamp(cfg, p - n * (WALL - 0.3), v(0.0, -1.0, 0.0)));
    }
    out
}

/// Seabed with the rocks that carry the keel, and the terrace of fan coral before the mouth.
fn ground(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let g = GROUND;
    let (tx, tr) = (22.6, 13.6);
    let floor = TERRACE;
    let mut out = vec![
        seabed(cfg, [LX, LY], &[[tx, 0.0, tr + 0.8], [C[0], 0.0, 11.0], [C[0] + 4.0, -7.0, 9.0], [C[0] - 6.0, -8.0, 6.0]], 1564),
        // threshold behind the cut, up to the floor of the hall
        bevel_plate(C[0] - 4.0, C[0] + 11.0, CUT, 12.0, STEPS[2][1], 0.4),
        // terrace, cut back where the front piece stands
        &lathe(cfg, &[[0.0, 1.0], [tr, 1.0], [tr, floor - 0.4], [tr - 0.4, floor], [0.0, floor]], tx, 0.0, 0.0, 96)
            - &bx(-LX, C[0] + 11.0, -LY, CUT, g, 9.0),
    ];
    // paving: scallops let into the terrace along its rim
    for k in 0..7 {
        let a = -30.0 + 40.0 * k as f64;
        let [x, y] = polar(tx, 0.0, tr - 2.2, a);
        if x > C[0] + 14.5 {
            out.push(scallop(cfg, v(x, y, floor - 0.1), UP, 1.3, a));
        }
    }
    // hedge of sea fans; the way in from the front stays open
    for (a, w, h) in [(52.0, 10.0, 12.0), (90.0, 12.0, 15.5), (128.0, 11.0, 13.0), (164.0, 10.0, 14.0)] {
        let [x, y] = polar(tx, 0.0, tr - 0.6, a);
        let [s, c] = [f64::to_radians(a).sin(), f64::to_radians(a).cos()];
        out.push(fan_coral(cfg, v(x, y, floor - 0.6), v(c, s, 0.0), w, h, rng));
    }
    // two posts of coral with pearls at the edge of the terrace
    for [x, y] in [[13.4, -18.6], [33.2, -17.6]] {
        out.push(lathe(cfg, &[[0.0, -0.4], [1.9, -0.4], [1.1, 1.6], [0.9, 7.6], [1.8, 9.0], [1.8, 9.5], [0.0, 9.5]], x, y, g, 28));
        out.push(sphere(1.9, cfg.seg(32)).translate(x, y, g + 10.9));
        out.push(barnacles(cfg, &|u, _| (v(x + u, y - 1.7, g + 0.2), UP), 0.0, 0.0, 1.0, 2, rng));
    }
    // rocks under the keel, behind the cut
    for ([dx, y, r], h) in [([-13.5, 2.0, 5.4], 5.5), ([-19.5, 0.8, 5.0], 9.5), ([-20.5, 8.0, 5.2], 9.5), ([-26.0, 3.4, 5.2], 16.5), ([-14.0, 10.0, 5.0], 6.0)] {
        out.push(brain_rock(cfg, C[0] + dx, y, r, h));
    }
    out.push(branch_coral(cfg, v(-32.6, -13.0, g - 0.2), UP, 13.0, 1.5, rng));
    out.push(sponges(cfg, -33.0, 16.0, g, 2.1, 10.0, 5, rng));
    out.push(brain_ball(cfg, v(-20.6, -18.6, g + 0.8), 3.4, 8));
    out.push(anemone(cfg, -27.6, -20.6, g, 2.2, rng));
    out.push(anemone(cfg, -14.4, -21.2, g, 1.8, rng));
    out.push(urchin(cfg, v(-26.0, -13.6, g), UP, 2.3));
    for [x, y, h] in [[-35.4, -4.0, 8.0], [-23.0, 21.6, 8.5], [-9.6, 22.4, 6.5], [8.0, 21.8, 7.5], [35.2, 21.0, 8.0], [35.2, -21.4, 6.5], [-35.0, -21.6, 6.0]] {
        out.push(sea_grass(cfg, x, y, g, h, 7, rng));
    }
    out.push(starfish(cfg, v(19.6, -20.4, g + 0.2), UP, 2.2, 15.0));
    out
}

/// Rock that tapers upward and stays behind the cut; its top is buried in the shell.
fn brain_rock(cfg: &Cfg, x: f64, y: f64, r: f64, h: f64) -> Manifold {
    let body = crate::kits::fey::Round { x, y, prof: vec![[1.0, r], [GROUND + 0.35 * h, 0.95 * r], [GROUND + h, 0.62 * r]] };
    &brain_column(cfg, &body, 1.0, GROUND + h, 0.6, (x.abs() * 10.0) as u64) ^ &bx(-LX, LX, CUT + 0.2, LY, 0.0, 60.0)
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

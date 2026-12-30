//! Goblinoid War Camp (#189), batch 4: Siege Workshop (#200), 3x3. A muddy yard, open on all sides, where a catapult is
//! being put together: three of its wheels are on, the fourth leans on the frame, and a tripod of poles hoists the
//! throwing arm. Beside it a battering ram on rollers, a beam on sawhorses, timber, rope and stone shot. One piece, `base`.
//!
//! Detail pass (#2661): the camp has found its first pilot. A goblin in cap and goggles sits in the spoon with wings of hide strapped
//! to its arms and begins to have doubts. Its mate stands beside the hoist with its fingers in its ears.
//!
//! Units mm, Z up, front = -Y.
use crate::geom::{V3, v};
use crate::kits::infernal::flame;
use crate::kits::steppe_camp::{big_wheel, rock};
use crate::kits::underdark::{filled, lathe};
use crate::kits::village::{G, at, bx, chain, cyl, cyl_x, cyl_y, diff, hull, on_face, rod, sphere, torus, union};
use crate::kits::village_base::barrel;
use crate::kits::village_props::{ladder, rope_coil, skull};
use crate::kits::war::{
    DEEP, Mood, Mud, PH, along, axe, beast_skull, clan_mark, goblin_head, iron_plate, log, mud, put, stake, tie, trophy_pole, tusk,
};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// Half side of the plate.
const C: f64 = 1.5 * G;
/// Height at which things are set down.
const Z: f64 = PH - 0.3;
/// Where the middle of the catapult stands.
const CAT: [f64; 2] = [7.0, 7.0];
/// Half length of its frame, the middle of its side beams, half their width, and their lower and upper edge.
const FL: f64 = 20.0;
const FX: f64 = 8.5;
const FW: f64 = 1.6;
const F0: f64 = 5.0;
const F1: f64 = 8.4;
/// The pilot's mate: place and turn (degrees).
const MATE: [f64; 3] = [25.0, 24.8, -30.0];
/// Wheels: radius, distance from the middle along the frame and across it.
const WR: f64 = 5.0;
const WY: f64 = 13.0;
const WX: f64 = 12.4;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(200);
    let rng = &mut rng;
    let ground = Mud {
        level: &[
            [-9.0, 26.0, -12.0, 37.0],
            [-33.0, -17.0, -30.0, 6.0],
            [-37.0, -10.0, 8.0, 36.0],
            [9.0, 34.0, -32.0, -20.0],
            [24.0, 37.0, -14.0, 36.0],
        ],
        ruts: &[[-5.4, -38.0, -5.4, -7.0], [6.0, -38.0, 5.0, -14.0]],
        prints: &[[-0.6, -31.0, 84.0, 6.0], [2.2, -24.0, 98.0, 6.0], [-1.0, -17.0, 86.0, 6.0], [-12.6, -20.0, 60.0, 5.4], [-9.6, -14.0, 70.0, 5.4]],
        pits: &[],
    };
    let mut parts = vec![mud(cfg, C, C, rng, &ground)];
    parts.push(put(&catapult(cfg, rng), CAT[0], CAT[1], Z, 0.0));
    parts.push(put(&pilot(cfg), CAT[0], CAT[1], Z, 0.0));
    parts.push(put(&mate(cfg), MATE[0], MATE[1], Z, MATE[2]));
    parts.extend(ram(cfg, rng));
    parts.extend(sawhorses(cfg, rng));
    parts.extend(timber(cfg, rng));
    parts.extend(shot(cfg, rng));
    parts.extend(corner(cfg, rng));
    parts.extend(litter(cfg, rng));
    let m = &union(&parts) ^ &bx(-C, C, -C, C, 0.0, 90.0);
    filled(vec![("base", m)])
}

/// The catapult on the ground at the origin; it throws toward -Y.
fn catapult(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut out = Vec::new();
    // side beams, hewn square, with their ends cut at a slant
    for q in [-1.0, 1.0] {
        let x = q * FX;
        let beam = hull(&[
            bx(x - FW, x + FW, -FL + 1.2, FL - 0.8, F0, F1),
            bx(x - FW, x + FW, -FL, FL, F0 + 1.2, F1 - 0.4),
        ]);
        let face = if q < 0.0 { "left" } else { "right" };
        out.push(beam);
        for u in [-17.4, 9.6, 17.4] {
            out.push(on_face(&iron_plate(cfg, 4.4, 2.9, rng).translate(u, -0.2, (F0 + F1) / 2.0), face, 2.0 * (FX + FW), 2.0 * FL));
        }
    }
    // cross beams; their tenons stand out through the side beams
    let e = FX + FW + 0.9;
    for y in [-18.0, -2.0, 18.0] {
        out.push(bx(-FX, FX, y - 1.4, y + 1.4, F0 + 0.2, F1 - 0.2));
        out.push(bx(-e, e, y - 0.8, y + 0.8, F0 + 0.8, F1 - 0.8));
    }
    // axles, three wheels, and the last one leaning on the frame beside its place
    for y in [-WY, WY] {
        out.push(cyl_x(y, WR, 1.1, -WX - 0.4, WX + 0.4, cfg.seg(20)));
    }
    let wheel = big_wheel(cfg, 0.0, 0.0, 0.0, WR, 0.0, 8).rotate(0.0, 0.0, 90.0);
    for (q, y) in [(-1.0, -WY), (-1.0, WY), (1.0, WY)] {
        out.push(wheel.translate(q * WX, y, 0.0));
    }
    out.push(wheel.rotate(0.0, -26.0, 0.0).translate(15.0, -5.4, 0.1));
    // a crib of logs carries the corner that has no wheel yet
    for d in [-2.0, 2.0] {
        out.push(log(cfg, v(4.8, -WY + d, 1.2), v(12.4, -WY + d, 1.2), 1.45, rng));
        out.push(log(cfg, v(FX + 0.8 * d, -WY - 3.6, 3.75), v(FX + 0.8 * d, -WY + 3.6, 3.75), 1.45, rng));
    }
    out.push(skein(cfg));
    // uprights with a padded crossbar that stops the arm
    let top = 24.4;
    for q in [-1.0, 1.0] {
        let x = q * FX;
        out.push(log(cfg, v(x, -2.0, F0 + 0.6), v(x, -2.0, top + 1.4), 1.6, rng));
        out.push(tie(cfg, v(x, -2.0, top - 2.6), v(0.0, 0.0, 1.0), 1.5));
        out.push(bx(x - 2.1, x + 2.1, -4.2, 0.2, F1 - 0.3, F1 + 0.9));
        let z = top + 0.2;
        out.push(tusk(cfg, &[v(q * 10.0, -2.2, z), v(q * 12.2, -3.0, z + 0.6), v(q * 13.4, -3.4, z + 3.4)], 1.1));
    }
    out.push(log(cfg, v(-11.4, -2.2, top), v(11.4, -2.2, top + 0.2), 1.75, rng));
    let pad = |x: f64, r: f64| sphere(1.0, cfg.seg(24)).scale(0.8, r, r).translate(x, -2.2, top + 0.1);
    out.push(hull(&[pad(-4.2, 2.2), pad(-1.6, 2.7), pad(1.8, 2.7), pad(4.2, 2.3)]));
    for (x, r) in [(-3.2, 2.35), (0.0, 2.62), (3.2, 2.42)] {
        out.push(tie(cfg, v(x, -2.2, top + 0.1), v(1.0, 0.0, 0.0), r));
    }
    // one brace is up; the other still lies in the mud
    out.push(log(cfg, v(FX, -16.6, F1 - 0.6), v(FX, -2.6, 21.4), 1.3, rng));
    out.push(tie(cfg, v(FX, -3.7, 20.3), v(0.0, 14.0, 13.6), 1.15));
    out.push(ladder(cfg, [-3.6, -13.0, 0.0], [-3.6, -4.4, top], 4.6, 8, 0.65, 0.55, 2.4));
    out.extend(arm(cfg, rng));
    union(&out)
}

/// Twisted ropes between the side beams that drive the arm, with a washer and a lever at each end.
fn skein(cfg: &Cfg) -> Manifold {
    let (y, z) = (5.0, 7.0);
    let mut out = vec![cyl_x(y, z, 1.6, -FX, FX, cfg.seg(20))];
    let n = 9;
    for k in 0..6 {
        let pts: Vec<V3> = (0..=n)
            .map(|i| {
                let t = i as f64 / n as f64;
                let a = PI * k as f64 / 3.0 + 1.6 * PI * t;
                v(FX * (2.0 * t - 1.0), y + 1.5 * a.cos(), z + 1.5 * a.sin())
            })
            .collect();
        out.push(chain(&pts, &[0.75], 10));
    }
    let e = FX + FW;
    for q in [-1.0, 1.0] {
        let (a, b) = (q * (e - 0.4), q * (e + 0.9));
        out.push(cyl_x(y, z, 2.7, a.min(b), a.max(b), cfg.seg(28)));
        let lever = bx(-0.6, 0.6, -3.6, 3.6, -0.65, 0.65).rotate(50.0, 0.0, 0.0);
        out.push(lever.translate(q * (e + 1.1), y, z));
    }
    union(&out)
}

/// The throwing arm with its spoon, on the hoist: two poles from the ground and one from the crossbar.
fn arm(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let (foot, tip) = (v(0.0, 3.6, 6.1), v(0.0, 23.2, 19.5));
    let d = (tip - foot).unit();
    let n = v(0.0, -d[2], d[1]);
    let mut out = vec![log(cfg, foot, tip, 1.5, rng)];
    for (t, r) in [(8.0, 1.46), (14.0, 1.42), (22.0, 1.36)] {
        out.push(tie(cfg, foot + d * t, d, r));
    }
    // spoon: half a bowl hollowed out of a burl
    let (r, wall) = (3.3, cfg.pick(0.9, 1.2));
    let s = cfg.seg(36);
    let bowl = &diff(&sphere(r, s), &[sphere(r - wall, s)]) ^ &bx(-r, r, -r, r, -r, 0.4);
    let rim = torus(r - 0.45, cfg.pick(0.5, 0.6), 10, s).translate(0.0, 0.0, 0.3);
    let tilt = d[2].atan2(d[1]).to_degrees();
    out.push(at(&union(&[bowl, rim]).rotate(tilt, 0.0, 0.0), tip + d * 2.5 + n * 0.8));
    // hoist
    let apex = v(0.0, 25.0, 35.6);
    for q in [-1.0, 1.0] {
        let base = v(14.0 * q, 21.0, 0.0);
        let u = (apex - base).unit();
        out.push(log(cfg, base - u * 0.6, apex + u * 2.6, 1.15, rng));
    }
    let bar = v(0.0, -2.2, 26.4);
    let u = (apex - bar).unit();
    out.push(log(cfg, bar - u * 0.4, apex + u * 2.2, 1.05, rng));
    out.push(at(&sphere(1.0, cfg.seg(16)).scale(1.9, 1.6, 1.3), apex));
    out.push(tie(cfg, apex - v(0.0, 0.0, 0.5), v(0.0, 0.0, 1.0), 1.6));
    // block and rope down to the arm; the fall is made fast to the left pole
    let rope = cfg.pick(0.5, 0.65);
    let hold = foot + d * 17.5;
    let block = apex - v(0.0, 0.6, 5.0);
    out.push(chain(&[apex, block], &[rope], 10));
    out.push(cyl_x(block[1], block[2], 1.5, -0.8, 0.8, cfg.seg(20)));
    out.push(bx(-1.2, 1.2, block[1] - 0.6, block[1] + 0.6, block[2] - 1.9, block[2] + 1.9));
    out.push(chain(&[block, hold], &[rope], 10));
    out.push(tie(cfg, hold, d, 1.42));
    let on_leg = |t: f64| v(-14.0, 21.0, 0.0) + (apex - v(-14.0, 21.0, 0.0)) * t;
    out.push(chain(&[block, on_leg(0.62) + v(0.8, -1.2, 0.0), on_leg(0.3)], &[rope], 10));
    for t in [0.27, 0.31] {
        out.push(tie(cfg, on_leg(t), apex - v(-14.0, 21.0, 0.0), 1.1));
    }
    out
}

/// Battering ram on four rollers: a trunk with rope handles, an iron cap and the skull of a beast at its head.
fn ram(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let x = -25.0;
    let (y0, y1) = (-30.0, 4.0);
    // the rear, which is thinner, lies lower, so that the trunk touches every roller
    let axis = |y: f64| Z + 6.4 - 0.45 * (y - y0) / (y1 - y0);
    let girth = |y: f64| {
        let t = (y - y0) / (y1 - y0);
        3.4 * if t < 0.5 { 1.0 - 0.04 * t } else { 0.98 - 0.16 * (t - 0.5) }
    };
    let mut out = vec![log(cfg, v(x, y0, axis(y0)), v(x, y1, axis(y1)), 3.4, rng)];
    for (y, dx) in [(-25.0, 0.4), (-16.0, -0.5), (-7.0, 0.2), (1.4, -0.3)] {
        out.push(log(cfg, v(x - 6.6 + dx, y, Z + 1.55), v(x + 6.4 + dx, y, Z + 1.6), 1.75, rng));
    }
    let s = cfg.seg(40);
    out.push(cyl_y(x, axis(y0), 3.75, y0 - 0.4, y0 + 3.6, s));
    for k in 0..8 {
        let a = PI * (k as f64 + 0.5) / 4.0;
        out.push(sphere(cfg.pick(0.5, 0.6), 10).translate(x + 3.75 * a.cos(), y0 + 1.8, axis(y0) + 3.75 * a.sin()));
    }
    out.push(beast_skull(cfg, 4.5).translate(x, y0 - 0.2, axis(y0) - 4.8));
    let r = cfg.pick(0.5, 0.65);
    for y in [-20.5, -11.5, -2.6] {
        let (z, g) = (axis(y), girth(y));
        out.push(tie(cfg, v(x, y - 1.5, z), v(0.0, 1.0, 0.0), 0.99 * g));
        out.push(tie(cfg, v(x, y + 1.5, z), v(0.0, 1.0, 0.0), 0.98 * g));
        for q in [-1.0, 1.0] {
            let p = |a: f64, dy: f64, dz: f64| v(x + q * a, y + dy, z + dz);
            let loop_ = [p(g - 0.3, -1.5, 0.0), p(g + 1.2, -1.3, -1.0), p(g + 1.6, 0.0, -1.5), p(g + 1.2, 1.3, -1.0), p(g - 0.3, 1.5, 0.0)];
            out.push(chain(&loop_, &[r], 10));
        }
    }
    // clan mark on the trunk's back
    let mark = clan_mark(cfg, 2, 2.0).rotate(-90.0, 0.0, 0.0);
    out.push(mark.translate(x, 0.2, axis(0.2) + 0.97 * girth(0.2)));
    out
}

/// Trestle on the origin: its top bar along Y, h high.
fn sawhorse(cfg: &Cfg, h: f64, rng: &mut Rng) -> Manifold {
    let l = 5.0;
    let mut out = vec![log(cfg, v(0.0, -l, h - 1.1), v(0.0, l, h - 1.0), 1.15, rng)];
    for y in [-l + 1.4, l - 1.4] {
        for q in [-1.0, 1.0] {
            out.push(log(cfg, v(0.2 * q, y, h - 0.9), v(2.7 * q, y + 0.12 * y, -0.4), 0.85, rng));
        }
        out.push(log(cfg, v(-2.4, 1.06 * y, 0.38 * h), v(2.4, 1.06 * y, 0.4 * h), 0.75, rng));
    }
    union(&out)
}

/// A beam on two sawhorses with a saw for two stuck in its cut, sawdust and offcuts below.
fn sawhorses(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let (y, h) = (-26.0, 8.2);
    let mut out: Vec<Manifold> = [(13.4, 4.0), (29.0, -5.0)].map(|(x, a)| put(&sawhorse(cfg, h, rng), x, y, Z, a)).to_vec();
    let (z0, z1, xs) = (Z + h - 0.4, Z + h + 3.0, 21.4);
    let mut beam = hull(&[
        bx(8.4, 34.8, y - 1.7, y + 1.7, z0 + 0.5, z1 - 0.5),
        bx(8.4, 34.8, y - 1.2, y + 1.2, z0, z1),
    ]);
    if !cfg.fdm {
        // marks of the axe
        let cuts: Vec<Manifold> = (0..9)
            .map(|i| bx(-0.15, 0.15, -3.0, 3.0, -0.2, 0.4).rotate(0.0, 0.0, 24.0).translate(10.0 + 2.8 * i as f64, y, z1))
            .collect();
        beam = diff(&beam, &cuts);
    }
    // the cut stands a little open above the blade
    out.push(diff(&beam, &[bx(xs - 0.55, xs + 0.55, y - 3.0, y + 3.0, z1 - 0.9, z1 + 1.0)]));
    let t = cfg.pick(0.4, 0.55);
    let (b0, e) = (z1 - 2.0, 7.4);
    let mut blade = vec![bx(xs - t, xs + t, y - e, y + e, b0 + 0.7, b0 + 2.9)];
    let n = 12;
    for i in 0..n {
        let c = y - e + 2.0 * e * (i as f64 + 0.5) / n as f64;
        blade.push(hull(&[bx(xs - t, xs + t, c - 0.6, c + 0.6, b0 + 0.7, b0 + 0.8), bx(xs - t, xs + t, c - 0.2, c + 0.2, b0, b0 + 0.1)]));
    }
    for q in [-1.0, 1.0] {
        blade.push(cyl(xs, y + q * (e - 0.2), b0 + 0.4, cfg.pick(0.65, 0.75), 5.0, 14));
        blade.push(sphere(0.95, 14).translate(xs, y + q * (e - 0.2), b0 + 5.4));
    }
    out.extend(blade);
    out.push(sphere(1.0, cfg.seg(28)).scale(3.4, 3.0, 1.3).translate(xs, y + 0.4, PH - 0.3));
    for (x, dy, a) in [(24.8, 2.6, 20.0), (18.0, -2.4, 65.0), (24.0, -3.6, 110.0)] {
        out.push(put(&bx(-1.7, 1.7, -0.9, 0.9, 0.0, 1.5), x, y + dy, Z - 0.2, a));
    }
    out
}

/// The stack of timber behind the ram, coils of rope, nails in a cask, a chopping block and the brace that is still to go up.
fn timber(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let mut out = Vec::new();
    for (row, n) in [4, 3, 2].into_iter().enumerate() {
        for i in 0..n {
            let y = 23.6 + 3.5 * i as f64 + 1.75 * row as f64;
            let z = Z + 1.6 + 3.05 * row as f64;
            let (a, b) = (rng.uniform(0.0, 1.4), rng.uniform(0.0, 1.6));
            out.push(log(cfg, v(-36.6 + a, y, z), v(-12.6 - b, y, z), 1.95, rng));
        }
    }
    for x in [-32.0, -17.0] {
        for y in [20.9, 36.6] {
            out.push(stake(cfg, v(x, y, DEEP), v(x, y, 11.0), 1.0));
        }
    }
    out.push(rope_coil(cfg, -31.6, 12.8, Z, 4.2, 4));
    out.push(rope_coil(cfg, -23.2, 11.4, Z, 3.6, 3));
    // the free end of the second coil
    let r = cfg.pick(0.5, 0.65);
    out.push(chain(&[v(-20.4, 10.4, PH + 0.5), v(-17.4, 8.8, PH + 0.2), v(-15.8, 10.6, PH + 0.2), v(-13.8, 9.6, PH + 0.2)], &[r], 10));
    out.push(barrel(cfg, -24.4, 17.4, Z, 2.3, 5.6));
    for _ in 0..cfg.choose(9, 6) {
        let (a, d) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(0.0, 1.1));
        let p = v(-24.4 + d * a.cos(), 17.4 + d * a.sin(), Z + 5.0);
        out.push(rod(p, p + v(rng.uniform(-0.5, 0.5), rng.uniform(-0.5, 0.5), 2.2), cfg.pick(0.35, 0.55), 8));
    }
    // block with an axe in it
    let (x, y) = (-14.4, 15.0);
    out.push(log(cfg, v(x, y, DEEP), v(x, y, Z + 5.2), 2.7, rng));
    let blade = axe(cfg, 10.0).rotate(0.0, 120.0, 0.0);
    out.push(put(&blade.translate(-6.0, 0.0, 6.0), x, y, Z + 5.2, 150.0));
    out.push(log(cfg, v(-13.2, -9.0, Z + 0.9), v(-12.0, 7.6, Z + 0.9), 1.3, rng));
    out
}

/// A pyramid of round stones, and one that rolled away.
fn shot(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let (r, p) = (2.7, 4.7);
    let mut out = Vec::new();
    let mut ball = |x: f64, y: f64, z: f64| {
        let m = sphere(r, 12).rotate(rng.uniform(0.0, 360.0), rng.uniform(0.0, 360.0), 0.0);
        out.push(m.translate(x, y, z));
    };
    for i in 0..4 {
        for q in [-0.5, 0.5] {
            ball(31.0 + q * p, -11.0 + p * i as f64, Z + 2.3);
        }
        if i < 3 {
            ball(31.0, -11.0 + p * (i as f64 + 0.5), Z + 2.3 + 3.25);
        }
    }
    ball(24.6, -14.0, Z + 2.2);
    for y in [-14.4, 6.6] {
        out.push(log(cfg, v(26.8, y, Z + 0.7), v(35.4, y, Z + 0.7), 1.1, rng));
    }
    out
}

/// Back right corner: the plan of the machine on a stretched hide, a pot of pitch over a fire, and a trophy pole at the
/// way in.
fn corner(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let mut out = vec![put(&plan(cfg, rng), 29.8, 31.6, Z, -8.0)];
    let (x, y) = (31.4, 17.6);
    for k in 0..3 {
        let a = 2.0 * PI * k as f64 / 3.0 + 0.4;
        out.push(rock(cfg, x + 2.9 * a.cos(), y + 2.9 * a.sin(), PH + 0.8, 2.1, rng, 0.95, 0.1));
        let b = a + PI / 3.0;
        out.push(log(cfg, v(x + 5.0 * b.cos(), y + 5.0 * b.sin(), PH), v(x + 0.6 * b.cos(), y + 0.6 * b.sin(), PH + 1.0), 0.85, rng));
        out.push(flame(cfg, x + 2.9 * b.cos(), y + 2.9 * b.sin(), Z + 0.3, 3.4, 1.0, rng, 4));
    }
    let r = 3.9;
    let w = cfg.pick(0.8, 1.1);
    let prof = [[0.0, 0.0], [2.2, 0.0], [r - 0.4, 1.4], [r, 3.0], [r - 0.3, 5.0], [r + 0.3, 5.6], [r + 0.3, 6.4], [r - 0.3 - w, 6.4], [r - 0.3 - w, 5.2], [0.0, 5.3]];
    let z = PH + 1.6;
    out.push(lathe(cfg, &prof, x, y, z, 48));
    for (dx, dy, k) in [(-1.0, 0.6, 0.7), (1.2, 0.4, 0.8), (0.2, -1.4, 0.65)] {
        out.push(sphere(k, 12).translate(x + dx, y + dy, z + 5.1));
    }
    out.push(rod(v(x + 0.4, y + 0.6, z + 4.6), v(x + 3.6, y + 2.4, z + 12.0), cfg.pick(0.6, 0.7), 12));
    out.push(put(&trophy_pole(cfg, 27.0, rng), -13.4, -32.6, DEEP, 8.0));
    out
}

/// Hide laced into a frame of poles, facing -Y, with a drawing of the catapult.
fn plan(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (e, h) = (5.8, 15.0);
    let mut out = Vec::new();
    for q in [-1.0, 1.0] {
        out.push(log(cfg, v(q * e, 0.0, -0.6), v(q * (e - 0.3), 0.0, h + 1.4), 1.0, rng));
        out.push(log(cfg, v(q * e, 0.2, 0.62 * h), v(q * (e + 0.2), 3.4, -0.4), 0.8, rng));
    }
    for z in [3.0, h - 0.4] {
        out.push(log(cfg, v(-e - 1.2, -0.1, z), v(e + 1.2, -0.1, z + 0.3), 0.85, rng));
        out.extend([-1.0, 1.0].map(|q| tie(cfg, v(q * e, 0.0, z + 0.1), v(0.0, 0.0, 1.0), 0.95)));
    }
    let edge = [[-3.9, 4.8], [-1.0, 5.2], [1.4, 4.7], [3.9, 5.1], [3.7, 8.6], [4.0, 12.6], [0.6, 12.2], [-3.8, 12.7], [-3.6, 8.4]];
    let mid = [0.0, 8.7];
    let y = cfg.pick(0.5, 0.6);
    // a star-shaped outline: one hull from the middle to each edge
    let dot = |p: [f64; 2]| cyl_y(p[0], p[1], 0.4, -y, y, 10);
    let n = edge.len();
    out.extend((0..n).map(|i| hull(&[dot(mid), dot(edge[i]), dot(edge[(i + 1) % n])])));
    let cord = cfg.pick(0.38, 0.52);
    let ends = [[-3.8, 3.2], [-1.0, 3.1], [1.4, 3.1], [4.0, 3.2], [5.6, 8.6], [4.2, 14.7], [0.6, 14.7], [-4.0, 14.7], [-5.6, 8.4]];
    for (p, q) in edge.iter().zip(ends) {
        out.push(chain(&[v(p[0], 0.0, p[1]), v(q[0], 0.0, q[1])], &[cord], 8));
    }
    // frame, wheels, uprights and arm in thick strokes
    let line = |a: [f64; 2], b: [f64; 2]| chain(&[v(a[0], -y, a[1]), v(b[0], -y, b[1])], &[cfg.pick(0.35, 0.5)], 8);
    out.extend([
        line([-2.9, 7.0], [2.9, 7.0]),
        line([-0.9, 7.0], [-0.9, 10.6]),
        line([-2.6, 7.0], [-0.9, 10.2]),
        line([0.2, 7.2], [2.6, 10.8]),
    ]);
    for x in [-2.0, 2.0] {
        out.push(torus(0.85, cfg.pick(0.35, 0.5), 8, 20).rotate(90.0, 0.0, 0.0).translate(x, -y, 6.2));
    }
    out.push(sphere(0.7, 12).translate(2.8, -y, 11.1));
    union(&out)
}

/// Chips, bones, a mallet and stones in the mud.
fn litter(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let mut out = Vec::new();
    for (x, y, r) in [(-36.0, -34.6, 1.7), (35.8, -35.6, 1.8), (-36.0, 7.0, 1.6), (36.0, 11.6, 1.5), (-1.0, 36.2, 1.6), (17.4, 36.0, 1.5)] {
        out.push(rock(cfg, x, y, PH + 0.2, r, rng, 0.9, 0.2));
    }
    // mallet
    let mallet = union(&[cyl(0.0, 0.0, 0.0, cfg.pick(0.55, 0.65), 6.0, 12), cyl_x(0.0, 6.0, 1.25, -1.9, 1.9, 16)]);
    let head = v(8.4, -17.6, PH + 0.9);
    out.push(along(&mallet, head + v(-5.6, -1.6, -0.6), head));
    for (x, y, a) in [(-15.6, 11.4, 40.0), (-10.6, 12.6, 100.0), (-11.0, 18.0, 10.0), (3.6, -28.6, 60.0)] {
        out.push(put(&bx(-1.1, 1.1, -0.6, 0.6, 0.0, 1.0), x, y, Z - 0.1, a));
    }
    out.push(skull(cfg, 35.0, -20.0, PH + 0.9, 2.8, 40.0));
    out
}

/// The pilot in the spoon of the throwing arm, in the frame of `catapult`: it leans back on the rim, its feet on both sides of
/// the hoist rope and its wings spread behind the poles.
fn pilot(cfg: &Cfg) -> Manifold {
    let s = cfg.seg(16);
    let e = |p: [f64; 3], r: [f64; 3]| sphere(1.0, cfg.seg(20)).scale(r[0], r[1], r[2]).translate(p[0], p[1], p[2]);
    let head = v(0.0, 27.5, 26.7);
    let mut out = vec![
        // the seat of its breeches fills the bottom of the spoon
        chain(&[v(0.0, 25.2, 20.9), v(0.0, 26.4, 24.6)], &[1.95, 1.2], s),
        goblin_head(cfg, Mood::Terror, [v(2.3, 0.6, 0.2), v(3.2, 1.0, 0.4)]).translate(head[0], head[1], head[2]),
        // leather cap
        &e([0.0, 0.1, 0.1], [1.9, 1.75, 1.75]).translate(head[0], head[1], head[2]) ^ &bx(-3.0, 3.0, head[1] - 1.2, head[1] + 3.0, head[2] + 0.2, head[2] + 3.0),
        chain(&[v(0.0, head[1] - 0.9, head[2] + 1.5), v(0.0, head[1] + 0.9, head[2] + 1.5)], &[cfg.pick(0.35, 0.5)], 10),
        // its scarf
        chain(&[v(-1.1, 26.2, 25.3), v(0.0, 25.9, 25.0), v(1.1, 26.4, 25.3), v(0.6, 28.3, 25.2), v(1.3, 29.6, 25.7), v(2.4, 30.4, 25.2)], &[0.62, 0.62, 0.62, 0.62, 0.6, 0.55], 12),
    ];
    let rim = cfg.pick(0.32, 0.5);
    for q in [-1.0, 1.0] {
        // goggles
        out.push(torus(0.68, rim, 8, 20).rotate(90.0, 0.0, -20.0 * -q).translate(q * 0.75, head[1] - 1.5, head[2] + 0.55));
        out.push(chain(&[v(q * 1.35, head[1] - 1.1, head[2] + 0.6), v(q * 1.75, head[1] + 0.2, head[2] + 0.6)], &[rim], 10));
        // legs over the front of the spoon
        out.push(chain(&[v(q * 0.9, 24.8, 21.4), v(q * 1.7, 22.5, 23.7), v(q * 1.7, 21.4, 21.6)], &[0.88, 0.7, 0.58], s));
        out.push(e([q * 1.75, 20.9, 21.3], [0.65, 1.1, 0.6]));
        // arm, and the wing on it: ribs with hide between them
        let p = |x: f64, y: f64, z: f64| v(q * x, y, z);
        let (shoulder, elbow, hand) = (p(1.1, 26.4, 24.5), p(4.2, 26.9, 25.7), p(7.6, 27.1, 27.4));
        out.push(chain(&[shoulder, elbow, hand], &[0.68, 0.6, 0.56], s));
        out.push(e([hand[0], hand[1], hand[2]], [0.8, 0.7, 0.75]));
        let tips = [p(9.2, 27.3, 24.4), p(6.4, 27.1, 22.6), p(3.4, 26.9, 21.9)];
        let (thin, r) = (cfg.pick(0.38, 0.52), cfg.pick(0.5, 0.6));
        let panel = |c: &[V3]| hull(&c.iter().map(|&x| at(&sphere(thin, 10), x)).collect::<Vec<_>>());
        // the hide hangs in arches from rib to rib
        let arch = |a: V3, b: V3| a.lerp(b, 0.5) + v(0.0, 0.0, 1.0);
        for (root, a, b) in [(hand, tips[0], tips[1]), (elbow, tips[1], tips[2])] {
            out.push(panel(&[root, a, arch(a, b)]));
            out.push(panel(&[root, arch(a, b), b]));
        }
        out.push(panel(&[elbow, hand, tips[1]]));
        out.push(panel(&[shoulder, elbow, tips[2]]));
        for (root, tip) in [(hand, tips[0]), (elbow.lerp(hand, 0.5), tips[1]), (elbow, tips[2])] {
            out.push(chain(&[root, tip], &[r, thin], 10));
        }
        // straps
        for f in [0.35, 0.75] {
            out.push(tie(cfg, elbow.lerp(hand, f), hand - elbow, 0.58));
        }
    }
    union(&out)
}

/// The mate in its apron, facing -Y, 12 mm high: its knees are bent, its eyes shut and its fingers in its ears.
fn mate(cfg: &Cfg) -> Manifold {
    let s = cfg.seg(16);
    let e = |p: [f64; 3], r: [f64; 3]| sphere(1.0, cfg.seg(20)).scale(r[0], r[1], r[2]).translate(p[0], p[1], p[2]);
    let head = v(0.0, -0.8, 10.5);
    let mut out = vec![
        chain(&[v(0.0, 0.2, 4.2), v(0.0, -0.3, 8.0)], &[1.4, 1.2], s),
        // apron, and its strings behind
        hull(&[e([0.0, -1.2, 5.0], [1.2, 0.5, 0.5]), e([0.0, -1.4, 2.6], [1.7, 0.45, 0.5])]),
        torus(1.4, cfg.pick(0.35, 0.5), 8, 24).translate(0.0, 0.1, 5.0),
        goblin_head(cfg, Mood::Winces, [v(2.0, 0.8, 1.1), v(2.7, 1.4, 2.3)]).translate(head[0], head[1], head[2]),
    ];
    for q in [-1.0, 1.0] {
        out.push(chain(&[v(q * 0.8, 0.2, 4.0), v(q * 1.4, -0.9, 2.3), v(q * 1.3, 0.1, 0.7)], &[0.88, 0.72, 0.6], s));
        out.push(e([q * 1.35, -0.5, 0.5], [0.72, 1.15, 0.62]));
        let hand = v(q * 2.45, head[1] - 0.3, head[2] - 0.3);
        out.push(chain(&[v(q * 1.2, -0.3, 7.8), v(q * 3.3, -0.6, 7.9), hand], &[0.68, 0.6, 0.55], s));
        out.push(e([hand[0], hand[1], hand[2]], [0.65, 0.75, 0.75]));
        out.push(chain(&[hand, v(q * 1.4, head[1], head[2] + 0.1)], &[cfg.pick(0.38, 0.5)], 10));
    }
    union(&out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bodies(m: &Manifold) -> usize {
        m.status().unwrap();
        m.decompose().iter().filter(|b| b.volume() > 0.01).count()
    }

    /// Both goblins are one body each. The pilot sits in the spoon, clear of the block over its head and of the rope.
    #[test]
    fn the_pilot_is_ready() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let goblin = pilot(cfg);
            assert_eq!([bodies(&goblin), bodies(&mate(cfg))], [1, 1], "fdm {fdm}");
            let machine = union(&arm(cfg, &mut Rng::new(200)));
            assert!((&goblin ^ &machine).volume() > 0.3, "not in the spoon, fdm {fdm}");
            let block = cyl_x(24.4, 30.6, 1.9, -1.2, 1.2, 24);
            assert!((&goblin ^ &block).is_empty(), "fdm {fdm}");
            // rear edge of the plate
            assert!(crate::kits::village::bounds(&goblin)[4] + CAT[1] < C, "fdm {fdm}");
        }
    }
}

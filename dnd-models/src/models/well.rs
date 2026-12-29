//! `well` (1x1): an octopus has come up the shaft of the well. One arm turns the crank: it has wound itself up, the bucket
//! is on its head as a hat. It gives back what was dropped in: a stack of coins, a boot, a horseshoe. Another arm dangles a
//! fish over a cat that stands up against the curb. At the back the frog of the well moves out, its belongings on a stick;
//! the water carrier has fled and left a pail and a clog.
use crate::geom::{M3, UP, V3, interp, linspace, rot, smoothstep, v};
use crate::kits::common::arclen;
use crate::kits::limbs::FlatCone;
use crate::kits::place::{Local, frame};
use crate::kits::prims::{Inter, Plane};
use crate::kits::sculpt::{disc, vine};
use crate::kits::undead::spline;
use crate::kits::village::{
    G, arange, bevel_plate, bx, cyl, cyl_x, diff, minmax, place, prism, relief_slab, rod, solid, union, warped_column,
};
use crate::kits::village_base::bark;
use crate::kits::village_walls::roof_rows;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Op, Ring, Sphere, Tube, add, sub};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::TAU;

/// Top of the plate, of the curb and of the coping on it.
const PH: f64 = 1.6;
const CURB: f64 = 10.6;
const RIM: f64 = CURB + 1.0;
/// Outer and inner radius of the curb.
const RO: f64 = 8.0;
const RI: f64 = 5.8;
/// Water in the shaft.
const WATER: f64 = 6.0;
/// Posts, axle, and the height at which the undersides of the roof meet.
const POST: f64 = 7.2;
const AXLE: f64 = 21.0;
const ZT: f64 = 34.0;
/// Handle of the crank.
const HANDLE: V3 = v(9.9, 0.0, 17.6);
/// Where the fish hangs: its tail in the arm of the octopus.
const FISH: V3 = v(-6.6, -7.9, 16.4);

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut parts = vec![ground(cfg), curb(cfg), windlass(cfg), roof(cfg)];
    for ops in [timber(cfg), octopus(cfg), hat(cfg), returned(cfg), fish(cfg), cat(cfg), frog(cfg), left_behind(cfg)] {
        let part = solid(Field::from_ops(&ops, cfg.vox(0.1), 0.6));
        parts.push(&part ^ &bx(-11.7, 11.7, -11.7, 11.7, PH - 0.4, 40.0));
    }
    Ok(Built { pieces: vec![("well", union(&parts))], info: Vec::new() })
}

// ---------------------------------------------------------------- well

/// Cobbles on the plate: each one a low dome round the middle of its cell.
fn ground(cfg: &Cfg) -> Manifold {
    let e = G / 2.0 - 0.9;
    let mut rng = Rng::new(7);
    let step = cfg.pick(2.3, 2.9);
    let mut sites = Vec::new();
    for (i, x) in arange(-13.0, 13.5, step).into_iter().enumerate() {
        for y in arange(-13.0, 13.5, step) {
            let shift = if i % 2 == 0 { 0.0 } else { step / 2.0 };
            sites.push([x + rng.uniform(-0.4, 0.4), y + shift + rng.uniform(-0.4, 0.4)]);
        }
    }
    let height = |x: f64, y: f64| {
        let (mut near, mut next) = (f64::INFINITY, f64::INFINITY);
        for s in &sites {
            let d = (x - s[0]).hypot(y - s[1]);
            if d < near {
                (near, next) = (d, near);
            } else {
                next = next.min(d);
            }
        }
        PH - 0.2 + 0.4 * smoothstep(0.0, cfg.pick(0.8, 1.1), next - near)
    };
    let xs: Vec<f64> = linspace(-e + 0.7, e - 0.7, cfg.seg(120)).collect();
    let cobbles = relief_slab(&xs, &xs, PH - 0.6, height);
    &bevel_plate(-e, e, -e, e, PH - 0.2, 0.5) + &cobbles
}

/// The curb of rough stones in three courses, the coping slabs on it, and the water with rings round the octopus.
fn curb(cfg: &Cfg) -> Manifold {
    let mut rng = Rng::new(11);
    // for each course the joints (degrees) and how far each stone stands out
    let courses: Vec<Vec<(f64, f64)>> = (0..3)
        .map(|k| {
            (0..10)
                .map(|i| (36.0 * f64::from(i) + 17.0 * f64::from(k) + rng.uniform(-5.0, 5.0), rng.uniform(-0.2, 0.2)))
                .collect()
        })
        .collect();
    let n = Noise3::new(1.1, 12);
    let groove = cfg.pick(0.35, 0.5);
    let face = |deg: f64, z: f64| {
        let k = (((z - PH) / 3.0).floor().max(0.0) as usize).min(2);
        // the stone whose left joint is the last one before this place
        let gap = |joint: f64| (deg - joint).rem_euclid(360.0);
        let stone = courses[k].iter().min_by(|a, b| gap(a.0).total_cmp(&gap(b.0))).expect("a course has stones");
        let right = courses[k].iter().map(|s| 360.0 - gap(s.0)).fold(360.0, f64::min);
        let side = gap(stone.0).min(right).to_radians() * RO;
        let up = z - PH - 3.0 * k as f64;
        // no joint at the foot and under the coping
        let below = if k == 0 { 9.0 } else { up };
        let above = if k == 2 { 9.0 } else { 3.0 - up };
        let d = side.min(below).min(above);
        let t = deg.to_radians();
        let rough = 0.13 * n.at(v(RO * t.cos(), RO * t.sin(), z)).clamp(-1.0, 1.0);
        RO - groove + (groove + stone.1 + rough) * smoothstep(0.05, 0.55, d)
    };
    let wall = warped_column(face, PH - 0.4, CURB + 0.05, cfg.seg(80), cfg.seg(400));
    let seg = cfg.seg(96);
    let coping = cyl(0.0, 0.0, CURB, RO + 0.4, 1.0, seg);
    let joints: Vec<Manifold> = [12.0, 71.0, 128.0, 197.0, 251.0, 312.0]
        .into_iter()
        .flat_map(|a| {
            let w = cfg.pick(0.17, 0.25);
            // over the top and down the edge
            [bx(-w, w, 0.0, 10.0, RIM - 0.3, RIM + 1.0), bx(-w, w, RO + 0.1, 10.0, CURB - 0.1, RIM + 1.0)]
                .map(|m| m.rotate(0.0, 0.0, a))
        })
        .collect();
    let ring = diff(&(&wall + &diff(&coping, &joints)), &[cyl(0.0, 0.0, PH, RI, 20.0, seg)]);
    let wide = cfg.pick(0.35, 0.55);
    let waves =
        [4.0, 5.4].map(|r| &cyl(0.0, 0.0, WATER - 0.2, r + wide, 0.45, seg) - &cyl(0.0, 0.0, WATER - 1.0, r - wide, 3.0, seg));
    &(&ring + &cyl(0.0, 0.0, PH - 0.3, RI + 0.1, WATER - PH + 0.3, seg)) + &union(&waves)
}

/// Posts with grain, a beam under the ridge and the braces between them.
fn timber(cfg: &Cfg) -> Vec<Op> {
    let grain = |seed: u64| bark(0.9, seed, cfg.pick(0.1, 0.06));
    let beam = Cuboid(v(0.0, 0.0, ZT - 1.0), v(9.6, 0.65, 0.8), 0.12, M3::ID);
    let mut o = vec![add(beam, 0.0)];
    for (s, seed) in [(-1.0, 3), (1.0, 4)] {
        let half = (ZT - 0.6 - CURB) / 2.0;
        let post = Cuboid(v(POST * s, 0.0, CURB + half), v(0.85, 0.85, half), 0.12, M3::ID);
        o.push(add(Displace(post, grain(seed), 0.12), 0.0));
        let (a, b) = (v(6.9 * s, 0.0, 27.6), v(2.7 * s, 0.0, 32.6));
        let brace = Cuboid((a + b) * 0.5, v(0.5, 0.5, (b - a).len() / 2.0), 0.12, frame(b - a, v(0.0, 1.0, 0.0)));
        o.push(add(brace, 0.05));
        if !cfg.fdm {
            // pegs of the brace and of the beam, front and back
            for (x, z) in [(6.75 * s, 27.9), (POST * s, ZT - 1.6)] {
                o.push(add(Cone(v(x, -0.95, z), v(x, 0.95, z), 0.32, 0.32), 0.03));
            }
        }
    }
    o
}

/// Axle with the rope on its drum, and the crank.
fn windlass(cfg: &Cfg) -> Manifold {
    let seg = cfg.seg(48);
    let turns: Vec<Manifold> = arange(-2.5, 3.0, cfg.pick(0.8, 1.4))
        .into_iter()
        .map(|x| &cyl_x(0.0, AXLE, 2.0, x - 0.15, x + 0.15, seg) - &cyl_x(0.0, AXLE, 1.5, -4.0, 4.0, seg))
        .collect();
    let drum = diff(&cyl_x(0.0, AXLE, 1.7, -3.0, 3.0, seg), &turns);
    let (r, x) = (cfg.r_haft(0.45), 8.6);
    let crank = &rod(v(x, 0.0, AXLE), v(x, 0.0, HANDLE[2]), r + 0.05, cfg.seg(24))
        + &rod(v(x, 0.0, HANDLE[2]), v(11.2, 0.0, HANDLE[2]), r, cfg.seg(24));
    &(&cyl_x(0.0, AXLE, 0.8, -8.6, 8.6, seg) + &drum) + &crank
}

/// Gable roof on the posts, 45 degrees, shingles.
fn roof(cfg: &Cfg) -> Manifold {
    let mut rng = Rng::new(7);
    let zt = ZT;
    let (ye, xe, t) = (8.0, 10.5, 1.6);
    let tv = t / 45.0_f64.to_radians().cos();
    let sf = 0.8;
    let slab = prism(
        &[
            [-ye, zt - ye + sf],
            [-ye + sf, zt - ye + sf],
            [0.0, zt],
            [ye - sf, zt - ye + sf],
            [ye, zt - ye + sf],
            [ye, zt - ye + tv],
            [0.0, zt + tv],
            [-ye, zt - ye + tv],
        ],
        -xe,
        xe,
    );
    let mut rows = Vec::new();
    for sgn in [-1.0, 1.0] {
        let dir = v(0.0, -sgn * 45.0_f64.to_radians().cos(), 45.0_f64.to_radians().sin());
        let n = v(0.0, sgn * 45.0_f64.to_radians().sin(), 45.0_f64.to_radians().cos());
        let big_x = dir.cross(n);
        let r = roof_rows(cfg, 2.0 * xe, ye / 45.0_f64.to_radians().cos(), "shingle", &mut rng, Some(2.6));
        rows.push(
            &place(&r, M3([dir, n, big_x]), v(0.0, sgn * ye, zt - ye + tv))
                ^ &bx(-xe, xe, minmax(0.0, sgn * ye)[0], minmax(0.0, sgn * ye)[1], 0.0, zt + 5.0),
        );
    }
    let ridge = cyl_x(0.0, zt + tv - 0.2, 1.0, -xe, xe, cfg.seg(48));
    rows.extend([slab, ridge]);
    union(&rows)
}

// ---------------------------------------------------------------- octopus

/// Center line of an arm, and the way its suckers face at each point.
struct Arm {
    p: Vec<V3>,
    n: Vec<V3>,
}

impl Arm {
    fn new(suckers: V3, pts: &[[f64; 3]]) -> Arm {
        Arm { p: Vec::new(), n: Vec::new() }.to(suckers, pts)
    }
    fn to(mut self, suckers: V3, pts: &[[f64; 3]]) -> Arm {
        self.p.extend(pts.iter().map(|&q| V3(q)));
        self.n.resize(self.p.len(), suckers);
        self
    }
    /// Turns of radius r round an axis through c, from the direction `start` toward axis x start; `pitch` mm on for each.
    fn coil(mut self, c: V3, axis: V3, start: V3, r: f64, turns: f64, pitch: f64) -> Arm {
        let (w, u) = (axis.unit(), start.perp(axis.unit()));
        let y = w.cross(u);
        let steps = (8.0 * turns).round() as usize;
        for t in linspace(0.0, turns, steps + 1) {
            let (s, cs) = (TAU * t).sin_cos();
            let out = u * cs + y * s;
            self.p.push(c + out * r + w * (pitch * t));
            self.n.push(-out);
        }
        self
    }
    /// The arm, from radius r0 to r1, with two rows of suckers.
    fn carve(&self, cfg: &Cfg, r0: f64, r1: f64) -> Vec<Op> {
        let (q, n) = (spline(&self.p, 6), spline(&self.n, 6));
        let s = arclen(&q);
        let end = s[s.len() - 1];
        let r1 = cfg.r_haft(r1);
        let radius = |x: f64| r1 + (r0 - r1) * (1.0 - x / end).max(0.0).powf(0.85);
        let rs: Vec<f64> = s.iter().map(|&x| radius(x)).collect();
        let mut o = vec![add(Tube::new(&q, &rs, false), 0.35)];
        let at = |x: f64, line: &[V3]| V3([0, 1, 2].map(|k| interp(x, &s, &line.iter().map(|p| p[k]).collect::<Vec<_>>())));
        // the first few would sit inside the body
        let (mut x, mut side) = (3.2, 1.0);
        while x < end - 0.7 {
            let r = radius(x);
            let d = (at(x + 0.1, &q) - at(x - 0.1, &q)).unit();
            let out = at(x, &n).perp(d);
            let m = (out + d.cross(out) * (0.55 * side)).unit();
            let (c, b) = (at(x, &q) + m * r, cfg.pick((0.42 * r).max(0.3), (0.5 * r).max(0.5)));
            o.push(add(Ellipsoid(c, v(b, b, 0.7 * b), frame(m, UP)), 0.05));
            if !cfg.fdm && b > 0.34 {
                o.push(sub(Sphere(c + m * (0.85 * b), 0.5 * b), 0.03));
            }
            side = -side;
            x += cfg.pick(1.25, 1.7) * b.max(0.4);
        }
        o
    }
}

/// The octopus: its body fills the middle of the shaft, its eyes look out over the front of the curb.
fn octopus(cfg: &Cfg) -> Vec<Op> {
    let skin = Noise3::new(0.8, 21);
    let warts = move |p: V3| 0.16 * skin.at(p).max(0.0);
    let mut o = vec![
        add(Displace(Ellipsoid(v(0.0, 1.2, 13.4), v(3.3, 3.0, 3.1), M3::ID), warts, 0.2), 0.0),
        add(Ellipsoid(v(0.0, -1.0, 11.9), v(3.1, 2.4, 2.3), M3::ID), 0.8),
        add(Cone(v(0.0, 0.0, 10.3), v(0.0, 0.0, WATER - 1.0), 3.2, 3.6), 0.8),
    ];
    // siphon
    o.push(add(Cone(v(-2.4, -1.4, 11.5), v(-3.9, -2.2, 12.3), 0.85, 0.7), 0.3));
    o.push(sub(Sphere(v(-4.45, -2.5, 12.6), cfg.pick(0.45, 0.4)), 0.05));

    let down = -UP;
    let arms = [
        // turns the crank
        Arm::new(down, &[[2.0, -1.6, 10.0], [4.9, -2.7, 12.6], [7.6, -3.3, 13.3], [9.2, -2.9, 14.7], [9.6, -2.0, 16.3]]).coil(
            v(9.75, 0.0, HANDLE[2]),
            v(-1.0, 0.0, 0.0),
            v(0.0, -1.0, 0.0),
            1.0,
            1.375,
            -0.9,
        ),
        // holds on to the left post
        Arm::new(down, &[[-2.2, 0.8, 10.0], [-4.9, 2.1, 12.4]]).coil(v(-POST, 0.0, 13.3), UP, v(0.3, 1.0, 0.0), 1.75, 1.5, 2.3),
        // dangles the fish
        Arm::new(down, &[[-1.8, -1.9, 10.0], [-3.2, -3.9, 12.7], [-4.3, -5.1, 14.3], [-4.9, -6.0, 15.7]]).coil(
            FISH,
            UP,
            v(-0.2, 1.0, 0.0),
            0.95,
            1.375,
            1.0,
        ),
        // puts a coin on the stack
        Arm::new(down, &[[1.9, -2.1, 10.0], [3.9, -4.7, 12.6], [5.7, -7.0, 12.7]])
            .to(v(-0.6, 0.6, -0.4), &[[7.2, -8.9, 11.1], [7.9, -9.9, 9.2]])
            .to(down, &[[8.5, -9.8, 7.8], [8.7, -9.0, 7.35], [8.2, -8.3, 7.35], [7.6, -8.2, 7.4]]),
        // hangs over the front, its tip rolled up
        Arm::new(down, &[[0.0, -2.2, 9.8], [-0.4, -5.0, 12.3], [-0.7, -7.5, 12.5]])
            .to(v(0.0, 1.0, 0.0), &[[-0.9, -9.0, 10.9], [-0.8, -9.0, 8.8]])
            .to(v(0.0, 0.0, -1.0), &[[-0.7, -9.5, 7.2], [-0.6, -10.5, 7.0]])
            .to(v(0.0, -1.0, 0.2), &[[-0.6, -11.0, 7.9], [-0.7, -10.4, 8.4]]),
        // waves goodbye to the frog
        Arm::new(v(1.0, 1.0, -0.6), &[[1.8, 1.8, 10.0], [3.5, 4.1, 12.6], [4.5, 5.7, 15.6], [5.6, 6.6, 18.2]])
            .to(v(1.0, 0.6, 1.0), &[[5.5, 7.3, 20.3], [4.4, 7.4, 21.3], [3.4, 7.0, 20.7], [3.6, 6.6, 19.8]]),
        // over the back
        Arm::new(down, &[[-1.6, 2.0, 10.0], [-3.2, 5.0, 12.5], [-4.3, 6.9, 12.5]])
            .to(v(0.5, -0.8, 0.0), &[[-4.8, 7.9, 10.8], [-4.7, 7.7, 8.7], [-3.9, 8.2, 7.2]])
            .to(v(0.0, 0.0, 1.0), &[[-2.9, 8.6, 7.1], [-2.6, 8.6, 7.9]]),
        // over the side, behind the crank
        Arm::new(down, &[[2.3, 0.8, 10.0], [5.2, 2.7, 12.6], [7.5, 3.4, 12.5]])
            .to(v(-1.0, -0.4, 0.0), &[[8.7, 3.6, 10.9], [8.5, 3.4, 8.7], [8.7, 2.6, 7.2]])
            .to(v(0.0, 0.0, 1.0), &[[8.8, 1.6, 7.0], [8.8, 1.2, 7.8]]),
    ];
    for arm in &arms {
        o.extend(arm.carve(cfg, 1.15, 0.5));
    }

    // eyes with bar pupils under heavy lids
    for s in [-1.0, 1.0] {
        let c = v(1.75 * s, -2.6, 13.3);
        let k = Local::new(c, rot(-6.0, 0.0, 24.0 * s), 1.0);
        o.push(add(Sphere(c, 1.0), 0.12));
        o.push(sub(k.cuboid([0.0, -1.0, -0.05], [0.55, 0.3, cfg.pick(0.18, 0.24)], 0.1), 0.02));
        let edge = Plane(k.p(0.0, 0.0, 0.32), k.dir(0.12 * s, -0.25, -1.0));
        o.push(add(Inter(Sphere(c, cfg.pick(1.2, 1.3)), edge, 0.08), 0.05));
    }
    o
}

/// Pail in the frame k, z from its bottom to its mouth: staves, two hoops, and room in it if it is `open`.
fn pail(cfg: &Cfg, k: &Local, open: bool) -> Vec<Op> {
    let wide = |z: f64| 1.7 + 0.4 * z / 3.0;
    let mut o = vec![add(k.disc([0.0, 0.0, 0.0], [0.0, 0.0, 3.0], wide(0.0), wide(3.0), 0.08), 0.0)];
    if !cfg.fdm {
        for a in arange(0.0, 360.0, 30.0) {
            let (s, c) = a.to_radians().sin_cos();
            let at = |z: f64| [wide(z) * c, wide(z) * s, z];
            o.push(sub(k.cone(at(-0.2), at(3.2), 0.13, 0.13), 0.02));
        }
    }
    let half = cfg.pick(0.3, 0.5);
    for z in [0.7, 2.3] {
        o.push(add(
            k.disc([0.0, 0.0, z - half], [0.0, 0.0, z + half], wide(z - half) + 0.18, wide(z + half) + 0.18, 0.08),
            0.02,
        ));
    }
    if open {
        let t = cfg.pick(0.65, 1.0);
        o.push(sub(k.disc([0.0, 0.0, 0.8], [0.0, 0.0, 3.6], wide(0.8) - t, wide(3.6) - t, 0.08), 0.05));
    }
    o
}

/// The bucket of the well, upside down on the head of the octopus, still tied to the rope.
fn hat(cfg: &Cfg) -> Vec<Op> {
    let mut o = pail(cfg, &Local::new(v(0.3, 1.0, 18.1), rot(180.0, 8.0, 0.0), 1.0), false);
    let r = cfg.r_haft(0.45);
    let bow = [[2.2, 1.0, 15.0], [2.3, 2.9, 14.6], [0.0, 4.3, 14.3], [-2.5, 2.9, 14.2], [-2.4, 1.0, 14.8]];
    o.push(add(vine(&bow.map(V3), &[r; 5]), 0.08));
    let rope = [[0.0, 4.4, 14.3], [0.2, 4.9, 16.3], [0.3, 3.7, 19.0], [0.3, 1.7, 21.2]];
    o.push(add(vine(&rope.map(V3), &[r; 4]), 0.08));
    o.push(add(Ellipsoid(V3(rope[0]), v(0.8, 0.75, 0.75), M3::ID), 0.1)); // knot
    o
}

// ---------------------------------------------------------------- what fell into the well

fn coin(cfg: &Cfg, c: V3, up: V3) -> Vec<Op> {
    let (n, r) = (up.unit(), 1.35);
    let half = n * cfg.pick(0.33, 0.5);
    let mut o = vec![add(disc(c - half, c + half, r, r, 0.08), 0.02)];
    if !cfg.fdm {
        o.push(sub(Ring(c + half, n, 0.95, 0.12), 0.02));
    }
    o
}

/// Front right: the stack of coins and the one that is put on it, more coins, a boot and a horseshoe.
fn returned(cfg: &Cfg) -> Vec<Op> {
    let mut rng = Rng::new(31);
    let mut o = Vec::new();
    let stack = |o: &mut Vec<Op>, x: f64, y: f64, count: i32, rng: &mut Rng| {
        let step = cfg.pick(0.64, 0.96);
        for i in 0..count {
            let c = v(x + rng.uniform(-0.15, 0.15), y + rng.uniform(-0.15, 0.15), PH + 0.35 + step * f64::from(i));
            o.extend(coin(cfg, c, UP));
        }
    };
    stack(&mut o, 8.3, -8.7, cfg.choose(6, 4), &mut rng);
    stack(&mut o, 10.1, -6.0, cfg.choose(3, 2), &mut rng);
    for (x, y, n) in [
        (5.9, -9.9, v(0.1, 0.15, 1.0)),
        (10.2, -10.5, v(-0.15, 0.1, 1.0)),
        (9.9, -3.0, v(0.1, 0.1, 1.0)),
        (9.0, -7.0, v(-0.45, -0.35, 1.0)),
    ] {
        o.extend(coin(cfg, v(x, y, PH + 0.4), n));
    }
    // under the tip of the arm
    o.extend(coin(cfg, v(8.2, -8.7, 6.7), v(0.08, 0.1, 1.0)));

    // boot, a hole in its toe
    let k = Local::new(v(3.4, -9.7, PH), rot(0.0, 0.0, 28.0), 1.0);
    o.extend([
        add(k.disc([0.0, 0.3, 0.4], [0.1, 0.5, 3.7], 0.85, 1.0, 0.12), 0.0),
        add(k.cone([0.0, 0.2, 0.75], [0.0, -1.3, 0.6], 0.8, 0.7), 0.25),
        add(k.cuboid([0.0, -0.5, 0.15], [0.8, 1.45, 0.25], 0.15), 0.05),
        add(k.disc([0.09, 0.47, 3.1], [0.1, 0.5, 3.75], 1.15, 1.2, 0.1), 0.05),
        sub(k.disc([0.09, 0.45, 2.6], [0.1, 0.5, 4.3], 0.5, cfg.pick(0.7, 0.6), 0.1), 0.05),
        sub(k.sphere([0.15, -2.0, 0.85], 0.42), 0.05),
    ]);
    // horseshoe
    let c = v(-3.6, -10.1, PH + 0.3);
    let shoe: Vec<V3> = linspace(-140.0, 140.0, 13)
        .map(|a: f64| c + rot(0.0, 0.0, 35.0) * v(1.15 * a.to_radians().sin(), -1.35 * a.to_radians().cos(), 0.0))
        .collect();
    o.push(add(Tube::new(&shoe, &[cfg.pick(0.42, 0.55); 13], false), 0.05));
    o
}

/// The fish, head down.
fn fish(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(FISH[0], FISH[1], 14.5), rot(0.0, 0.0, -45.0), 1.0);
    let mut o = vec![
        add(k.ell([0.0, 0.0, 0.0], [1.15, 0.72, 1.7]), 0.0),
        add(k.cone([0.0, 0.0, 0.9], [0.0, 0.0, 3.4], 0.7, 0.5), 0.3),
        add(k.cone([0.0, 0.0, -1.1], [0.0, 0.0, -1.85], 0.55, 0.38), 0.2),
    ];
    let t = cfg.pick(0.6, 1.0);
    let across = k.dir(1.0, 0.0, 0.0);
    for s in [-1.0, 1.0] {
        o.push(add(FlatCone::new(k.p(0.0, 0.0, 3.2), k.p(0.95 * s, 0.0, 4.9), 0.5, 0.45, t, across), 0.08)); // tail
        o.push(add(FlatCone::new(k.p(0.8 * s, 0.0, -0.2), k.p(1.35 * s, 0.0, 0.8), 0.5, 0.35, t, across), 0.08)); // fins
        o.push(add(k.sphere([0.25, 0.5 * s, -1.0], cfg.pick(0.3, 0.4)), 0.02));
        if !cfg.fdm {
            o.push(sub(Ring(k.p(0.0, 0.55 * s, -1.1), k.dir(0.0, s, 0.3), 0.72, 0.1), 0.02)); // gill
        }
    }
    o
}

// ---------------------------------------------------------------- bystanders

/// The cat, upright: one paw on the curb, the other one reaches for the fish.
fn cat(cfg: &Cfg) -> Vec<Op> {
    // -y points to the well
    let k = Local::new(v(-7.42, -7.42, PH), rot(0.0, 0.0, 135.0), 1.0);
    let (r, thin) = (cfg.r_haft(0.5), cfg.r_feature(0.32));
    let mut o = vec![
        add(k.ell([0.0, 0.9, 1.75], [1.15, 1.1, 1.25]), 0.0),
        add(k.cone([0.0, 0.7, 2.2], [0.0, -0.3, 4.6], 0.95, 0.85), 0.4),
        add(k.cone([0.0, -0.3, 4.6], [0.1, -0.8, 5.9], 0.75, 0.65), 0.3),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(k.ell_r([0.85 * s, 0.75, 1.3], [0.55, 1.0, 1.05], rot(20.0, 0.0, 0.0)), 0.2));
        o.push(add(k.cone([0.85 * s, 1.2, 0.4], [0.9 * s, -0.2, 0.35], r, 0.5), 0.12));
    }
    let paws =
        [[[0.6, -0.6, 4.7], [0.85, -1.5, 5.2], [0.75, -2.3, 6.3]], [[-0.6, -0.2, 4.8], [-1.35, 0.0, 6.4], [-1.1, -0.3, 8.4]]];
    for [a, b, c] in paws {
        o.push(add(k.cone(a, b, 0.6, r), 0.2));
        o.push(add(k.cone(b, c, r, r), 0.08));
        o.push(add(k.sphere(c, 0.58), 0.1));
    }
    let tail = [[0.0, 1.9, 0.9], [0.9, 2.5, 0.5], [2.2, 1.9, 0.5], [3.1, 0.9, 0.55], [3.2, 0.2, 1.1]];
    o.push(add(k.vine(&tail, &[0.55, r, r, r, r]), 0.15));

    let h = Local::new(k.p(0.15, -0.9, 6.5), k.r * rot(-48.0, 0.0, -14.0), 1.0);
    o.push(add(h.ell([0.0, 0.0, 0.0], [1.08, 0.98, 0.95]), 0.2));
    o.push(add(h.ell([0.0, -0.8, -0.28], [0.55, 0.45, 0.4]), 0.12));
    for s in [-1.0, 1.0] {
        o.push(add(h.cone([0.6 * s, 0.1, 0.6], [0.82 * s, 0.15, 1.4], 0.48, thin), 0.06));
        o.push(add(h.sphere([0.45 * s, -0.75, 0.22], cfg.pick(0.27, 0.36)), 0.02));
        if !cfg.fdm {
            o.push(sub(h.sphere([0.68 * s, -0.32, 0.95], 0.2), 0.05)); // hollow of the ear
        }
    }
    o
}

/// The frog on an upturned pail, its belongings in a cloth on a stick.
fn frog(cfg: &Cfg) -> Vec<Op> {
    let foot = v(7.9, 7.9, PH);
    let mut o = pail(cfg, &Local::new(foot + UP * 2.95, rot(180.0, 0.0, 0.0), 1.0), false);
    // -y points away from the well
    let k = Local::new(foot + UP * 2.9, rot(0.0, 0.0, 55.0), 1.0);
    let r = cfg.r_haft(0.45);
    o.extend([
        add(k.ell_r([0.0, 0.3, 1.1], [1.15, 1.3, 0.9], rot(-35.0, 0.0, 0.0)), 0.05),
        add(k.ell([0.0, -0.75, 2.1], [1.15, 0.95, 0.68]), 0.25),
        add(k.ell([0.0, -0.8, 1.45], [0.75, 0.6, 0.5]), 0.2),
    ]);
    if !cfg.fdm {
        // the mouth, corners down
        let lip = [[-0.95, -1.25, 1.8], [-0.55, -1.65, 1.95], [0.0, -1.8, 2.0], [0.55, -1.65, 1.95], [0.95, -1.25, 1.8]];
        o.push(sub(k.vine(&lip, &[0.12; 5]), 0.03));
    }
    for s in [-1.0, 1.0] {
        o.push(add(k.sphere([0.65 * s, -0.75, 2.75], cfg.pick(0.45, 0.5)), 0.08));
        o.push(add(k.cone([0.7 * s, 0.7, 0.75], [1.45 * s, -0.4, 0.95], 0.65, r), 0.12));
        o.push(add(k.cone([1.45 * s, -0.4, 0.95], [1.1 * s, 0.35, 0.25], r, r), 0.06));
        o.push(add(k.cone([1.1 * s, 0.35, 0.25], [1.35 * s, -0.95, 0.2], r, cfg.r_feature(0.35)), 0.06));
    }
    // one hand on the pail, the other one holds the stick
    let (a, b) = (v(0.95, -1.75, 1.0), v(1.35, 2.5, 4.3));
    o.push(add(k.cone([-0.75, -0.6, 1.3], [-0.85, -1.35, 0.15], r, r), 0.1));
    o.push(add(k.cone([0.75, -0.6, 1.3], a.lerp(b, 0.12).0, r, r + 0.05), 0.1));
    let (end, stick) = (k.at(b), cfg.r_haft(0.45));
    o.push(add(Cone(k.at(a), end, stick, stick), 0.04));
    let bag = end - UP * 1.15;
    o.push(add(Ellipsoid(bag, v(1.15, 1.15, 1.0), M3::ID), 0.1));
    for s in [-1.0, 1.0] {
        // ends of the cloth, knotted on the stick
        o.push(add(Cone(end, end + k.dir(s, 0.2, 0.7) * 0.95, 0.5, cfg.r_feature(0.33)), 0.08));
    }
    o
}

/// Back left: the pail of the water carrier in its puddle, and one clog.
fn left_behind(cfg: &Cfg) -> Vec<Op> {
    let d = v(-0.75, -0.66, 0.0);
    let mut o = pail(cfg, &Local::new(v(-7.3, 9.4, PH + 1.95), frame(d + UP * 0.05, UP), 1.0), true);
    let puddle = [(-10.2, 6.7, 1.5, 1.2), (-10.1, 4.9, 1.2, 1.3), (-10.4, 3.2, 0.7, 0.6), (-9.2, 8.0, 1.3, 1.2)];
    for (x, y, rx, ry) in puddle {
        o.push(add(Ellipsoid(v(x, y, PH), v(rx, ry, 0.55), M3::ID), 0.3));
    }
    let r = cfg.r_haft(0.45);
    let bow = [[-10.5, 9.1, 3.7], [-11.1, 8.0, 2.7], [-10.8, 6.3, 2.05], [-9.4, 5.4, 2.6], [-8.0, 6.2, 3.7]];
    o.push(add(vine(&bow.map(V3), &[r; 5]), 0.08));

    let k = Local::new(v(1.6, 10.2, PH), rot(0.0, 0.0, 74.0), 1.0);
    o.extend([
        add(k.ell([0.0, 0.0, 0.65], [0.95, 1.7, 0.85]), 0.0),
        add(k.cone([0.0, -1.2, 0.75], [0.0, -1.9, 1.2], 0.6, 0.4), 0.25),
        add(k.cuboid([0.0, 0.9, 0.2], [0.65, 0.5, 0.35], 0.12), 0.1),
        sub(k.ell([0.0, 0.55, 1.35], [0.55, 0.85, 0.75]), 0.08),
    ]);
    o
}

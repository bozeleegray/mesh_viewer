//! Cupcake Mimic, Medium, 25 mm base: the only cupcake on the plate that nobody baked. A mouse came for the treat whose
//! flag says EAT ME, and is being reeled in: the tongue has gone twice round its waist and lifted its hindquarters off
//! the plate while its claws rip the lace doily. The mimic props itself up on one sticky arm and holds the fork ready
//! in the other.
//!
//! The case is pleated paper, torn where the arms broke through. The frosting is the upper jaw: a rope piped with a star
//! nozzle, with a ribbed palate, fangs, slobber, a lidded cherry for the main eye and two small eyes between the turns.
//!
//! Base: a plate with a lace doily, crumbs, sprinkles and what is left of the last mouse. Original design. Stand-in stat
//! block: Mimic.
//!
//! Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
use crate::bases::{base_dims, bevel_base, one_body};
use crate::geom::{basis, interp, linspace, rot, smoothstep, v, M3, UP, V3};
use crate::kits::candy::{self, TwistTube};
use crate::kits::limbs::{limb, FlatCone};
use crate::kits::common::tube_chunks;
use crate::kits::fur::{fur_pass, Bald, LockFur};
use crate::kits::loft::Loft;
use crate::kits::parts::bone_ops;
use crate::kits::prims::{Blade, Stone};
use crate::kits::undead::{even, spline, taper};
use crate::noise::{bubbles, Noise3};
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Displace, Ellipsoid, Field, Func, Op, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 25.0;
const SEED: u64 = 4815;
/// Axis of the paper case, and the height of its rim over the doily.
const CY: f64 = 3.0;
const RIM: f64 = 7.0;
/// The mouse: hips and chest over the doily.
const HIPS: V3 = V3([-3.6, -5.7, 5.7]);
const CHEST: V3 = V3([1.0, -8.2, 2.7]);

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, r_top) = base_dims(DIAM);
    let g = h + 0.45; // top of the doily
    let mut ops = case(cfg, g);
    ops.extend(lower_jaw(cfg, g));
    ops.extend(upper_jaw(cfg, g));
    ops.extend(slobber(cfg, g));
    ops.extend(tongue(cfg, g));
    ops.extend(arms(cfg, g));
    let mut mimic = candy::figure_field(cfg, &ops, h, cfg.pick(0.139, 0.147));
    mimic.fill_voids();

    let mut plate = Field::new(v(-r_top, -r_top, h - 0.6), v(r_top, r_top, h + 3.6), cfg.vox(0.14));
    plate.apply_ops(&ground(cfg, h, g, r_top));
    plate.within(r_top - 0.1);

    let mut all = vec![bevel_base(DIAM, cfg)];
    for mut f in [mimic, mouse(cfg, g), plate] {
        f.floor(h - 0.5);
        all.push(f.to_solid()?);
    }
    Ok(one_body(&all)?.into())
}

/// Radius of the paper case at height z over the doily.
fn case_r(z: f64) -> f64 {
    5.5 + 1.9 * (z / RIM).clamp(0.0, 1.1)
}

/// The pleated paper case, its rim pulled down in front, with the tears where the arms come out.
fn case(cfg: &Cfg, g: f64) -> Vec<Op> {
    let wall = cfg.pick(1.25, 1.4);
    // greaseproof paper: crumpled where the thing inside has pushed, spotted with fat, its edge cut in teeth
    let (crumple, spots) = (Noise3::new(1.5, SEED + 6), bubbles(2.6, 0.35, (0.5, 1.1), SEED + 7));
    let deep = cfg.pick(1.0, 0.0);
    let paper = move |p: V3| {
        let (q, a) = (p[0].hypot(p[1] - CY), (p[1] - CY).atan2(p[0]));
        let z = p[2] - g;
        let pleat = (13.0 * a).sin().abs() - 0.6; // sharp valleys, round ridges
        let crease = 0.13 * (1.0 - crumple.at(p).abs() / 0.09).max(0.0) - 0.05 * spots(p).min(0.5);
        let r = case_r(z) + 0.5 * pleat * smoothstep(-0.4, 1.2, z) + 0.1 - deep * crease;
        let front = (a + PI / 2.0) / 0.55;
        let teeth = 0.16 * deep * (1.0 - 4.0 * ((39.0 * a / TAU).rem_euclid(1.0) - 0.5).abs());
        let rim = RIM + teeth + 0.45 * pleat + 0.3 * (3.0 * a).sin() - 1.0 * (-front * front).exp();
        let d = smax(0.8 * (q - r), z - rim, 0.2);
        smax(d, -(q - r + wall).max(3.4 - z), 0.25).max(-z - 0.6)
    };
    let mut ops = vec![add(Func(paper, v(-8.4, CY - 8.4, g - 0.6), v(8.4, CY + 8.4, g + RIM + 0.8)), 0.0)];
    // flaps of torn paper round the shoulders
    for (sx, y) in [(1.0, 1.6), (-1.0, 0.8)] {
        let c = v(sx * 6.5, y, g + 4.6);
        let out = v(sx, 0.15 * (y - CY), 0.12).unit();
        let m = basis(out, UP);
        for (i, a) in linspace(0.0, TAU, 7).take(6).enumerate() {
            let d = m.0[0] * (a + 0.3).cos() + m.0[1] * (a + 0.3).sin();
            let len = [1.5, 1.1, 1.7, 1.2, 1.4, 1.0][i];
            let flap = FlatCone::new(c + d * 1.4 - out * 0.7, c + d * (2.0 + 0.5 * len) + out * (0.75 * len), 1.05, cfg.pick(0.2, 0.6), cfg.pick(0.75, 1.3), out.cross(d));
            ops.push(add(flap, 0.12));
        }
    }
    ops
}

/// Gums, teeth and throat inside the case.
fn lower_jaw(cfg: &Cfg, g: f64) -> Vec<Op> {
    let gum = Noise3::new(1.1, SEED);
    let flesh = move |p: V3| {
        let (q, a) = (p[0].hypot(p[1] - CY), (p[1] - CY).atan2(p[0]));
        let z = p[2] - g;
        // a swollen ring of gum, higher between the teeth, that falls away to the throat
        let ring = 1.0 * (-((q - 5.5) / 0.9).powi(2)).exp() * (1.0 - 0.16 * (13.0 * a).cos());
        let top = 5.2 + ring - 1.5 * smoothstep(4.6, 1.0, q) + 0.12 * gum.at(p) + 0.06 * gum.at(p * 2.3) - 0.6 * smoothstep(1.0, 0.0, ((a + PI / 2.0) / 0.5).abs());
        smax((z - top) * 0.75, q - case_r(z) + 0.7, 0.3).max(2.6 - z)
    };
    let mut ops = vec![
        add(Func(flesh, v(-7.4, CY - 7.4, g + 2.6), v(7.4, CY + 7.4, g + 6.8)), 0.1),
        sub(Ellipsoid(v(0.0, CY + 1.6, g + 5.6), v(2.7, 2.2, 1.9), M3::ID), 0.5),
    ];
    // fangs: a big pair in front, small ones to the hinge
    for (i, a) in linspace(-176.0, -4.0, 14).enumerate() {
        let off = (a + 90.0).abs();
        if off < 14.0 {
            continue; // the tongue lies here
        }
        let l = if (18.0..36.0).contains(&off) { 3.0 } else { [2.1, 1.7][i % 2] };
        let at = |r: f64, z: f64| v(r * a.to_radians().cos(), CY + r * a.to_radians().sin(), g + z);
        ops.push(add(Tube::new(&[at(5.8, 5.6), at(6.2, 6.3 + 0.45 * l), at(5.7, 6.1 + l)], &[0.8, 0.62, cfg.pick(0.25, 0.6)], false), 0.12));
    }
    ops
}

/// Point of the upper jaw, in the axes of a closed cupcake with the case's rim at z = 0: the jaw is thrown open.
fn jaw(g: f64) -> (M3, impl Fn(f64, f64, f64) -> V3 + Copy) {
    let m = rot(-29.0, 0.0, 0.0);
    let hinge = v(0.0, CY + 6.0, g + RIM - 0.1);
    (m, move |x: f64, y: f64, z: f64| hinge + m * v(x, y - 6.0, z))
}

fn upper_jaw(cfg: &Cfg, g: f64) -> Vec<Op> {
    let (m, p) = jaw(g);
    let thick = |r: f64| candy::stout(cfg, r);
    let mut ops = vec![
        add(Ellipsoid(p(0.0, 0.0, 1.5), v(7.0, 7.0, 1.7), m), 0.2),
        sub(Ellipsoid(p(0.0, -0.5, -0.7), v(5.5, 5.8, 1.7), m), 0.3),
        add(Cone(p(0.0, 0.0, 3.4), p(0.0, 0.0, 8.0), 3.2, 1.0), 0.0),
    ];
    // gum over the upper fangs, ribs of the palate
    let arch = |r: f64, z: f64, n: usize| {
        linspace(-200.0, 20.0, n).map(|a: f64| p(r * a.to_radians().cos(), r * a.to_radians().sin(), z)).collect::<Vec<_>>()
    };
    ops.push(add(even(&arch(6.2, 0.05, 40), 0.72), 0.25));
    for (r, y) in [(4.3, 0.4), (3.3, 1.0), (2.3, 1.6)] {
        let rib = linspace(-160.0, -20.0, 12).map(|a: f64| p(r * a.to_radians().cos(), y + r * a.to_radians().sin(), 0.72));
        ops.push(add(even(&rib.collect::<Vec<_>>(), 0.42), 0.2));
    }
    // piped with a star nozzle: a rope of ridges wound to a peak
    let turns = 3.6;
    let t = linspace(0.0, 1.0, 110).collect::<Vec<_>>();
    let coil = |u: f64| {
        let (r, a) = (6.2 * (1.0 - u).powf(0.85), TAU * turns * u + 0.9);
        p(r * a.cos(), r * a.sin(), 1.9 + 8.6 * u)
    };
    let line = t.iter().map(|&u| coil(u)).collect::<Vec<_>>();
    let radius = |u: f64| interp(u, &[0.0, 0.035, 0.6, 1.0], &[0.9, 1.62, 1.42, 0.9]);
    let rope = TwistTube::tapered(&line, &linspace(0.0, 1.0, 60).map(radius).collect::<Vec<_>>(), 6, cfg.pick(0.34, 0.26), 26.0);
    // air whipped into the frosting: burst bubbles, and a crust that has begun to crack
    let (burst, crust) = (bubbles(2.0, 0.3, (0.25, 0.46), SEED + 8), Noise3::new(2.2, SEED + 9));
    let dry = move |p: V3| 0.2 * burst(p) + 0.1 * (1.0 - crust.at(p).abs() / 0.05).max(0.0) * (3.0 * crust.at(p * 0.4)).clamp(0.0, 1.0);
    ops.push(add(Displace(rope, dry, 0.2), 0.05));
    let out = |u: f64| (coil(u) - p(0.0, 0.0, 1.9 + 8.6 * u - 0.7)).unit();
    // two small eyes between the turns
    let front = |k: f64, da: f64| (k - 0.25 + da / 360.0 - 0.9 / TAU) / turns;
    let eyes = [(front(2.0, 32.0), 1.3), (front(2.0, -38.0), 1.1)];
    for (u, r) in eyes {
        let o = (out(u) * 0.75 + v(0.0, -0.6, 0.0)).unit();
        let c = coil(u) + out(u) * (radius(u) * 0.9);
        ops.extend([add(Sphere(c, r + 0.12), 0.25), sub(Sphere(c + o * r, r * 0.86), 0.08), add(Sphere(c + o * 0.2, r * 0.94), 0.03)]);
        ops.push(sub(Ellipsoid(c + o * (r + 0.16), v(0.22, 0.66, 0.4) * r, basis(o, UP)), 0.04));
    }
    // melted frosting runs over the gum
    for (a, l, r) in [(-204.0f64, 0.9, 0.9), (-178.0, 1.5, 0.75), (-160.0, 0.2, 1.0), (-139.0, 1.0, 0.7), (-119.0, 0.3, 1.05), (-97.0, 1.5, 0.72), (-78.0, 0.2, 0.95), (-58.0, 0.8, 0.8), (-37.0, 0.1, 1.05), (-17.0, 1.7, 0.72), (3.0, 0.4, 1.0), (24.0, 1.1, 0.8)] {
        let (s, c) = a.to_radians().sin_cos();
        let at = |q: f64, z: f64| p(q * c, q * s, z);
        ops.push(add(Tube::new(&[at(6.3, 1.9), at(6.85, 0.8), at(6.75, 0.6 - l)], &[r + 0.35, r, thick(0.75 * r)], false), 0.55));
    }
    // sprinkles
    let mut rng = Rng::new(SEED);
    let mut done: Vec<V3> = eyes.iter().map(|&(u, _)| coil(u) + out(u)).collect();
    for _ in 0..400 {
        let u = rng.uniform(0.03, 0.79);
        let o = (out(u) + UP * rng.uniform(-0.3, 0.4)).unit();
        let q = coil(u) + o * (radius(u) + 0.05);
        if done.len() > 27 || done.iter().any(|&e| (e - q).len() < 2.0) {
            continue;
        }
        done.push(q);
        let d = o.cross(rng.normal3(0.0, 1.0)).unit() * 0.6;
        let r = cfg.pick(0.36, 0.6);
        // rods, bent rods, beads and confetti
        let side = o.cross(d).unit();
        ops.push(match done.len() % 5 {
            0 => add(Tube::new(&[q - d * 1.1, q - d * 0.4 + side * 0.32, q + d * 0.4 + side * 0.32, q + d * 1.1], &[r; 4], true), 0.04),
            2 => add(Sphere(q, r * 1.25), 0.04),
            4 => add(candy::marshmallow(q + o * 0.05, o, 0.78, cfg.pick(0.28, 0.5), 0.1), 0.04),
            _ => add(Cone(q - d * 1.1, q + d * 1.1, r, r), 0.04),
        });
    }
    ops.extend(cherry(cfg, p(0.0, -1.7, 11.6)));
    // fangs
    for (i, a) in linspace(-172.0, -8.0, 12).map(f64::to_radians).enumerate() {
        let off = (a.to_degrees() + 90.0).abs();
        let l = if (20.0..34.0).contains(&off) { 3.7 } else { [2.0, 2.6][i % 2] };
        let at = |r: f64, z: f64| p(r * a.cos(), r * a.sin(), z);
        ops.push(add(Tube::new(&[at(6.2, 0.1), at(6.45, -0.5 * l), at(5.85, -l)], &[0.74, 0.65, cfg.pick(0.27, 0.6)], false), 0.05));
    }
    // rolled wafer, and the flag that baits the trap
    let (w0, wd) = (p(3.1, 1.2, 4.6), (m * v(0.5, -0.25, 1.0)).unit());
    ops.push(add(TwistTube::new(&[w0, w0 + wd * 3.4, w0 + wd * 6.8], 1.05, 2, 0.16, 2.0), 0.05));
    if !cfg.fdm {
        ops.push(sub(Cone(w0 + wd * 6.1, w0 + wd * 8.0, 0.34, 0.34), 0.03)); // its wall is too thin for FDM
    }
    let s0 = p(-3.0, -2.6, 5.0);
    let s1 = s0 + v(-0.5, -0.2, 9.6);
    ops.push(add(Cone(s0, s1, cfg.pick(0.48, 0.66), cfg.pick(0.43, 0.62)), 0.1));
    ops.push(flag(cfg, s1 - UP * 2.45));
    ops
}

/// The cherry: a big eye between two heavy lids, a dimple and the stem.
fn cherry(cfg: &Cfg, c: V3) -> Vec<Op> {
    let look = v(0.16, -1.0, 0.14).unit();
    let m = basis(look, UP);
    let (r, ball) = (2.45, 1.75);
    let e = c + look * 1.05;
    // lids: a shell over the eyeball, parted along two arcs
    let lids = move |p: V3| {
        let q = m.inv(p - e);
        let gape = (0.62 + 0.16 * q[0]) - 0.17 * q[0] * q[0]; // the brow hangs lower on one side
        let low = -0.95 + 0.2 * q[0] * q[0];
        let open = smax(q[1] - gape, low - q[1], 0.05).max(-q[2]);
        smax(q.len() - ball - 0.42, -open, 0.12)
    };
    let b = V3::splat(ball + 0.5);
    let stem = spline(&[c + UP * 1.9, c + v(0.3, 0.5, 3.4), c + v(1.5, 0.9, 4.8)], 6);
    vec![
        // candied: a syrup skin with a few wrinkles, and the seam of the fruit down one side
        add(Displace(Sphere(c, r), move |p: V3| {
            let q = p - c;
            let a = q[1].atan2(q[0]);
            0.05 * (6.0 * a + 2.0 * q[2]).sin() * (q[2].abs() / r).min(1.0) + 0.16 * (1.0 - ((a - 0.5) / 0.09).abs()).max(0.0)
        }, 0.2), 0.15),
        sub(Ellipsoid(c + UP * (r + 0.25), v(1.2, 1.2, 0.6), M3::ID), 0.3),
        add(Func(lids, e - b, e + b), 0.1),
        add(Sphere(e, ball), 0.0),
        add(Ellipsoid(e + look * (ball - 0.12), v(0.92, 0.92, 0.34), m), 0.03), // iris
        sub(Ellipsoid(e + look * (ball + 0.22), v(0.24, 0.74, 0.42), m), 0.08),
        add(taper(&stem, candy::stout(cfg, 0.46), candy::stout(cfg, 0.5)), 0.12),
        add(Sphere(stem[stem.len() - 1], candy::stout(cfg, 0.72)), 0.1),
    ]
}

/// Swallow-tailed paper flag to the right of the stick at c, with raised letters: EAT ME.
fn flag(cfg: &Cfg, c: V3) -> Op {
    const LETTERS: [(f64, f64, &[[f64; 4]]); 5] = {
        const E: &[[f64; 4]] = &[[0.0, 0.0, 0.0, 1.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.5, 0.8, 0.5], [0.0, 1.0, 1.0, 1.0]];
        const A: &[[f64; 4]] = &[[0.0, 0.0, 0.5, 1.0], [0.5, 1.0, 1.0, 0.0], [0.2, 0.36, 0.8, 0.36]];
        const T: &[[f64; 4]] = &[[0.5, 0.0, 0.5, 1.0], [0.0, 1.0, 1.0, 1.0]];
        const M: &[[f64; 4]] = &[[0.0, 0.0, 0.0, 1.0], [0.0, 1.0, 0.5, 0.35], [0.5, 0.35, 1.0, 1.0], [1.0, 1.0, 1.0, 0.0]];
        [(-5.15, 0.3, E), (-3.55, 0.3, A), (-1.95, 0.3, T), (-4.2, -1.75, M), (-2.5, -1.75, E)]
    };
    let half = cfg.pick(0.47, 0.64);
    let (relief, weight) = (cfg.pick(0.3, 0.38), cfg.pick(0.21, 0.26));
    let f = move |p: V3| {
        let q = p - c;
        let n = -(q[1] - 0.35 * (0.85 * q[0]).sin()); // toward the reader
        let notch = -(q[0] + 6.4) + 1.0 - 0.55 * q[2].abs();
        let sheet = smax(smax(q[2].abs() - 2.3, q[0].max(notch), 0.1), n.abs() - half, 0.12);
        let ink = LETTERS.iter().fold(9.0f64, |d, &(x, z, strokes)| {
            strokes.iter().fold(d, |d, s| {
                let at = |i: usize| v(x + 1.15 * s[i], z + 1.45 * s[i + 1], 0.0);
                let (a, b, w) = (at(0), at(2) - at(0), v(q[0], q[2], 0.0));
                let t = ((w - a).dot(b) / b.dot(b)).clamp(0.0, 1.0);
                d.min((w - a - b * t).len())
            })
        });
        sheet.min(smax(ink - weight, (n - half - relief).max(-n), 0.08)) * 0.85
    };
    add(Func(f, c - v(6.6, 1.3, 2.5), c + v(0.2, 1.3, 2.5)), 0.05)
}

/// Strings of slobber between the jaws, toward the corners of the mouth.
fn slobber(cfg: &Cfg, g: f64) -> Vec<Op> {
    let (_, p) = jaw(g);
    let mut ops = Vec::new();
    for (a, r) in [(-150.0f64, 0.36), (-128.0, 0.33), (-34.0, 0.36), (-14.0, 0.4)] {
        let (s, c) = a.to_radians().sin_cos();
        let (top, low) = (p(5.7 * c, 5.7 * s, 0.0), v(5.6 * c, CY + 5.6 * s, g + 5.8));
        let r = cfg.pick(r, 0.62);
        let at = |t: f64| low.lerp(top, t);
        ops.push(add(Tube::new(&[low, at(0.2), at(0.42), at(0.52), at(0.62), at(0.8), top], &[0.8, r * 1.1, r, r * 1.45, r, r * 1.1, 0.8], false), 0.2));
    }
    ops
}

/// Axes of the mouse: forward, up and to its right (the viewer's side).
fn mouse_axes() -> (V3, V3, V3) {
    let a = (CHEST - HIPS).unit();
    let u = UP.perp(a).unit();
    (a, u, a.cross(u))
}

/// Out of the throat, over the lip and twice round the mouse.
fn tongue(cfg: &Cfg, g: f64) -> Vec<Op> {
    let (a, u, r) = mouse_axes();
    let thin = cfg.pick(0.5, 0.58);
    // center line, the direction its upper face looks in, half width, half thickness
    let mut rows = vec![
        (v(0.3, CY + 1.6, g + 4.2), UP, 2.3, 1.0),
        (v(0.2, 1.4, g + 6.0), UP, 2.2, 0.95),
        (v(-0.2, -1.8, g + 7.6), UP, 1.9, 0.85),
        (v(-0.8, -4.6, g + 8.5), (UP + u).unit(), 1.45, 0.72),
    ];
    let coil = HIPS + UP * g + a * 1.25;
    for t in linspace(12.0, 640.0, 22) {
        let (s, c) = t.to_radians().sin_cos();
        let out = u * c + r * s;
        let q = coil + a * (t / 360.0 * 1.95) + out * interp(t, &[0.0, 400.0, 640.0], &[2.15, 1.9, 1.85]);
        rows.push((q, out, interp(t, &[0.0, 90.0, 640.0], &[1.2, 1.02, 0.85]), interp(t, &[0.0, 200.0], &[0.66, 0.58])));
    }
    // the tip stands off and curls
    let (end, out) = (rows[rows.len() - 1].0, rows[rows.len() - 1].1);
    rows.push((end + out * 0.9 + a * 0.5 + UP * 0.9, out, 0.75, thin));
    rows.push((end + out * 1.6 + a * 1.2 + UP * 2.0, out, 0.6, thin));
    const N: usize = 220;
    let faces: Vec<V3> = rows.iter().map(|w| w.1).collect();
    let face = move |i: usize| {
        let t = i as f64 / (N - 1) as f64 * (faces.len() - 1) as f64;
        let k = (t as usize).min(faces.len() - 2);
        faces[k].lerp(faces[k + 1], t - k as f64)
    };
    let body = Loft::new(&rows.iter().map(|&(c, _, w, h)| (c, w, h, h)).collect::<Vec<_>>(), UP, N).roll(|i, _| face(i));
    let furrow = linspace(0.03, 0.93, 150).map(|t| body.surf(t, 0.0, 1.0, 0.06)).collect::<Vec<_>>();
    // taste buds on both sides of the furrow, smaller toward the tip
    let mut buds = Vec::new();
    if !cfg.fdm {
        for (i, t) in linspace(0.05, 0.92, 96).enumerate() {
            let ang = 24.0 + 17.0 * (i % 3) as f64 + 5.0 * (1.9 * i as f64).sin();
            let r = (0.27 - 0.08 * t) * (1.0 + 0.2 * (2.7 * i as f64).sin());
            buds.push(add(Sphere(body.surf(t, ang, if i % 2 == 0 { 1.0 } else { -1.0 }, -0.06), r), 0.08));
        }
    }
    let mut ops: Vec<Op> = body.pieces(12);
    ops.extend(tube_chunks(&furrow, &vec![0.24; furrow.len()], 10, false).into_iter().map(|t| sub(t, 0.15)));
    ops.extend(buds);
    ops
}

/// Arms of pulled frosting: the right one is planted on the plate, the left one holds the fork.
fn arms(cfg: &Cfg, g: f64) -> Vec<Op> {
    let thick = |r: f64| candy::stout(cfg, r).max(cfg.pick(0.0, 0.62));
    let mut ops = Vec::new();
    let mut arm = |pts: &[V3], radii: &[f64]| {
        ops.push(add(TwistTube::tapered(pts, radii, 3, 0.34, 6.5), 0.35));
        ops.push(add(limb(pts, radii, 8), 0.0)); // fills the grooves to an even depth
    };
    // planted arm
    let wrist = v(-9.1, -2.9, g + 1.35);
    arm(&[v(-5.6, 0.9, g + 4.4), v(-8.0, 0.8, g + 6.2), v(-10.1, 0.0, g + 6.0), v(-10.0, -1.7, g + 3.4), wrist], &[1.7, 1.25, 1.1, 0.88, 0.85]);
    // raised arm
    let (f0, f1) = (v(9.5, -4.4, g - 0.4), v(9.9, -2.7, g + 18.0));
    let ax = (f1 - f0).unit();
    let on = |z: f64| f0 + ax * z;
    let palm = on(8.6) + v(0.0, 1.05, 0.0);
    arm(&[v(5.6, 1.7, g + 4.3), v(8.4, 2.2, g + 3.6), v(10.3, 1.7, g + 4.4), v(10.4, 0.2, g + 6.8), palm + v(0.1, 0.35, -0.7)], &[1.7, 1.25, 1.1, 0.88, 0.9]);
    // splayed hand, webbed with frosting
    ops.push(add(Ellipsoid(wrist - UP * 0.5 + v(0.0, -0.3, 0.0), v(1.15, 1.1, 0.7), M3::ID), 0.4));
    for (a, l) in [(-168.0f64, 1.7), (-128.0, 2.4), (-92.0, 2.7), (-55.0, 2.5), (-8.0, 1.9)] {
        let d = v(a.to_radians().cos(), a.to_radians().sin(), 0.0);
        let q = [wrist - UP * 0.5, wrist + d * (0.62 * l) - UP * 0.25, wrist + d * l - UP * 1.0];
        ops.push(add(Tube::new(&q, &[0.7, thick(0.52), thick(0.4)], false), 0.42));
        ops.push(add(Cone(q[2], q[2] + d * cfg.pick(0.6, 0.2) - UP * 0.25, cfg.pick(0.36, 0.58), cfg.pick(0.18, 0.56)), 0.08));
    }
    // drips
    for (q, l) in [(v(-8.6, 0.8, g + 5.4), 1.7), (v(-10.1, -0.4, g + 4.8), 1.3), (v(8.0, 2.2, g + 2.9), 1.2), (v(10.4, 1.4, g + 3.6), 1.5)] {
        ops.push(add(Tube::new(&[q, q - UP * (0.6 * l), q - UP * l], &[0.75, thick(0.36), thick(0.5)], false), 0.3));
    }
    // fork: its handle stands on the plate, three tines up
    let wide = v(0.86, 0.5, 0.0);
    let nrm = ax.cross(wide).unit();
    let t = cfg.pick(0.85, 1.1);
    ops.push(add(Blade::new(&[on(0.0), on(1.6), on(4.0), on(10.5), on(12.0), on(13.2), on(14.3)], &[1.0, 0.95, 0.5, 0.55, 0.95, 1.65, 1.7], t, nrm), 0.06));
    ops.push(add(Cone(on(3.0), on(11.8), thick(0.5), thick(0.5)), 0.2));
    for x in [-1.26, 0.0, 1.26] {
        let q = |z: f64, b: f64| on(z) + wide * x + nrm * b;
        ops.push(add(Tube::new(&[q(13.8, 0.0), q(16.0, 0.12), q(18.0, 0.0)], &[thick(0.45), thick(0.42), cfg.pick(0.32, 0.56)], false), 0.1));
    }
    // fist round it
    ops.push(add(Ellipsoid(palm, v(0.95, 0.75, 1.55), M3::ID), 0.3));
    let (e, b) = (v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0));
    for i in 0..3 {
        let c = on(7.55 + 1.02 * i as f64);
        let q = linspace(60.0, 300.0, 9).map(|a: f64| c + (b * a.to_radians().cos() + e * a.to_radians().sin()) * 1.0);
        ops.push(add(even(&q.collect::<Vec<_>>(), 0.52), 0.12));
    }
    let c = on(10.5);
    let q = linspace(-20.0, -190.0, 7).map(|a: f64| c + (b * a.to_radians().cos() + e * a.to_radians().sin()) * 0.98);
    ops.push(add(even(&q.collect::<Vec<_>>(), 0.52), 0.12));
    ops
}

/// The mouse, hauled back by the waist: hind feet in the air, claws in the doily.
fn mouse(cfg: &Cfg, g: f64) -> Field {
    let (a, u, r) = mouse_axes();
    let z = UP * g;
    let (hips, chest) = (HIPS + z, CHEST + z);
    let body = |f: f64, up: f64, side: f64| hips + a * f + u * up + r * side;
    let feat = |r: f64| cfg.r_feature(r).max(cfg.pick(0.0, 0.6));
    let mut ops = vec![
        add(Ellipsoid(body(0.1, 0.0, 0.0), v(1.75, 1.7, 2.0), basis(a, u)), 0.0),
        add(Cone(body(0.0, 0.0, 0.0), chest, 1.5, 1.45), 0.4),
        add(Ellipsoid(chest, v(1.55, 1.6, 1.9), basis(a, u)), 0.5),
    ];
    // hind legs: one kicks free, one is braced against the case
    let mut leg = |hip: V3, knee: V3, heel: V3, toe: V3, up: V3| {
        ops.push(add(Tube::new(&[hip, knee], &[1.15, 0.72], false), 0.3));
        ops.push(add(Tube::new(&[knee, heel], &[0.66, feat(0.44)], false), 0.2));
        ops.push(add(Cone(heel, toe, feat(0.46), feat(0.5)), 0.15));
        let d = (toe - heel).unit();
        let s = d.cross(up).unit();
        for k in [-1.0, -0.33, 0.33, 1.0] {
            let b = toe + s * (0.36 * k);
            ops.push(add(Cone(b, b + d * 0.85 + s * (0.45 * k), feat(0.3), cfg.pick(0.28, 0.56)), 0.08));
        }
    };
    leg(body(0.2, -0.3, 1.1), body(0.9, -1.5, 2.3), body(-1.5, -1.6, 2.7), body(-3.2, -0.9, 2.9), u);
    leg(body(0.0, 0.0, -0.9), v(-4.4, -4.0, g + 4.0), v(-5.5, -3.1, g + 2.6), v(-5.9, -2.4, g + 4.4), v(-0.6, -0.8, 0.0));
    // forelegs with claws that have hold of the lace
    for (side, el, hand) in [(1.0, v(1.5, -10.4, g + 1.7), v(2.9, -10.2, g + 0.35)), (-1.0, v(3.6, -7.0, g + 1.5), v(5.3, -7.5, g + 0.35))] {
        ops.push(add(Tube::new(&[chest + r * (0.9 * side) - u * 0.4, el], &[0.9, 0.55], false), 0.3));
        ops.push(add(Tube::new(&[el, hand], &[0.52, feat(0.42)], false), 0.15));
        ops.push(add(Ellipsoid(hand, v(0.62, 0.62, 0.4), M3::ID), 0.15));
        for k in [-38.0, -12.0, 14.0, 40.0f64] {
            let d = rot(0.0, 0.0, k) * v(0.9, -0.42, 0.0).unit();
            ops.push(add(Tube::new(&[hand, hand + d * 0.75 + UP * 0.12, hand + d * cfg.pick(1.25, 1.0) - UP * 0.4], &[feat(0.3), feat(0.3), cfg.pick(0.2, 0.56)], false), 0.06));
        }
    }
    // tail: up in a panic
    let tail = spline(&[body(-1.4, 0.3, 0.0), body(-2.6, 0.9, 0.3), body(-3.3, 2.4, 0.5), body(-2.9, 4.0, 1.1), body(-3.9, 5.3, 1.4), body(-5.0, 5.0, 1.2)], 7);
    ops.push(add(taper(&tail, 0.68, cfg.r_haft(0.44)), 0.25));
    let mut f = candy::open_field(cfg, &ops, g, cfg.pick(0.115, 0.13), 2.6);

    f.apply_ops(&mouse_head(cfg, chest));
    // coat: short locks combed back along the body, finer on the head
    let (skull, nose) = head_line(chest);
    let regions = [
        LockFur::new(cfg, vec![(hips, chest, 2.1)], -a - UP * 0.35, 0.36, 1.0, 0.12, SEED + 3),
        LockFur::new(cfg, vec![(chest, skull, 1.7)], -a - UP * 0.6, 0.32, 0.8, 0.1, SEED + 4),
        LockFur::new(cfg, vec![(skull, nose, 0.8)], skull - nose, 0.24, 0.45, 0.05, SEED + 5),
    ];
    let quiet = [(nose, nose + (nose - skull) * 0.4, 0.5)];
    fur_pass(&mut f, &regions, &Bald, &quiet, 0.6);
    f.apply_ops(&mouse_features(cfg, chest));
    f
}

/// Axes of the mouse's head, thrown up, and a point in them: across, up, forward.
fn head_axes(chest: V3) -> (M3, impl Fn(f64, f64, f64) -> V3 + Copy) {
    let c = chest + v(2.0, -0.7, 1.75);
    let m = basis(v(0.76, -0.6, 0.2), UP);
    (m, move |x: f64, y: f64, z: f64| c + m * v(x, y, z))
}

/// Middle of the skull and end of the muzzle.
fn head_line(chest: V3) -> (V3, V3) {
    let (_, p) = head_axes(chest);
    (p(0.0, 0.0, 0.0), p(0.0, 0.1, 2.3))
}

/// The bare head, mouth wide open.
fn mouse_head(cfg: &Cfg, chest: V3) -> Vec<Op> {
    let (m, p) = head_axes(chest);
    let c = p(0.0, 0.0, 0.0);
    vec![
        add(Cone(chest, c, 1.4, 1.15), 0.4),
        add(Ellipsoid(c, v(1.42, 1.35, 1.6), m), 0.4),
        add(Cone(p(0.0, 0.05, 0.9), p(0.0, 0.1, 2.35), 0.95, cfg.pick(0.5, 0.65)), 0.35),
        add(Cone(p(0.0, -0.75, 0.5), p(0.0, -1.55, 1.75), 0.68, cfg.pick(0.42, 0.62)), 0.2),
        sub(Cone(p(0.0, -0.75, 1.15), p(0.0, -0.95, 2.6), cfg.pick(0.36, 0.28), cfg.pick(0.5, 0.36)), 0.1),
    ]
}

/// What stays free of fur: nose, tongue, teeth, eyes and the pricked ears.
fn mouse_features(cfg: &Cfg, chest: V3) -> Vec<Op> {
    let (m, p) = head_axes(chest);
    let mut ops = vec![
        add(Sphere(p(0.0, 0.3, 2.7), 0.42), 0.08),
        add(Cone(p(0.0, -1.2, 1.2), p(0.0, -1.2, 1.7), 0.34, 0.32), 0.05), // tongue
    ];
    for s in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(p(0.62 * s, -0.12, 1.75), v(0.52, 0.46, 0.7), m), 0.15)); // whisker pads
        ops.push(add(Cone(p(0.2 * s, -0.2, 2.35), p(0.18 * s, -0.75, 2.35), cfg.pick(0.3, 0.6), cfg.pick(0.28, 0.6)), 0.03));
        // eyes start out of the head, under raised brows
        ops.push(add(Sphere(p(0.92 * s, 0.55, 1.0), 0.62), 0.06));
        ops.push(sub(Ring(p(0.92 * s, 0.55, 1.0), (m * v(0.75 * s, 0.35, 0.6)).unit(), 0.68, 0.1), 0.05));
        ops.push(add(Cone(p(0.45 * s, 1.2, 1.15), p(1.3 * s, 1.0, 0.75), 0.24, 0.2), 0.12));
        // ears: cupped discs
        let e = p(1.45 * s, 1.5, -0.35);
        let d = (m * v(0.42 * s, 0.1, 0.9)).unit();
        let em = basis(d, m * v(0.35 * s, 1.0, 0.0));
        ops.push(add(Ellipsoid(e, v(1.4, 1.5, cfg.pick(0.58, 0.85)), em), 0.15));
        ops.push(sub(Ellipsoid(e + d * cfg.pick(0.62, 0.95), v(1.02, 1.12, 0.55), em), 0.1));
    }
    ops
}

/// The doily and what lies on it.
fn ground(cfg: &Cfg, h: f64, g: f64, r_top: f64) -> Vec<Op> {
    const N: f64 = 22.0;
    let k = cfg.pick(0.9, 0.72); // size of the holes
    // rips behind the claws of the mouse; on FDM the lace between them would be too thin
    let paws = [(2.9, -10.2), (5.3, -7.5)];
    let rips: Vec<(V3, V3)> = paws[..cfg.choose(2, 0)]
        .iter()
        .flat_map(|&(x, y)| [-0.5, 0.5].map(|k| (v(x + 0.35 * k - 0.3, y + k, 0.0), v(x - 2.5 + 0.3 * k.abs(), y + 1.15 * k + 0.95, 0.0))))
        .collect();
    let lace = move |p: V3| {
        let (q, a) = (p[0].hypot(p[1]), p[1].atan2(p[0]));
        let cell = |shift: f64| ((N * a / TAU + shift).rem_euclid(1.0) - 0.5) * TAU / N * q; // arc length from the cell's middle
        let (s, t) = (cell(0.0), cell(0.5));
        let edge = q - (r_top - 0.95 + 0.75 * (1.0 - (s / 1.5).powi(2)).max(0.0).sqrt());
        let hole = |x: f64, y: f64, rx: f64, ry: f64| ((x / (k * rx)).hypot(y / (k * ry)) - 1.0) * k * rx.min(ry);
        let rf = r_top - 0.95;
        let mut open = hole(s, q - rf + 0.2, 0.6, 0.55); // one eyelet to a scallop
        open = open.min(hole(t, q - rf + 1.55, 0.62, 0.85)).min(hole(s, q - rf + 3.2, 0.55, 0.7));
        for (b, e) in &rips {
            let (w, l) = (v(p[0], p[1], 0.0) - *b, *e - *b);
            let k = (w.dot(l) / l.dot(l)).clamp(0.0, 1.0);
            open = open.min((w - l * k).len() - 0.3 * (1.0 - 0.7 * k));
        }
        // raised cords round the rows of holes
        let cord = |r: f64| 0.22 * (-((q - r) / 0.3).powi(2)).exp();
        let top = g + cord(rf - 4.5);
        smax(smax(p[2] - top, edge, 0.12), -open.max(h + 0.04 - p[2]), 0.08) * 0.85
    };
    let mut ops = vec![add(Func(lace, v(-r_top, -r_top, h - 0.6), v(r_top, r_top, g + 0.4)), 0.0)];
    ops.extend(candy::sprinkles(cfg, h, r_top, 11, SEED, &[(0.0, CY, 7.4), (-0.5, -7.5, 4.0), (4.0, -9.0, 3.4), (-9.3, -3.4, 3.3), (9.5, -4.4, 1.8), (-8.4, 6.0, 3.0), (8.6, 6.2, 2.4)], 0.5));
    // crumbs
    let mut rng = Rng::new(SEED + 9);
    for (x, y, r) in [(7.3, -4.6, 0.85), (7.9, -6.9, 0.5), (-6.2, -8.6, 0.8), (-4.6, -9.9, 0.5), (-10.4, 2.6, 0.7), (10.3, 3.4, 0.55), (-0.6, -10.8, 0.6), (4.6, 9.8, 0.7), (-3.6, 10.2, 0.55)] {
        let r = cfg.pick(r, (1.2 * r).max(0.8));
        let m = rot(rng.uniform(0.0, 90.0), rng.uniform(0.0, 90.0), 0.0);
        ops.push(add(Stone::new(v(x, y, g + 0.35 * r), v(r, 0.85 * r, 0.75 * r), m, rng.integers(0, 9999) as u64, 9, 0.06), 0.08));
    }
    // the last mouse: a skull and some ribs
    let c = v(-8.7, 5.6, g + 0.75);
    let m = basis(v(-0.62, -0.78, -0.1), UP);
    let p = |x: f64, y: f64, z: f64| c + m * v(x, y, z);
    ops.extend([
        add(Ellipsoid(c, v(1.05, 0.95, 1.25), m), 0.05),
        add(Cone(p(0.0, -0.2, 0.8), p(0.0, -0.35, 2.3), 0.72, 0.42), 0.25),
        sub(Ellipsoid(p(0.0, -0.1, 2.6), v(0.24, 0.3, 0.3), m), 0.05),
    ]);
    for s in [-1.0, 1.0] {
        ops.push(sub(Sphere(p(0.82 * s, 0.25, 0.95), 0.46), 0.08));
        ops.push(add(Cone(p(0.95 * s, -0.25, 0.3), p(0.55 * s, -0.3, 1.5), 0.24, 0.24), 0.08));
        ops.push(add(Cone(p(0.17 * s, -0.5, 2.35), p(0.15 * s, -0.95, 2.45), cfg.r_feature(0.2), 0.2), 0.04));
    }
    ops.extend(bone_ops(cfg, v(8.0, 7.4, g + 0.3), v(9.9, 4.9, g + 0.35), 0.42, 0.75));
    ops.extend(bone_ops(cfg, v(7.4, 6.0, g + 0.85), v(10.2, 6.0, g + 0.4), 0.42, 0.7));
    ops
}

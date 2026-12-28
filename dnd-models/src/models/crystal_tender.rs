//! Crystal Tender (#1840), Small NPC, 25 mm base: a deep gnome woman tuning the tallest crystal of the garden. The narrow
//! end of an ear horn is in her left ear, its bell flat against the crystal; the small hammer is raised for the next
//! tap, her eyes are shut, and she has come up on the toes of one felt slipper. Her apron is made of polishing cloths
//! tucked into the belt, and a roll of graded hammers hangs across her back.
//! Base: the crystals on their rock, gravel raked in rings round them, a stool with folded cloths and a flask of polish,
//! and a blind cave cricket on a stone, listening too.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, v, UP, V3};
use crate::kits::elemental::crystal;
use crate::kits::human::grip_ops;
use crate::kits::sculpt::*;
use crate::noise::Noise2;
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Ellipsoid, Field, Func, Op, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 25.0;
const FLOOR: f64 = 0.35;
const SIDES: [f64; 2] = [-1.0, 1.0];
/// Foot of the tall crystal, and half the distance between two of its opposite faces.
const TALL: [f64; 2] = [6.7, 0.3];
const TALL_R: f64 = 2.05;
/// The cricket's stone.
const STONE: [f64; 2] = [-4.6, -7.2];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, r_top) = base_dims(DIAM);
    let mut o = vec![gravel(cfg, h, r_top)];
    let z0 = h + FLOOR;
    crystals(cfg, z0, &mut o);
    stool(cfg, z0, &mut o);
    cricket(cfg, z0, &mut o);
    tender(cfg, z0, &mut o);
    Ok(finish(cfg, DIAM, cfg.pick(0.1, 0.088), cfg.pick(0.04, 0.12), &o)?.into())
}

// ---------------------------------------------------------------- base
/// Gravel raked in rings round the crystals and round the cricket's stone, one small dome per pebble.
fn gravel(cfg: &Cfg, h: f64, r_top: f64) -> Op {
    let n = Noise2::new(1.0, 1840);
    let (pitch, cell, tall) = (cfg.pick(1.25, 1.7), cfg.pick(0.62, 1.05), cfg.pick(0.17, 0.26));
    ground(h, r_top, 1.0, move |x, y| {
        let a = (x - TALL[0]).hypot(y - TALL[1]);
        let b = (x - STONE[0]).hypot(y - STONE[1]);
        let near = if b < 3.9 { b + 0.4 } else { a };
        let seam = bump(b - 3.9, 0.35);
        let ring = 0.17 * (TAU * near / pitch).cos() * (1.0 - seam);
        let mut top: f64 = 0.0;
        let (i, j) = ((x / cell).floor(), (y / cell).floor());
        for (di, dj) in [-1.0, 0.0, 1.0].into_iter().flat_map(|a| [-1.0, 0.0, 1.0].map(|b| (a, b))) {
            let (ci, cj) = (i + di, j + dj);
            let (px, py) = (0.5 + 0.35 * n.at(ci * 3.7 + 0.3, cj * 5.1 + 0.7), 0.5 + 0.35 * n.at(ci * 4.3 + 9.4, cj * 2.9 + 5.2));
            let d = (x - (ci + px) * cell).hypot(y - (cj + py) * cell);
            top = top.max(tall * (1.0 - (d / (0.68 * cell)).powi(2)).max(0.0).sqrt());
        }
        FLOOR + ring + top - 0.08
    })
}

/// The cluster on its rock: the tall crystal she listens to and its neighbors.
fn crystals(cfg: &Cfg, z0: f64, o: &mut Vec<Op>) {
    let mut rng = Rng::new(1840);
    for (x, y, r, z) in [(6.7, 0.5, 3.3, 1.2), (5.6, 4.6, 2.9, 1.1), (7.6, -4.0, 2.4, 0.9)] {
        o.push(add(boulder(v(x, y, z0 - 0.1), v(r, r * 0.92, z), &mut rng, 22), 0.15));
    }
    let r_min = cfg.pick(0.0, 0.62);
    // foot, lean, length, apothem, turn
    for (x, y, dx, dy, len, r, turn) in [
        (TALL[0], TALL[1], 0.0, 0.0, 16.4, TALL_R, 30.0),
        (6.0, 4.3, 0.06, 0.13, 11.6, 1.5, 12.0),
        (8.3, 3.4, 0.16, 0.12, 7.6, 1.05, 40.0),
        (3.5, 5.6, -0.12, 0.2, 7.4, 1.05, 5.0),
        (7.4, -3.5, 0.08, -0.16, 7.8, 1.2, 22.0),
        (9.2, -2.4, 0.2, -0.08, 5.2, 0.85, 50.0),
        (5.7, -4.9, -0.18, -0.26, 4.4, 0.85, 8.0),
        (8.0, -6.0, 0.12, -0.3, 3.4, 0.7, 33.0),
        (4.6, 7.6, -0.1, 0.3, 4.2, 0.75, 25.0),
    ] {
        let d = v(dx, dy, 1.0).unit();
        let r: f64 = f64::max(r, r_min);
        o.push(add(crystal(v(x, y, z0 - 0.3), d, len, r, (2.1 * r / len).min(0.5), turn), 0.06));
    }
    if !cfg.fdm {
        // growth lines across the faces of the tall crystal
        for (z, deg) in [(3.1, 90.0), (3.7, 90.0), (5.4, 30.0), (8.9, 30.0), (9.4, 30.0), (6.2, 150.0), (7.0, -30.0), (4.4, -30.0), (4.9, -30.0), (10.6, -150.0), (5.8, -90.0), (6.3, -90.0)] {
            let a = f64::to_radians(deg);
            let n = v(-a.sin(), -a.cos(), 0.0);
            let t = v(-n[1], n[0], 0.0);
            let c = v(TALL[0], TALL[1], z0 + z) + n * (TALL_R + 0.05);
            o.push(sub(Cone(c - t * 1.3, c + t * 0.75, 0.14, 0.14), 0.02));
        }
    }
}

/// Stone stool behind her: folded cloths and a flask of polish.
fn stool(cfg: &Cfg, z0: f64, o: &mut Vec<Op>) {
    let l = Local::new(v(-4.3, 7.5, z0), rot(0.0, 0.0, 24.0), 1.0);
    o.push(add(l.disc([0.0, 0.0, -0.3], [0.0, 0.0, 2.2], 1.9, 1.5, 0.15), 0.1));
    o.push(add(l.cuboid([0.0, 0.0, 2.5], [2.5, 1.85, 0.5], 0.2), 0.08));
    for (k, (w, turn)) in [(1.25, -6.0), (1.15, 5.0), (1.2, -2.0)].into_iter().enumerate() {
        let k = k as f64;
        let c = Local::new(l.p(-0.95, 0.0, 3.3 + 0.62 * k), l.r * rot(0.0, 0.0, turn), 1.0);
        o.push(add(c.cuboid([0.0, 0.0, 0.0], [w, 1.3, 0.36], 0.28), 0.02));
        if !cfg.fdm {
            // the fold: open edges toward -y
            o.push(sub(c.cone([-w, -1.32, 0.02], [w, -1.32, 0.02], 0.09, 0.09), 0.04));
        }
    }
    // flask with a round belly and a stopper
    o.push(add(l.ell([1.35, 0.1, 3.85], [0.95, 0.95, 0.98]), 0.05));
    o.push(add(l.disc([1.35, 0.1, 4.5], [1.35, 0.1, 5.5], 0.45, 0.4, 0.06), 0.12));
    o.push(add(Ring(l.p(1.35, 0.1, 5.35), UP, 0.36, cfg.pick(0.2, 0.26)), 0.03));
    o.push(add(l.disc([1.35, 0.1, 5.4], [1.35, 0.1, 6.05], 0.34, 0.46, 0.1), 0.03));
}

/// A blind cave cricket as large as a cat, its feelers stretched out toward the sound.
fn cricket(cfg: &Cfg, z0: f64, o: &mut Vec<Op>) {
    let mut rng = Rng::new(77);
    o.push(add(boulder(v(STONE[0], STONE[1], z0 + 0.1), v(2.5, 2.1, 1.2), &mut rng, 24), 0.1));
    let l = Local::new(v(STONE[0] - 0.5, STONE[1] - 0.1, z0 + 1.2), rot(0.0, 0.0, 68.0), 1.12); // -y is forward: toward the crystal
    // humped back in overlapping rings, thorax, bowed head without eyes
    for (y, z, r) in [(2.0, 0.5, 0.5), (1.5, 0.78, 0.74), (0.9, 1.0, 0.94), (0.25, 1.12, 1.06), (-0.45, 1.1, 1.06)] {
        o.push(add(l.ell_r([0.0, y, z], [r * 0.9, 0.55, r], rot(-10.0, 0.0, 0.0)), cfg.pick(0.04, 0.15)));
    }
    o.push(add(l.ell_r([0.0, -1.15, 0.95], [0.86, 0.6, 0.9], rot(14.0, 0.0, 0.0)), 0.05));
    o.push(add(l.ell_r([0.0, -1.8, 0.7], [0.62, 0.55, 0.8], rot(-16.0, 0.0, 0.0)), 0.06));
    for s in SIDES {
        // jumping leg: thick thigh up along the body, thin shin down behind it
        let (hip, knee, foot) = ([s * 0.75, -0.2, 0.75], [s * 1.3, 1.75, 1.9], [s * 1.45, 2.35, -1.15]);
        o.push(add(l.cone(hip, knee, 0.58, 0.33), 0.06));
        o.push(add(l.cone(knee, foot, cfg.pick(0.29, 0.4), cfg.pick(0.28, 0.4)), 0.03));
        for (y0, y1) in [(-0.6, -0.35), (-1.2, -1.65)] {
            let r = cfg.pick(0.28, 0.4);
            o.push(add(l.vine(&[[s * 0.5, y0, 0.55], [s * 1.1, (y0 + y1) / 2.0, 0.7], [s * 1.45, y1, -0.75]], &[r]), 0.04));
        }
        // feelers: out from the brow and down to the gravel
        o.push(add(l.vine(&[[s * 0.25, -2.0, 1.2], [s * 0.5, -2.9, 1.15], [s * 0.95, -3.8, 0.3], [s * 1.35, -4.6, -1.2]], &[cfg.pick(0.3, 0.42), cfg.pick(0.28, 0.42)]), 0.04));
    }
}

// ---------------------------------------------------------------- the tender
fn tender(cfg: &Cfg, z0: f64, o: &mut Vec<Op>) {
    let at = |x: f64, y: f64, z: f64| v(x, y, z0 + z);
    // leaning to her left, toward the crystal
    let rows = [
        (2.2, 2.75, 2.45, -3.4, 1.0), (3.5, 2.6, 2.3, -3.3, 1.0), (5.0, 2.3, 2.0, -3.1, 0.9), (6.1, 1.95, 1.7, -2.9, 0.8),
        (7.5, 2.1, 1.8, -2.55, 0.65), (8.7, 1.95, 1.5, -2.2, 0.55), (9.5, 1.5, 1.25, -1.95, 0.5), (10.2, 0.95, 0.95, -1.8, 0.45),
    ];
    let shape = Profile(rows.iter().map(|&(z, a, b, x, y)| [z0 + z, a, b, x, y]).collect());
    let mut b: Vec<Op> = Vec::new();
    legs(cfg, z0, &mut b);
    let (lo, hi) = shape.bbox(1.1);
    let s = shape.clone();
    let dress = move |p: V3| {
        let (a, r, rc) = s.polar(p[0], p[1], p[2]);
        let z = p[2] - z0;
        let low = step(5.9, 2.2, z);
        let folds = low * 0.2 * (9.0 * a + 0.9 * (2.0 * a).sin()).sin();
        let gathers = 0.06 * bump(z - 6.9, 0.9) * (17.0 * a).sin();
        // the blouse is wrapped over the chest, right over left
        let wrap = 0.17 * step(-0.05, 0.05, (z - 7.6) * 0.7 + a * 1.3) * step(1.5, 1.2, a.abs()) * step(6.3, 6.6, z);
        smax((r - rc - folds - gathers - wrap) * 0.8, (2.75 - z).max(z - 10.2), 0.2)
    };
    b.push(add(Func(dress, lo, hi), 0.0));
    cloths(cfg, &shape, z0, &mut b);
    // twisted sash that holds the cloths
    let s = shape.clone();
    b.push(add(Func(move |p: V3| {
        let (a, r, rc) = s.polar(p[0], p[1], p[2]);
        let z = p[2] - z0 - 6.05;
        let twist = 0.09 * (14.0 * a + 4.0 * z).sin();
        ((r - rc - 0.12).hypot(z) - 0.52 - twist) * 0.85
    }, lo, hi), 0.03));
    let probe = Field::from_ops(&b, cfg.vox(0.16), 0.8);
    let spot = |deg: f64, z: f64| {
        let (c, d) = shape.ray(deg, z0 + z);
        on(&probe, c, d, 5.0).map(|(p, n)| Local::new(p, basis(UP, -n), 1.0)) // -y is outward
    };
    o.extend(b);
    // knot of the sash and its ends
    if let Some(l) = spot(-24.0, 6.05) {
        o.push(add(l.ell([0.0, -0.1, 0.0], [0.6, 0.45, 0.55]), 0.06));
        for (x, z) in [(-0.55, -2.0), (0.45, -2.4)] {
            o.push(add(l.vine(&[[0.0, -0.2, -0.1], [x * 0.7, -0.5, -0.9], [x, -0.3, z]], &[0.3, cfg.pick(0.34, 0.44), cfg.pick(0.36, 0.46)]), 0.05));
        }
    }
    // tuning fork in the sash
    if let Some(l) = spot(34.0, 5.6) {
        let r = cfg.pick(0.29, 0.42);
        let x = cfg.pick(0.5, 0.66);
        o.push(add(l.cone([0.0, -0.1, -1.3], [0.0, -0.3, 0.9], r, r), 0.03));
        o.push(add(l.vine(&[[-x, -0.34, 2.7], [-x, -0.34, 1.3], [0.0, -0.32, 0.8], [x, -0.34, 1.3], [x, -0.34, 2.7]], &[r]), 0.03));
        o.push(add(l.sphere([0.0, -0.1, -1.4], r * 1.4), 0.03));
    }
    tool_roll(cfg, &shape, z0, o);

    let head = Local::new(at(-1.35, 0.0, 11.75), rot(2.0, 15.0, -8.0), 1.04);
    o.push(add(Cone(at(-1.8, 0.5, 9.4), head.p(0.0, 0.5, -1.2), 0.95, 0.82), 0.2));
    // soft scarf round the neck
    let k = Local::new(at(-1.75, 0.45, 10.05), rot(-4.0, 10.0, 0.0), 1.0);
    for (r, z) in [(1.3, -0.12), (1.18, 0.38)] {
        let line: Vec<V3> = linspace(0.0, TAU, 33).map(|t| k.p(r * t.sin(), r * t.cos(), z + 0.1 * (3.0 * t).sin())).collect();
        o.push(add(Tube::new(&line, &[cfg.pick(0.38, 0.44); 33], true), 0.06));
    }
    face(cfg, &head, o);
    hair(cfg, &head, o);
    horn_arm(cfg, z0, &head, o);
    hammer_arm(cfg, z0, o);
}

/// Polishing cloths tucked into the sash, two layers all round, each with its own hem, weave and folds.
fn cloths(cfg: &Cfg, shape: &Profile, z0: f64, o: &mut Vec<Op>) {
    // angle from the front, half width, hem, how far it stands off, weave
    let all = [
        (28.0, 1.25, 2.6, 0.16, 0), (-32.0, 1.3, 2.9, 0.16, 1), (85.0, 1.35, 2.5, 0.16, 2), (-90.0, 1.3, 2.7, 0.16, 0), (142.0, 1.3, 2.8, 0.16, 1), (-145.0, 1.35, 2.5, 0.16, 2),
        (-3.0, 1.15, 3.3, 0.42, 3), (58.0, 1.05, 3.9, 0.42, 1), (-62.0, 1.1, 3.7, 0.42, 2), (115.0, 1.05, 3.5, 0.42, 3), (-118.0, 1.1, 3.9, 0.42, 0), (178.0, 1.2, 3.4, 0.42, 1_i32),
    ];
    let fdm = cfg.fdm;
    let (lo, hi) = shape.bbox(1.4);
    for (i, (deg, half, hem, off, weave)) in all.into_iter().enumerate() {
        let s = shape.clone();
        let i = i as f64;
        let a0 = f64::to_radians(deg);
        let f = move |p: V3| {
            let (a, r, rc) = s.polar(p[0], p[1], p[2]);
            let z = p[2] - z0;
            let turn = a - a0 - TAU * ((a - a0) / TAU).round();
            let low = step(6.0, 3.0, z);
            let u = turn * (rc + off) - 0.12 * low * (2.0 * z + i).sin();
            let w = half * (0.78 + 0.22 * low); // drawn together at the sash
            let wave = low * 0.16 * (2.6 * u + 1.7 * i).sin();
            let edge = (u.abs() - w).max(hem + 0.18 * (1.3 * u + i).sin() - z);
            let m = z - hem;
            let relief = if fdm {
                0.0
            } else {
                let border = 0.08 * bump(edge + 0.32, 0.14);
                border + match weave {
                    0 => 0.09 * bump((m - 0.8).abs() - 0.22, 0.13), // two woven bands
                    1 => 0.07 * bump(crate::geom::modulo(u + 0.3, 0.6) - 0.3, 0.12), // stripes
                    2 => 0.07 * bump(crate::geom::modulo(z, 0.7) - 0.35, 0.13), // cross stripes
                    _ => 0.0,
                }
            };
            smax((r - rc - off - 0.3 * low - wave + relief) * 0.8, edge.max(z - 6.1), 0.1).max(rc - 1.1 - r)
        };
        o.push(add(Func(f, lo, hi), 0.02));
    }
}

/// Leather roll across the back with five hammers, from the lowest note to the highest, and its strap over the chest.
fn tool_roll(cfg: &Cfg, shape: &Profile, z0: f64, o: &mut Vec<Op>) {
    let l = Local::new(v(-2.45, 2.55, z0 + 7.6), rot(0.0, 24.0, 0.0), 1.0); // +y is outward
    o.push(add(l.cuboid([0.0, -0.25, 0.0], [2.35, 0.5, 1.15], 0.22), 0.06));
    o.push(add(l.cuboid([0.0, 0.05, -0.25], [2.4, 0.42, cfg.pick(0.3, 0.36)], 0.12), 0.03)); // the band that holds them
    let n = cfg.choose(5, 3);
    for k in 0..n {
        let t = k as f64 / (n - 1) as f64;
        let x = 1.85 - 3.7 * t;
        let r = cfg.pick(0.27, 0.4);
        let size = lerp(0.5, cfg.pick(0.3, 0.44), t);
        let top = lerp(1.85, 1.5, t);
        o.push(add(l.cone([x, 0.38, -1.35 + 0.2 * t], [x, 0.38, top], r, r), 0.03));
        o.push(add(l.cone([x, 0.2, -1.2], [x, 0.38, -1.35 + 0.2 * t], r, r * 1.35), 0.03));
        o.push(add(l.disc([x, 0.38 - 2.0 * size, top], [x, 0.38 + 1.25 * size, top], size, size, 0.07), 0.02));
        if !cfg.fdm {
            o.push(add(l.cuboid([x, 0.52, -0.25], [r + 0.12, 0.17, 0.36], 0.1), 0.03)); // its loop
        }
    }
    // strap: over the left shoulder, down across the chest to the right hip and back
    let line: Vec<V3> = linspace(-120.0, 120.0, 33).map(|deg: f64| {
        let z = 8.05 + 1.35 * deg.to_radians().sin() - 0.25;
        let (c, d) = shape.ray(deg, z0 + z);
        let r = shape.polar(c[0] + d[0], c[1] + d[1], c[2]).2;
        c + d * (r + 0.14)
    }).collect();
    for dz in [-0.2, 0.2] {
        let p: Vec<V3> = line.iter().map(|&q| q + UP * dz).collect();
        o.push(add(Tube::new(&p, &[cfg.pick(0.26, 0.36); 33], true), 0.06));
    }
}

/// Gray leggings and felt slippers with turned-up toes; the right heel is off the ground.
fn legs(cfg: &Cfg, z0: f64, o: &mut Vec<Op>) {
    let at = |x: f64, y: f64, z: f64| v(x, y, z0 + z);
    for (hip, ankle, dir, lift) in [
        (at(-4.3, 1.1, 3.8), at(-5.0, 2.3, 1.9), v(-0.35, -1.0, 0.0), 32.0),
        (at(-2.3, 0.9, 3.8), at(-1.6, 0.0, 0.95), v(0.35, -1.0, 0.0), 0.0),
    ] {
        o.push(add(Cone(hip, ankle, 1.2, 0.8), 0.2));
        let f = Local::new(v(ankle[0], ankle[1], ankle[2] - 0.95), basis(UP, -dir) * rot(lift, 0.0, 0.0), 1.0);
        o.push(add(f.ell([0.0, -0.8, 0.6], [0.86, 1.6, 0.7]), 0.2));
        o.push(add(f.ell([0.0, 0.2, 0.55], [0.75, 0.75, 0.62]), 0.15));
        if lift == 0.0 {
            o.push(add(f.cuboid([0.0, -0.8, 0.1], [0.86, 1.6, 0.2], 0.12), 0.05)); // sole
        }
        // the turned-up tip
        let tip = Local::new(f.p(0.0, -1.9, 0.5), f.r * rot(-lift, 0.0, 0.0), 1.0);
        o.push(add(tip.vine(&[[0.0, 0.2, 0.0], [0.0, -0.5, 0.05], [0.0, -0.95, 0.5], [0.0, -0.75, 0.95]], &[0.62, 0.5, 0.36, cfg.pick(0.28, 0.42)]), 0.12));
        if lift > 0.0 {
            // the ball of the foot, flat on the gravel
            o.push(add(tip.ell([0.0, 0.25, -0.45], [0.8, 0.9, 0.5]), 0.2));
        }
        // rolled felt cuff, and the seam along the instep
        let u = (hip - ankle).unit();
        o.push(add(Ring(ankle + u * 0.35, u, 0.78, cfg.pick(0.32, 0.4)), 0.06));
        if !cfg.fdm {
            o.push(add(f.vine(&[[0.0, -0.75, 1.22], [0.0, -1.3, 1.12], [0.0, -1.85, 0.95]], &[0.16]), 0.06));
        }
    }
}

fn face(cfg: &Cfg, l: &Local, o: &mut Vec<Op>) {
    let t = |r: f64| cfg.r_feature(r * l.s) / l.s;
    o.extend([
        add(l.ell([0.0, 0.3, 0.3], [1.85, 2.05, 2.0]), 0.05),
        add(l.ell([0.0, -0.7, -0.75], [1.42, 1.35, 1.2]), 0.55),
        add(l.ell([0.0, -1.55, -1.65], [0.58, 0.5, 0.45]), 0.35),
        add(l.ell([0.0, -1.7, 0.68], [1.2, 0.35, 0.3]), 0.3),
    ]);
    for s in SIDES {
        o.push(sub(l.ell([s * 0.78, -2.15, 0.12], [0.52, 0.34, 0.42]), 0.2));
        o.push(add(l.ell([s * 1.02, -1.42, -0.68], [0.6, 0.56, 0.46]), 0.35)); // cheek
        // eye shut: the lid and the line of lashes under it
        o.push(add(l.ell([s * 0.8, -1.66, 0.08], [0.56, 0.42, 0.44]), 0.12));
        if !cfg.fdm {
            let lash = [-1.0f64, -0.5, 0.0, 0.5, 1.0].map(|u| [s * 0.8 + 0.56 * u, -2.12 + 0.3 * u * u, -0.14 + 0.26 * u * u]);
            o.push(sub(l.vine(&lash, &[0.13, 0.17, 0.17, 0.13]), 0.03));
        }
        // brows raised in high thin arcs, the left one higher
        let z = if s > 0.0 { 1.2 } else { 1.06 };
        o.push(add(l.vine(&[[s * 0.42, -1.96, z], [s * 0.85, -1.92, z + 0.2], [s * 1.35, -1.6, z - 0.12]], &[cfg.pick(0.13, 0.26), cfg.pick(0.17, 0.3), cfg.pick(0.1, 0.24)]), 0.05));
        // great pointed ear, a hollow leaf swept out and back
        let root = l.p(s * 1.55, 0.35, -0.35);
        let d = l.dir(s * 0.8, 0.42, 0.62);
        let m = basis(d, l.dir(s * 0.35, -1.0, 0.1)); // width, thickness, length
        let e = Local::new(root, m, l.s);
        o.push(add(e.ell([0.0, 0.0, 1.35], [0.92, cfg.pick(0.42, 0.6), 1.6]), 0.15));
        o.push(add(e.cone([0.0, 0.0, 1.9], [0.0, 0.0, 3.5], 0.55, t(0.34)), 0.3));
        if !cfg.fdm {
            o.push(sub(e.ell([0.0, 0.48, 1.45], [0.5, 0.36, 1.15]), 0.1));
        }
        o.push(add(l.sphere([s * 1.85, 0.15, -0.8], 0.36), 0.12));
        o.push(sub(l.cone([s * 2.05, -0.15, 0.15], [s * 2.9, 0.62, 1.4], cfg.pick(0.36, 0.3), 0.14), 0.08));
    }
    // long nose
    o.push(add(l.cone([0.0, -1.95, 0.3], [0.0, -2.65, -0.45], 0.25, 0.38), 0.14));
    o.push(add(l.sphere([0.0, -2.68, -0.55], 0.4), 0.1));
    for s in SIDES {
        o.push(add(l.sphere([s * 0.32, -2.28, -0.55], 0.24), 0.1));
    }
    // a small smile
    o.push(sub(l.vine(&[[-0.78, -1.75, -1.0], [-0.3, -2.02, -1.2], [0.3, -2.02, -1.2], [0.78, -1.75, -1.0]], &[0.1, 0.16, 0.16, 0.1]), 0.05));
    o.push(add(l.vine(&[[-0.45, -1.92, -1.42], [0.0, -2.02, -1.48], [0.45, -1.92, -1.42]], &[0.12, 0.2, 0.12]), 0.08));
}

/// Hair combed back in strands and wound in a knot on the crown, a crystal pin through it.
fn hair(cfg: &Cfg, l: &Local, o: &mut Vec<Op>) {
    let k = *l;
    let fdm = cfg.fdm;
    let cap = move |p: V3| {
        let q = k.local(p) - v(0.0, 0.35, 0.35);
        let r = v(q[0] / 2.1, q[1] / 2.28, q[2] / 2.22);
        let n = r.len();
        // strands run from the hairline to the knot, behind the crown
        let c = q - v(0.0, 0.9, 1.9);
        let a = c[0].atan2(-(c[1] * 0.91 - c[2] * 0.42));
        let strand = if fdm { 0.06 * (11.0 * a).sin() } else { 0.085 * (24.0 * a + 0.8 * (5.0 * a).sin()).sin() };
        let strand = strand * step(0.25, 1.1, c.len()) * step(0.3, 1.3, c[0].hypot(c[1] * 0.91 - c[2] * 0.42));
        let edge = 0.85 - 0.72 * q[1] - 0.25 * (1.0 - (q[0] / 0.7).powi(2)).max(0.0); // a peak over the brow
        smax((n - 1.0) * 2.0 - strand, (edge - q[2]).min(q[2] + 1.9 - 9.0 * step(1.0, 0.5, q[1])) * 0.8, 0.15) * k.s
    };
    let e = V3::splat(3.1 * l.s);
    o.push(add(Func(cap, l.c - e, l.c + e), 0.03));
    // the knot: one thick coil
    let b = Local::new(l.p(0.0, 1.35, 2.75), l.r * rot(-34.0, 0.0, 0.0), l.s);
    o.push(add(b.ell([0.0, 0.0, 0.1], [0.95, 0.95, 0.85]), 0.1));
    for dt in [-0.2, 0.2] {
        let coil: Vec<[f64; 3]> = linspace(0.0, 2.3 * TAU, 34).map(|a| {
            let t = a / (2.3 * TAU);
            let r = lerp(1.05, 0.2, t * t) + if fdm { 0.0 } else { dt * 0.6 };
            [r * a.cos(), r * a.sin(), -0.3 + 1.25 * t + if fdm { 0.0 } else { dt }]
        }).collect();
        o.push(add(b.vine(&coil, &[cfg.pick(0.3, 0.42)]), 0.03));
    }
    // the pin: a rod with a crystal on its end
    let r = cfg.pick(0.3, 0.42);
    let (p, q) = (b.p(1.7, -0.15, 0.1), b.p(-1.5, 0.2, 0.75));
    o.push(add(Cone(p, q, r, r), 0.03));
    o.push(add(crystal(q, (q - p).unit() + v(0.0, 0.0, 0.2), 1.75, cfg.pick(0.42, 0.5), 0.5, 15.0), 0.04));
    // locks that have come loose at the temples
    for s in SIDES {
        o.push(add(l.vine(&[[s * 1.5, -0.95, 1.15], [s * 1.8, -1.0, 0.4], [s * 1.62, -1.12, -0.35], [s * 1.75, -1.0, -1.0]], &[0.34, 0.34, 0.31, cfg.pick(0.29, 0.42)]), 0.06));
    }
}

/// Wide sleeve pushed up to the elbow, the bare forearm under a wrapped wrist.
fn arm(cfg: &Cfg, sh: V3, e: V3, w: V3, o: &mut Vec<Op>) {
    let (u, f) = ((e - sh).unit(), (w - e).unit());
    let c = sh + (e - sh) * 0.78;
    o.push(add(Union(vec![Box::new(Sphere(sh, 1.05)), Box::new(Cone(sh, c, 1.02, 1.2))], 0.3), 0.3));
    o.push(sub(Ring(sh + (e - sh) * 0.42, (u + f * 0.35).unit(), 1.16, 0.15), 0.15));
    o.push(add(Ring(c + u * 0.1, u, 0.92, cfg.pick(0.36, 0.42)), 0.04));
    o.push(add(Cone(c, e, 0.76, 0.72), 0.08));
    o.push(add(Union(vec![Box::new(Cone(e, w, 0.72, 0.48)), Box::new(Ellipsoid(e + (w - e) * 0.32, v(0.78, 0.78, 1.05), basis(f, UP)))], 0.3), 0.15));
    for t in linspace(0.62, 0.92, cfg.choose(3, 2)) {
        o.push(add(Ring(e + (w - e) * t, (f + u * 0.15).unit(), 0.36, cfg.pick(0.25, 0.34)), 0.04));
    }
}

/// Left arm: the ear horn, from her ear to the face of the tall crystal.
fn horn_arm(cfg: &Cfg, z0: f64, head: &Local, o: &mut Vec<Op>) {
    let ear = head.p(1.95, -0.35, -0.15);
    let bell = v(TALL[0] - TALL_R + 0.12, TALL[1] - 0.15, z0 + 11.0);
    let axis = (bell - ear).unit();
    let len = (bell - ear).len();
    // flared tube with two raised bands and a rolled rim
    let n = 24;
    let p: Vec<V3> = linspace(0.0, 1.0, n).map(|t| ear + axis * (len * t)).collect();
    let r: Vec<f64> = linspace(0.0, 1.0, n).map(|t| cfg.pick(0.34, 0.45) + 0.2 * t + 0.62 * t.powi(5)).collect();
    for i in 1..n {
        o.push(add(disc(p[i - 1] - axis * 0.03, p[i] + axis * 0.03, r[i - 1], r[i], 0.02), 0.0));
    }
    for (t, r) in [(0.03, 0.42), (0.6, 0.55), (0.7, 0.62)] {
        o.push(add(Ring(ear + axis * (len * t), axis, r, cfg.pick(0.18, 0.24)), 0.03));
    }
    o.push(add(Ring(bell - axis * 0.25, axis, 1.02, cfg.pick(0.25, 0.32)), 0.04));
    // the hand closes round the tube from below and in front
    let hand = ear + axis * (len * 0.33);
    let out = v(0.1, -1.0, -0.35).perp(axis);
    let sh = v(-0.35, 0.5, z0 + 8.75);
    let rh = cfg.pick(0.38, 0.5);
    let back = hand + out * (rh + 0.35);
    let (e, w) = two_bone(sh, back + v(0.1, -0.1, -0.95), 2.7, 2.7, v(1.0, -0.9, -1.0));
    arm(cfg, sh, e, w, o);
    o.push(add(Cone(w, back, 0.48, 0.5), 0.12));
    o.extend(grip_ops(cfg, hand, axis, out, rh, cfg.pick(1.0, 0.84), -1.0, 215.0, true));
}

/// Right arm: out and up, the tuning hammer cocked for the next tap.
fn hammer_arm(cfg: &Cfg, z0: f64, o: &mut Vec<Op>) {
    let hand = v(-7.5, -2.3, z0 + 11.4);
    let sh = v(-4.05, 0.65, z0 + 8.75);
    let axis = v(-0.38, -0.12, 0.92).unit();
    let toward = v(1.0, 0.15, 0.0).perp(axis); // the way the hammer will swing
    let (e, w) = two_bone(sh, hand + v(0.1, 0.75, -0.75), 2.9, 2.9, v(-0.9, 0.5, -1.0));
    arm(cfg, sh, e, w, o);
    let out = v(-0.25, 1.0, 0.0).perp(axis);
    let rh = cfg.pick(0.3, 0.44);
    o.push(add(Cone(w, hand + out * (rh + 0.3), 0.48, 0.5), 0.12));
    o.extend(grip_ops(cfg, hand, axis, out, rh, cfg.pick(1.0, 0.84), 1.0, 230.0, true));
    let (butt, top) = (hand - axis * 1.7, hand + axis * 3.9);
    o.push(add(Cone(butt, top, rh, rh * 0.95), 0.03));
    o.push(add(Ellipsoid(butt, v(rh + 0.16, rh + 0.16, 0.42), basis(axis, UP)), 0.04));
    // head: a crystal for the face, a round felt pad behind
    let m = basis(toward, axis);
    let l = Local::new(top - axis * 0.2, m, 1.0); // z toward the swing
    o.push(add(l.disc([0.0, 0.0, -0.85], [0.0, 0.0, 0.9], 0.62, 0.62, 0.1), 0.03));
    for z in [-0.7, 0.75] {
        o.push(add(Ring(l.p(0.0, 0.0, z), toward, 0.55, cfg.pick(0.2, 0.26)), 0.03));
    }
    o.push(add(crystal(l.p(0.0, 0.0, 0.5), toward, 1.75, cfg.pick(0.5, 0.56), 0.35, 0.0), 0.03));
    o.push(add(l.ell([0.0, 0.0, -1.2], [0.72, 0.72, 0.58]), 0.05));
    if !cfg.fdm {
        for k in 0..6 {
            let a = k as f64 * PI / 3.0;
            let (x, y) = (a.cos(), a.sin());
            o.push(sub(l.vine(&[[0.74 * x, 0.74 * y, -1.05], [0.6 * x, 0.6 * y, -1.6], [0.1 * x, 0.1 * y, -1.82]], &[0.08]), 0.05)); // stitches of the pad
        }
    }
    o.push(add(l.cone([0.0, 0.3, 0.0], [0.0, 0.85, 0.0], rh + 0.08, rh), 0.05)); // end of the haft through the head
}

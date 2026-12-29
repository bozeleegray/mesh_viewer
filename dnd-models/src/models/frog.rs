//! Frog (#1092), Tiny beast on a 25 mm base: the frog prince on a princess's cushion. She has kissed him between the eyes, seen
//! that nothing happened and run, out of one of her slippers; he still sits there with his eyes shut and his lips pursed,
//! ready for the next try. The frog is shown well over life size next to the slipper.
use crate::bases::{base_dims, heightfield, Style};
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::limbs::{limb, FlatCone};
use crate::kits::monster::frog::{along, spindle};
use crate::kits::place::{finish, Disc, Local};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Displace, Ellipsoid, Field, Func, Op, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
const SEED: u64 = 10926;
/// Cushion: half width, height of the seam, how far it swells above and below the seam.
const HALF: f64 = 6.2;
const SEAM: f64 = 1.7;
const SWELL: f64 = 2.3;
const SAG: f64 = 2.6;

/// Point with z above the base top.
fn above(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, z + base_dims(DIAM).1)
}

/// The cushion's frame, its origin on the ground.
fn cushion_frame() -> Local {
    Local::new(above(0.0, 1.0, 0.0), rot(0.0, 0.0, 7.0), 1.0)
}

/// 1 on the seam, less inside: a square with round corners.
fn square(x: f64, y: f64) -> f64 {
    ((x / HALF).powi(4) + (y / HALF).powi(4)).powf(0.25)
}

/// The point of the cushion's upper side over (x, y), `lift` above it.
fn on_cushion(x: f64, y: f64, lift: f64) -> V3 {
    let q = cushion_frame().local(above(x, y, 0.0));
    let m = square(q[0], q[1]).min(1.0);
    above(x, y, SEAM + SWELL * (1.0 - m.powf(2.2)).powf(1.0 / 2.2) + lift)
}

/// The same point with the direction that leaves the cushion there.
fn cushion_up(x: f64, y: f64) -> V3 {
    let p = |dx: f64, dy: f64| on_cushion(x + dx, y + dy, 0.0);
    (p(0.2, 0.0) - p(-0.2, 0.0)).cross(p(0.0, 0.2) - p(0.0, -0.2)).unit()
}

// ------------------------------------------------------------------ what the princess left behind
fn cushion(cfg: &Cfg, f: &mut Field) {
    let l = cushion_frame();
    let pillow = move |p: V3| {
        let q = l.local(p);
        let (z, c) = (q[2] - SEAM, if q[2] > SEAM { SWELL } else { SAG });
        let g = (square(q[0], q[1]).powf(2.2) + (z / c).abs().powf(2.2)).powf(1.0 / 2.2);
        let slope = v(q[0] / (HALF * HALF), q[1] / (HALF * HALF), z / (c * c)).len();
        if g < 0.05 { -1.0 } else { (0.8 * g * (g - 1.0) / (slope + 1e-9)).max(-1.0) }
    };
    let e = V3::splat(HALF * 1.6);
    f.add(Func(pillow, l.c - e, l.c + e), 0.1);
    // drawn-out corners, each with a tassel that hangs to the ground
    let mut ops = Vec::new();
    let r = cfg.pick(0.34, 0.5);
    for (sx, sy) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
        let at = |d: f64, z: f64| l.p(sx * d, sy * d, z);
        ops.push(add(Cone(at(4.7, SEAM), at(5.75, 1.5), 1.05, 0.55), 0.5));
        ops.push(add(Sphere(at(6.0, 1.4), 0.68), 0.08));
        ops.push(add(Cone(at(6.2, 1.15), at(6.85, 0.45), 0.6, 0.85), 0.05));
        for i in 0..cfg.choose(9, 0) {
            // threads of the tassel
            let a = TAU * f64::from(i) / 9.0;
            let m = basis(at(6.85, 0.45) - at(6.2, 1.15), UP);
            let off = m.0[0] * a.cos() + m.0[1] * a.sin();
            ops.push(sub(Cone(at(6.3, 1.04) + off * 0.68, at(6.95, 0.34) + off * 0.96, 0.08, 0.13), 0.04));
        }
    }
    // piping along the seam
    let seam: Vec<V3> = linspace(0.0, TAU, 97)
        .map(|a| {
            let (x, y) = (HALF * a.cos(), HALF * a.sin());
            let m = square(x, y);
            l.p(x / m, y / m, SEAM)
        })
        .collect();
    ops.push(add(Tube::new(&seam, &vec![r; seam.len()], true), 0.08));
    f.apply_ops(&ops);
    // creases that run from the corners towards the weight in the middle
    let mut creases = Vec::new();
    for k in 0..4 {
        for (turn, from, to) in [(-15.0, 0.62, 0.86), (0.0, 0.55, 0.92), (15.0, 0.6, 0.84)] {
            let a = (45.0 + 90.0 * f64::from(k) + turn as f64).to_radians();
            let line: Vec<V3> = linspace(from, to, 7)
                .map(|t| {
                    let q = l.p(1.19 * HALF * t * a.cos(), 1.19 * HALF * t * a.sin(), 0.0);
                    on_cushion(q[0], q[1], 0.05)
                })
                .collect();
            let w = cfg.pick(0.2, 0.32);
            creases.push(sub(Tube::new(&line, &[0.5 * w, 0.8 * w, w, w, w, 0.8 * w, 0.5 * w], true), 0.2));
        }
    }
    f.apply_ops(&creases);
}

/// Her slipper, dropped on the run: pointed toe, low heel, a bow.
fn slipper(cfg: &Cfg) -> Vec<Op> {
    let l = Local::new(above(3.7, -8.6, 0.25), rot(0.0, 0.0, 84.0), 1.0);
    let mut ops = vec![
        add(l.ell([0.0, -1.25, 0.65], [0.98, 1.55, 0.72]), 0.0),
        add(l.cone([0.0, -0.4, 0.75], [0.0, 1.4, 1.35], 0.8, 0.75), 0.3),
        add(l.ell([0.0, 1.5, 1.65], [0.86, 0.9, 1.0]), 0.3),
        sub(l.ell([0.0, 0.75, 2.5], [cfg.pick(0.5, 0.36), 1.5, 1.0]), 0.08),
        add(l.cone([0.0, 1.75, 1.2], [0.0, 1.85, -0.3], 0.56, cfg.pick(0.42, 0.52)), 0.12),
    ];
    for s in [-1.0, 1.0] {
        ops.push(add(l.ell_r([s * 0.48, -1.25, 1.42], [0.5, 0.32, 0.36], rot(0.0, -s * 18.0, 0.0)), 0.05));
    }
    ops.push(add(l.sphere([0.0, -1.3, 1.45], 0.3), 0.04));
    ops
}

/// The golden ball he fetched out of the well, with a fly on it that he does not see.
fn ball(cfg: &Cfg) -> Vec<Op> {
    let (c, r) = (above(-2.9, -9.0, 1.75), 1.65);
    let axis = v(0.35, 0.2, 1.0).unit();
    let mut ops = vec![add(Sphere(c, r), 0.05)];
    for t in [-0.45, 0.45] {
        ops.push(sub(Ring(c + axis * t, axis, (r * r - t * t).sqrt() + 0.03, cfg.pick(0.13, 0.2)), 0.04));
    }
    // the fly, looking at the frog
    let up = v(0.1, 0.25, 1.0).unit();
    let m = basis(up, v(-0.4, -1.0, 0.0)); // y: to its tail
    let at = |x: f64, y: f64, z: f64| c + up * r + m * v(x, y, z);
    ops.push(add(Ellipsoid(at(0.0, 0.15, 0.25), v(0.45, 0.75, 0.42), m), 0.06));
    ops.push(add(Sphere(at(0.0, -0.65, 0.3), 0.42), 0.04));
    for s in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(at(s * 0.5, 0.65, 0.42), v(0.36, 0.85, cfg.pick(0.3, 0.4)), m * rot(0.0, s * 14.0, s * -24.0)), 0.03));
    }
    ops
}

/// The rose she had brought, behind the cushion.
fn rose(cfg: &Cfg) -> Vec<Op> {
    let r = cfg.pick(0.42, 0.52);
    let c = above(2.6, 9.6, 1.0);
    let stem = [above(-4.2, 9.0, 0.4), above(-1.4, 9.9, 0.55), above(1.0, 9.9, 0.7), c];
    let mut ops = vec![add(limb(&stem, &[r, r, r, r + 0.1], 5), 0.1), add(Ellipsoid(c, V3::splat(1.1), M3::ID), 0.1)];
    let out = v(0.75, 0.0, 0.66).unit(); // the way the flower opens
    let m = basis(out, UP);
    let turns = cfg.pick(1.9, 1.2);
    let curl: Vec<V3> = linspace(0.0, 1.0, 40)
        .map(|t| {
            let (a, tilt) = (TAU * turns * t, 0.12 + 1.25 * t);
            c + (m * v(a.cos() * tilt.sin(), a.sin() * tilt.sin(), tilt.cos())) * 1.12
        })
        .collect();
    ops.push(sub(Tube::new(&curl, &vec![cfg.pick(0.13, 0.2); 40], true), 0.05)); // edge of the rolled petals
    for (a, b) in [(stem[1], above(-2.3, 8.3, 0.45)), (stem[1], above(-0.7, 11.0, 0.35))] {
        ops.push(add(FlatCone::new(a, a.lerp(b, 0.65), 0.75, 0.6, cfg.pick(0.6, 1.0), (b - a).cross(UP).unit()), 0.08));
        ops.push(add(Cone(a.lerp(b, 0.5), b, 0.5, 0.3), 0.1));
    }
    ops
}

/// Flagstones of the palace terrace.
fn terrace(cfg: &Cfg, f: &mut Field) {
    let (_, h, r_top) = base_dims(DIAM);
    let stones = heightfield(Style::Flagstone, SEED);
    let slab = move |p: V3| {
        let r = p[0].hypot(p[1]);
        let t = (0.25 + stones(p[0], p[1])) * ((r_top - 0.2 - r) / 0.9).clamp(0.0, 1.0);
        (0.8 * (p[2] - h - t)).max(r - r_top - 1.0)
    };
    f.add(Func(slab, above(-r_top - 1.0, -r_top - 1.0, -0.7), above(r_top + 1.0, r_top + 1.0, 1.6)), 0.0);
    let mut ops = slipper(cfg);
    ops.extend(ball(cfg));
    ops.extend(rose(cfg));
    f.apply_ops(&ops);
}

// ------------------------------------------------------------------ the frog
/// Toes from `root` along the cushion: (turn from straight ahead towards the outer side in degrees, length).
fn toes(cfg: &Cfg, ops: &mut Vec<Op>, root: V3, s: f64, fan: &[(f64, f64)], pad: f64) {
    let r = cfg.pick(0.32, 0.5);
    for &(deg, len) in fan {
        let a = deg.to_radians();
        let at = |t: f64, lift: f64| on_cushion(root[0] + s * a.sin() * len * t, root[1] - a.cos() * len * t, lift);
        let (knuckle, tip) = (at(0.5, 0.4), at(1.0, 0.2));
        ops.push(add(Cone(root, knuckle, 0.45, r + 0.05), 0.15));
        ops.push(add(Cone(knuckle, tip, r + 0.05, r), 0.06));
        ops.push(add(Ellipsoid(tip, v(pad, pad, pad * 0.75), basis(cushion_up(tip[0], tip[1]), tip - root)), 0.06));
    }
}

/// Thigh and shank folded against the flank, the long foot forward on the cushion.
fn hind_leg(cfg: &Cfg, ops: &mut Vec<Op>, s: f64) {
    let (hip, knee) = (above(s * 2.1, 4.2, 5.5), above(s * 4.7, 1.3, 6.1));
    let ankle = on_cushion(s * 3.9, 4.5, 0.5);
    let ball = on_cushion(s * 4.4, 1.7, 0.42);
    ops.push(add(Cone(hip, knee, 1.6, 0.85), 0.7));
    ops.push(add(spindle(hip, knee, 0.42, 1.45, 1.35, 0.42, v(s * 0.15, 0.0, 0.0)), 0.6));
    ops.push(add(Cone(knee, ankle, 0.85, 0.55), 0.3));
    ops.push(add(spindle(knee, ankle, 0.35, 0.95, 0.85, 0.32, v(s * 0.15, 0.0, 0.0)), 0.3));
    ops.push(add(Cone(ankle, ball, 0.58, 0.52), 0.25));
    // webbing, pressed on the cushion
    let web = on_cushion(s * 4.75, 0.55, 0.08);
    let m = basis(cushion_up(web[0], web[1]), v(s * 0.3, -1.0, 0.0));
    ops.push(add(Ellipsoid(web, v(1.35, 1.35, cfg.pick(0.32, 0.5)), m), 0.15));
    toes(cfg, ops, ball, s, &[(-30.0, 1.7), (-8.0, 2.4), (14.0, 2.9), (38.0, 2.0)], cfg.pick(0.4, 0.55));
}

fn front_leg(cfg: &Cfg, ops: &mut Vec<Op>, s: f64) {
    let (shoulder, elbow) = (above(s * 2.4, -0.3, 7.1), above(s * 3.4, -0.5, 5.5));
    let palm = on_cushion(s * 2.5, -2.6, 0.38);
    ops.push(add(Cone(shoulder, elbow, 1.05, 0.72), 0.5));
    ops.push(add(Cone(elbow, palm, 0.74, 0.5), 0.3));
    ops.push(add(spindle(elbow, palm, 0.32, 0.82, 0.76, 0.3, v(0.0, 0.0, 0.0)), 0.3));
    ops.push(add(Ellipsoid(palm, v(0.72, 0.72, 0.45), M3::ID), 0.2));
    toes(cfg, ops, palm, s, &[(-52.0, 1.3), (-16.0, 1.7), (18.0, 1.8), (54.0, 1.5)], cfg.pick(0.42, 0.56));
}

/// Trunk, head and legs, eyes shut and lips pursed.
fn frog(cfg: &Cfg, f: &mut Field) {
    let (n1, n2) = (Noise3::new(1.5, SEED + 1), Noise3::new(0.55, SEED + 2));
    let a = cfg.pick(0.03, 0.0);
    let skin = move |p: V3| 0.06 * n1.at(p) + a * n2.at(p);
    let mut ops = vec![
        add(Displace(Ellipsoid(above(0.0, 2.0, 6.4), v(3.3, 4.2, 2.5), rot(-34.0, 0.0, 0.0)), skin, 0.12), 0.15),
        add(Ellipsoid(above(0.0, 4.0, 5.0), v(3.0, 2.3, 1.9), M3::ID), 0.8), // rump
        add(Ellipsoid(above(0.0, 0.3, 5.7), v(2.9, 2.4, 2.6), M3::ID), 0.8), // belly, resting on the cushion
        add(Ellipsoid(above(0.0, -2.4, 9.3), v(3.35, 3.0, 1.6), rot(-8.0, 0.0, 0.0)), 0.8), // head
        add(Ellipsoid(above(0.0, -4.3, 9.35), v(2.2, 1.55, 1.2), rot(-8.0, 0.0, 0.0)), 0.6), // snout
        add(Ellipsoid(above(0.0, -2.0, 8.2), v(2.9, 2.5, 1.25), M3::ID), 0.6), // jaw
        add(Ellipsoid(above(0.0, -2.1, 7.3), v(2.3, 1.8, 1.4), M3::ID), 0.5), // throat, full of breath
    ];
    for s in [-1.0, 1.0] {
        hind_leg(cfg, &mut ops, s);
        front_leg(cfg, &mut ops, s);
        ops.push(add(Ellipsoid(above(s * 1.95, -2.7, 10.35), v(1.4, 1.6, 0.9), M3::ID), 0.4));
        ops.push(add(Sphere(above(s * 2.1, -2.9, 11.05), 1.28), 0.12)); // the eye under its lid
    }
    f.apply_ops(&ops);

    // the mouth: a line from cheek to cheek, its corners drawn up
    let within = above(0.0, -1.6, 9.0);
    let line: Vec<V3> = linspace(-1.0, 1.0, 41)
        .filter_map(|t| {
            let a = 1.75 * t;
            f.surface_point(within, v(a.sin(), -a.cos(), 0.02 + 0.12 * t.powi(4)), 7.0)
        })
        .collect();
    let mut ops = Vec::new();
    if line.len() > 1 {
        ops.push(sub(Tube::new(&line, &vec![cfg.pick(0.17, 0.27); line.len()], true), 0.08));
    }
    // folds on both sides of the back
    for s in [-1.0, 1.0] {
        let ridge: Vec<V3> = [(1.95, 0.3), (2.1, 1.6), (1.95, 3.0), (1.5, 4.4)]
            .iter()
            .filter_map(|&(x, y)| f.surface_point(above(s * x, y, 5.6), UP, 6.0))
            .collect();
        if ridge.len() > 1 {
            ops.push(add(limb(&ridge, &[0.36, 0.42, 0.4, 0.3], 5), 0.25));
        }
    }
    // lips, pursed so far that they stand clear of the snout
    if let Some(p) = f.surface_point(within, v(0.0, -1.0, 0.02), 7.0) {
        ops.push(add(Ellipsoid(p + v(0.0, 0.15, 0.0), v(0.95, 0.6, 0.8), M3::ID), 0.3));
        for (z, w) in [(0.34, 0.68), (-0.34, 0.74)] {
            ops.push(add(Ellipsoid(p + v(0.0, -0.42, z), v(w, 0.5, 0.42), M3::ID), 0.05));
        }
    }
    for s in [-1.0, 1.0] {
        // the shut lids meet in a line that sags in the middle
        let c = above(s * 2.1, -2.9, 11.05);
        let ahead = v(s * 0.72, -0.7, 0.0).unit();
        let side = UP.cross(ahead);
        let slit: Vec<V3> = linspace(-1.05, 1.05, 15)
            .map(|a: f64| c + (ahead * a.cos() + side * a.sin() + UP * (0.38 - 0.62 * a.cos())).unit() * 1.3)
            .collect();
        ops.push(sub(Tube::new(&slit, &vec![cfg.pick(0.16, 0.26); 15], true), 0.05));
        if let Some(p) = f.surface_point(above(0.0, -4.2, 9.4), v(s * 0.5, -0.75, 0.8), 4.0) {
            ops.push(sub(Sphere(p, cfg.pick(0.2, 0.28)), 0.06)); // nostril
        }
    }
    f.apply_ops(&ops);

    // warts on the back and thighs
    let mut rng = Rng::new(SEED + 3);
    let mut warts = Vec::new();
    for _ in 0..cfg.choose(60, 16) {
        let (x, y) = (rng.uniform(-3.6, 3.6), rng.uniform(1.2, 5.6));
        let r = rng.uniform(0.2, 0.42).max(cfg.pick(0.2, 0.36));
        if let Some(p) = f.surface_point(above(x * 0.8, y, 5.4), v(x * 0.12, 0.0, 1.0), 6.0) {
            let n = f.normal(p);
            warts.push(add(Ellipsoid(p, v(r, r, r * 0.6), along(n)), 0.12));
        }
    }
    f.apply_ops(&warts);
}

/// The print of the princess's lips between his eyes, in relief.
fn kiss(cfg: &Cfg, f: &mut Field) {
    let Some(c) = f.surface_point(above(0.0, -4.2, 9.2), v(0.0, -0.05, 1.0), 4.0) else { return };
    let n = f.normal(c);
    let m = basis(n, v(0.0, 1.0, 0.0)); // x across his face, y towards the crown
    let m = m * rot(0.0, 0.0, -9.0); // she was in a hurry
    let (t, k) = (cfg.pick(0.24, 0.34), cfg.pick(1.0, 1.15));
    let mut ops = Vec::new();
    for s in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(c + m * v(s * 0.42 * k, 0.4 * k, 0.0), v(0.58 * k, 0.27 * k, t), m * rot(0.0, 0.0, -s * 20.0)), 0.04));
        ops.push(add(Ellipsoid(c + m * v(s * 0.3 * k, -0.4 * k, 0.0), v(0.58 * k, 0.29 * k, t), m * rot(0.0, 0.0, s * 16.0)), 0.04));
    }
    f.apply_ops(&ops);
}

/// His crown, a size too large and slipping back.
fn crown(cfg: &Cfg, f: &mut Field) -> f64 {
    let l = Local::new(above(0.25, -0.75, 10.75), rot(-14.0, 9.0, 12.0), 1.12);
    let mut ops = vec![
        add(l.disc([0.0, 0.0, -1.5], [0.0, 0.0, 1.0], 1.6, 1.85, 0.08), 0.08),
        sub(Disc::new(l.p(0.0, 0.0, 0.3), l.p(0.0, 0.0, 1.8), 1.2, 1.35), 0.05),
        add(l.ell([0.0, 0.0, 0.3], [1.15, 1.15, 0.95]), 0.1), // velvet cap
    ];
    let mut top = f64::NEG_INFINITY;
    let r = cfg.pick(0.34, 0.45);
    let n = cfg.choose(7, 6);
    for i in 0..n {
        let a = TAU * (f64::from(i) + 0.25) / f64::from(n);
        let at = |r: f64, z: f64| l.p(r * a.cos(), r * a.sin(), z);
        ops.push(add(Cone(at(1.55, 0.7), at(1.95, 2.0), 0.52, r), 0.06));
        ops.push(add(Sphere(at(2.0, 2.2), cfg.pick(0.42, 0.52)), 0.04));
        top = top.max(at(2.0, 2.2)[2] + 0.45);
        let gem = cfg.pick(0.3, 0.4);
        ops.push(add(Ellipsoid(at(1.78, 0.25), v(gem, gem * 1.3, gem), basis(UP, l.dir(a.cos(), a.sin(), 0.0))), 0.03));
    }
    if !cfg.fdm {
        for (z, r) in [(-0.35, 1.72), (0.85, 1.84)] {
            ops.push(add(Ring(l.p(0.0, 0.0, z), l.dir(0.0, 0.0, 1.0), r * l.s, 0.17), 0.04));
        }
    }
    f.apply_ops(&ops);
    top
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (r, h, _) = base_dims(DIAM);
    let mut f = Field::new(above(-r, -r, -0.7), above(r, r, 15.6), cfg.vox(0.09));
    terrace(cfg, &mut f);
    cushion(cfg, &mut f);
    frog(cfg, &mut f);
    kiss(cfg, &mut f);
    let top = crown(cfg, &mut f) - h;
    figure(finish(cfg, f, DIAM)?, &[("top", top)])
}

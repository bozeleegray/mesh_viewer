//! Crab (#1093), Tiny beast on a 25 mm base: a ghost crab on the skull of a drowned pirate, which it has made its castle. It
//! threatens all comers with the pirate's dagger in one claw and holds up a gold coin in the other; under its nose a
//! smaller crab makes off with another coin. The crabs are shown well over life size so that their legs print.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::arthro::{chela, jointed_plated, Shell};
use crate::kits::bones::plain_skull;
use crate::kits::limbs::{limb, FlatCone};
use crate::kits::place::{finish, Disc, Local};
use crate::noise::Noise2;
use crate::rng::Rng;
use crate::sdf::{add, rod, sub, Cone, Ellipsoid, Field, Func, Op, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 25.0;
const SEED: u64 = 10931;
/// Size of the skull against that of the kit.
const SKULL: f64 = 2.2;

/// Point with z above the base top.
fn above(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, z + base_dims(DIAM).1)
}

/// The skull's frame: it looks along local -y, its upper teeth in the sand.
fn skull_frame() -> Local {
    Local::new(above(0.0, 1.5, 4.6), rot(-6.0, 0.0, -8.0), SKULL)
}

/// The crab's frame, the front of the shell a little raised.
fn shell_frame() -> Local {
    Local::new(above(0.0, 1.2, 11.2), rot(-10.0, 0.0, 0.0), 1.0)
}

/// Coin of radius r round c, 2t thick, with a sunken ring and a boss on both faces.
fn coin(cfg: &Cfg, c: V3, axis: V3, r: f64, t: f64) -> Vec<Op> {
    let n = axis.unit();
    let mut ops = vec![add(Disc::new(c - n * t, c + n * t, r, r), 0.04)];
    for s in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(c + n * s * t, v(r * 0.38, r * 0.38, 0.22), basis(n, v(0.3, 1.0, 0.2))), 0.05));
        if !cfg.fdm {
            ops.push(sub(Ring(c + n * s * (t + 0.03), n, r * 0.7, 0.13), 0.03));
        }
    }
    ops
}

// ------------------------------------------------------------------ the pirate
fn pirate(cfg: &Cfg, f: &mut Field) {
    let l = skull_frame();
    let mut ops = plain_skull(cfg, l.c, l.r, l.s, None);
    ops.push(add(Ellipsoid(above(0.0, 2.2, 0.2), v(4.0, 4.4, 1.3), M3::ID), 0.4)); // sand under the braincase
    // the patch over the left eye; the socket behind it is filled
    ops.push(add(l.sphere([0.72, -1.95, -0.3], 0.66), 0.05));
    ops.push(add(l.ell_r([0.76, -2.2, -0.28], [0.86, 0.36, 0.8], rot(0.0, 0.0, 14.0)), 0.05));
    f.apply_ops(&ops);
    // its strap: across the right brow, round the head and back under the left ear
    let e = v(0.72, -2.15, -0.3).unit();
    let t = v(-0.9, -0.1, 0.45).perp(e);
    let ring: Vec<V3> = linspace(0.0, TAU, 73)
        .filter_map(|a| f.surface_point(l.p(0.0, 0.2, 0.0), l.r * (e * a.cos() + t * a.sin()), 9.0))
        .collect();
    let r = cfg.pick(0.36, 0.5);
    if ring.len() > 1 {
        f.add(Tube::new(&ring, &vec![r; ring.len()], true), 0.05);
    }
    if !cfg.fdm {
        // a crack over the left temple
        let crack = [(0.5, -1.7, 1.2), (0.8, -1.3, 1.0), (0.75, -0.9, 1.4), (1.2, -0.6, 1.1), (1.2, -0.1, 1.35)];
        let line: Vec<V3> = crack.iter().filter_map(|&(x, y, z)| f.surface_point(l.p(0.0, 0.2, 0.0), l.dir(x, y, z), 9.0)).collect();
        if line.len() > 1 {
            f.sub(Tube::new(&line, &vec![0.14; line.len()], true), 0.05);
        }
    }
    // barnacles on the back of the head
    let mut shells = Vec::new();
    for (x, y, z, r) in [(-0.35, 1.0, 0.1, 0.85), (0.12, 1.0, 0.3, 0.7), (0.3, 1.0, -0.12, 0.8), (-0.05, 1.0, -0.25, 0.62)] {
        let Some(p) = f.surface_point(l.p(0.0, 0.2, 0.0), l.dir(x, y, z), 9.0) else { continue };
        let n = f.normal(p);
        shells.push(add(Cone(p - n * 0.2, p + n * r * 0.6, r * 1.15, r * 0.72), 0.15));
        if !cfg.fdm {
            shells.push(sub(Sphere(p + n * r * 1.3, r * 0.45), 0.06));
        }
    }
    f.apply_ops(&shells);
}

// ------------------------------------------------------------------ the crab
/// Boxy carapace of a ghost crab: broader in front, flat on top, its sides nearly straight.
fn carapace(l: Local) -> Op {
    let shell = move |p: V3| {
        let q = l.local(p);
        let r = v(3.65 - 0.15 * q[1].clamp(-3.5, 3.5), 3.05, if q[2] > 0.0 { 1.65 } else { 1.2 });
        let u = q.zip(r, |a, r| (a / r).abs());
        let g = (u[0].powf(2.8) + u[1].powf(2.8) + u[2].powf(2.8)).powf(1.0 / 2.8);
        let slope = u.zip(r, |a, r| a / r).len();
        if g < 0.05 { -1.0 } else { (0.8 * g * (g - 1.0) / (slope + 1e-9)).max(-1.0) }
    };
    let e = V3::splat(5.4);
    add(Func(shell, l.c - e, l.c + e), 0.12)
}

/// Shell, belly, mouth and stalked eyes.
fn body(cfg: &Cfg, f: &mut Field, l: &Local) {
    let mut ops = vec![carapace(*l)];
    ops.push(add(l.ell([0.0, 0.6, -1.1], [2.4, 2.1, 1.9]), 0.25)); // the belly, pressed on the crown of the skull
    for s in [-1.0, 1.0] {
        ops.push(add(l.ell([s * 0.6, -2.75, -0.45], [0.58, 0.5, 0.85]), 0.08)); // mouthparts, shut like doors
        ops.push(add(l.cone([s * 3.55, -2.2, 0.25], [s * 4.05, -3.2, 0.45], 0.6, cfg.r_feature(0.32)), 0.2)); // corner of the shell
        let r = cfg.pick(0.48, 0.58);
        ops.push(sub(l.ell([s * 1.55, -3.0, 0.75], [0.8, 0.7, 0.6]), 0.15)); // orbit
        ops.push(add(l.cone([s * 1.45, -2.3, 0.3], [s * 1.85, -2.9, 2.6], r + 0.1, r), 0.15));
        ops.push(add(l.ell_r([s * 1.95, -2.95, 3.4], [0.78, 0.74, 1.12], rot(0.0, s * 8.0, 0.0)), 0.08));
    }
    f.apply_ops(&ops);
    // the grooves of the shell, and grains that thin out to the back
    let on_top = |f: &Field, x: f64, y: f64| f.surface_point(l.p(x, y, 0.0), l.dir(0.0, 0.0, 1.0), 2.6);
    let mut relief = Vec::new();
    for s in [-1.0, 1.0] {
        let line: Vec<V3> = [(1.0, -1.7), (1.15, -0.9), (0.7, -0.1), (0.8, 0.6), (1.35, 1.3)].iter().filter_map(|&(x, y)| on_top(f, s * x, y)).collect();
        if line.len() > 1 {
            relief.push(sub(Tube::new(&line, &vec![cfg.pick(0.17, 0.24); line.len()], true), 0.12));
        }
    }
    let mut rng = Rng::new(SEED);
    for _ in 0..cfg.choose(110, 26) {
        let (x, y) = (rng.uniform(-3.2, 3.2), rng.uniform(-2.3, 2.3));
        if rng.uniform(0.0, 1.0) > 0.95 - 0.17 * (y + 2.3) || (x.abs() > 0.5 && x.abs() < 1.6 && y.abs() < 1.8) {
            continue;
        }
        if let Some(p) = on_top(f, x, y) {
            relief.push(add(Sphere(p - UP * 0.06, cfg.pick(0.2, 0.42)), 0.04));
        }
    }
    f.apply_ops(&relief);
}

/// Four pairs of walking legs, knees high, feet gripping the skull. `skull`: the field before the crab was added.
fn legs(cfg: &Cfg, f: &mut Field, l: &Local, skull: &Field) {
    let c = skull_frame().p(0.0, 0.2, 0.0);
    let mut ops = Vec::new();
    for s in [-1.0, 1.0] {
        for (i, (deg, stride)) in [(-27.0f64, 1.0), (-1.0, -1.0), (25.0, 1.0), (52.0, -1.0)].into_iter().enumerate() {
            let a = (deg + s * stride).to_radians();
            let out = v(s * a.cos(), a.sin(), 0.0);
            let hip = l.p(s * 2.5, -1.65 + 1.1 * i as f64, -0.7);
            let d = out + UP * 0.42;
            let Some(foot) = skull.surface_point(c, d, 9.0) else { continue };
            let knee = above(6.7 * out[0], 1.6 + 6.2 * out[1], 11.3 - 0.35 * (i as f64 - 1.5).abs());
            let wrist = knee + out * 0.55 - UP * 1.25;
            let ankle = wrist.lerp(foot, 0.52) + out * 0.45;
            let pts = [hip, knee, wrist, ankle, foot - d.unit() * 0.35];
            let prof = [[0.68, 0.92, 0.7, 0.45], [0.62, 0.74, 0.66, 0.6], [0.6, 0.66, 0.52, 0.4], [0.5, 0.48, 0.45, 0.4]];
            jointed_plated(cfg, &mut ops, &pts, &prof, |_| out + UP * 0.8, Shell { flat: 1.25, ..Shell::default() }, 0.95, (0.15, 0.06));
        }
    }
    f.apply_ops(&ops);
}

/// Arm from the shell to the wrist.
fn arm(cfg: &Cfg, ops: &mut Vec<Op>, pts: &[V3; 3]) {
    let prof = [[0.72, 0.98, 0.8, 0.5], [0.75, 1.02, 0.9, 0.5]];
    jointed_plated(cfg, ops, pts, &prof, |_| UP, Shell::default(), 0.95, (0.2, 0.06));
    ops.push(add(Sphere(pts[2], 0.78), 0.12));
}

/// The big right claw with the pirate's dagger.
fn dagger_claw(cfg: &Cfg, f: &mut Field, l: &Local) {
    let (mut ops, mut teeth) = (Vec::new(), Vec::new());
    let wrist = above(-6.1, -4.4, 14.8);
    arm(cfg, &mut ops, &[l.p(-2.3, -2.4, -0.2), above(-4.9, -5.0, 12.6), wrist]);
    let a = v(0.37, -0.6, 0.71).unit(); // the way the blade points
    let d = v(-0.82, 0.17, 0.55).perp(a); // the way the claw points
    let up = a.cross(d);
    let up = if up[2] > 0.0 { up } else { -up }; // from the fixed to the hinged finger
    chela(cfg, &mut ops, &mut teeth, wrist, d, up, 2.6, 1.35, 3.0, cfg.pick(18.0, 22.0));
    f.apply_ops(&ops);
    f.apply_ops(&teeth);
    // the dagger, its grip between the fingers
    let g = wrist + d * (2.6 + 1.35) + up * 0.17;
    let r = cfg.pick(0.52, 0.6);
    let mut ops = vec![add(rod(g - a * 1.7, g + a * 1.7, r), 0.04), add(Sphere(g - a * 2.1, 0.78), 0.06)];
    for t in [-1.35, -0.95, 0.95, 1.35] {
        if !cfg.fdm {
            ops.push(add(Ring(g + a * t, a, r, 0.13), 0.03)); // wire wound round the grip
        }
    }
    let guard = g + a * 1.85;
    for s in [-1.0, 1.0] {
        ops.push(add(limb(&[guard, guard + up * s * 0.9, guard + up * s * 1.6 + a * 0.45], &[0.5, 0.46, 0.46], 4), 0.06));
        ops.push(add(Sphere(guard + up * s * 1.6 + a * 0.45, 0.56), 0.05));
    }
    let (root, tip) = (guard + a * 0.1, guard + a * 6.6);
    ops.push(add(FlatCone::new(root, tip, 0.92, cfg.pick(0.34, 0.52), cfg.pick(0.72, 1.0), up), 0.05));
    ops.push(add(Cone(root, root.lerp(tip, 0.88), cfg.pick(0.52, 0.64), cfg.pick(0.38, 0.52)), 0.12)); // midrib
    f.apply_ops(&ops);
}

/// The smaller left claw with a gold coin, its face to the front.
fn coin_claw(cfg: &Cfg, f: &mut Field, l: &Local) {
    let (mut ops, mut teeth) = (Vec::new(), Vec::new());
    let wrist = above(6.1, -5.2, 12.9);
    arm(cfg, &mut ops, &[l.p(2.3, -2.4, -0.2), above(4.7, -5.0, 11.6), wrist]);
    let d = v(0.35, 0.0, 0.94).unit();
    let up = v(0.0, -1.0, 0.0);
    chela(cfg, &mut ops, &mut teeth, wrist, d, up, 2.0, 1.0, 2.3, cfg.pick(24.0, 28.0));
    f.apply_ops(&ops);
    f.apply_ops(&teeth);
    f.apply_ops(&coin(cfg, wrist + d * 4.9 + up * 0.2, up, 2.05, cfg.pick(0.42, 0.52)));
}

// ------------------------------------------------------------------ the beach
/// A smaller crab running off with a coin on its back, steadied with both claws.
fn thief(cfg: &Cfg, f: &mut Field) {
    let l = Local::new(above(5.3, -6.4, 0.35), rot(0.0, 0.0, 38.0), 0.9);
    let r = cfg.pick(0.52, 0.6);
    let mut ops = vec![add(l.ell([0.0, 0.0, 1.15], [1.9, 1.45, 0.95]), 0.0), add(l.cone([0.0, 0.1, 0.0], [0.0, 0.1, 1.0], 1.2, 1.2), 0.2)];
    for s in [-1.0, 1.0] {
        for (y, back) in [(-0.45, -0.5), (0.35, 0.15), (1.0, 0.95)] {
            let line = [l.p(s * 1.2, y, 1.1), l.p(s * 2.35, y + back * 0.5, 1.75), l.p(s * 3.1, y + back, -0.3)];
            ops.push(add(limb(&line, &[r + 0.05, r, r], 4), 0.12));
        }
        // eyes, and claws up to the coin
        ops.push(add(l.cone([s * 0.45, -1.1, 1.2], [s * 0.5, -1.55, 1.85], r, r), 0.1));
        ops.push(add(l.cone([s * 1.3, -0.8, 1.2], [s * 2.05, -1.2, 1.7], r, 0.6), 0.1));
        ops.push(add(l.cone([s * 2.05, -1.2, 1.7], [s * 1.6, -0.7, 2.75], 0.62, 0.62), 0.1));
    }
    let (c, axis) = (l.p(0.0, 0.2, 2.45), l.dir(0.12, -0.2, 1.0));
    ops.push(add(Cone(l.p(0.0, 0.2, 1.4), c, 1.1, 1.3), 0.1)); // no gap between back and coin
    ops.extend(coin(cfg, c, axis, 1.75, cfg.pick(0.42, 0.52)));
    f.apply_ops(&ops);
}

/// Feather of the last gull that came to look, stuck in the sand.
fn feather(cfg: &Cfg, f: &mut Field) {
    let (root, tip) = (above(-7.6, 5.0, 0.0), above(-8.0, 6.5, 8.2));
    let d = (tip - root).unit();
    let m = basis(d, v(0.6, 0.8, 0.0)); // y: out of the flat side
    let mid = root.lerp(tip, 0.6);
    let r = cfg.pick(0.45, 0.52);
    let mut ops = vec![add(Ellipsoid(mid, v(1.35, cfg.pick(0.42, 0.56), 3.5), m), 0.0)];
    for (s, z) in [(1.0, -0.9), (-1.0, 0.6), (1.0, 1.7)] {
        let edge = mid + d * z + m.0[0] * s * 1.5;
        ops.push(sub(Cone(edge, edge - m.0[0] * s * 0.75 - d * 0.7, 0.3, 0.14), 0.05)); // splits in the vane
    }
    ops.push(add(Tube::new(&[root - UP * 0.5, root.lerp(tip, 0.5), tip], &[r + 0.08, r, r], true), 0.08));
    f.apply_ops(&ops);
}

fn beach(cfg: &Cfg, f: &mut Field) {
    let (_, h, r_top) = base_dims(DIAM);
    let (n1, n2) = (Noise2::new(3.6, SEED + 1), Noise2::new(0.5, SEED + 2));
    let grit = cfg.pick(0.03, 0.0);
    let sand = move |p: V3| {
        let (x, y) = (p[0], p[1]);
        let r = x.hypot(y);
        let n = n1.at(x, y);
        let ripple = 0.14 * (3.1 * (0.35 * x + y + 1.1 * n)).sin();
        let heap = 0.45 * (-((x / 4.6).hypot((y - 1.6) / 5.6) - 1.0).max(0.0) * 4.0).exp(); // drifted against the skull
        let t = (0.42 + ripple + 0.12 * n + grit * n2.at(x, y) + heap) * ((r_top - 0.2 - r) / 1.3).clamp(0.0, 1.0);
        (0.75 * (p[2] - h - t)).max(r - r_top - 1.0)
    };
    f.add(Func(sand, above(-r_top - 1.0, -r_top - 1.0, -0.7), above(r_top + 1.0, r_top + 1.0, 1.7)), 0.0);
    // the treasure: a small stack and what has rolled away
    let t = cfg.pick(0.42, 0.52);
    let mut ops = Vec::new();
    for (i, (x, y)) in [(-6.0, -5.9), (-5.75, -6.1), (-6.1, -6.0)].into_iter().enumerate() {
        ops.extend(coin(cfg, above(x, y, 0.75 + (2.0 * t - 0.06) * i as f64), UP, 1.75, t));
    }
    for (x, y, z, tx, ty) in [(-3.0, -8.3, 0.7, 8.0, -5.0), (-8.6, -3.0, 0.75, -6.0, 9.0), (-0.2, -8.9, 0.8, 24.0, 12.0), (8.7, 1.0, 0.8, 10.0, -20.0), (5.6, 8.0, 0.7, -8.0, 6.0)] {
        ops.extend(coin(cfg, above(x, y, z), rot(tx, ty, 0.0) * UP, 1.6, t));
    }
    // pebbles, and a scallop shell with its ribs
    let mut rng = Rng::new(SEED + 3);
    for (x, y, r) in [(-9.4, 1.6, 0.8), (-1.6, 9.6, 0.95), (0.4, 10.2, 0.7), (8.9, 4.6, 0.75), (-9.6, 3.6, 0.6)] {
        let m = rot(rng.uniform(-20.0, 20.0), rng.uniform(-20.0, 20.0), rng.uniform(0.0, 180.0));
        ops.push(add(Ellipsoid(above(x, y, 0.3 + r * 0.2), v(r * 1.15, r * 0.9, r * 0.75), m), 0.1));
    }
    let hinge = above(-4.6, 9.4, 0.7);
    for i in 0..cfg.choose(7, 5) {
        let a = (200.0 + 140.0 * f64::from(i) / cfg.pick(6.0, 4.0)) * PI / 180.0;
        let end = hinge + v(a.cos() * 1.9, a.sin() * 1.9, 0.15);
        ops.push(add(Cone(hinge, end, 0.36, 0.52), 0.06));
    }
    f.apply_ops(&ops);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (r, h, _) = base_dims(DIAM);
    let mut f = Field::new(above(-r, -r, -0.7), above(r, r, 26.0), cfg.vox(0.1));
    beach(cfg, &mut f);
    pirate(cfg, &mut f);
    let skull = f.clone();
    let l = shell_frame();
    body(cfg, &mut f, &l);
    let top = f.surface_point(l.p(0.0, 1.0, 0.0), UP, 3.0).ok_or("no shell")?[2] - h;
    legs(cfg, &mut f, &l, &skull);
    dagger_claw(cfg, &mut f, &l);
    coin_claw(cfg, &mut f, &l);
    thief(cfg, &mut f);
    feather(cfg, &mut f);
    figure(finish(cfg, f, DIAM)?, &[("top", top)])
}

//! Pearl Diver (#1745), Medium NPC, 25 mm base: a water genasi who has just surfaced, the sea still heaped round her
//! thighs, holds an open oyster high to see its pearl. Meanwhile an octopus has moved into her tub and is handing itself
//! another of her catch over the rim.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, smoothstep, v, M3, UP, V3};
use crate::kits::bandit;
use crate::kits::faces::{self, Woman};
use crate::kits::folk::*;
use crate::kits::pose::{Joints, Pose, Sides};
use crate::noise::Noise3;
use crate::sdf::{add, smax, sub, Cone, Cuboid, Ellipsoid, Func, Op, Prim, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
const S: f64 = 0.97;
/// Her right hand, on the line of the weight stone, and the stone in the water.
const LINE_HAND: V3 = v(-6.6, -1.9, 12.6 + H);
const STONE: V3 = v(-8.7, -1.5, 1.0 + H);
/// Her left hand, under the oyster.
const PALM: V3 = v(7.3, -1.9, 28.0 + H);
/// Middle of the tub's bottom, and of the coral head.
const TUB: V3 = v(5.9, -5.9, H - 0.4);
const CORAL: V3 = v(-6.8, 5.4, H);

fn joints() -> Joints {
    Pose {
        scale: S,
        pelvis: at(0.0, 0.4, 13.8),
        pelvis_rot: v(2.0, -4.0, 0.0),
        chest_rot: v(-4.0, 8.0, 6.0),
        head_rot: v(-14.0, -3.0, 20.0),
        head_scale: 1.12,
        span_mul: 0.87,
        hand: Sides(LINE_HAND, PALM - UP * 0.5),
        elbow_pole: Sides(v(-0.6, 1.0, -0.4), v(1.0, 0.2, -0.6)),
        ankle: Sides(at(-2.3, -0.4, 1.45), at(2.2, 1.0, 1.45)),
        knee_pole: Sides(v(-0.3, -1.0, 0.0), v(0.3, -1.0, 0.0)),
        toe: Sides(v(-0.25, -1.0, 0.0), v(0.25, -1.0, 0.0)),
        ..Pose::default()
    }
    .solve()
}

/// Height of the water above the base top: heaped up round her, ringed with ripples.
fn water(x: f64, y: f64) -> f64 {
    let d = (x / 1.15).hypot(y - 0.4);
    let heap = 8.0 * (-(d / 4.7).powi(3)).exp();
    let ripple = 0.3 + 0.17 * (TAU * d / 1.75).cos();
    let t = (x - TUB[0]).hypot(y - TUB[1]);
    heap + ripple + 0.14 * (TAU * t / 1.5).cos() * smoothstep(5.5, 3.0, t)
}

/// The sea, its splashes against her legs and the drops that cling to them.
fn sea(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![ground(base_dims(DIAM).2, 9.6, water)];
    for (i, (deg, r)) in [(-150.0, 4.4), (-105.0, 5.0), (-48.0, 4.3), (-8.0, 4.0), (48.0, 4.4), (100.0, 5.1), (150.0, 4.2)].into_iter().enumerate() {
        let (s, c) = f64::to_radians(deg).sin_cos();
        let (x, y) = (r * s * 1.1, 0.4 - r * c);
        let h = if i % 2 == 0 { 2.6 } else { 1.8 };
        let lean = v(s, -c, 0.0) * 0.9;
        o.push(tongue(cfg, at(x, y, water(x, y) - 0.7), lean, h, 0.62));
        o.push(add(Sphere(at(x, y, water(x, y) - 0.7) + lean + UP * (h + 0.15), cfg.pick(0.38, 0.52)), 0.12));
    }
    o
}

/// Short wrap round her hips; its hem is cut in `clothes`.
fn skirt(cfg: &Cfg, j: &Joints) -> Gown<impl Fn(f64, f64) -> f64 + Send + Sync> {
    let deep = cfg.pick(0.14, 0.1);
    Gown {
        rows: vec![
            [-4.8, 3.55, 2.75, 0.0, 0.0],
            [-2.6, 3.45, 2.6, 0.0, 0.0],
            [-0.4, 3.2, 2.35, 0.0, 0.05],
            [1.0, 2.75, 2.0, 0.0, 0.05],
            [1.9, 2.4, 1.75, 0.0, 0.05],
        ],
        folds: move |a: f64, z: f64| deep * smoothstep(1.4, -3.0, z) * (9.0 * a + 0.8 * z).sin(),
        frame: Local(j.pelvis, j.rp, 1.0),
    }
}

/// The wrap, the band round her chest, and the sash.
fn clothes(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let cloth = skirt(cfg, j);
    let l = cloth.frame;
    let (lo, hi) = cloth.bbox();
    let cut = move |p: V3| {
        let q = l.r.inv(p - l.c);
        let a = q[0].atan2(-q[1]);
        // the hem runs aslant, shortest over her left thigh
        let hem = -3.9 + 0.8 * (a - 0.7).cos();
        smax(cloth.at(p), (hem - q[2]) * 0.8, 0.15)
    };
    let mut o = vec![add(Func(cut, lo, hi), 0.15)];
    let gown = skirt(cfg, j);
    // the edge that wraps over, and the knot at her left hip
    let edge = [(-25.0, 1.3), (5.0, -0.6), (30.0, -2.4), (44.0, -3.0)];
    o.push(add(curve(&gown.line(&edge, 0.05), &[cfg.pick(0.28, 0.48)]), 0.08));
    o.push(add(gown.band(-180.0, 180.0, 1.25, 0.15, cfg.pick(0.4, 0.55)), 0.08));
    let (c, n) = gown.on(48.0, 1.1, 0.35);
    o.push(add(Sphere(c, 0.7), 0.15));
    for (a, z) in [(40.0, -1.8), (62.0, -1.2)] {
        o.push(add(curve(&[c, gown.on((a + 48.0) / 2.0, (z + 1.1) / 2.0, 0.35).0 + n * 0.1, gown.on(a, z, 0.25).0], &[cfg.pick(0.38, 0.5), 0.46, 0.5]), 0.08));
    }
    let chest = Gown {
        rows: vec![[-0.7, 2.55, 1.95, 0.0, -0.05], [0.4, 2.85, 2.25, 0.0, -0.2], [1.6, 3.0, 2.0, 0.0, 0.0]],
        folds: |_: f64, _: f64| 0.0,
        frame: Local(j.chest, j.rc, 1.0),
    };
    o.push(add(chest.band(-180.0, 180.0, -0.6, 0.0, cfg.pick(0.3, 0.46)), 0.08));
    o.push(add(chest.band(-180.0, 180.0, 1.5, 0.0, cfg.pick(0.3, 0.46)), 0.08));
    o.push(add(chest, 0.12));
    o
}

/// Neck, bare trunk, arms and legs, and the hand on the line.
fn body(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let c = Local(j.chest, j.rc, S);
    let p = Local(j.pelvis, j.rp, S);
    let mut o = vec![
        add(p.ell([0.0, 0.1, 0.0], [2.9, 2.0, 1.9]), 0.3),
        add(p.ell([0.0, 0.0, 2.6], [2.05, 1.5, 2.2]), 1.1),
        add(c.ell([0.0, 0.0, -0.1], [2.5, 1.8, 2.5]), 1.2),
        add(c.ell([0.0, 0.2, 1.7], [3.1, 1.6, 1.35]), 0.9),
        add(Cone(c.p(0.0, 0.3, 2.3), j.neck + j.rh * v(0.0, 0.1, 1.2), 0.95 * S, 0.82 * S), 0.5),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(c.ell([s * 0.98, -1.35, 0.35], [1.05, 0.85, 1.0]), 0.6));
        let (sh, e, w) = (j.sh[s], j.elbow[s], j.wrist[s]);
        o.push(add(Sphere(sh, 1.2 * S), 0.7));
        o.push(add(Cone(sh, e, 0.98 * S, 0.76 * S), 0.45));
        o.push(add(Cone(e, w, 0.78 * S, 0.58 * S), 0.3));
        // a cord band above each wrist
        o.push(add(hoop(mix(e, w, 0.84), w - e, 0.66, cfg.pick(0.26, 0.42)), 0.05));
        o.extend(bandit::leg_ops(j, s, 0.86));
    }
    // her right hand round the line, the back of it away from the stone
    let (h, w) = (j.hand[-1.0], j.wrist[-1.0]);
    let a = (h - STONE).unit();
    let out = (w - h).perp(a).unit();
    let r = cfg.r_haft(0.4);
    o.extend(grip(cfg, h, a, out, r, 0.86, 1.0));
    o.push(add(Cone(w, h + out * (r + 0.35), 0.52, 0.52), 0.22));
    o
}

/// Her face, turned up to the pearl, the goggles pushed up, and hair that still drifts as it did under water.
fn head(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.head, j.rh, j.hs);
    let look = Woman {
        look: (0.16, 0.14),
        brows: [0.2, 0.26],
        nose: (0.46, 0.25),
        broad: 0.96,
        mouth: [[-0.6, -1.84, -1.2], [-0.25, -2.08, -1.42], [0.3, -2.08, -1.42], [0.68, -1.82, -1.12]],
    };
    let mut o = faces::woman(cfg, &l, &look);
    // goggles on the forehead: two rims, their glass, a bridge and the strap
    for s in [-1.0, 1.0] {
        let c = l.p(s * 0.68, -1.88, 1.42);
        let n = l.dir(s * 0.2, -1.0, 0.55);
        o.push(add(hoop(c, n, 0.46 * l.s, cfg.pick(0.24, 0.42)), 0.06));
        o.push(add(Ellipsoid(c - n * 0.1, v(0.45, 0.45, 0.22) * l.s, basis(n, UP)), 0.08));
    }
    o.push(add(l.tube(&[[-0.3, -2.0, 1.45], [0.0, -2.1, 1.52], [0.3, -2.0, 1.45]], &[cfg.pick(0.22, 0.42)]), 0.05));
    let strap: Vec<[f64; 3]> = linspace(52.0, 308.0, 17)
        .map(|a: f64| {
            let (s, c) = a.to_radians().sin_cos();
            [2.0 * s, 0.35 - 2.3 * c, 1.15]
        })
        .collect();
    o.push(add(l.tube(&strap, &[cfg.pick(0.26, 0.44)]), 0.06));
    // locks that rise toward her right and behind, away from the oyster
    let locks: [([[f64; 3]; 4], [f64; 3], f64); 6] = [
        ([[-0.8, 0.2, 1.8], [-2.0, 0.7, 3.0], [-2.2, 1.0, 4.3], [-3.3, 1.2, 5.4]], [0.6, 0.6, 0.3], 0.5),
        ([[0.2, 0.8, 1.9], [-0.2, 1.8, 3.3], [-1.1, 2.0, 4.6], [-0.6, 2.4, 6.0]], [1.0, 0.0, 0.2], 0.55),
        ([[-1.3, 1.0, 0.8], [-2.8, 1.9, 1.2], [-3.4, 2.3, 2.8], [-4.8, 2.6, 3.1]], [0.0, 0.3, 1.0], 0.55),
        ([[0.8, 1.2, 1.2], [1.0, 2.8, 2.2], [0.2, 3.4, 3.8], [0.8, 3.8, 5.0]], [1.0, 0.0, 0.0], 0.5),
        ([[-0.9, 1.5, -0.3], [-1.9, 2.9, -0.5], [-2.3, 3.5, 1.0], [-3.6, 4.0, 1.2]], [0.2, 0.0, 1.0], 0.55),
        ([[0.7, 1.6, -0.5], [1.6, 2.9, -1.0], [1.3, 3.7, 0.3], [2.2, 4.4, 1.3]], [1.0, 0.0, 0.2], 0.45),
    ];
    for (pts, side, w) in locks {
        o.extend(lock(cfg, &l, &pts, side, w, 3, (0.62, 0.3), 0.18));
    }
    o
}

/// The oyster on her raised palm, gaping toward the front, the pearl in the lower shell.
fn oyster(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.hand[1.0] + UP * 1.3, rot(16.0, 0.0, 12.0), 1.0);
    let mut o = Vec::new();
    // palm, and fingers curled up round the shell
    let w = j.wrist[1.0];
    o.push(add(l.ell([0.0, 0.0, -1.0], [1.25, 1.1, 0.55]), 0.25));
    o.push(add(Cone(w, l.p(0.0, 0.0, -1.05), 0.56, 0.62), 0.25));
    let r = cfg.pick(0.34, 0.5);
    let fingers = if cfg.fdm { vec![-60.0, 20.0, 100.0] } else { vec![-75.0, -20.0, 40.0, 100.0] };
    for a in fingers {
        let (s, c) = f64::to_radians(a).sin_cos();
        o.push(add(l.tube(&[[0.5 * s, -0.5 * c, -1.0], [1.55 * s, -1.4 * c, -0.85], [2.0 * s, -1.75 * c, 0.0]], &[r]), 0.1));
    }
    o.push(add(l.tube(&[[-0.6, 0.5, -1.0], [-1.7, 1.0, -0.7], [-2.05, 0.9, 0.05]], &[r * 1.1]), 0.1));
    // lower shell, hollowed; upper shell hinged open at the back
    o.push(add(l.ell([0.0, 0.0, 0.0], [2.15, 1.8, 0.85]), 0.1));
    o.push(sub(l.ell([0.0, -0.1, 0.75], [1.75, 1.45, 0.75]), 0.12));
    let lid = Local(l.p(0.0, 1.45, 0.2), l.r * rot(-68.0, 0.0, 0.0), 1.0);
    o.push(add(lid.ell([0.0, -1.55, 0.2], [2.1, 1.8, 0.7]), 0.15));
    o.push(sub(lid.ell([0.0, -1.6, -0.45], [1.7, 1.45, 0.6]), 0.12));
    if !cfg.fdm {
        // growth ridges on the outside of both shells
        for x in [-1.2, 0.0, 1.2] {
            o.push(sub(lid.tube(&[[x * 0.2, -0.3, 0.85], [x * 0.75, -1.5, 0.98], [x * 1.25, -2.8, 0.6]], &[0.11]), 0.05));
        }
    }
    o.push(add(l.sphere([0.1, -0.25, 0.55], 0.82), 0.04)); // pearl
    o
}

/// The stone on its line: the line runs from the loop above her hand down into the water.
fn weight(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let h = j.hand[-1.0];
    let a = (h - STONE).unit();
    let r = cfg.pick(0.4, 0.52);
    let mut o = vec![add(curve(&[STONE, h - a * 2.0, h, h + a * 1.3], &[r]), 0.08)];
    // the spare end falls in a loop from her fist
    let top = h + a * 1.3;
    o.push(add(curve(&[top, top + v(-0.9, -0.5, 0.2), h + v(-1.3, -0.6, -1.6), h + v(-0.7, -0.3, -3.4), mix(STONE, h, 0.66)], &[r]), 0.08));
    o.push(add(boulder(STONE, v(1.45, 1.3, 1.35), M3::ID, 1745), 0.2));
    o.push(add(hoop(STONE + UP * 0.2, v(1.0, 0.25, 0.1), 1.3, cfg.pick(0.3, 0.45)), 0.08));
    o
}

/// Net bag with her catch, hung from the sash at her left hip.
fn net_bag(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let gown = skirt(cfg, j);
    let c = gown.on(86.0, -2.3, 1.25).0;
    let radii = v(1.4, 1.5, 1.9);
    let mut o = vec![add(Ellipsoid(c, radii, M3::ID), 0.15)];
    // the shells that fill it out
    for d in [v(0.7, -0.8, -0.6), v(1.0, 0.4, 0.2), v(0.5, -0.5, 0.9), v(0.6, 0.9, -0.8)] {
        o.push(add(Ellipsoid(c + d, v(0.7, 0.75, 0.55), rot(30.0 * d[0], 40.0 * d[1], 0.0)), 0.08));
    }
    // meshes: two sets of cords wound opposite ways
    let n = cfg.choose(5, 3);
    for turn in [-1.0, 1.0] {
        for k in 0..n {
            let line: Vec<V3> = linspace(0.12, 0.92, 9)
                .map(|t: f64| {
                    let (lat, lon) = ((t - 0.5) * TAU / 2.0, TAU * k as f64 / n as f64 + turn * 2.6 * t);
                    c + v(lat.cos() * lon.sin() * (radii[0] + 0.12), -lat.cos() * lon.cos() * (radii[1] + 0.12), lat.sin() * (radii[2] + 0.12))
                })
                .collect();
            o.push(add(Tube::new(&line, &[cfg.pick(0.24, 0.4); 9], true), 0.04));
        }
    }
    let neck = c + UP * 2.2;
    o.push(add(Cone(c + UP * 1.5, neck, 0.7, 0.45), 0.2));
    for deg in [70.0, 102.0] {
        o.push(add(curve(&[neck, gown.on(deg, 1.2, 0.2).0], &[cfg.pick(0.36, 0.5)]), 0.08));
    }
    o
}

/// Dive knife in its sheath, strapped to her right thigh.
fn knife(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let gown = skirt(cfg, j);
    let top = gown.on(-72.0, -1.4, 0.35).0;
    let tip = mix(j.hip[-1.0], j.knee[-1.0], 0.72) + v(-1.55, -0.6, 0.0);
    let d = (top - tip).unit();
    let m = basis(d, v(-1.0, -0.2, 0.0));
    let mut o = vec![
        add(Cone(tip, top, cfg.pick(0.36, 0.5), 0.68), 0.12),
        add(Cuboid(top + d * 0.15, v(cfg.pick(0.28, 0.45), 0.85, 0.3), 0.12, m), 0.08),
        add(Cone(top, top + d * 2.0, 0.45, 0.5), 0.08),
        add(Sphere(top + d * 2.1, 0.6), 0.08),
    ];
    // strap round the thigh
    let s = mix(tip, top, 0.55);
    let thigh = mix(j.hip[-1.0], j.knee[-1.0], 0.55);
    o.push(add(hoop(thigh, j.knee[-1.0] - j.hip[-1.0], 1.45, cfg.pick(0.3, 0.45)), 0.08));
    o.push(add(Cone(s, thigh + (s - thigh).unit() * 1.3, 0.4, 0.45), 0.15));
    o
}

/// A shut oyster lying in the frame l.
fn shut(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let mut o = vec![add(l.ell([0.0, 0.0, 0.0], [1.0, 0.8, 0.5]), 0.08), add(l.sphere([0.0, 0.62, 0.0], 0.36), 0.15)];
    if !cfg.fdm {
        o.push(sub(l.tube(&[[-1.05, 0.0, 0.0], [-0.7, -0.6, 0.0], [0.0, -0.82, 0.0], [0.7, -0.6, 0.0], [1.05, 0.0, 0.0]], &[0.1]), 0.04));
    }
    o
}

/// The floating tub, its catch, and the octopus that has climbed into it.
fn tub(cfg: &Cfg) -> Vec<Op> {
    let l = Local(TUB, rot(4.0, -5.0, 0.0), 1.0);
    let mut o = vec![
        add(Disc(l.p(0.0, 0.0, 0.0), l.p(0.0, 0.0, 3.5), 2.75, 0.25), 0.15),
        sub(Disc(l.p(0.0, 0.0, 1.9), l.p(0.0, 0.0, 5.0), 2.15, 0.2), 0.08),
    ];
    let axis = l.dir(0.0, 0.0, 1.0);
    for z in [1.2, 3.1] {
        o.push(add(hoop(l.p(0.0, 0.0, z), axis, 2.76, cfg.pick(0.26, 0.42)), 0.05));
    }
    if !cfg.fdm {
        for a in round(14, 0.1) {
            let (s, c) = a.sin_cos();
            o.push(sub(l.tube(&[[2.8 * s, 2.8 * c, 0.3], [2.8 * s, 2.8 * c, 3.6]], &[0.1]), 0.04));
        }
    }
    for (x, y, turn) in [(-1.1, 0.5, 30.0), (0.2, -1.2, -50.0), (1.1, 0.8, 75.0)] {
        o.extend(shut(cfg, &Local(l.p(x, y, 2.15), l.r * rot(8.0, -6.0, turn), 0.9)));
    }
    // the octopus looks up at her
    let head = Local(l.p(-0.1, 0.1, 3.5), l.r * rot(14.0, 0.0, -148.0), 1.0);
    o.push(add(l.cone([0.0, 0.1, 1.8], [-0.1, 0.1, 3.3], 1.2, 0.95), 0.2));
    o.push(add(head.ell([0.0, 0.4, 0.55], [1.35, 1.55, 1.3]), 0.35));
    for s in [-1.0, 1.0] {
        o.push(add(head.sphere([s * 0.8, -0.8, 0.55], 0.55), 0.12));
        if !cfg.fdm {
            o.push(sub(head.sphere([s * 0.92, -1.32, 0.62], 0.2), 0.02));
        }
    }
    let tip = cfg.pick(0.34, 0.5);
    // arms over the rim and down the staves
    for (deg, turn) in [(-40.0, 0.5), (50.0, -0.5), (125.0, 0.45)] {
        let q = |a: f64, r: f64, z: f64| {
            let (s, c) = f64::to_radians(a).sin_cos();
            [r * s, -r * c, z]
        };
        let pts = [q(deg, 0.6, 2.8), q(deg, 1.9, 3.9), q(deg, 2.75, 3.65), q(deg + 18.0 * turn, 3.0, 2.2), q(deg + 60.0 * turn, 3.0, 1.2), q(deg + 85.0 * turn, 3.1, 2.0)];
        o.push(add(l.tube(&pts, &[0.75, 0.66, 0.6, 0.55, 0.5, tip]), 0.12));
    }
    // and one holds up the oyster it has helped itself to
    o.push(add(l.tube(&[[-0.7, 0.0, 2.9], [-2.2, -0.3, 4.1], [-2.3, -0.6, 5.4], [-1.6, -0.8, 5.9]], &[0.72, 0.6, 0.52, tip]), 0.12));
    o.extend(shut(cfg, &Local(l.p(-1.65, -0.8, 5.9), l.r * rot(0.0, 35.0, 20.0), 1.0)));
    o
}

/// A small ray gliding at the surface, its tail trailing.
fn ray(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(-6.2, -6.2, 0.55), rot(0.0, 0.0, -130.0), 1.0);
    let flat = move |p: V3| {
        let q = l.r.inv(p - l.c);
        // a diamond with rounded corners, thick in the middle and thin at the wing tips
        let d = q[0].abs() / 3.0 + (q[1] + 0.25 * q[0].abs()).abs() / 2.5 - 1.0;
        let thick = 0.42 + 0.55 * (1.0 - (q[0].abs() / 2.2)).max(0.0);
        smax(d * 1.6, (q[2].abs() - thick) * 0.8, 0.35)
    };
    let e = v(4.0, 4.0, 1.2);
    let mut o = vec![add(Func(flat, l.c - e, l.c + e), 0.2)];
    o.push(add(l.ell([0.0, -0.3, 0.55], [0.75, 1.5, 0.6]), 0.4));
    for s in [-1.0, 1.0] {
        o.push(add(l.sphere([s * 0.45, -1.25, 0.95], cfg.pick(0.3, 0.45)), 0.05));
    }
    o.push(add(l.tube(&[[0.0, 1.7, 0.1], [0.2, 3.0, -0.1], [1.0, 4.0, -0.15], [2.0, 4.3, -0.15]], &[0.6, 0.5, cfg.pick(0.34, 0.5)]), 0.15));
    if !cfg.fdm {
        for (x, y) in [(-1.6, -0.1), (-0.9, 0.7), (1.5, 0.0), (1.0, 0.8), (0.0, 0.9)] {
            o.push(sub(l.sphere([x, y, 0.95 - 0.12 * f64::abs(x)], 0.24), 0.05));
        }
    }
    o
}

/// The coral head: a knobbed boulder with branches, their tips swollen.
fn coral(cfg: &Cfg) -> Vec<Op> {
    let l = Local(CORAL, rot(0.0, 0.0, 30.0), 1.0);
    let knobs = Noise3::new(0.75, 1745);
    let body = l.ell([0.0, 0.0, 0.4], [2.5, 2.2, 2.2]);
    let e = v(3.0, 3.0, 3.0);
    let mid = l.p(0.0, 0.0, 0.4);
    let rough = move |p: V3| {
        body.at(p) + 0.22 * knobs.at(p)
    };
    let mut o = vec![add(Func(rough, mid - e, mid + e), 0.2)];
    let tip = cfg.pick(0.55, 0.65);
    for (mid, end) in [
        ([-0.8, -0.4, 3.2], [-1.6, -0.6, 4.9]),
        ([0.4, 0.3, 3.6], [0.1, 0.5, 6.0]),
        ([1.3, -0.5, 2.8], [2.3, -0.9, 4.1]),
        ([0.2, 1.1, 2.9], [0.8, 2.0, 4.4]),
    ] {
        let root = [mid[0] * 0.4, mid[1] * 0.4, 1.4];
        o.push(add(l.tube(&[root, mid, end], &[0.75, 0.6, 0.5]), 0.25));
        o.push(add(l.sphere(end, tip), 0.15));
        let side = [mid[0] - end[1] * 0.3, mid[1] + end[0] * 0.3, mid[2] + 1.1];
        o.push(add(l.tube(&[mid, side], &[0.5, cfg.pick(0.4, 0.5)]), 0.2));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let j = joints();
    let mut ops = sea(cfg);
    ops.extend(body(cfg, &j));
    ops.extend(clothes(cfg, &j));
    ops.extend(head(cfg, &j));
    ops.extend(oyster(cfg, &j));
    ops.extend(weight(cfg, &j));
    ops.extend(net_bag(cfg, &j));
    ops.extend(knife(cfg, &j));
    ops.extend(coral(cfg));
    ops.extend(ray(cfg));
    ops.extend(tub(cfg));
    let f = field(cfg, &ops, 0.112);
    Ok(finish(cfg, f, DIAM)?.into())
}

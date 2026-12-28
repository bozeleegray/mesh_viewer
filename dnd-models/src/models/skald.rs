//! Skald (#1774), Medium NPC, 25 mm base: the last verse in the mead hall. She has climbed from the bench onto the table, one
//! boot among the plates, the harp propped on her hip, and at the word "dragon" she flings out the arm with the drinking
//! horn. The mead goes on ahead of the story. A mouse has come out for the crumbs and forgotten to eat.
//! Apron dress with two brooches and beads, long plaits, painted cheeks, a cloak trimmed with wolf fur.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, modulo, rot, v, M3, UP, V3};
use crate::kits::bandit;
use crate::kits::folk::*;
use crate::kits::pose::{self, surface_ring, Joints, Pose, Sides};
use crate::kits::sculpt::{bump, step};
use crate::noise::Noise2;
use crate::sdf::{add, bounds, ops_bounds, smax, smin, sub, Cone, Ellipsoid, Field, Func, Op, Prim, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;

const DIAM: f64 = 25.0;
const S: f64 = 0.93;
const SIDES: [f64; 2] = [-1.0, 1.0];
/// Tops of the table and of the bench.
const TABLE: f64 = 8.6;
const BENCH: f64 = 4.8;
/// Foot of the harp, on her left hip.
const HARP: V3 = v(4.0, -0.9, 17.2 + H);
/// Fist round the drinking horn, and the direction from there to the horn's mouth.
const HORN: V3 = v(-6.6, -3.4, 33.2 + H);
const HORN_UP: V3 = v(-0.47, -0.26, 0.84);

/// Point in the plane of the harp: a toward its pillar, b up, c out of the plane toward the viewer.
fn harp(a: f64, b: f64, c: f64) -> V3 {
    HARP + v(0.93, -0.37, 0.0) * a + UP * b + v(-0.37, -0.93, 0.0) * c
}

/// Right boot on the table, left boot on the bench.
fn joints() -> Joints {
    Pose {
        scale: S,
        pelvis: at(0.7, 1.3, 19.75),
        pelvis_rot: v(-2.0, 3.0, -8.0),
        chest_rot: v(-6.0, -6.0, 4.0),
        head_rot: v(-8.0, -4.0, -22.0),
        head_scale: 1.12,
        span_mul: 0.86,
        ankle: Sides(at(-3.4, -1.6, TABLE + 1.2), at(2.9, 1.9, BENCH + 1.2)),
        toe: Sides(v(-0.35, -1.0, 0.0), v(0.2, -1.0, 0.0)),
        knee_pole: Sides(v(-0.45, -1.0, 0.0), v(0.2, -1.0, 0.0)),
        hand: Sides(HORN, harp(2.62, 3.9, 0.0)),
        elbow_pole: Sides(v(-0.3, 0.6, -0.8), v(1.0, 0.8, -0.3)),
        ..Pose::default()
    }
    .solve()
}

// ---------------------------------------------------------------- the hall
/// Board with grain along the y axis of its frame and `n` planks side by side. e: half sizes.
fn boards(cfg: &Cfg, l: Local, e: V3, n: usize, seed: u64) -> Op {
    let noise = Noise2::new(1.0, seed);
    let w = 2.0 * e[0] / n as f64;
    let deep = cfg.pick(0.28, 0.34);
    let shape = move |p: V3| {
        let q = l.r.inv(p - l.c);
        let d = q.abs() - e + V3::splat(0.18);
        let block = d.max(V3::splat(0.0)).len() + d[0].max(d[1]).max(d[2]).min(0.0) - 0.18;
        let x = q[0] + e[0];
        let i = (x / w).floor().clamp(0.0, (n - 1) as f64);
        let seam = (x - i * w).min((i + 1.0) * w - x);
        let gap = if n > 1 && x > 0.5 && x < 2.0 * e[0] - 0.5 { deep * bump(seam, 0.24) } else { 0.0 };
        let grain = 0.035 * (q[0] * 8.0 + 1.8 * noise.at(q[0] * 0.5 + 7.0 * i, q[1] * 0.35)).sin() + 0.05 * noise.at(q[0] * 2.5, q[1] * 0.3 + 5.0 * i);
        (block + gap - grain) * 0.85
    };
    let r = l.r.extent(e + V3::splat(0.2));
    add(Func(shape, l.c - r, l.c + r), 0.03)
}

/// Floor of planks strewn with rushes, bench and table on their trestles.
fn hall(cfg: &Cfg) -> Vec<Op> {
    let n = Noise2::new(1.0, 1774);
    let mut o = vec![ground(base_dims(DIAM).2, 1.0, move |x, y| {
        let (u, w) = (x + 0.15 * y + 0.9, 2.9);
        let i = (u / w).floor();
        let edge = (w / 2.0 - (u - (i + 0.5) * w).abs()).min((modulo(y + 5.0 * (i * 2.4).sin(), 13.0) - 6.5).abs());
        0.38 + 0.05 * (i * 5.1).sin() + 0.04 * (u * 8.0 + 1.5 * n.at(u, y * 0.4)).sin() - 0.36 * bump(edge, 0.34)
    })];
    let flat = |x: f64, y: f64, z: f64| Local(at(x, y, z), M3::ID, 1.0);
    // standing boards: the grain runs up
    let upright = M3([v(1.0, 0.0, 0.0), UP, v(0.0, -1.0, 0.0)]);
    let post = |x: f64, y: f64, z: f64| Local(at(x, y, z), upright, 1.0);
    o.push(boards(cfg, flat(-5.05, -1.4, TABLE - 0.6), v(4.15, 6.0, 0.6), 3, 1));
    for (y, k) in [(-5.4, 2), (2.6, 3)] {
        o.push(boards(cfg, post(-5.0, y, TABLE / 2.0 - 0.4), v(2.3, TABLE / 2.0 - 0.1, 0.55), 1, k));
        o.push(boards(cfg, flat(-5.0, y, 0.6), v(3.1, 0.8, 0.5), 1, k + 10));
    }
    o.push(boards(cfg, flat(-5.0, -1.4, 3.4), v(0.5, 5.2, 0.7), 1, 4));
    o.push(boards(cfg, flat(2.9, 0.0, BENCH - 0.5), v(2.0, 8.4, 0.5), 1, 5));
    for (y, k) in [(-5.6, 6), (5.6, 7)] {
        o.push(boards(cfg, post(2.9, y, BENCH / 2.0 - 0.3), v(1.5, BENCH / 2.0 - 0.1, 0.55), 1, k));
    }
    // rushes on the floor
    let r = cfg.pick(0.27, 0.42);
    for (x, y, a, l) in [(7.6, -2.2, 0.5, 3.2), (7.2, 0.6, 1.9, 2.8), (6.9, 3.6, 1.1, 3.4), (8.9, 0.9, 1.5, 2.6), (-0.1, -8.0, 0.2, 2.9), (0.2, 8.6, 2.8, 3.0), (-3.4, 7.8, 0.4, 3.2), (5.8, -7.4, 2.3, 2.6)] {
        let d = v(f64::cos(a), f64::sin(a), 0.0) * (l / 2.0);
        let c = at(x, y, 0.5);
        o.push(add(curve(&[c - d, c + d.cross(UP) * 0.12 + UP * 0.08, c + d], &[r, r, cfg.pick(0.25, 0.4)]), 0.08));
    }
    bone(cfg, &mut o, at(7.4, -5.0, 0.85), v(0.55, 0.84, 0.05), 1.0);
    o
}

/// Gnawed bone: a shaft with two knobs at either end.
fn bone(cfg: &Cfg, o: &mut Vec<Op>, c: V3, d: V3, s: f64) {
    let d = d.unit();
    let side = d.cross(UP).unit();
    let r = cfg.pick(0.38, 0.5) * s;
    o.push(add(curve(&[c - d * (1.7 * s), c + side * (0.12 * s), c + d * (1.7 * s)], &[r * 1.15, r, r * 1.15]), 0.08));
    for a in SIDES {
        for b in SIDES {
            o.push(add(Sphere(c + d * (a * 1.85 * s) + side * (b * 0.42 * s), 0.55 * s), 0.12));
        }
    }
}

/// On the table: a plate with a joint of meat, the mug that her boot tipped over, and the mouse.
fn supper(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    let top = |x: f64, y: f64, z: f64| at(x, y, TABLE + z);
    let c = top(-7.0, 1.7, 0.0);
    o.push(add(Disc(c - UP * 0.2, c + UP * 0.45, 2.15, 0.15), 0.05));
    o.push(add(hoop(c + UP * 0.5, UP, 1.95, cfg.pick(0.27, 0.4)), 0.08));
    // the joint, its bone toward the edge of the table
    let (m, d) = (c + v(0.45, 0.1, 1.05), v(-0.86, 0.45, 0.22).unit());
    o.push(add(Ellipsoid(m, v(0.98, 0.9, 1.35), basis(d, UP)), 0.05));
    o.push(add(Cone(m + d * 0.8, m + d * 2.3, 0.6, cfg.pick(0.38, 0.5)), 0.2));
    for a in SIDES {
        o.push(add(Sphere(m + d * 2.45 + d.cross(UP).unit() * (0.33 * a), 0.48), 0.1));
    }
    if !cfg.fdm {
        // a bite out of it, and cuts across the crust
        o.push(sub(Sphere(m + v(0.75, -0.75, 0.55), 0.55), 0.06));
        for t in [-0.35, 0.15, 0.6] {
            let q = |a: f64| m + d * t + (UP * a.cos() + d.cross(UP).unit() * a.sin()) * 0.98;
            o.push(sub(curve(&[q(-0.1), q(0.45), q(0.95)], &[0.13]), 0.04));
        }
    }

    // mug: staves and two hoops, lying on its side with the mouth toward the front edge
    let l = Local(top(-6.7, -4.0, 1.12), basis(v(0.28, -0.96, -0.03), UP), 1.0); // z out of the mouth
    let staves = move |p: V3| {
        let q = l.r.inv(p - l.c);
        let r = q[0].hypot(q[1]);
        let i = modulo(q[1].atan2(q[0]) / PI * 5.5, 1.0) - 0.5;
        smax((r - 1.18 + 0.12 * bump(0.5 - i.abs(), 0.2)) * 0.85, q[2].abs() - 1.4, 0.1)
    };
    let e = V3::splat(2.0);
    o.push(add(Func(staves, l.c - e, l.c + e), 0.04));
    for z in [-0.9, 0.85] {
        o.push(add(hoop(l.p(0.0, 0.0, z), l.dir(0.0, 0.0, 1.0), 1.14, cfg.pick(0.26, 0.38)), 0.04));
    }
    o.push(sub(Cone(l.p(0.0, 0.0, -0.3), l.p(0.0, 0.0, 2.0), 0.78, 0.84), 0.05));
    o.push(add(l.tube(&[[-0.95, 0.4, 0.85], [-1.85, 0.7, 0.65], [-1.9, 0.7, -0.6], [-0.95, 0.4, -0.85]], &[cfg.pick(0.32, 0.45)]), 0.08));
    // the beer runs to the edge and over it
    let run = [top(-6.4, -5.2, 0.05), top(-6.1, -6.4, 0.05), top(-6.0, -7.3, 0.0), top(-6.0, -7.55, -0.7), top(-5.95, -7.5, -1.7)];
    o.push(add(curve(&run, &[0.6, 0.75, 0.5, 0.42, 0.48]), 0.15));
    o.push(add(Ellipsoid(top(-6.2, -6.1, 0.0), v(1.25, 0.75, 0.26), M3::ID), 0.15));

    // the mouse looks up at her, the crumb still in its paws
    let l = Local(top(-2.6, -6.2, 0.1), rot(-8.0, 0.0, 112.0), 0.9);
    o.extend(mouse(cfg, &l, &[[0.0, 0.7, 0.25], [0.5, 1.35, 0.15], [1.3, 1.3, 0.12], [1.75, 0.6, 0.12]]));
    // crumbs
    for (x, y) in [(-3.9, -6.6), (-4.4, -5.6), (-1.6, -4.9), (-4.6, 3.3)] {
        o.push(add(Sphere(top(x, y, 0.12), cfg.pick(0.32, 0.42)), 0.06));
    }
    o
}

// ---------------------------------------------------------------- the skald
/// Skirt of the dress, drawn tight between her thighs by the raised knee; cut off square at the hem.
fn skirt(cfg: &Cfg, j: &Joints) -> Op {
    let line = |sx: f64, t: f64| mix(j.hip[sx], j.knee[sx], t);
    let spans: Vec<(V3, V3)> = linspace(-0.1, 1.05, 9).map(|t| (line(-1.0, t), line(1.0, t))).collect();
    let mid = mix(line(-1.0, 0.86), line(1.0, 0.86), 0.5);
    let down = ((j.knee[-1.0] - j.hip[-1.0]).unit() + (j.knee[1.0] - j.hip[1.0]).unit()).unit();
    let across = (line(1.0, 0.86) - line(-1.0, 0.86)).unit();
    let amp = cfg.pick(0.24, 0.3);
    let n = cfg.pick(2.7, 1.9);
    let cloth = move |p: V3| {
        let d = spans.iter().enumerate().map(|(i, &(a, b))| {
            let q = p - a;
            let t = (q.dot(b - a) / (b - a).dot(b - a)).clamp(0.0, 1.0);
            (q - (b - a) * t).len() - 1.85 - 0.045 * i as f64
        }).reduce(|a, b| smin(a, b, 0.5)).expect("spans");
        let z = (p - mid).dot(down); // 0 at the hem, negative above it
        let u = (p - mid).dot(across);
        let fold = amp * step(-7.0, -0.5, z) * ((n * u + 0.25 * z).sin() + 0.4 * (1.7 * n * u + 1.0).sin());
        // woven band above the hem
        let band = 0.17 * step(-1.75, -1.6, z);
        smax((d - fold - band) * 0.8, z, 0.12)
    };
    let (lo, hi) = bounds(SIDES.map(|sx| Cone(j.hip[sx], j.knee[sx], 3.4, 3.4).bbox()));
    add(Func(cloth, lo, hi), 0.45)
}

fn body(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let c = |x: f64, y: f64, z: f64| j.chest + j.rc * (v(x, y, z) * S);
    let w = |x: f64, y: f64, z: f64| j.pelvis + j.rp * (v(x, y, z) * S);
    let mut o = vec![
        add(Ellipsoid(w(0.0, 0.1, 0.2), v(2.75, 2.1, 1.9) * S, j.rp), 0.0),
        add(Ellipsoid(w(0.0, 0.0, 2.6), v(2.2, 1.75, 2.2) * S, j.rp), 1.1),
        add(Ellipsoid(c(0.0, 0.05, 0.0), v(2.6, 1.95, 2.8) * S, j.rc), 1.0),
        add(Ellipsoid(c(0.0, 0.3, 2.0), v(3.45, 1.55, 1.15) * S, j.rc), 0.9),
        add(Cone(c(0.0, 0.35, 2.3), j.neck + j.rh * v(0.0, 0.1, 1.2), 1.05 * S, 0.88 * S), 0.6),
    ];
    for sx in SIDES {
        o.push(add(Ellipsoid(c(sx * 1.15, -1.2, 0.55), v(1.2, 1.0, 1.15) * S, j.rc), 0.7));
    }
    o.push(skirt(cfg, j));
    for sx in SIDES {
        // sleeves of the underdress, gathered at the wrist
        o.extend(pose::arm(j, sx, 1.1, false));
        let (e, a) = (j.elbow[sx], j.wrist[sx]);
        o.push(add(hoop(mix(e, a, 0.9), a - e, 0.72 * S, cfg.pick(0.34, 0.45)), 0.08));
        for t in [0.12, 0.3] {
            // the cloth creases inside the elbow
            let inner = ((j.sh[sx] - e).unit() + (a - e).unit()).unit();
            let q = mix(e, a, t);
            let side = (a - e).cross(inner).unit();
            o.push(sub(curve(&[q + side * 0.95, q + inner * 0.95, q - side * 0.95], &[0.08, 0.19, 0.08]), 0.2));
        }
        o.extend(bandit::leg_ops(j, sx, 1.03));
        let sole = H - 0.06 + if sx < 0.0 { TABLE } else { BENCH };
        let (b, d) = bandit::boot_ops(cfg, j, sx, sole, 0.45, true, 0.3);
        o.extend(b);
        o.extend(d);
    }
    o
}

fn head(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.head, j.rh, j.hs);
    let mut o = vec![
        add(l.ell([0.0, 0.2, 0.2], [1.8, 2.15, 2.1]), 0.35),
        add(l.ell([0.0, -0.72, -0.85], [1.42, 1.35, 1.65]), 0.6),
        // the jaw is dropped: she sings it out
        add(l.sphere([0.0, -1.5, -2.3], 0.46), 0.5),
        add(l.ell([0.0, -1.6, -1.45], [0.75, 0.55, 0.75]), 0.4),
    ];
    for sx in SIDES {
        o.push(add(l.sphere([sx * 0.92, -1.42, -0.68], 0.52), 0.4));
        o.push(sub(l.ell([sx * 0.68, -2.2, 0.05], [0.5, 0.36, 0.36]), 0.22));
        o.push(add(l.ell([sx * 0.68, -1.76, 0.04], [0.42, 0.32, 0.36]), 0.04));
        if !cfg.fdm {
            o.push(sub(l.sphere([sx * 0.68 - 0.05, -2.12, 0.08], 0.16), 0.02));
            for (h, r) in [(0.36, 0.12), (-0.33, 0.09)] {
                let lid: Vec<[f64; 3]> = linspace(-80.0, 80.0, 7).map(|a: f64| { let (n, c) = a.to_radians().sin_cos(); [sx * (0.68 + 0.45 * n), -2.02 + 0.2 * n.abs(), 0.04 + h * c] }).collect();
                o.push(add(l.tube(&lid, &[r]), 0.03));
            }
        }
        // brows raised high
        let brow: Vec<[f64; 3]> = linspace(0.25, 1.25, 6).map(|x: f64| [sx * x, -1.98 + 0.27 * x * x, 0.62 + 0.24 * (PI * x / 1.4).sin()]).collect();
        o.push(add(l.tube(&brow, &[cfg.pick(0.12, 0.24), cfg.pick(0.14, 0.26), cfg.pick(0.08, 0.2)]), 0.08));
        o.push(add(l.sphere([sx * 0.21, -2.2, -0.66], 0.19), 0.1));
        // ears, half under the hair
        o.push(add(l.ell_r([sx * 1.85, 0.1, -0.3], [cfg.pick(0.3, 0.45), 0.45, 0.65], rot(-12.0, 0.0, sx * 18.0)), 0.12));
        // ear ring
        o.push(add(l.sphere([sx * 1.92, 0.0, -1.15], cfg.pick(0.32, 0.45)), 0.08));
    }
    o.push(add(l.cone([0.0, -1.9, 0.3], [0.0, -2.38, -0.54], 0.2, 0.23), 0.16));
    o.push(add(l.sphere([0.0, -2.38, -0.58], 0.25), 0.1));
    // open mouth: lips round it, the upper teeth
    let lips: Vec<[f64; 3]> = linspace(0.0, 2.0 * PI, 17).map(|a| [0.5 * a.sin(), -2.03 + 0.12 * a.sin().powi(2), -1.52 + 0.46 * a.cos()]).collect();
    o.push(add(l.tube(&lips, &[cfg.pick(0.15, 0.22)]), 0.08));
    o.push(sub(l.ell([0.0, -2.15, -1.54], [0.42, 0.62, 0.38]), 0.05));
    if !cfg.fdm {
        o.push(add(l.cuboid([0.0, -1.86, -1.22], [0.32, 0.14, 0.13], 0.05), 0.03));
        o.push(add(l.ell([0.0, -1.7, -1.82], [0.27, 0.3, 0.12]), 0.05)); // tongue
    }
    // hair combed back from a middle parting
    let teeth = cfg.pick(12.0, 7.0);
    let depth = 0.1;
    let hair = move |p: V3| {
        let q = l.r.inv(p - l.c) / l.s;
        let e = v(q[0] / 2.08, (q[1] - 0.6) / 2.3, (q[2] - 0.5) / 2.2);
        let comb = depth * (teeth * q[2].atan2(q[1] - 0.3)).sin() * step(0.2, 0.8, q[0].abs());
        let part = 0.2 * bump(q[0], 0.3) * step(1.2, 0.2, q[1]);
        ((e.len() - 1.0) * 2.05 - comb + part) * 0.8 * l.s
    };
    let e = V3::splat(3.2);
    o.push(add(Func(hair, l.c - e, l.c + e), 0.06));
    o.push(add(l.ell([0.0, 1.4, -0.9], [1.7, 1.3, 1.6]), 0.4));
    // a plait laid round the head like a crown
    let w = cfg.pick(0.5, 0.6);
    for i in 0..cfg.choose(22, 15) {
        let a = i as f64 / cfg.pick(22.0, 15.0) * 2.0 * PI;
        let (s, c) = a.sin_cos();
        let q = [2.0 * s, 0.5 - 2.2 * c, 1.35 + 0.28 * c];
        let m = basis(v(c, 2.2 * s / 2.0, 0.45), v(s, -c, 0.3));
        o.push(add(l.ell_r(q, [w * 0.72, w * 0.8, w * 1.05], m), cfg.pick(0.04, 0.12)));
    }
    o
}

/// Two long plaits: one over her breast, the other thrown back over the fur by the turn of her head.
fn plaits(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.head, j.rh, j.hs);
    let c = |x: f64, y: f64, z: f64| j.chest + j.rc * (v(x, y, z) * S);
    let w = cfg.pick(0.72, 0.85);
    let mut o = plait(cfg, &[l.p(-1.65, 0.3, -1.1), l.p(-1.75, -0.2, -2.3), c(-1.35, -2.15, 2.5), c(-0.7, -2.3, 1.1), c(-0.3, -2.2, -0.5)], j.rc * v(-0.2, -1.0, 0.1), w);
    let back = [l.p(1.6, 1.1, -1.0), l.p(1.9, 1.6, -2.3), c(2.7, 2.4, 2.9), c(4.1, 3.0, 2.1), c(5.3, 3.0, 0.6)];
    o.extend(plait(cfg, &back, v(0.4, 0.6, 0.7), w));
    o
}

/// Half of the front that the cloak leaves open, in degrees, at a height.
fn opening(z: f64) -> f64 {
    interp(z, &[(7.0, 104.0), (22.0, 96.0), (26.0, 64.0), (28.5, 38.0)])
}

fn cloak_shape(cfg: &Cfg) -> Gown<impl Fn(f64, f64) -> f64 + Send + Sync> {
    let n = cfg.pick(9.0, 7.0);
    Gown {
        rows: vec![
            [5.5, 5.5, 4.0, 1.7, 1.3],
            [13.0, 4.7, 3.5, 1.0, 0.7],
            [19.0, 4.1, 3.0, 0.4, 0.25],
            [24.0, 4.1, 2.75, 0.0, 0.0],
            [26.4, 4.3, 2.45, 0.0, 0.1],
            [27.6, 3.7, 2.25, 0.0, 0.2],
            [28.3, 2.9, 2.0, 0.0, 0.3],
        ],
        folds: move |a: f64, z: f64| {
            let amp = interp(z, &[(6.5, 0.55), (15.0, 0.38), (24.0, 0.14), (28.0, 0.0)]);
            amp * ((n * a + 0.07 * z).sin() + 0.4 * (1.8 * n * a - 0.1 * z + 0.8).sin())
        },
        frame: Local(at(0.7, 1.9, 0.0), M3::ID, 1.0),
    }
}

/// Cloak of heavy wool, open in front; the wolf fur lies round her shoulders and down both edges.
fn cloak(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let g = cloak_shape(cfg);
    let (lo, hi) = g.bbox();
    let wall = cfg.pick(0.95, 1.15);
    let cloth = move |p: V3| {
        let d = g.at(p);
        let q = p - g.frame.c;
        let z = q[2];
        let r = q[0].hypot(q[1]);
        let open = (opening(z).to_radians() - q[0].atan2(-q[1]).abs()) * r.min(5.0) * 0.8;
        // the hem clears the table on her right and hangs lower on her left
        let hem = 9.4 - 0.3 * q[0] + 0.25 * (1.3 * q[0] + 0.6 * q[1]).sin() - z;
        smax(smax(d, -(d + wall), 0.2), smax(open, hem * 0.9, 0.2), 0.25)
    };
    let mut o = vec![add(Func(cloth, lo, hi), 0.12)];
    // fur: a roll that dips over the breast, covered with tufts
    let c = |x: f64, y: f64, z: f64| j.chest + j.rc * (v(x, y, z) * S);
    let ring = |a: f64| c(3.0 * a.sin(), 0.45 - 1.85 * a.cos(), 2.75 - 0.95 * a.cos());
    let line: Vec<V3> = linspace(0.0, 2.0 * PI, 41).map(ring).collect();
    o.push(add(Tube::new(&line, &[0.78; 41], true), 0.25));
    let (n, r) = cfg.choose((26, 0.36), (14, 0.55));
    let end = cfg.pick(0.25, 0.45);
    for (k, lift) in [70.0f64, 25.0, -20.0].into_iter().enumerate() {
        for i in 0..n {
            let a = (i as f64 + 0.5 * (k % 2) as f64) / n as f64 * 2.0 * PI + 0.08 * (i as f64 * 2.3).sin();
            let out = j.rc * v(a.sin(), -a.cos(), 0.0);
            let (s, u) = lift.to_radians().sin_cos();
            let q = ring(a) + out * (0.62 * u) + UP * (0.62 * s);
            let sweep = j.rc * v(a.cos(), a.sin(), 0.0) * (0.35 * (i as f64 * 1.7).sin());
            let d = (out * (0.9 - 0.4 * u) - UP * (0.9 - 0.5 * s) + sweep).unit() * (1.35 + 0.25 * (i as f64 * 3.1).sin());
            o.push(add(curve(&[q, q + d * 0.55 + out * 0.12, q + d], &[r, r * 0.95, end]), cfg.pick(0.1, 0.2)));
        }
    }
    let g = cloak_shape(cfg);
    for sx in SIDES {
        let mut z = 25.0;
        while z > 11.5 - 2.0 * (sx + 1.0) {
            let deg = sx * (opening(z) + 3.0);
            let (q, out) = g.on(deg, z, -0.25);
            for (t, y) in [(-1.0, 0.0), (1.0, 0.5)] {
                // toward the opening and toward the back
                let along = UP.cross(out).unit() * t;
                let d = -UP + along * 0.35 + out * 0.2;
                let q = q + along * 0.3 - UP * y;
                o.push(add(curve(&[q, q + d * 0.7 + out * 0.1, q + d * 1.25], &[r * 1.15, r, end]), cfg.pick(0.12, 0.2)));
            }
            z -= cfg.pick(1.0, 1.5);
        }
    }
    o
}

/// Belt, brooches with their beads, straps and the paint on her cheeks: laid on the finished surface.
fn trimmings(cfg: &Cfg, f: &mut Field, j: &Joints) -> Result<()> {
    let miss = "Skald: no surface under a trimming";
    let c = |x: f64, y: f64, z: f64| j.chest + j.rc * (v(x, y, z) * S);
    let front = j.rc * v(0.0, -1.0, 0.0);
    // belt: two cords and a ring
    let waist = j.pelvis + j.rp * v(0.0, 0.0, 2.3 * S);
    let ring = surface_ring(f, waist, j.rp * UP, j.rp * v(0.0, -1.0, 0.0), 48, 0.02, 3.4, None);
    if ring.len() < 40 {
        return Err(miss.into());
    }
    let r = cfg.pick(0.27, 0.42);
    let closed: Vec<V3> = ring.iter().chain(ring.first()).copied().collect();
    for h in cfg.choose(vec![-0.24, 0.24], vec![0.0]) {
        let p: Vec<V3> = closed.iter().map(|&q| q + UP * h).collect();
        f.add(Tube::new(&p, &vec![r; p.len()], true), 0.06);
    }
    f.add(hoop(ring[0] + front * 0.12, front, 0.55, cfg.pick(0.25, 0.4)), 0.05);
    // brooches
    for sx in SIDES {
        let q = f.surface_point(c(sx * 1.75, 0.0, 1.45), front, 4.0).ok_or(miss)?;
        f.add(Ellipsoid(q, v(0.62, 0.82, 0.42), basis(front, UP)), 0.05);
        if !cfg.fdm {
            f.add(Sphere(q + front * 0.38, 0.22), 0.04);
            f.sub(hoop(q + front * 0.36, front, 0.4, 0.07), 0.03);
        }
        // strap of the apron over the shoulder, up into the fur
        let strap: Option<Vec<V3>> = [1.7, 2.1, 2.5].iter().map(|&z| f.surface_point(c(sx * 1.8, 0.2, z), front, 4.0)).collect();
        f.add(curve(&strap.ok_or(miss)?, &[cfg.pick(0.34, 0.45)]), 0.08);
    }
    // two strings of beads from brooch to brooch
    for (sag, n) in cfg.choose(vec![(0.9, 9), (2.1, 11)], vec![(1.6, 7)]) {
        for t in linspace(0.06, 0.94, n) {
            let x = 1.75 * (2.0 * t - 1.0);
            let z = 1.05 - sag * 4.0 * t * (1.0 - t);
            let q = f.surface_point(c(x, 0.0, z), front, 4.0).ok_or(miss)?;
            f.add(Sphere(q + front * 0.05, cfg.pick(0.27, 0.42)), 0.04);
        }
    }
    // three strokes of paint on each cheek
    let l = Local(j.head, j.rh, j.hs);
    for sx in SIDES {
        for k in 0..cfg.choose(3, 2) {
            let z = -0.42 - cfg.pick(0.3, 0.5) * k as f64;
            let p: Vec<V3> = [0.62, 0.95, 1.3].iter().filter_map(|&x| f.surface_point(l.p(sx * x * 0.7, -0.4, z), l.dir(sx * x * 0.35, -1.0, 0.0), 3.0)).collect();
            if p.len() == 3 {
                f.sub(curve(&p, &[cfg.pick(0.1, 0.16)]), 0.03);
            }
        }
    }
    Ok(())
}

// ---------------------------------------------------------------- what she holds
/// Small harp: sound box against her ribs, bowed pillar, carved neck, and her fist round the pillar.
fn harp_ops(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let line = |p: &[(f64, f64)]| p.iter().map(|&(a, b)| harp(a, b, 0.0)).collect::<Vec<_>>();
    let mut o = vec![
        add(curve(&line(&[(0.15, 0.0), (-0.75, 3.5), (-1.6, 7.0)]), &[1.0, 0.85, 0.65]), 0.1),
        add(Ellipsoid(harp(0.35, 0.0, 0.0), v(1.15, 1.0, 0.8), basis(UP, v(-0.37, -0.93, 0.0))), 0.25),
        add(curve(&line(&[(0.5, 0.1), (1.75, 1.7), (2.62, 3.9), (3.2, 6.0), (3.4, 7.7)]), &[0.7, 0.55, 0.5, 0.52, 0.6]), 0.2),
        add(curve(&line(&[(-1.6, 7.0), (-0.7, 7.95), (1.2, 7.35), (3.4, 7.9)]), &[0.62, 0.6, 0.55, 0.62]), 0.2),
    ];
    // sound holes
    if !cfg.fdm {
        for t in [0.3, 0.62] {
            o.push(sub(Sphere(harp(0.15 - 1.75 * t, 7.0 * t, 1.0), 0.3), 0.03));
        }
    }
    // strings, each with its peg
    let r = cfg.pick(0.25, 0.45);
    for (t, a) in cfg.choose(vec![(0.2, 2.35), (0.4, 1.5), (0.6, 0.65), (0.8, -0.2)], vec![(0.28, 2.0), (0.62, 0.45)]) {
        let b = 7.55;
        o.push(add(Cone(harp(0.15 - 1.75 * t, 7.0 * t, 0.0), harp(a, b, 0.0), r, r), 0.05));
        o.push(add(Cone(harp(a, b, 0.0), harp(a, b + 0.95, 0.0), cfg.pick(0.27, 0.42), cfg.pick(0.27, 0.42)), 0.06));
    }
    // the pillar ends in a raven's head
    let h = harp(3.65, 8.5, 0.0);
    let d = v(0.93, -0.37, -0.12).unit();
    o.push(add(Ellipsoid(h, v(0.68, 0.72, 0.85), basis(d, UP)), 0.3));
    o.push(add(Cone(h + d * 0.5, h + d * 1.75 - UP * 0.25, 0.42, cfg.pick(0.26, 0.42)), 0.1));
    if !cfg.fdm {
        for s in SIDES {
            o.push(sub(Sphere(h + d * 0.35 + UP * 0.2 + v(-0.37, -0.93, 0.0) * (0.68 * s), 0.16), 0.03));
        }
    }
    let (axis, e) = (harp(2.95, 5.0, 0.0) - harp(2.15, 2.75, 0.0), j.elbow[1.0]);
    let c = harp(2.62, 3.9, 0.0);
    let out = (e - c).unit() * 0.7 + v(0.93, -0.37, 0.0) * 0.6;
    o.extend(grip(cfg, c, axis, out, 0.52, 0.95, 1.0));
    o.push(add(Cone(j.wrist[1.0], c + out.perp(axis.unit()).unit() * 0.95, 0.6, 0.55), 0.25));
    o
}

/// Drinking horn with a metal rim and tip, her fist round it, and the mead that leaves it. `finish` cuts the figure to the
/// width of its base: the mead has to end before that.
fn horn_ops(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let d = HORN_UP.unit();
    let side = v(0.86, 0.48, 0.63).perp(d).unit(); // the horn curves back over the wrist
    let p = |t: f64, bend: f64| HORN + d * t + side * bend;
    let line = [p(-3.0, 1.3), p(-1.6, 0.35), p(0.0, 0.0), p(1.6, 0.1), p(3.0, 0.45)];
    let mut o = vec![add(curve(&line, &[cfg.pick(0.34, 0.5), 0.55, 0.74, 1.0, 1.3]), 0.05)];
    let up = (line[4] - line[3]).unit();
    let m = line[4];
    o.push(add(Sphere(line[0], cfg.pick(0.5, 0.62)), 0.06));
    for (t, r) in [(-0.15, 1.3), (-0.75, 1.17)] {
        o.push(add(hoop(m + up * t, up, r, cfg.pick(0.27, 0.4)), 0.05));
    }
    // cut the mouth flat, then let the mead heap up in it
    o.push(sub(Disc(m + up * 0.12, m + up * 2.2, 2.2, 0.05), 0.04));
    // the big wave, a smaller one beside it, and drops at their ends
    let fling = v(-0.9, -0.38, 0.0).unit();
    let q = |a: f64, b: f64, c: f64| m + fling * (0.8 * a) + UP * b + fling.cross(UP).unit() * c;
    o.push(add(curve(&[m - up * 0.4, q(0.35, 1.0, 0.0), q(1.6, 1.75, 0.1), q(2.8, 1.35, 0.0), q(3.3, 0.45, -0.1)], &[1.05, 0.9, 0.68, 0.52, cfg.pick(0.38, 0.52)]), 0.15));
    for s in SIDES {
        let tip = q(1.3 - 0.4 * s, 2.0 + 0.3 * s, 1.5 * s);
        o.push(add(curve(&[m, q(0.4, 1.05, 0.5 * s), tip], &[0.75, 0.55, cfg.pick(0.34, 0.5)]), 0.25));
        o.push(add(Sphere(tip, cfg.pick(0.45, 0.58)), 0.12));
    }
    o.push(add(Sphere(q(3.35, 0.35, -0.1), 0.6), 0.15));
    o.push(add(curve(&[q(1.9, 1.7, 0.1), q(2.5, 2.3, 0.2), q(3.2, 2.45, 0.2)], &[0.55, 0.42, cfg.pick(0.34, 0.5)]), 0.25));
    o.push(add(Sphere(q(3.25, 2.45, 0.2), cfg.pick(0.45, 0.58)), 0.12));

    let e = j.elbow[-1.0];
    let out = (e - HORN).unit() * 0.8 + v(-0.3, 0.5, -0.1);
    o.extend(grip(cfg, HORN, d, out, 0.76, 0.98, 1.0));
    o.push(add(Cone(j.wrist[-1.0], HORN + out.perp(d).unit() * 1.2, 0.62, 0.6), 0.25));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let j = joints();
    let mut skin = body(cfg, &j);
    skin.extend(head(cfg, &j));
    let mut rest = hall(cfg);
    rest.extend(supper(cfg));
    rest.extend(cloak(cfg, &j));
    rest.extend(plaits(cfg, &j));
    rest.extend(harp_ops(cfg, &j));
    rest.extend(horn_ops(cfg, &j));
    let (lo, hi) = bounds([ops_bounds(&skin), ops_bounds(&rest)]);
    let mut f = Field::new(v(lo[0] - 0.6, lo[1] - 0.6, H - 0.7), hi + V3::splat(0.6), cfg.vox(0.11));
    f.apply_ops(&skin);
    trimmings(cfg, &mut f, &j)?; // while nothing else hides her
    f.apply_ops(&rest);
    Ok(finish(cfg, f, DIAM)?.into())
}

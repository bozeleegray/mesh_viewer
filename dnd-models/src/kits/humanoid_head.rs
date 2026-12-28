//! Heads of the people in `humanoid.rs`: faces, ears, hair, beards and headgear, round a skull at the origin with a radius
//! of about 3 mm.
use super::baseline::SIDES;
use super::held::rivet;
use super::humanoid::{Beard, Ears, Face, Hair, Hat, Person};
use super::node::*;
use super::relief::{fur, masked, scales, spots};
use crate::Cfg;
use crate::geom::{M3, UP, V3, linspace, v};
use crate::rng::Rng;
use std::f64::consts::PI;

const X: V3 = v(1.0, 0.0, 0.0);
const Y: V3 = v(0.0, 1.0, 0.0);
const O: V3 = v(0.0, 0.0, 0.0);

fn pair(f: impl Fn(f64) -> Node) -> Vec<Node> {
    SIDES.map(f).into()
}

#[derive(Clone, Copy, PartialEq)]
enum Pupil {
    Round,
    Slit,
}

/// Eyeball between lids of the thickness t.
fn eye(c: V3, r: f64, t: f64, pupil: Pupil) -> Node {
    let lid = |t: f64, z: f64, n: f64| sphere(c, r + t).and(plane(c + v(0.0, 0.0, z), v(0.0, 0.0, n)));
    let hole = match pupil {
        Pupil::Round => sphere(c - v(0.0, r * 1.02, 0.0), r * 0.28),
        Pupil::Slit => ellipsoid(c - v(0.0, r, 0.0), v(0.055, 0.12, r * 0.75)),
    };
    join(vec![sphere(c, r), lid(t, r * 0.35, -1.0), lid(t * 0.7, -r * 0.55, 1.0)], 0.0).minus(vec![hole], 0.0)
}

/// Face and skull of a human; an orc has a heavier jaw, a broad nose and tusks, a goblin a wide head with a long nose.
fn manlike(kind: Face) -> Node {
    let (orc, goblin) = (kind == Face::Orc, kind == Face::Goblin);
    let o = |other: f64, orc_: f64| if orc { orc_ } else { other };
    let g = |other: f64, goblin_: f64| if goblin { goblin_ } else { other };
    let mut p = vec![
        ellipsoid(v(0.0, 0.25, 0.3), v(g(2.75, 3.0), g(2.9, 3.0), g(3.0, 2.9))),
        ellipsoid(v(0.0, -0.85 - o(0.0, 0.25), -1.35), v(o(2.15, 2.55), 2.0, 1.65)),
    ];
    p.extend(pair(|s| ellipsoid(v(s * 1.4, -2.0, -0.15), v(0.75, 0.62, 0.55)))); // cheekbones
    p.push(sphere(v(0.0, -2.35 - o(0.0, 0.25), -2.2), o(0.7, 0.85))); // chin
    p.push(tube_by(&[v(-1.5, -2.35, 0.82), v(0.0, -2.75, 0.95), v(1.5, -2.35, 0.82)], 4, |_| o(0.3, 0.48)));
    let head = join(p, 0.7).minus(pair(|s| ellipsoid(v(s * 0.95, -2.75, 0.22), v(0.6, 0.55, 0.42))), 0.25);
    let nose = if goblin {
        tube(&[v(0.0, -2.75, 0.4), v(0.0, -3.6, -0.3), v(0.0, -4.3, -0.9)], &[0.35, 0.42, 0.22], 4)
    } else if orc {
        let mut n = vec![capsule(v(0.0, -2.8, 0.4), v(0.0, -3.25, -0.6), 0.32, 0.5)];
        n.extend(pair(|s| sphere(v(s * 0.45, -3.05, -0.75), 0.36)));
        join(n, 0.2)
    } else {
        let mut n = vec![capsule(v(0.0, -2.75, 0.45), v(0.0, -3.25, -0.62), 0.25, 0.36), sphere(v(0.0, -3.3, -0.72), 0.38)];
        n.extend(pair(|s| sphere(v(s * 0.33, -3.02, -0.85), 0.27)));
        join(n, 0.18)
    };
    let (back, mouth) = (o(0.0, 0.2), g(0.72, 1.2));
    let upper = ellipsoid(v(0.0, -2.9 - back, -1.55), v(mouth, 0.3, 0.17));
    let lower = ellipsoid(v(0.0, -2.85 - back, -1.86), v(mouth * 0.85, 0.3, 0.2));
    let mut cuts = vec![ellipsoid(v(0.0, -3.1 - back, -1.7), v(mouth + 0.08, 0.3, 0.055))];
    cuts.extend(pair(|s| sphere(v(s * 0.22 * o(1.0, 1.4), -3.25, -1.06), 0.12))); // nostrils
    let mut p = vec![join(vec![head, nose, upper, lower], 0.2).minus(cuts, 0.04)];
    let r = g(0.42, 0.5);
    p.extend(pair(|s| eye(v(s * 0.95, -2.0 - r, 0.2), r, 0.12, Pupil::Round)));
    let head = join(p, 0.0);
    if !orc {
        return head;
    }
    let tusk = |s: f64| [v(s * 0.75, -2.85, -2.0), v(s * 0.85, -3.15, -1.3), v(s * 0.95, -3.05, -0.7)];
    let mut p = vec![head];
    p.extend(pair(|s| tube(&tusk(s), &[0.32, 0.25, 0.1], 3)));
    join(p, 0.08)
}

/// Head of a big cat with a ruff.
fn cat(cfg: &Cfg, open: bool) -> Node {
    let least = |r| super::humanoid::least(cfg, r, r);
    let mut p = vec![ellipsoid(v(0.0, 0.2, 0.25), v(2.8, 2.7, 2.75)), ellipsoid(v(0.0, -1.8, 1.0), v(1.9, 1.2, 0.9))];
    p.extend(pair(|s| ellipsoid(v(s * 0.58, -2.55, -0.85), v(0.72, 0.62, 0.58)))); // whisker pads
    p.push(ellipsoid(v(0.0, -2.25, if open { -2.15 } else { -1.55 }), v(0.62, 0.62, 0.42))); // chin
    p.push(ellipsoid(v(0.0, -2.25, -0.25), v(0.75, 0.8, 0.55))); // muzzle
    let mut head = join(p, 0.55)
        .minus(vec![block(v(0.0, -3.15, -1.0), v(0.05, 0.5, 0.35), 0.0)], 0.08) // split lip
        .minus(vec![ellipsoid(v(0.0, -2.8, -1.28), v(1.05, 0.55, 0.06))], 0.05);
    if open {
        head = head.minus(vec![ellipsoid(v(0.0, -2.55, -1.65), v(0.75, 0.85, 0.42))], 0.1);
        let mut p = vec![head, ellipsoid(v(0.0, -2.5, -1.95), v(0.45, 0.55, 0.14))]; // tongue
        p.extend(pair(|s| capsule(v(s * 0.5, -2.85, -1.3), v(s * 0.48, -2.9, -1.85), least(0.2), 0.06)));
        p.extend(pair(|s| capsule(v(s * 0.42, -2.75, -2.0), v(s * 0.42, -2.82, -1.65), least(0.17), 0.05)));
        head = join(p, 0.04);
    }
    let socket = |s: f64| ellipsoid_on(v(s * 1.05, -2.45, 0.45), v(0.68, 0.55, 0.45), turn(Y, s * 12.0));
    let nose = prism(&[[-0.42, 0.2], [0.42, 0.2], [0.0, -0.32]], 0.4, turn(X, 75.0), v(0.0, -3.15, -0.38), 0.12);
    let mut p = vec![head.minus(pair(socket), 0.2), nose];
    p.extend(pair(|s| eye(v(s * 1.05, -2.0, 0.42), 0.5, 0.11, Pupil::Slit)));
    let mut p = vec![join(p, 0.05)];
    let mut ruff = Vec::new();
    for s in SIDES {
        // roots of the whiskers
        for (i, j) in (0..3).flat_map(|i| [(i, 0), (i, 1)]) {
            let (i, j) = (f64::from(i), f64::from(j));
            p.push(sphere(v(s * (0.45 + 0.24 * i), -3.02 + 0.12 * i, -0.72 - 0.22 * j), 0.1));
        }
        for (k, (y, z)) in [(-1.2, -0.6), (-0.6, -1.3), (0.1, -1.8), (-0.9, -1.6), (0.4, -0.9)].into_iter().enumerate() {
            let b = v(s * 2.1, y, z);
            let tip = b + v(s, 0.6, -0.6 - 0.15 * k as f64);
            ruff.push(tube(&[b, (b + tip) / 2.0 + v(s * 0.15, 0.0, 0.1), tip], &[0.55, 0.36, 0.1], 3));
        }
    }
    let mut p = vec![join(p, 0.0)];
    p.extend(ruff);
    // no fur on the eyes, the nose and the mouth
    let mask = |p: V3| {
        (((p[1] + 2.1) / 0.5).clamp(0.0, 1.0) + ((p[0].abs() - 1.7) / 0.4).clamp(0.0, 1.0)).clamp(0.0, 1.0)
    };
    let (hair, spot) = (fur(v(0.0, 0.6, -0.8), 0.22, 0.45, 3), spots(1.1, 0.1, 21, 0.6));
    join(p, 0.25).relief(0.34, masked(move |p| hair(p) + spot(p), mask))
}

/// Head of a dragon with six horns.
fn dragon() -> Node {
    let mut p = vec![
        ellipsoid(v(0.0, 0.2, 0.2), v(2.6, 2.9, 2.6)),
        capsule(v(0.0, -1.0, -0.2), v(0.0, -4.3, -0.8), 1.75, 1.0),
        capsule(v(0.0, -1.0, -1.4), v(0.0, -3.9, -1.65), 1.35, 0.75),
    ];
    p.extend(pair(|s| ellipsoid(v(s * 1.3, -1.7, 0.85), v(0.62, 0.9, 0.42)))); // brows
    let head = join(p, 0.6)
        .minus(vec![ellipsoid(v(0.0, -3.0, -1.18), v(1.4, 1.6, 0.07))], 0.04)
        .minus(pair(|s| sphere(v(s * 0.55, -5.15, -0.55), 0.22)), 0.0)
        .minus(pair(|s| ellipsoid(v(s * 1.3, -2.0, 0.35), v(0.5, 0.5, 0.38))), 0.15);
    let mut p = vec![head];
    p.extend(pair(|s| eye(v(s * 1.3, -1.75, 0.35), 0.38, 0.12, Pupil::Slit)));
    for s in SIDES {
        let q = |x: f64, y: f64, z: f64| v(s * x, y, z);
        p.push(tube(&[q(1.3, 0.9, 1.7), q(1.9, 2.6, 2.5), q(2.0, 4.3, 2.2)], &[0.62, 0.42, 0.12], 5));
        p.push(tube(&[q(2.0, 0.6, 0.2), q(3.0, 2.4, 0.0), q(3.3, 3.8, -0.6)], &[0.42, 0.34, 0.22], 4));
        p.push(tube(&[q(1.9, -1.6, -1.3), q(2.5, -0.6, -1.5), q(2.9, 0.3, -2.0)], &[0.34, 0.28, 0.2], 3));
    }
    p.push(tube(&[v(0.0, -1.5, 2.15), v(0.0, 0.5, 2.7), v(0.0, 2.6, 1.9)], &[0.5, 0.45, 0.22], 4)); // crest
    for s in SIDES {
        let y = |i: i32| -3.5 + 0.55 * f64::from(i);
        p.extend((0..3).map(|i| capsule(v(s * 0.9, y(i), -1.1), v(s * 0.95, y(i), -1.42), 0.2, 0.12)));
    }
    let skin = scales(O, v(0.0, -1.0, 0.2), UP, 2.2, 0.75, 0.14);
    join(p, 0.08).relief(0.14, masked(skin, |p| ((p[2] + 0.8) / 0.4).clamp(0.0, 1.0)))
}

fn bear() -> Node {
    let p = vec![
        ellipsoid(O, v(3.0, 2.9, 2.9)),
        ellipsoid(v(0.0, -2.4, -0.8), v(1.6, 1.4, 1.15)),
        ellipsoid(v(0.0, -1.8, 1.0), v(2.3, 0.9, 0.5)),
        ellipsoid(v(0.0, 0.7, 0.2), v(3.3, 2.8, 3.1)),
    ];
    let head = join(p, 0.6).minus(pair(|s| ellipsoid(v(s * 1.15, -2.45, 0.35), v(0.55, 0.5, 0.4))), 0.2);
    let mut p = vec![head, ellipsoid(v(0.0, -3.7, -0.45), v(0.62, 0.38, 0.4))];
    p.extend(pair(|s| eye(v(s * 1.15, -2.1, 0.33), 0.38, 0.12, Pupil::Round)));
    let head = join(p, 0.08)
        .minus(pair(|s| sphere(v(s * 0.25, -4.05, -0.55), 0.12)), 0.0)
        .minus(vec![ellipsoid(v(0.0, -3.2, -1.45), v(0.95, 0.5, 0.06))], 0.04);
    let mut p = vec![head];
    p.extend(pair(|s| capsule(v(s * 0.6, -3.35, -1.3), v(s * 0.62, -3.4, -2.0), 0.22, 0.06)));
    let hair = fur(v(0.0, 0.5, -0.8), 0.3, 0.6, 3);
    join(p, 0.0).relief(0.32, masked(hair, |p| ((p[1] + 2.6) / 0.5).clamp(0.0, 1.0)))
}

/// Ear of a cat with tufts of hair in it, and a nick on the left side.
fn cat_ear(s: f64) -> Node {
    let base = v(s * 1.65, 0.35, 2.0);
    let r = turn(UP, -s * 18.0) * turn(Y, s * 16.0);
    let upright = M3([r.0[0], r.0[2], r.0[1]]);
    let inner = prism(&[[-0.6, 0.25], [0.6, 0.25], [0.08, 2.15]], 0.6, upright, base + r * v(0.0, -0.4, 0.0), 0.0);
    let mut ear = prism(&[[-0.95, 0.0], [0.95, 0.0], [0.12, 2.75]], 0.55, upright, base, 0.2).minus(vec![inner], 0.1);
    for (x, z) in [(-0.2, 0.4), (0.2, 0.45), (0.0, 0.9)] {
        let b = base + r * v(x, -0.1, z);
        ear = join(vec![ear, capsule(b, b + r * v(x * 0.6, -0.55, 0.75), 0.22, 0.07)], 0.08);
    }
    if s > 0.0 { ear.minus(vec![sphere(base + r * v(0.75, 0.0, 1.25), 0.32)], 0.0) } else { ear }
}

fn ears(kind: Ears) -> Vec<Node> {
    match kind {
        Ears::None => Vec::new(),
        Ears::Human => pair(|s| {
            let hollow = ellipsoid(v(s * 2.95, 0.25, -0.1), v(0.18, 0.4, 0.6));
            ellipsoid(v(s * 2.72, 0.35, -0.15), v(0.42, 0.62, 0.88)).minus(vec![hollow], 0.1)
        }),
        Ears::Pointed(tip) => pair(|s| capsule(v(s * 2.6, 0.3, -0.3), v(s * tip[0], tip[1], tip[2]), 0.62, 0.15)),
        Ears::Goblin => pair(|s| {
            let flat = block_on(v(s * 4.2, 0.6, 0.5), v(2.3, 0.42, 2.0), turn(UP, s * 8.0), 0.0);
            capsule(v(s * 2.5, 0.4, 0.0), v(s * 6.2, 0.9, 1.1), 0.95, 0.2).and(flat)
        }),
        Ears::Cat => pair(cat_ear),
        Ears::Bear => pair(|s| {
            let hollow = ellipsoid(v(s * 2.3, 0.2, 2.55), v(0.5, 0.3, 0.5));
            ellipsoid(v(s * 2.3, 0.6, 2.5), v(0.9, 0.55, 0.85)).minus(vec![hollow], 0.0)
        }),
    }
}

/// Point at the distance `lift` from the skull; th from the front to the left, ph upward.
fn scalp(th: f64, ph: f64, lift: f64) -> V3 {
    v((2.85 + lift) * ph.cos() * th.sin(), -(3.0 + lift) * ph.cos() * th.cos(), (3.1 + lift) * ph.sin()) + v(0.0, 0.25, 0.3)
}

/// Lock of hair along the points that thins out from r to `tip`.
fn lock(cfg: &Cfg, pts: &[V3], r: f64, tip: f64) -> Node {
    let tip = cfg.fdm_min(tip, 0.5);
    tube_by(pts, 4, |t| r * (1.0 - t).powf(0.8) + tip * t)
}

/// Plait of three strands with a ring and a tuft at its end.
fn plait(cfg: &Cfg, pts: &[V3; 3], r: f64) -> Node {
    let p = curve(pts, 8);
    let n = p.len();
    let mut along = vec![0.0];
    for w in p.windows(2) {
        along.push(along[along.len() - 1] + (w[1] - w[0]).len());
    }
    let strand = |k: usize| {
        let line: Vec<V3> = (0..n)
            .map(|i| {
                let d = (p[(i + 1).min(n - 1)] - p[i.saturating_sub(1)]).unit();
                let a = d.cross(Y).unit();
                let ph = along[i] / (r * 2.2) * 2.0 * PI + k as f64 * 2.0 * PI / 3.0;
                p[i] + a * (ph.sin() * r * 0.45) + d.cross(a) * ((2.0 * ph).sin() * r * 0.2)
            })
            .collect();
        let rs: Vec<f64> = linspace(0.0, 1.0, n).map(|t| r * 0.55 * (1.0 - 0.4 * t)).collect();
        bent_rod(&line, &rs)
    };
    let (a, b) = (p[n - 2], p[n - 1]);
    let mut parts: Vec<Node> = (0..3).map(strand).collect();
    parts.push(torus(a, r * 0.55, r * 0.22, b - p[n - 3]));
    parts.push(lock(cfg, &[a, b + (b - a) * 0.8], r * 0.6, 0.1));
    join(parts, 0.1)
}

fn hair(cfg: &Cfg, style: Hair) -> Vec<Node> {
    let mut out = Vec::new();
    match style {
        Hair::None => return out,
        Hair::Mohawk => {
            return (0..11)
                .map(|i| {
                    let i = f64::from(i);
                    let a = -0.9 + i * 0.33;
                    let b = v(0.0, 0.25 + 3.0 * a.sin(), 0.3 + 3.1 * a.cos());
                    let tip = b + v(0.0, 0.9 + 0.03 * i, 1.2 - 0.05 * i);
                    lock(cfg, &[b, (b + tip) / 2.0 + v(0.0, 0.2, 0.15), tip], 0.55, 0.1)
                })
                .collect();
        }
        _ => out.push(ellipsoid(v(0.0, 0.35, 0.45), v(3.0, 3.12, 3.1)).and(plane(v(0.0, -2.0, 1.25), v(0.0, -0.45, -1.0)))),
    }
    let mut rng = Rng::new(29);
    // locks follow the scalp from the crown; long ones then hang
    for i in 0..14 {
        let th = -PI + (f64::from(i) + 0.5) * 2.0 * PI / 14.0;
        let front = th.cos() > 0.55;
        for j in 0..4 {
            let ph = 0.35 + f64::from(j) * 0.3;
            if front && ph < 0.9 {
                continue; // the face stays free
            }
            let b = scalp(th, ph, 0.05);
            let d = (b - v(0.0, 0.25, 0.3)).unit();
            if style == Hair::Wild {
                let d = (d + v(0.0, 0.8, 0.7) + rng.normal3(0.0, 0.25)).unit() * 2.6;
                out.push(lock(cfg, &[b, b + d * 0.5 + v(0.0, 0.0, 0.2), b + d], 0.7, 0.33));
            } else if style == Hair::Long && !front {
                let p1 = scalp(th * 1.05, ph - 0.5, 0.35);
                let p2 = p1 + v(0.15 * th.sin(), 0.5, -2.5);
                let p3 = p2 + v(0.25 * th.sin(), 0.3, -2.5 + 0.3 * f64::from(j));
                out.push(lock(cfg, &[b, p1, p2, p3], 0.6, 0.12));
            } else {
                let flow = (v(0.0, 0.3, -0.5) - d.cross(v(th.cos(), th.sin(), 0.0))).unit();
                let tip = b + flow * 1.3 + d * 0.1;
                out.push(lock(cfg, &[b, (b + tip) / 2.0 + d * 0.25, tip], 0.5, 0.1));
            }
        }
    }
    match style {
        Hair::Long => out.push(ellipsoid(v(0.0, 1.8, -2.4), v(2.6, 1.0, 2.6))),
        Hair::Bun => {
            let coil = |k: i32| {
                let k = f64::from(k);
                torus(v(0.0, 2.75, 2.1 + 0.12 * k), 0.75 - 0.18 * k, 0.4, v(0.0, 1.0, 0.4))
            };
            let mut p: Vec<Node> = (0..3).map(coil).collect();
            p.push(sphere(v(0.0, 2.8, 2.15), 0.75));
            out.push(join(p, 0.15).relief(0.08, |p| 0.08 * ((p[2] - 2.1).atan2(p[0]) * 9.0).sin().abs()));
        }
        Hair::Plaits => out.extend(pair(|s| {
            plait(cfg, &[v(s * 2.45, 0.6, -0.4), v(s * 2.65, 0.2, -2.8), v(s * 2.5, -0.4, -5.3)], 0.72)
        })),
        _ => {}
    }
    out
}

fn beard(cfg: &Cfg, style: Beard) -> Vec<Node> {
    let length = match style {
        Beard::None => return Vec::new(),
        Beard::Short => 1.6,
        Beard::Long => 5.5,
        Beard::Plaits => 2.0,
    };
    let mut out = Vec::new();
    let jaw = [(-2.3, 0.0, -0.8), (-1.9, -1.4, -1.6), (-1.0, -2.4, -2.2), (0.0, -2.75, -2.4), (1.0, -2.4, -2.2), (1.9, -1.4, -1.6), (
        2.3, 0.0, -0.8,
    )];
    for (i, (x, y, z)) in jaw.into_iter().enumerate() {
        let l = length * (1.0 - 0.15 * (i as f64 - 3.0).abs() / 3.0);
        for up in [0.0, 0.55] {
            let b = v(x, y - 0.15, z + up);
            let tip = b + v(x * 0.1, -0.35, -1.0).unit() * l;
            out.push(lock(cfg, &[b, (b + tip) / 2.0 - v(0.0, 0.35, 0.0), tip], 0.6, 0.12));
        }
    }
    let moustache = |s: f64| [v(s * 0.2, -3.2, -1.25), v(s * 0.8, -3.15, -1.45), v(s * 1.25, -2.85, -1.95)];
    out.extend(pair(|s| lock(cfg, &moustache(s), 0.32, 0.08)));
    if style == Beard::Plaits {
        out.extend(pair(|s| plait(cfg, &[v(s * 0.6, -2.85, -2.6), v(s * 0.65, -3.0, -4.2), v(s * 0.6, -2.9, -5.6)], 0.62)));
    }
    out
}

fn helm(cfg: &Cfg, who: &Person) -> Node {
    let c = v(0.0, 0.25, 0.4);
    let big = v(3.42, 3.58, 3.55);
    let brow = |z: f64, up: f64| plane(v(0.0, -3.0, z), v(0.0, -0.42 * up, -up));
    let mut p = vec![
        ellipsoid(c, v(3.25, 3.4, 3.4)).and(brow(0.95, 1.0)),
        capsule(v(0.0, 0.35, 3.0), v(0.0, 0.7, 3.95), 0.9, 0.15),
        ellipsoid(c, big).and(brow(1.35, 1.0).and(brow(0.9, -1.0))), // rim
        block_on(v(0.0, -3.25, 0.15), v(0.24, 0.16, 0.95), turn(X, -10.0), 0.06), // over the nose
    ];
    let (sin, cos) = 0.55_f64.sin_cos();
    p.extend(linspace(-2.6, 2.6, 9).map(|th| {
        let q = v(cos * th.sin(), -cos * th.cos(), sin).zip(big, |a, b| a * b);
        rivet(cfg, q + c - v(0.0, 0.0, 0.55), 0.14)
    }));
    if who.hat == Hat::ClosedHelm {
        let c = v(0.0, 0.1, -0.6);
        let opening = vec![
            ellipsoid(c, v(2.75, 2.85, 2.7)),
            block(v(0.0, -3.0, -0.3), v(1.7, 1.6, 1.25), 0.0),
            block(v(0.0, -3.0, -1.8), v(0.85, 1.6, 1.2), 0.0),
        ];
        p.push(ellipsoid(c, v(3.3, 3.45, 3.2)).and(plane(UP, UP)).minus(opening, 0.0));
    }
    if who.helm_crest {
        let ridge = tube(&[v(0.0, -1.6, 3.5), v(0.0, 0.6, 4.2), v(0.0, 2.8, 3.2)], &[0.42, 0.48, 0.3], 4);
        p.push(join(vec![ridge, ellipsoid(v(0.0, 0.6, 4.8), v(0.36, 1.7, 0.75))], 0.3));
    }
    if who.helm_horns {
        let line = |s: f64| [v(s * 2.6, 0.2, 1.0), v(s * 4.2, 0.0, 2.2), v(s * 4.6, -0.2, 4.0)];
        p.extend(pair(|s| tube(&line(s), &[0.75, 0.55, 0.2], 5)));
    }
    join(p, 0.08)
}

/// Hood that is open in front and falls to the shoulders, with or without a hanging point.
pub fn hood(pointed: bool) -> Node {
    let opening = ellipsoid(v(0.0, -3.4, -0.7), v(2.45, 2.2, 2.9));
    let shell = ellipsoid(v(0.0, 0.45, 0.35), v(3.55, 3.6, 3.75))
        .minus(vec![opening.clone()], 0.25)
        .minus(vec![ellipsoid(v(0.0, 0.3, 0.3), v(3.0, 3.1, 3.2))], 0.0);
    let inside = capsule(v(0.0, 0.6, -1.0), v(0.0, 0.6, -4.8), 2.2, 3.2);
    let front = block(v(0.0, -4.4, -3.5), v(5.0, 2.2, 3.0), 0.0);
    let drape = capsule(v(0.0, 1.0, -1.6), v(0.0, 1.0, -4.3), 3.2, 4.0).minus(vec![inside, front], 0.0);
    let rim = opening.shell(0.35).and(ellipsoid(v(0.0, 0.45, 0.35), v(3.7, 3.75, 3.9)));
    let mut p = vec![shell, drape, rim];
    if pointed {
        p.push(tube(&[v(0.0, 2.0, 2.4), v(0.0, 3.6, 2.0), v(0.0, 4.6, 0.9)], &[1.5, 0.9, 0.25], 4));
    }
    join(p, 0.25).relief(0.2, folds(O, UP, 7.0, 0.2, -1.0, 4.0))
}

fn wizard_hat() -> Node {
    let brim = cylinder(v(0.0, 0.2, 1.2), v(0.0, 0.2, 1.85), 5.0, 0.22)
        .bent(1.0, |p| p + UP * (0.035 * (p[0] * p[0] + (p[1] - 0.2).powi(2))));
    let line = [v(0.0, 0.2, 1.6), v(0.0, 0.6, 4.4), v(0.0, 1.5, 6.9), v(0.3, 3.0, 8.4), v(0.6, 4.0, 8.0)];
    let cone = tube(&line, &[3.05, 2.15, 1.25, 0.55, 0.25], 6);
    let band = capsule(v(0.0, 0.2, 1.6), v(0.0, 0.4, 2.6), 3.2, 2.85).and(slab(1.75, 2.45));
    join(vec![brim, cone, band], 0.25).relief(0.15, folds(v(0.0, 0.2, 0.0), UP, 5.0, 0.15, -8.0, 6.0))
}

fn straw_hat() -> Node {
    let crown = ellipsoid(v(0.0, 0.3, 2.0), v(2.95, 2.95, 2.1));
    let straw = |p: V3| if (p[0] * 9.0).sin() * (p[1] * 9.0).sin() > 0.0 { 0.08 } else { 0.0 };
    join(vec![cylinder(v(0.0, 0.3, 1.4), v(0.0, 0.3, 2.05), 5.8, 0.24), crown], 0.3).relief(0.08, straw)
}

/// Flat cap with a feather.
fn cap() -> Node {
    let quill = tube(&[v(1.8, 1.6, 2.4), v(2.6, 2.8, 4.4), v(2.4, 4.2, 6.0)], &[0.25, 0.22, 0.12], 4);
    let vane = ellipsoid_on(v(2.5, 2.9, 4.4), v(0.25, 1.0, 1.9), turn(X, -35.0));
    let feather = join(vec![quill, vane], 0.15).relief(0.06, |p| 0.06 * ((p[2] - p[1]) * 10.0).sin().abs());
    let crown = ellipsoid(v(0.0, 0.55, 1.4), v(3.15, 3.2, 2.2)).and(plane(v(0.0, 0.0, 0.9), -UP));
    join(vec![crown, torus(v(0.0, 0.45, 1.0), 2.95, 0.3, UP), feather], 0.1)
}

fn bandana() -> Node {
    let cloth = ellipsoid(v(0.0, 0.35, 0.6), v(3.05, 3.1, 2.95)).and(plane(v(0.0, -2.6, 0.75), v(0.0, -0.25, -1.0)));
    let mut p = vec![cloth, sphere(v(0.0, 3.0, 0.7), 0.6)];
    let end = |s: f64| [v(0.0, 2.9, 0.7), v(s * 0.6, 3.8, -0.1), v(s * 0.9, 4.1, -1.5)];
    p.extend(pair(|s| tube(&end(s), &[0.5, 0.4, 0.2], 4)));
    join(p, 0.2).relief(0.12, folds(O, UP, 8.0, 0.12, -3.5, 4.0))
}

fn kerchief() -> Node {
    let cloth = ellipsoid(v(0.0, 0.45, 0.55), v(3.15, 3.15, 3.0)).and(plane(v(0.0, -1.4, -0.6), v(0.0, -0.6, -1.0)));
    let end = prism(&[[-1.3, 0.0], [1.3, 0.0], [0.0, -2.3]], 0.35, turn(X, 105.0), v(0.0, 2.9, -0.6), 0.12);
    join(vec![cloth, end], 0.25).relief(0.12, folds(O, UP, 6.0, 0.12, -3.5, 4.0))
}

fn headgear(cfg: &Cfg, who: &Person) -> Vec<Node> {
    let mut out: Vec<Node> = match who.hat {
        Hat::None => Vec::new(),
        Hat::Helm | Hat::ClosedHelm => vec![helm(cfg, who)],
        Hat::Hood => vec![hood(false)],
        Hat::Cowl => vec![hood(true)],
        Hat::Wizard => vec![wizard_hat()],
        Hat::Straw => vec![straw_hat()],
        Hat::Cap => vec![cap()],
        Hat::Bandana => vec![bandana()],
        Hat::Kerchief => vec![kerchief()],
    };
    if who.mask {
        let cloth = ellipsoid(v(0.0, -0.9, -1.1), v(2.95, 2.25, 1.55)).and(plane(v(0.0, 0.0, -0.35), UP));
        out.push(cloth.relief(0.1, folds(v(0.0, -1.0, 0.0), UP, 6.0, 0.1, 0.0, 2.5)));
    }
    if who.horns {
        let line = |s: f64| [v(s * 1.4, -0.6, 2.2), v(s * 2.5, 0.5, 3.6), v(s * 3.0, 2.1, 4.0), v(s * 2.8, 3.4, 3.0)];
        let rings = |p: V3| 0.08 * ((p - v(0.0, 0.0, 2.0)).len() * 9.0).sin().abs();
        out.extend(pair(|s| tube(&line(s), &[0.78, 0.62, 0.45, 0.16], 5).relief(0.08, rings)));
    }
    out
}

/// The whole head. Hair is left out under a hat that covers it.
pub fn head(cfg: &Cfg, who: &Person) -> Node {
    let mut p = vec![match who.race.face {
        Face::Cat => cat(cfg, who.mouth_open),
        Face::Dragon => dragon(),
        Face::Bear => bear(),
        kind => manlike(kind),
    }];
    p.extend(ears(who.race.ears));
    if matches!(who.race.face, Face::Human | Face::Orc | Face::Goblin)
        && !matches!(who.hat, Hat::Helm | Hat::ClosedHelm | Hat::Hood | Hat::Cowl)
    {
        p.extend(hair(cfg, who.hair));
    }
    p.extend(beard(cfg, who.beard));
    p.extend(headgear(cfg, who));
    join(p, 0.05)
}

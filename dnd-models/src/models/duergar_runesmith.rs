//! Duergar Runesmith (#1834), Medium NPC, 25 mm base: a gray dwarf bent over a basalt anvil, burning the last rune into
//! the blade of an axe.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::loft::{self, cord, facing, grip, lock, muscle, Loft, Row};
use crate::kits::props::{cyl, ring};
use crate::noise::Noise2;
use crate::sdf::{rod, Cone, Cuboid, Field, Func, Local, Prim, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;

const FRONT: V3 = v(0.0, -1.0, 0.0);
/// Middle of the body, left of the anvil.
const MID: f64 = 1.3;
/// Height of the belt over the base top.
const BELT: f64 = 9.0;

/// Strokes (x0, y0, x1, y1) of the runes, in a cell of 1 x 2.
const RUNES: [&[[f64; 4]]; 5] = [
    &[[-0.4, -1.0, -0.4, 1.0], [-0.4, 0.9, 0.45, 0.35], [-0.4, 0.1, 0.45, -0.45]],
    &[[0.0, -1.0, 0.0, 1.0], [0.0, 1.0, 0.6, 0.3], [0.0, 1.0, -0.6, 0.3]],
    &[[-0.45, -1.0, -0.45, 1.0], [0.45, -1.0, 0.45, 1.0], [-0.45, 0.35, 0.45, -0.35]],
    &[[-0.5, -1.0, 0.5, 0.2], [0.5, -1.0, -0.5, 0.2], [-0.5, 0.2, 0.0, 1.0], [0.5, 0.2, 0.0, 1.0]],
    &[[-0.4, -1.0, -0.4, 1.0], [-0.4, 1.0, 0.45, 0.5], [0.45, 0.5, -0.4, 0.0], [-0.4, 0.0, 0.45, -1.0]],
];

fn upright(c: V3) -> Local {
    Local { c, r: M3::ID, s: 1.0 }
}

/// Rune `i` cut into the surface z = 0 of the frame k, `s` = half its height.
fn rune(cfg: &Cfg, f: &mut Field, k: &Local, i: usize, s: f64) {
    let r = cfg.pick(0.29, 0.33);
    for [x0, y0, x1, y1] in RUNES[i] {
        f.sub(rod(k.p(v(x0 * s, y0 * s, 0.0)), k.p(v(x1 * s, y1 * s, 0.0)), r), 0.04);
    }
}

/// Signed distance to a closed polygon.
fn polygon(pts: &[[f64; 2]], x: f64, y: f64) -> f64 {
    let (mut best, mut inside) = (f64::INFINITY, false);
    for (i, a) in pts.iter().enumerate() {
        let b = pts[(i + 1) % pts.len()];
        let (ex, ey, qx, qy) = (b[0] - a[0], b[1] - a[1], x - a[0], y - a[1]);
        let t = ((qx * ex + qy * ey) / (ex * ex + ey * ey)).clamp(0.0, 1.0);
        best = best.min((qx - ex * t).hypot(qy - ey * t));
        if (a[1] > y) != (b[1] > y) && qx < ex * qy / ey {
            inside = !inside;
        }
    }
    if inside { -best } else { best }
}

/// Six-sided basalt column of radius r from below the ground up to a top through `top` with normal n.
fn column(top: V3, n: V3, r: f64, turn: f64) -> impl Prim {
    let n = n.unit();
    let at = move |p: V3| {
        let q = p - top;
        let a = q[1].atan2(q[0]) - turn;
        let sector = (a / (PI / 3.0)).round() * PI / 3.0;
        let side = q[0].hypot(q[1]) * (a - sector).cos() - r;
        // cooling joints across the column
        let joint = 0.16 * (1.0 - ((p[2] + turn) / 2.7 - ((p[2] + turn) / 2.7).round()).abs() * 14.0).max(0.0);
        let (s, t) = (side + joint + 0.2, q.dot(n) + 0.2);
        s.max(0.0).hypot(t.max(0.0)) + s.max(t).min(0.0) - 0.2
    };
    let w = 1.2 * r;
    Func(at, v(top[0] - w, top[1] - w, -0.6), top + v(w, w, 0.6 * r))
}

/// Gaunt gray face, bald, a rune cut into the scalp.
fn head(cfg: &Cfg, f: &mut Field, k: &Local) {
    f.add(k.ball(v(0.0, 0.35, 0.65), v(2.3, 2.5, 2.35)), 0.4);
    f.add(k.ball(v(0.0, -0.8, -1.3), v(1.65, 1.5, 1.3)), 0.5);
    f.add(k.ball(v(0.0, -1.85, 0.95), v(1.6, 0.6, 0.42)), 0.25);
    for x in [-1.0, 1.0] {
        let p = |a: f64, y: f64, z: f64| k.p(v(x * a, y, z));
        f.add(k.ball(v(x * 1.4, -1.45, -0.35), v(0.65, 0.65, 0.42)), 0.2);
        f.sub(k.ball(v(x * 1.55, -1.75, -1.15), v(0.5, 0.5, 0.45)), 0.25); // hollow cheek
        f.sub(k.ball(v(x * 0.9, -2.3, 0.35), v(0.58, 0.5, 0.36)), 0.12);
        f.add(k.sphere(v(x * 0.88, -1.88, 0.3), 0.44), 0.02);
        f.add(cord(&[p(0.35, -2.1, 0.0), p(0.9, -2.15, -0.12), p(1.4, -1.8, 0.05)], &[0.14, 0.17, 0.14]), 0.08);
        // brows: drawn together, wild at the outer ends
        f.add(cord(&[p(0.25, -2.5, 0.62), p(1.0, -2.45, 1.0), p(1.75, -1.95, 1.25), p(2.3, -1.7, 1.75)], &[0.36, 0.42, 0.36, cfg.pick(0.27, 0.48)]), 0.08);
        // long ears
        f.add(k.ball(v(x * 2.3, 0.35, 0.0), v(0.45, 0.7, 0.95)), 0.15);
        f.add(Cone(p(2.4, 0.5, 0.3), p(3.15, 1.1, 1.5), 0.55, cfg.pick(0.32, 0.45)), 0.2);
        f.sub(k.ball(v(x * 2.75, -0.05, 0.1), v(0.3, 0.3, 0.55)), 0.12);
        f.add(ring(&Local { c: p(2.5, 0.2, -1.15), r: rot(90.0, 0.0, 0.0), s: 1.0 }, 0.0, 0.5, cfg.pick(0.27, 0.36), 0.0, 0.0, 1.0), 0.05);
        f.add(k.ball(v(x * 0.45, -2.6, -0.45), v(0.36, 0.42, 0.32)), 0.1);
    }
    f.add(k.cone(v(0.0, -2.2, 0.7), v(0.0, -2.95, -0.3), 0.34, 0.52), 0.12);
    for z in [1.75, 2.2] {
        let line = [-0.9, 0.0, 0.9].map(|x: f64| k.p(v(x, -1.98 + 0.8 * (z - 1.75) + 0.2 * x * x, z + 0.12 * (x * 3.0).cos())));
        f.sub(cord(&line, &[0.15; 3]), 0.1);
    }
    let n = v(0.0, 0.1, 1.0).unit();
    let c = k.p(v(0.0, 0.5, 0.65) + n * 2.32);
    rune(cfg, f, &Local { c, r: k.r * basis(n, v(0.0, 1.0, 0.0)), s: 1.0 }, 3, 1.05);
}

/// White beard: a mass of locks gathered into three tails, each shut in iron clasps.
fn beard(cfg: &Cfg, f: &mut Field, k: &Local) {
    let chin = k.p(v(0.0, -1.7, -1.6));
    let tails = [(0.0, 9.5, 1.0), (-1.0, 10.9, 0.78), (1.0, 10.9, 0.78)];
    let mid = |z: f64, y: f64| v(chin[0] + 0.3, y, z);
    f.add(Loft::new(&[(chin, 1.7, 0.6, 1.1), (mid(14.9, chin[1] - 0.2), 2.0, 0.65, 1.2), (mid(13.4, chin[1]), 1.6, 0.55, 1.2)], FRONT, 10), 0.25);
    for (row, n) in [(0.0, 8), (1.0, 7), (2.0, 5)] {
        for u in linspace(-1.0, 1.0, n) {
            let a = 1.3 * u;
            let p = k.p(v(1.8 * a.sin(), 0.3 - 2.15 * a.cos(), -1.0 - 0.45 * row + 0.8 * u * u));
            let e = mid(12.9 + 0.4 * u * u, chin[1] - 0.75 + 0.55 * u * u) + v(u * 1.9, 0.0, 0.0);
            let m = p.lerp(e, 0.5) + v(u * 0.9, -0.75 - 0.2 * row, 0.0);
            let rows: Vec<Row> = linspace(0.0, 1.0, 7)
                .map(|t| {
                    let q = p * (1.0 - t).powi(2) + m * (2.0 * t * (1.0 - t)) + e * (t * t);
                    (q + v(0.22 * (7.0 * t + 2.3 * row + 3.0 * u).sin(), 0.0, 0.0), 0.45, 0.52, 0.52)
                })
                .collect();
            f.add(Loft::new(&rows, v(1.0, 0.0, 0.0), 11).blade(cfg.pick(0.17, 0.0)), 0.1);
        }
    }
    for (x, z1, r) in tails {
        let line = |t: f64| mid(13.6 + (z1 - 13.6) * t, chin[1] - 0.15 + 0.9 * t) + v(x * (1.35 + 0.75 * t), 0.0, 0.0);
        let radii = [1.0, 0.95, 0.8, 0.95, 0.72].map(|q| q * r);
        f.add(cord(&[0.0, 0.25, 0.5, 0.75, 1.0].map(line), &radii), 0.15);
        f.add(Cone(line(1.0), line(1.0) - UP * 0.7, 0.6 * r, cfg.pick(0.34, 0.45)), 0.12);
        for t in [0.45, 0.88] {
            let c = Local { c: line(t), r: facing(line(1.0) - line(0.0)), s: 1.0 };
            f.add(cyl(&c, -0.42, 0.42, r * 0.98 + 0.12, r * 0.98 + 0.12, 0.12), 0.03);
            f.sub(ring(&c, 0.0, r * 0.98 + 0.16, 0.13, 0.0, 0.0, 1.0), 0.04);
        }
    }
    for x in [-1.0, 1.0] {
        let (root, out) = (k.p(v(x * 0.15, -2.5, -0.95)), k.r * v(x, -0.3, -0.35).unit());
        f.add(lock(cfg, root, out, 2.7, 0.6, k.r * v(0.3 * x, 0.0, 1.0), k.r * v(x * 0.3, 0.1, -1.0), 0.48, 0.05), 0.1);
    }
}

fn boot(cfg: &Cfg, f: &mut Field, ankle: V3, yaw: f64) {
    let k = Local { c: v(ankle[0], ankle[1], 0.5), r: rot(0.0, 0.0, yaw), s: 1.0 };
    f.add(k.ball(v(0.0, -1.4, 0.95), v(1.45, 2.1, 1.1)), 0.4);
    f.add(k.ball(v(0.0, 0.4, 0.9), v(1.3, 1.35, 1.3)), 0.4);
    f.add(k.cuboid(v(0.0, -1.1, 0.1), v(1.45, 2.55, 0.4), 0.32, M3::ID), 0.05);
    // iron toe cap
    f.add(k.ball(v(0.0, -2.35, 0.75), v(1.42, 1.35, 1.0)), 0.03);
    f.add(ring(&upright(ankle + UP * 1.3), 0.0, 1.45, 0.42, 0.0, 0.0, 1.0), 0.12);
    let strap = [k.p(v(-1.35, -0.4, 1.0)), k.p(v(0.0, -0.75, 1.95)), k.p(v(1.35, -0.4, 1.0))];
    f.add(cord(&strap, &[cfg.pick(0.3, 0.36); 3]), 0.06);
}

/// Body behind the anvil, bare-chested under an apron of thick riveted hide.
fn body(cfg: &Cfg, f: &mut Field) {
    let legs = [(v(MID - 2.0, 2.6, 8.0), v(-2.2, 1.5, 5.0), v(-2.4, 3.6, 1.9), -22.0), (v(MID + 2.0, 2.2, 8.0), v(5.0, -0.3, 5.3), v(5.4, 0.9, 1.9), 26.0)];
    for (hip, knee, ankle, yaw) in legs {
        f.add(Cone(hip, knee, 2.05, 1.6), 0.3);
        f.add(Cone(knee, ankle, 1.6, 1.3), 0.3);
        for (z, tilt) in [(0.8, 0.5), (0.0, -0.4), (-0.9, 0.3)] {
            // trousers bagged round the knee
            f.sub(ring(&Local { c: knee + UP * z, r: facing(v(tilt, 0.3, 1.0).unit()), s: 1.0 }, 0.0, 1.85, 0.28, 0.0, 0.0, 1.0), 0.25);
        }
        boot(cfg, f, ankle, yaw);
    }
    let trunk = [
        (v(MID, 2.3, 6.6), 3.6, 2.7, 2.6),
        (v(MID, 2.2, 8.4), 3.9, 3.1, 2.9),
        (v(MID, 1.9, 10.6), 3.8, 3.2, 2.9),
        (v(MID - 0.1, 1.3, 13.0), 4.3, 3.1, 3.1),
        (v(MID - 0.2, 0.7, 15.0), 4.1, 2.4, 2.7),
        (v(MID - 0.3, 0.1, 16.3), 2.3, 1.8, 1.9),
    ];
    f.add(Loft::new(&trunk, FRONT, 24), 0.2);
    // back: shoulder blades, the furrow of the spine with its knobs
    for x in [-1.0, 1.0] {
        f.add(muscle(v(MID + x * 2.5, 3.3, 15.2), v(MID + x * 1.7, 4.1, 12.0), 1.2, 0.7, 0.6), 0.35);
    }
    let spine = linspace(9.8, 15.4, 7).map(|z| f.surface_point(v(MID - 0.1, 1.5, z), v(0.0, 1.0, 0.0), 6.0)).collect::<Vec<_>>();
    let spine: Vec<V3> = spine.into_iter().flatten().collect();
    if spine.len() > 1 {
        f.sub(cord(&spine, &vec![0.4; spine.len()]), 0.5);
        spine.iter().for_each(|&q| f.add(Sphere(q - v(0.0, 0.42, 0.0), 0.5), 0.35));
    }
    // apron: a shell round the front of the body, bib and skirt in slabs that overlap
    let hull = [
        (v(MID, 1.0, 2.6), 4.6, 3.6, 3.6),
        (v(MID, 1.4, 5.5), 4.4, 3.5, 3.4),
        (v(MID, 2.0, 8.4), 4.0, 3.2, 3.0),
        (v(MID, 1.9, 10.6), 3.9, 3.3, 3.0),
        (v(MID - 0.1, 1.3, 13.0), 4.3, 3.2, 3.2),
        (v(MID - 0.2, 0.7, 15.0), 4.1, 2.5, 2.8),
    ];
    let thick = cfg.pick(0.5, 0.6);
    for (z0, z1, half, out) in [(2.4, 5.6, 3.3, 0.25), (5.0, 9.2, 3.45, 0.55), (9.0, 14.6, 2.75, 0.3)] {
        let hull = Loft::new(&hull, FRONT, 20);
        let slab = move |p: V3| {
            let edge = ((p[0] - MID).abs() - half).max((p[2] - (z0 + z1) / 2.0).abs() - (z1 - z0) / 2.0).max(p[1] - 0.9);
            let (a, b) = ((hull.at(p) - out).abs() - thick + 0.18, edge + 0.18);
            a.max(0.0).hypot(b.max(0.0)) + a.max(b).min(0.0) - 0.18
        };
        f.add(Func(slab, v(MID - half, -5.0, z0), v(MID + half, 0.9, z1)), 0.05);
        // rivets along the edges
        let (zs, xs) = (linspace(z0 + 0.6, z1 - if z0 < 9.0 { 1.3 } else { 0.7 }, if z0 < 5.0 { 2 } else { 3 }).collect::<Vec<_>>(), linspace(0.6 - half, half - 0.6, 5).collect::<Vec<_>>());
        let spots = zs.iter().flat_map(|&z| [(0.6 - half, z), (half - 0.6, z)]).chain(xs.iter().map(|&x| (x, z0 + 0.6)));
        for (x, z) in spots.collect::<Vec<_>>() {
            if let Some(q) = f.surface_point(v(MID + x, 0.8, z), FRONT, 6.5) {
                f.add(Sphere(q, cfg.pick(0.32, 0.4)), 0.04);
            }
        }
    }
    // straps over the shoulders, crossed on the back
    for x in [-1.0, 1.0] {
        let way: [(f64, f64, f64); 7] = [(x * 2.1, -2.4, 13.6), (x * 2.3, -0.3, 15.6), (x * 2.0, 1.4, 16.4), (x * 1.2, 3.0, 14.6), (0.0, 3.8, 12.6), (-x * 1.6, 3.6, 10.6), (-x * 2.4, 3.2, 9.2)];
        let line: Vec<V3> = way
            .iter()
            .filter_map(|&(a, y, z)| {
                let o = v(MID - 0.1 + a * 0.75, 1.0, z.min(14.4));
                let d = v(MID - 0.1 + a, y, z) - o;
                f.surface_point(o, if d.len() < 0.3 { v(0.0, 1.0, 0.0) } else { d }, 6.0)
            })
            .collect();
        f.add(cord(&line, &vec![cfg.pick(0.48, 0.55); line.len()]), 0.04);
    }
    f.add(ring(&Local { c: v(MID - 0.1, 4.45, 12.6), r: facing(v(0.0, 1.0, 0.1)), s: 1.0 }, 0.0, 0.95, 0.34, 0.0, 0.0, 1.0), 0.06);
    let c = v(MID, 2.1, BELT);
    let belt = |p: V3| (((p[0] - MID) / 4.35).hypot((p[1] - 2.1) / 3.95) * 3.95 - 3.95).max((p[2] - BELT).abs() - 0.75) * 0.9;
    f.add(Func(belt, c - v(4.6, 4.3, 1.0), c + v(4.6, 4.3, 1.0)), 0.06);
    if let Some(q) = f.surface_point(c, FRONT, 6.0) {
        let k = upright(q);
        f.add(k.cuboid(V3::splat(0.0), v(1.3, 0.4, 1.05), 0.15, M3::ID), 0.03);
        f.sub(k.cuboid(v(0.0, -0.4, 0.0), v(0.8, 0.3, 0.55), 0.1, M3::ID), 0.04);
        f.add(k.cuboid(v(0.0, -0.2, 0.0), v(0.3, 0.3, 0.7), 0.1, M3::ID), 0.04);
    }
    // pouch on the right hip
    let p = Local { c: v(MID - 4.2, 3.4, 7.9), r: rot(0.0, 0.0, -65.0), s: 1.0 };
    f.add(p.cuboid(V3::splat(0.0), v(1.4, 0.95, 1.35), 0.4, M3::ID), 0.1);
    f.add(p.cuboid(v(0.0, -0.45, 0.55), v(1.5, 0.75, 0.85), 0.3, M3::ID), 0.03);
    f.add(p.sphere(v(0.0, -1.2, 0.05), 0.36), 0.05);
}

/// Tongs through a belt loop on his left hip, jaws up.
fn tongs(cfg: &Cfg, f: &mut Field) {
    let k = Local { c: v(MID + 4.75, 1.9, BELT + 0.5), r: rot(0.0, 0.0, 78.0) * rot(5.0, 0.0, 0.0), s: 1.0 };
    let r = cfg.pick(0.42, 0.5);
    for x in [-1.0, 1.0] {
        let line = [(0.95, -5.6), (0.75, -3.0), (0.0, 0.4), (-0.95, 1.5), (-0.9, 2.5), (-0.3, 3.3)].map(|(a, z)| k.p(v(x * a, x * 0.12, z)));
        f.add(cord(&line, &[r, r, r * 1.15, r, r, r]), 0.05);
    }
    f.add(Cone(k.p(v(0.0, -0.7, 0.4)), k.p(v(0.0, 0.8, 0.4)), 0.55, 0.55), 0.05);
    f.add(ring(&Local { c: k.p(UP * -0.9), ..k }, 0.0, 0.85, 0.36, 0.0, 0.0, 1.0), 0.08);
}

/// Frame of the anvil's face, sloped toward the front: x along the haft of the axe, z out of the blade.
fn anvil_face() -> Local {
    Local { c: v(-3.1, -6.3, 6.3), r: rot(24.0, 0.0, 0.0), s: 1.0 }
}

/// The axe on the anvil: haft to his left hand, a bearded blade with two runes finished and the third under the iron.
fn axe(cfg: &Cfg, f: &mut Field, k: &Local) {
    let z = 0.95;
    f.add(cord(&[-2.0, 1.0, 4.0, 7.0, 9.3].map(|x| k.p(v(x, 1.1, z))), &[0.62, 0.62, 0.58, 0.62, 0.75]), 0.05);
    f.add(Sphere(k.p(v(9.5, 1.1, z)), 0.9), 0.1);
    f.add(k.cuboid(v(0.0, 1.1, z), v(1.35, 1.1, 0.95), 0.25, M3::ID), 0.05);
    f.add(k.cuboid(v(0.0, 2.5, z), v(0.95, 0.8, 0.8), 0.2, M3::ID), 0.08);
    let shape = [[-1.3, 0.6], [-1.9, -0.6], [-3.3, -1.5], [-3.7, -2.4], [-2.6, -3.3], [-0.9, -3.85], [0.9, -3.9], [2.6, -3.5], [4.1, -2.6], [3.6, -1.5], [2.0, -0.7], [1.3, 0.6]];
    let (m, thin) = (*k, cfg.pick(0.38, 0.5));
    let blade = move |p: V3| {
        let q = m.r.inv(p - m.c);
        let half = 0.75 - (0.75 - thin) * ((-2.7 - q[1]) / 1.1).clamp(0.0, 1.0);
        let (a, b) = (polygon(&shape, q[0], q[1]) + 0.15, (q[2] - z).abs() - half + 0.15);
        (a.max(0.0).hypot(b.max(0.0)) + a.max(b).min(0.0) - 0.15) * 0.9
    };
    f.add(Func(blade, k.c - V3::splat(5.0), k.c + V3::splat(5.0)), 0.08);
    for (i, x) in [(4, -1.75), (0, 0.0)] {
        rune(cfg, f, &Local { c: k.p(v(x, -1.5, z + 0.76)), ..*k }, i, 0.95);
    }
}

/// Where the iron meets the blade, and the direction of its shaft.
fn iron_line(k: &Local) -> (V3, V3) {
    (k.p(v(1.9, -1.4, 1.6)), v(-0.5, 0.12, 0.86).unit())
}

/// Rune iron: a square stamp on a collared shaft, a wrapped grip and a ring at the end.
fn rune_iron(cfg: &Cfg, f: &mut Field, k: &Local) {
    let (tip, d) = iron_line(k);
    let m = basis(d, UP);
    f.add(Cuboid(tip + d * 0.45, v(0.95, 0.95, 0.6), 0.12, m), 0.03);
    f.add(Cone(tip + d * 0.9, tip + d * 1.9, 0.75, 0.48), 0.05);
    f.add(rod(tip + d * 1.5, tip + d * 9.6, cfg.pick(0.48, 0.55)), 0.05);
    for z in [2.6, 4.1, 8.6] {
        f.add(ring(&Local { c: tip + d * z, r: m, s: 1.0 }, 0.0, 0.5, 0.34, 0.0, 0.0, 1.0), 0.05);
    }
    let end = Local { c: tip + d * 10.5, r: basis(FRONT, d), s: 1.0 };
    f.add(ring(&end, 0.0, 0.85, cfg.pick(0.36, 0.45), 0.0, 0.0, 1.0), 0.08);
}

/// Both arms: bare and corded, forearms in riveted iron-bound cuffs.
fn arms(cfg: &Cfg, f: &mut Field, k: &Local) {
    let (tip, d) = iron_line(k);
    let haft = k.r * v(1.0, 0.0, 0.0);
    let arms = [
        (-1.0, v(MID - 4.0, 0.6, 14.9), v(-7.6, -1.0, 13.4), tip + d * 6.2, d, v(-0.35, 0.9, 0.1), 1.0, cfg.pick(0.48, 0.55)),
        (1.0, v(MID + 3.8, 0.7, 14.9), v(7.6, -1.2, 11.2), k.p(v(6.4, 1.1, 0.95)), haft, v(0.0, 0.75, 0.75), 1.0, 0.6),
    ];
    for (x, sh, el, hand, axis, back, turn, rh) in arms {
        let wr = grip(cfg, f, hand, axis, back, rh, 0.76, turn, 0.0);
        f.add(Sphere(sh, 1.95), 0.6);
        f.add(Cone(sh, el, 1.55, 1.15), 0.4);
        f.add(muscle(sh.lerp(el, 0.15) + UP * 0.3, el, 1.35, 1.2, 0.42), 0.25);
        f.add(muscle(sh + v(x * 0.4, 0.0, 0.7), sh.lerp(el, 0.5), 1.45, 1.4, 0.6), 0.2);
        f.add(Sphere(el, 1.2), 0.3);
        f.add(Cone(el, wr, 1.3, 0.85), 0.3);
        // cuff
        let ax = (wr - el).unit();
        let len = (wr - el).len();
        let c = Local { c: el, r: facing(ax), s: 1.0 };
        f.add(Cone(c.p(UP * (0.36 * len)), c.p(UP * (0.86 * len)), 1.5, 1.2), 0.05);
        for (t, r) in [(0.27, 1.42), (0.88, 1.12)] {
            f.add(ring(&c, t * len, r, 0.36, 0.0, 0.0, 1.0), 0.05);
        }
        for i in 0..6 {
            let a = f64::from(i) * PI / 3.0 + 0.3;
            f.add(c.sphere(v(1.4 * a.cos(), 1.4 * a.sin(), 0.58 * len), cfg.pick(0.32, 0.4)), 0.04);
        }
    }
}

/// Distance from (x, y) to the crack, and how far along it.
fn crack(x: f64, y: f64) -> (f64, f64) {
    const LINE: [[f64; 2]; 6] = [[-12.0, -0.5], [-7.6, -2.2], [-2.0, -2.6], [2.2, -5.2], [6.2, -5.0], [12.0, -7.4]];
    let (mut best, mut along, mut s) = (f64::INFINITY, 0.0, 0.0);
    for w in LINE.windows(2) {
        let (ex, ey) = (w[1][0] - w[0][0], w[1][1] - w[0][1]);
        let l = ex.hypot(ey);
        let t = (((x - w[0][0]) * ex + (y - w[0][1]) * ey) / (l * l)).clamp(0.0, 1.0);
        let d = (x - w[0][0] - ex * t).hypot(y - w[0][1] - ey * t);
        if d < best {
            (best, along) = (d, s + l * t);
        }
        s += l;
    }
    (best, along)
}

/// A finished blade standing in the quench: point down, tang up.
fn blade(cfg: &Cfg, f: &mut Field, foot: V3, d: V3, len: f64, w: f64) {
    let m = basis(d.unit(), v(0.4, -1.0, 0.0));
    let t = cfg.pick(0.32, 0.66);
    let k = Local { c: foot, r: m, s: 1.0 };
    let flat = move |p: V3| {
        let q = k.r.inv(p - k.c);
        let ridge = t + 0.5 * (1.0 - q[0].abs() / w).clamp(0.0, 1.0);
        ((q[0].abs() - w).max(q[1].abs() - ridge)).max((q[2] + 0.8 * q[0].abs() - len).max(-q[2]) * 0.78) * 0.9
    };
    let e = V3::splat(w + 0.3);
    f.add(Func(flat, foot.min(k.p(UP * len)) - e, foot.max(k.p(UP * len)) + e), 0.05);
    f.add(Cone(k.p(UP * (len - 0.5)), k.p(UP * (len + 1.9)), 0.62, 0.48), 0.08);
}

/// Basalt anvil and columns, the magma crack with an iron heating in it, and the quenching trough.
fn scenery(cfg: &Cfg, g: &mut Field, r_top: f64, k: &Local, seed: u64) {
    let (n1, n2) = (Noise2::new(3.0, seed), Noise2::new(0.9, seed + 1));
    let ripple = cfg.pick(0.16, 0.12);
    loft::ground(g, r_top, move |x, y| {
        let (d, s) = crack(x, y);
        let wide = 1.35 + 0.5 * n1.at(2.0 * x, 2.0 * y);
        let crust = 0.95 + 0.3 * n1.at(x, y) + 0.12 * n2.at(x, y) + 0.6 * (-(d - wide).max(0.0) / 1.2).exp();
        let melt = 0.15 + ripple * (4.4 * s - 1.6 * d * d).sin();
        melt + (crust - melt) * ((d - wide) / 0.3 + 0.5).clamp(0.0, 1.0)
    });
    for (x, y, r) in [(3.4, -5.4, 0.55), (4.6, -4.8, 0.42), (8.6, -6.0, 0.6), (-9.0, -1.7, 0.6)] {
        g.add(Sphere(v(x, y, 0.2), r), 0.1);
    }
    // anvil: one great column broken off aslant, lesser ones round it, an iron plate let into the top
    let n = k.r * UP;
    g.add(column(k.p(UP * -0.4), n, 3.15, 0.0), 0.05);
    for (x, y, z, r, turn) in [(-7.7, -5.0, 3.6, 1.55, 0.3), (-6.6, -8.0, 2.2, 1.4, 0.0), (0.6, -9.0, 1.9, 1.3, 0.2), (-3.0, -10.1, 1.5, 1.2, 0.5)] {
        g.add(column(v(x, y, z), v(0.1 * x, 0.05 * y, 2.0), r, turn), 0.05);
    }
    g.add(k.cuboid(v(0.0, 0.0, -0.2), v(3.3, 2.7, 0.5), 0.2, M3::ID), 0.04);
    let side = Local { c: v(k.c[0], k.c[1], 0.0), r: M3::ID, s: 1.0 };
    for (a, i) in [(-60.0f64, 1), (-120.0, 2)] {
        let d = v(a.to_radians().cos(), a.to_radians().sin(), 0.0);
        rune(cfg, g, &Local { c: side.p(d * 3.15 + UP * 3.65), r: basis(d, UP), s: 1.0 }, i, 0.78);
    }
    // columns at his back right, a hammer on the lower one
    for (x, y, z, turn) in [(-7.6, 4.6, 7.4, 0.1), (-5.2, 7.4, 9.4, 0.1), (-8.2, 1.9, 3.0, 0.4), (-2.4, 9.2, 5.0, 0.1), (0.4, 9.7, 2.4, 0.5)] {
        g.add(column(v(x, y, z), v(-0.12, -0.2, 1.0), 1.6, turn), 0.05);
    }
    let a = 0.1 - PI / 3.0;
    let front = v(a.cos(), a.sin(), 0.0);
    rune(cfg, g, &Local { c: v(-7.6, 4.6, 3.95) + front * 1.6, r: basis(front, UP), s: 1.0 }, 3, 0.9);
    let h = Local { c: v(-7.6, 4.5, 8.1), r: rot(0.0, 0.0, 35.0) * rot(10.0, 0.0, 0.0), s: 1.0 };
    g.add(h.cuboid(v(0.0, 0.0, 0.25), v(1.5, 0.75, 0.75), 0.18, M3::ID), 0.04);
    g.add(rod(h.p(v(0.0, -2.8, 0.25)), h.p(v(0.0, 0.9, 0.25)), cfg.pick(0.45, 0.52)), 0.04);
    // spare iron heating in the crack
    let (a, b) = (v(5.2, -5.3, 0.6), v(7.6, -2.6, 2.6));
    let d = (b - a).unit();
    g.add(rod(a, b + d * 1.2, cfg.pick(0.46, 0.55)), 0.05);
    g.add(Cuboid(a, v(0.8, 0.8, 0.6), 0.12, basis(d, UP)), 0.05);
    g.add(Cone(b - d * 0.2, b + d * 1.6, 0.68, 0.62), 0.05);
    g.add(column(v(8.4, -2.3, 1.9), UP, 1.3, 0.2), 0.05);
    // quenching trough
    let t = Local { c: v(6.4, 6.6, 1.7), r: rot(0.0, 0.0, -44.0), s: 1.0 };
    g.add(t.cuboid(V3::splat(0.0), v(3.5, 2.05, 2.0), 0.3, M3::ID), 0.05);
    g.sub(t.cuboid(UP * 2.0, v(2.8, 1.35, 1.1), 0.2, M3::ID), 0.08);
    for x in [-2.3, 2.3] {
        g.add(t.cuboid(v(x, 0.0, -0.1), v(0.4, 2.25, 1.75), 0.12, M3::ID), 0.04);
    }
    blade(cfg, g, t.p(v(-1.7, 0.1, 0.4)), t.r * v(-0.12, 0.2, 1.0), 6.4, 1.1);
    blade(cfg, g, t.p(v(0.2, 0.3, 0.4)), t.r * v(0.1, 0.18, 1.0), 4.6, 1.0);
    blade(cfg, g, t.p(v(1.8, 0.2, 0.4)), t.r * v(0.22, 0.12, 1.0), 3.2, 0.85);
    for x in [-1.7, 0.2, 1.8] {
        g.add(ring(&Local { c: t.p(v(x, 0.2, 0.85)), r: M3::ID, s: 1.0 }, 0.0, 1.0, cfg.pick(0.28, 0.42), 0.0, 0.0, 1.0), 0.1);
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (diam, seed) = (25.0, 1834);
    let (r_base, _, r_top) = base_dims(diam);
    // z = 0 is the base top
    let (lo, hi) = (v(-r_base, -r_base, -0.6), v(r_base, r_base, 23.0));
    let mut f = Field::new(lo, hi, cfg.vox(0.092));
    let mut ground = Field::new(lo, hi, f.h);
    body(cfg, &mut f);
    tongs(cfg, &mut f);
    let k = Local { c: v(MID - 0.6, -1.9, 18.2), r: rot(0.0, 0.0, -14.0) * rot(15.0, 0.0, 0.0), s: 1.0 };
    f.add(Cone(v(MID - 0.2, 0.9, 15.2), k.p(v(0.0, 0.8, -0.8)), 1.9, 1.65), 0.4);
    head(cfg, &mut f, &k);
    beard(cfg, &mut f, &k);
    let face = anvil_face();
    axe(cfg, &mut f, &face);
    rune_iron(cfg, &mut f, &face);
    arms(cfg, &mut f, &face);
    scenery(cfg, &mut ground, r_top, &face, seed);
    figure(loft::finish(cfg, f, &ground, diam)?, &[("top", k.p(v(0.0, 0.5, 3.0))[2])])
}

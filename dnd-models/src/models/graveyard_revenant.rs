//! Graveyard Revenant (#1074), Huge, 50 mm base: the whole churchyard has a grievance. The dead of a mass grave have risen as one: a giant of
//! earth and corpses with headstones down its back, three skulls that look three ways, and hands whose fingers are arms.
use crate::geom::{basis, v, M3, UP, V3};
use crate::kits::bones::{bone, rib};
use crate::kits::folk::{curve, Local};
use crate::kits::harness::shaft;
use crate::kits::legends::{blades, floor, hide, on, soil, WIDE};
use crate::kits::person::{open_hand, skull};
use crate::kits::sculpt;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Op, Sphere};
use crate::{figure, Built, Cfg, Result};

/// Bodies of earth: middle and radii. The last one is the breast.
const EARTH: [(V3, V3); 4] = [
    (on(0.0, 2.6, 1.5), v(17.5, 15.0, 6.0)),
    (on(0.4, 4.4, 8.5), v(11.0, 9.4, 8.0)),
    (on(0.0, 4.2, 17.5), v(9.6, 7.8, 8.0)),
    (on(0.0, 2.2, 26.0), v(11.6, 7.8, 7.6)),
];
/// Shoulder, elbow, wrist, palm; right and left.
const ARMS: [[V3; 4]; 2] = [
    [on(-10.0, 1.4, 28.0), on(-17.6, -1.6, 20.0), on(-14.6, -10.6, 13.4), on(-13.4, -13.0, 11.0)],
    [on(10.0, 1.4, 28.0), on(17.4, 0.4, 32.0), on(14.6, -8.6, 36.4), on(13.4, -10.8, 38.6)],
];

/// Point on the body of earth i in this direction, `sunk` mm below its surface.
fn face(i: usize, d: V3, sunk: f64) -> V3 {
    let (c, r) = EARTH[i];
    let d = d.unit();
    c + d * (1.0 / d.zip(r, |a, b| a / b).len() - sunk)
}

/// Frame for a skull that looks along d, its crown toward `up`.
fn looking(d: V3, up: V3) -> M3 {
    let y = -d.unit();
    let z = up.perp(y).unit();
    M3([y.cross(z), y, z])
}

/// Headstone of height h whose foot is at p, along `up`, its face toward `front`.
fn headstone(cfg: &Cfg, p: V3, up: V3, front: V3, w: f64, h: f64, cross: bool) -> Vec<Op> {
    let m = looking(front, up);
    let l = Local(p, m, 1.0);
    let t = 0.85;
    let mut o = Vec::new();
    if cross {
        o.push(add(l.cuboid([0.0, 0.0, 0.5 * h - 1.5], [0.85, t, 0.5 * h + 1.5], 0.2), 0.1));
        o.push(add(l.cuboid([0.0, 0.0, 0.68 * h], [w, t, 0.85], 0.2), 0.08));
    } else {
        let z = h - w;
        o.push(add(l.cuboid([0.0, 0.0, 0.5 * z - 1.5], [w, t, 0.5 * z + 1.5], 0.2), 0.1));
        o.push(add(l.disc([0.0, -t, z], [0.0, t, z], w, w, 0.2), 0.05));
        if !cfg.fdm {
            // the inscription is no longer legible, only its lines
            for (i, k) in [0.62, 0.7, 0.45].into_iter().enumerate() {
                let y = z - 0.2 - 1.0 * i as f64;
                o.push(sub(l.cone([-k * w, -t, y], [k * w, -t, y], 0.17, 0.17), 0.04));
            }
        }
        o.push(sub(l.sphere([w, 0.0, z + 0.4 * w], 0.32 * w), 0.1)); // chipped
    }
    o
}

/// The arm of a dead man from a along d: bones or withered flesh, a hand that grasps.
fn reach(cfg: &Cfg, a: V3, d: V3, palm: V3, len: f64, flesh: bool, left: bool) -> Vec<Op> {
    let d = d.unit();
    let e = a + d * len;
    let mut o = Vec::new();
    if flesh {
        o.push(add(Cone(a - d * 1.5, e, 1.05, 0.68), 0.25));
        o.push(add(Ellipsoid(a + d * (0.4 * len), v(1.05, 1.05, 0.3 * len), basis(d, palm)), 0.3));
    } else {
        let w = d.cross(palm).unit() * 0.42;
        o.extend(bone(cfg, a - d * 1.5 + w, e + w * 0.6, 0.42, 0.7));
        o.extend(bone(cfg, a - d * 1.5 - w, e - w * 0.6, 0.38, 0.62));
    }
    o.extend(open_hand(cfg, e + d * 0.7, d, palm, 0.98, 0.55, 0.5, left));
    o
}

fn ground(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![floor(WIDE, soil(cfg, 10741))];
    for (i, (x, y)) in [(-19.0, -6.0), (18.6, 6.4), (-16.0, 14.0), (12.0, 17.6), (3.0, -20.0)].into_iter().enumerate() {
        o.extend(blades(cfg, on(x, y, 0.4), 3.4, 7, 10742 + i as u64));
    }
    // a stone that still stands, and the sexton's spade; the sexton has left
    o.extend(headstone(cfg, on(17.6, -5.6, 0.2), v(0.12, 0.08, 1.0), v(-0.2, -1.0, 0.0), 2.7, 7.0, false));
    let (p, d) = (on(-6.4, -17.6, 0.8), v(0.15, 0.18, 1.0).unit());
    o.extend(shaft(cfg, p, d, 12.0, false));
    let h = cfg.r_haft(0.6);
    o.push(add(Cone(p, p + d * 12.0, h, h), 0.05));
    let m = looking(v(0.3, -1.0, 0.1), d);
    o.push(add(Cuboid(p + d * 1.4, v(1.7, 0.5, 2.2), 0.3, m), 0.1));
    o.push(add(Cone(p + d * 12.0 - m.0[0] * 1.5, p + d * 12.0 + m.0[0] * 1.5, 0.62, 0.62), 0.1));
    o.push(add(Ellipsoid(p, v(2.6, 2.2, 1.1), M3::ID), 0.3));
    o
}

/// Earth, roots, and the dead in it.
fn body(cfg: &Cfg) -> Vec<Op> {
    let mut o: Vec<Op> = EARTH.iter().enumerate().map(|(i, (c, r))| add(hide(Ellipsoid(*c, *r, M3::ID), 2.6, 0.5, 10750 + i as u64), 2.5)).collect();
    for (i, a) in ARMS.iter().enumerate() {
        for (k, r) in [(0, [5.0, 3.9]), (1, [4.1, 2.9]), (2, [3.0, 2.8])] {
            o.push(add(hide(Cone(a[k], a[k + 1], r[0], r[1]), 1.9, 0.4, 10760 + (3 * i + k) as u64), 1.0));
        }
    }
    // skulls that look out of the earth
    for (n, (i, d, s)) in [
        (3, v(-0.62, -1.0, -0.1), 1.0),
        (3, v(0.7, -1.0, 0.0), 0.95),
        (2, v(0.05, -1.0, 0.1), 1.1),
        (2, v(-0.9, -0.6, 0.2), 0.95),
        (1, v(0.75, -1.0, 0.25), 1.05),
        (1, v(-0.45, -1.0, 0.3), 0.95),
        (0, v(-0.9, -0.9, 0.55), 1.05),
        (0, v(0.35, -1.0, 0.5), 1.0),
        (0, v(1.0, 0.15, 0.6), 1.0),
        (2, v(0.8, 0.9, 0.1), 1.0),
        (1, v(-0.6, 1.0, 0.2), 1.0),
    ]
    .into_iter()
    .enumerate()
    {
        let tilt = v(0.5 * (2.1 * n as f64).sin(), 0.0, 1.0);
        o.extend(skull(cfg, face(i, d, 0.7), looking(d + UP * 0.1, tilt), s, n % 2 == 0));
    }
    // arms that reach out of it
    for (n, (i, d, up, len)) in [
        (0, v(-0.25, -1.0, 0.55), 0.6, 5.0),
        (0, v(0.8, -0.8, 0.5), 0.8, 5.4),
        (0, v(-1.0, 0.1, 0.55), 0.9, 5.2),
        (1, v(0.15, -1.0, 0.1), 0.3, 4.6),
        (2, v(0.75, -0.9, 0.0), 0.2, 4.8),
        (2, v(-0.45, -1.0, -0.2), -0.5, 4.4),
        (3, v(0.1, -1.0, 0.25), 0.2, 4.6),
        (2, v(-1.0, 0.7, 0.0), 0.3, 4.8),
        (1, v(1.0, 0.7, 0.2), 0.5, 5.0),
    ]
    .into_iter()
    .enumerate()
    {
        let e = v(d[0], d[1], 0.0).unit();
        o.extend(reach(cfg, face(i, d, 0.4), e + UP * up, UP * 0.4 + v(-e[1], e[0], 0.0), len, n % 3 != 1, n % 2 == 0));
    }
    // two rib cages, half dug out
    for (i, d, s) in [(3, v(0.02, -1.0, -0.55), 1.0), (1, v(-0.95, -0.55, 0.0), 0.9)] {
        let m = looking(d, UP + v(0.25, 0.0, 0.0));
        let c = face(i, d, 1.2);
        o.extend(bone(cfg, c + m * v(0.0, -1.9, 3.0) * s, c + m * v(0.0, -1.9, -2.6) * s, 0.5, 0.75));
        for k in 0..5 {
            let z = 2.4 - 1.1 * f64::from(k);
            o.extend(rib(cfg, c + m * v(0.0, 0.0, z) * s, m, (2.1 + 0.12 * f64::from(k)) * s, std::f64::consts::PI, 2.0 * std::f64::consts::PI, 0.36));
        }
    }
    // roots across it
    for p in [
        [face(3, v(-1.0, -0.5, 0.6), 0.2), face(3, v(-0.2, -1.0, 0.55), 0.0), face(3, v(0.5, -1.0, -0.35), 0.0), face(2, v(1.0, -0.4, -0.2), 0.3)],
        [face(2, v(-1.0, -0.3, 0.5), 0.3), face(2, v(-0.7, -1.0, -0.3), 0.0), face(1, v(0.35, -1.0, 0.2), 0.0), face(1, v(1.0, -0.6, -0.1), 0.3)],
        [face(3, v(1.0, 0.8, 0.4), 0.3), face(3, v(0.0, 1.0, -0.2), 0.0), face(2, v(-0.6, 1.0, 0.1), 0.0), face(1, v(-1.0, 0.6, 0.0), 0.3)],
    ] {
        o.push(add(curve(&p, &[0.9, 0.7, 0.75, 0.6]), 0.3));
    }
    o
}

/// Headstones along the backbone and on the shoulders.
fn stones(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    for (i, d, up, w, h, cross) in [
        (3, v(-0.1, 0.8, 0.75), v(-0.1, 0.55, 1.0), 2.9, 7.6, false),
        (3, v(-0.75, 0.35, 0.8), v(-0.55, 0.2, 1.0), 2.4, 6.6, true),
        (3, v(0.75, 0.45, 0.8), v(0.5, 0.35, 1.0), 2.5, 6.0, false),
        (2, v(0.15, 1.0, 0.35), v(0.1, 1.0, 0.8), 2.7, 6.4, false),
        (1, v(-0.15, 1.0, 0.4), v(-0.15, 1.0, 0.7), 2.4, 5.6, true),
    ] {
        o.extend(headstone(cfg, face(i, d, 0.8), up, v(0.15 * d[0], -1.0, 0.35), w, h, cross));
    }
    o
}

/// Three skulls on one neck of earth, the middle one foremost.
fn heads(cfg: &Cfg) -> Vec<Op> {
    let c = on(0.0, -4.6, 33.4);
    let mut o = vec![add(hide(Cone(on(0.0, 0.6, 29.0), c, 5.0, 3.4), 1.8, 0.35, 10770), 1.2)];
    for (p, d, tilt, s) in [
        (v(-3.4, -0.6, 0.6), v(-0.85, -1.0, -0.1), -0.25, 1.35),
        (v(3.4, -0.4, 0.2), v(0.9, -1.0, 0.1), 0.3, 1.3),
        (v(0.0, -2.0, 1.4), v(0.0, -1.0, -0.2), 0.0, 1.7),
    ] {
        o.extend(skull(cfg, c + p, looking(d, v(tilt, 0.0, 1.0)), s, true));
    }
    // a shroud over them, torn
    for (a, b, e) in [(-0.9, -6.4, 25.4), (0.0, -1.0, 24.0), (0.9, 6.0, 26.4)] {
        let line = [c + v(2.2 * a, 0.2, 4.0), c + v(3.6 * a, 3.4, 3.0), on(1.1 * b, 6.4, 30.0), on(1.5 * b, 9.6, e)];
        o.push(add(curve(&line, &[1.0, 1.2, 1.3, 0.6]), 0.8));
    }
    o
}

/// Five arms for the fingers of each hand.
fn hands(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    for (i, a) in ARMS.iter().enumerate() {
        let s = if i == 0 { -1.0 } else { 1.0 };
        let d = (a[3] - a[2]).unit();
        // palms: the right one down to the prey, the left one to the front
        let palm = if i == 0 { v(0.5, 0.4, -0.8) } else { v(-0.3, -1.0, -0.4) }.perp(d).unit();
        let side = palm.cross(d);
        o.push(add(hide(Ellipsoid(a[3], v(3.4, 2.1, 3.0), M3([side, palm, d])), 1.6, 0.3, 10780 + i as u64), 0.6));
        for k in 0..4 {
            let t = -1.0 + 2.0 * f64::from(k) / 3.0;
            let f = (d + side * (0.5 * t) + palm * 0.25).unit();
            o.extend(reach(cfg, a[3] + side * (2.4 * t) + d * 1.6, f, palm, 3.4 - 0.5 * t.abs(), k % 2 == 0, k < 2));
        }
        let f = (side * -s + d * 0.4 + palm * 0.5).unit();
        o.extend(reach(cfg, a[3] - side * (2.2 * s), f, palm, 2.6, true, i == 0));
    }
    // graveclothes on the forearms
    for a in ARMS {
        for t in [0.3, 0.55] {
            let p = a[1].lerp(a[2], t);
            let m = basis(a[2] - a[1], UP);
            let r = 3.95 - 1.1 * t;
            let line: Vec<V3> = (0..=12).map(|k| { let (s, c) = (f64::from(k) * std::f64::consts::TAU / 12.0).sin_cos(); p + m * v(r * s, r * c, 0.8 * s) }).collect();
            o.push(add(curve(&line, &[0.7]), 0.2));
        }
    }
    o.push(add(Sphere(ARMS[1][1], 3.9), 0.8)); // elbow of the raised arm
    o
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let mut o = ground(cfg);
    o.extend(body(cfg));
    o.extend(stones(cfg));
    o.extend(heads(cfg));
    o.extend(hands(cfg));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    // top of the middle skull
    figure(sculpt::finish(cfg, WIDE, 0.14, 0.0, &parts(cfg))?, &[("top", 34.8 + 2.0 * 1.7)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_piece() {
        crate::kits::gith::assert_whole(WIDE, parts);
    }

    #[test]
    fn skulls_look_forward() {
        let m = looking(v(0.0, -1.0, 0.0), UP);
        assert!((m * v(0.0, -1.0, 0.0) - v(0.0, -1.0, 0.0)).len() < 1e-9 && (m * UP - UP).len() < 1e-9);
        assert!((m * v(1.0, 0.0, 0.0) - v(1.0, 0.0, 0.0)).len() < 1e-9);
    }
}

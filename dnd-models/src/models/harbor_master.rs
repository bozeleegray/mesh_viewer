//! Harbor Master (#1734), Medium NPC, 25 mm base: up on a bollard at the edge of the quay, waving a ship off with a
//! rolled chart and bawling after it. A gull has settled on her bicorne and screams along.
//! The wind blows toward her left (+x): coat tails, hair and the signal flag all follow it.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::folk::*;
use crate::noise::Noise2;
use crate::sdf::{add, smax, sub, Cone, Ellipsoid, Func, Op, Sphere, Tube};
use crate::{union, Built, Cfg, Result};
use std::f64::consts::PI;

const DIAM: f64 = 25.0;
/// Top of the quay and of the bollard above the base top.
const QUAY: f64 = 1.5;
const BOLLARD: f64 = 5.6;
const POST: (f64, f64) = (0.0, 1.0);

/// Edge of the quay: positive on the stones, negative over the water.
fn inland(x: f64, y: f64) -> f64 {
    y + 5.6 + 0.22 * x
}

fn quay(x: f64, y: f64) -> f64 {
    let e = inland(x, y);
    // paving: a row of coping stones along the edge, then slabs in bond
    let u = x - 0.22 * y;
    let (row, start, depth) = if e < 2.6 { (0.0, 0.0, 2.6) } else { (((e - 2.6) / 3.3).floor() + 1.0, 2.6, 3.3) };
    let across = (e - start).rem_euclid(depth);
    let along = (u + 2.3 * (row % 2.0) + 0.7 * row).rem_euclid(4.7);
    let joint = across.min(depth - across).min(along.min(4.7 - along));
    let cell = ((u + 2.3 * (row % 2.0) + 0.7 * row) / 4.7).floor();
    let stone = QUAY + 0.07 * (5.0 * cell + 3.0 * row).sin() - 0.3 * (1.0 - joint / 0.28).clamp(0.0, 1.0);
    let water = 0.3 + 0.2 * (1.9 * e + 0.8 * (0.9 * x).sin()).sin();
    let t = (e / 0.9).clamp(0.0, 1.0);
    water + (stone - water) * t
}

/// Bollard with the mooring line round it, the line's coil, and the signal flag.
fn scene(cfg: &Cfg) -> Vec<Op> {
    let c = |z: f64| at(POST.0, POST.1, z);
    let mut o = vec![
        add(Disc(c(0.4), c(QUAY + 0.55), 2.75, 0.2), 0.05),
        add(union![0.5; Cone(c(1.4), c(4.2), 2.15, 1.85), Disc(c(BOLLARD - 1.25), c(BOLLARD), 3.2, 0.42)], 0.15),
    ];
    for a in round(6, 0.5) {
        o.push(add(Sphere(c(QUAY + 0.55) + v(2.4 * a.cos(), 2.4 * a.sin(), 0.0), cfg.pick(0.27, 0.36)), 0.04)); // bolts
    }
    // three turns of the line, then over the edge into the water
    let r = cfg.pick(0.42, 0.52);
    let mut line: Vec<V3> = linspace(0.0, 1.0, 49).map(|t| {
        let a = -2.2 - 6.0 * PI * (1.0 - t);
        c(2.55 + 1.55 * (1.0 - t)) + v(2.4 * a.cos(), 2.4 * a.sin(), 0.0)
    }).collect();
    line.extend(spline(&[line[48], at(-3.2, -2.8, 1.95), at(-4.8, -4.4, 1.85), at(-6.0, -5.6, 0.7), at(-6.6, -7.4, 0.3)], 8).into_iter().skip(1));
    o.extend(rope(cfg, &line, r));
    // the coil
    let k = at(7.3, -0.6, QUAY);
    let coil: Vec<V3> = linspace(0.0, 1.0, 100).map(|t| {
        let a = 8.0 * PI * t;
        let rr = 2.2 + 0.12 * (3.0 * a).sin();
        k + v(rr * a.cos(), rr * a.sin(), 0.3 + 2.0 * t)
    }).collect();
    let r = cfg.pick(0.5, 0.56);
    o.extend(rope(cfg, &coil, r));
    let end = coil[99];
    o.extend(rope(cfg, &spline(&[end, end + v(0.3, 1.3, -0.4), end + v(-0.6, 2.5, -1.9), end + v(-1.9, 3.3, -2.1)], 8), r));
    // staff and swallow-tailed flag, quartered
    let (foot, top) = (at(2.3, 8.0, 0.6), at(2.3, 8.0, 18.6));
    let pr = cfg.r_haft(0.5);
    o.push(add(Cone(foot, top, pr, pr), 0.0));
    o.push(add(Disc(foot, foot + UP * 1.8, 1.2, 0.25), 0.2));
    o.push(add(Sphere(top, pr + 0.35), 0.05));
    let t = cfg.pick(0.4, 0.55);
    let s = top - UP * 4.0;
    let flag = move |p: V3| {
        let q = p - s;
        let (x, z) = (q[0], q[2] + 0.12 * q[0]);
        let y = q[1] - 0.55 * (x * 0.95).sin() * (x / 3.0).clamp(0.0, 1.0);
        let notch = x - 6.9 + 2.0 * (1.0 - z.abs() / 3.0).max(0.0);
        let raised = if (x > 2.7) == (z > 0.0) { 0.16 } else { 0.0 };
        (smax(smax(z.abs() - 3.0, notch * 0.8, 0.15), -x, 0.05)).max((y.abs() - t - raised) * 0.75)
    };
    o.push(add(Func(flag, s - v(0.2, 1.7, 4.2), s + v(7.6, 1.7, 3.4)), 0.05));
    for z in [2.6, -2.6] {
        o.push(add(hoop(s + UP * z, UP, pr + 0.05, cfg.pick(0.34, 0.42)), 0.05));
    }
    o
}

/// Laid rope: a tube with strands winding round it.
fn rope(cfg: &Cfg, p: &[V3], r: f64) -> Vec<Op> {
    let mut o = vec![add(Tube::new(p, &vec![r; p.len()], true), 0.05)];
    if !cfg.fdm {
        let mut run = 0.0;
        for w in p.windows(2) {
            run += (w[1] - w[0]).len();
            if run < 0.62 {
                continue;
            }
            run = 0.0;
            let d = (w[1] - w[0]).unit();
            let up = if d[2].abs() > 0.8 { v(1.0, 0.0, 0.0) } else { UP };
            let side = d.cross(up).unit();
            o.push(sub(hoop(w[0], d + side * 0.6, r * 1.12, 0.08), 0.04));
        }
    }
    o
}

fn chart_ends() -> (V3, V3) {
    let b = stand();
    let hand = b.p(-7.6, -3.9, 18.6);
    (hand, v(-0.42, -0.2, 0.88).unit())
}

fn stand() -> Local {
    Local(at(POST.0, POST.1, BOLLARD), rot(0.0, 0.0, -12.0), 1.0)
}

/// Trunk: leans after the ship, right shoulder forward.
fn trunk() -> Local {
    let b = stand();
    let m = b.1 * rot(5.0, -5.0, 0.0);
    Local(b.p(0.0, 0.1, 9.0) - m * v(0.0, 0.0, 9.0), m, 1.0)
}

fn body(cfg: &Cfg) -> Vec<Op> {
    let (b, t) = (stand(), trunk());
    let mut o = Vec::new();
    // coat, open in front below the waist
    let folds = |a: f64, z: f64| {
        let k = ((10.0 - z) / 6.0).clamp(0.0, 1.0);
        k * (0.34 * (7.0 * a + 0.8 * (2.0 * a).sin()).cos() + 0.12 * (4.0 * a + 1.0).cos())
    };
    let coat = Gown {
        rows: vec![[3.2, 4.1, 3.4, 1.0, 0.9], [6.6, 3.25, 2.75, 0.4, 0.45], [9.4, 2.45, 2.0, 0.0, 0.15], [11.2, 1.98, 1.6, 0.0, 0.05], [13.6, 2.4, 1.85, 0.0, -0.05], [15.6, 2.6, 1.65, 0.0, 0.2], [16.8, 1.8, 1.3, 0.0, 0.25], [17.6, 1.05, 1.0, 0.0, 0.15]],
        folds,
        frame: t,
    };
    let half = |z: f64| interp(z, &[(3.0, 1.9), (6.5, 1.35), (9.7, 0.35)]);
    let slit = Func(move |p: V3| {
        let q = t.1.inv(p - t.0);
        smax(((q[0] - 0.15).abs() - half(q[2])) * 0.9, (q[1] + 0.35).max(q[2] - 9.8).max(2.4 - q[2]), 0.15)
    }, t.0 - v(4.5, 6.0, 0.0), t.0 + v(4.5, 3.0, 11.0));
    let hem = coat.band(32.0, 322.0, 3.45, 0.0, cfg.pick(0.36, 0.5));
    let edge = |s: f64| -> Tube {
        let pts: Vec<(f64, f64)> = [3.6, 5.2, 6.8, 8.4, 9.9].iter().map(|&z| {
            // angle at which the cloth passes the opening
            let a = linspace(0.0, 60.0, 121).find(|&a| (t.1.inv(coat.on(s * a, z, 0.0).0 - t.0)[0] - 0.15).abs() >= half(z) + 0.12).unwrap_or(35.0);
            (s * a, z)
        }).collect();
        curve(&coat.line(&pts, 0.0), &[cfg.pick(0.34, 0.5)])
    };
    let edges = [edge(-1.0), edge(1.0)];
    let sash = coat.band(-180.0, 180.0, 10.75, 0.0, cfg.pick(0.45, 0.55));
    let sash2 = coat.band(-180.0, 180.0, 11.45, 0.0, cfg.pick(0.42, 0.5));
    let lapels: Vec<Tube> = [-1.0, 1.0].map(|s| curve(&coat.line(&[(s * 16.0, 11.9), (s * 33.0, 13.2), (s * 40.0, 14.6), (s * 34.0, 15.9), (s * 28.0, 16.7)], 0.1), &[cfg.pick(0.34, 0.5)])).into();
    let buttons: Vec<V3> = [12.4, 13.55, 14.7].iter().flat_map(|&z| [-1.0, 1.0].map(|s| coat.on(s * interp(z, &[(12.4, 13.0), (14.7, 24.0)]), z, 0.22).0)).collect();
    let pockets: Vec<Tube> = [-68.0, 68.0].map(|a| curve(&coat.line(&[(a - 17.0, 8.1), (a, 7.85), (a + 17.0, 8.1)], 0.08), &[cfg.pick(0.32, 0.48)])).into();
    let (strap, sn) = coat.on(-64.0, 10.6, 0.3);
    let (low, _) = coat.on(-62.0, 7.2, 0.75);
    o.push(add(coat, 0.0));
    for s in [-1.0, 1.0] {
        o.push(add(t.ell([s * 0.98, -1.35, 13.65], [1.02, 0.85, 1.05]), 0.5));
    }
    o.push(sub(slit, 0.12));
    o.push(add(hem, 0.1));
    for e in edges.into_iter().chain(lapels).chain(pockets) {
        o.push(add(e, 0.08));
    }
    o.push(add(sash, 0.06));
    o.push(add(sash2, 0.06));
    for p in buttons {
        o.push(add(Sphere(p, cfg.pick(0.3, 0.42)), 0.04));
    }
    // vent of the coat at the back
    if !cfg.fdm {
        o.push(sub(t.tube(&[[0.35, 2.4, 9.0], [0.6, 3.6, 6.4], [1.0, 4.5, 3.4]], &[0.1, 0.25, 0.4]), 0.15));
    }
    // breeches and turned-down boots, planted on the bollard
    for s in [-1.0, 1.0] {
        let (hip, a, f) = (t.p(s * 1.0, 0.1, 9.2), b.p(s * 1.3, 0.75, 1.3), b.dir(s * 0.22, -1.0, 0.0));
        let (k, a) = two_bone(hip, a, 4.2, 4.1, f + b.dir(s * 0.4, 0.0, 0.0));
        let d = (k - a).unit();
        o.push(add(union![0.3; Cone(hip, k, 1.3, 1.0), Sphere(k, 1.0)], 0.15));
        o.extend(shoe(a, f, 0.92));
        o.push(add(Cone(a, mix(a, k, 0.75), 0.82, 1.08), 0.12));
        o.push(add(Disc(mix(a, k, 0.58), mix(a, k, 0.86), 1.3, 0.2), 0.06));
        o.push(add(hoop(mix(a, k, 0.86), d, 1.12, cfg.pick(0.3, 0.42)), 0.06));
    }
    // tide book on a strap from the sash
    let r = cfg.pick(0.32, 0.48);
    o.push(add(curve(&[strap, mix(strap, low, 0.5) + sn * 0.15, low], &[r]), 0.05));
    let side = UP.cross(sn).unit();
    o.extend(book(cfg, &Local(low - UP * 0.2 + sn * 0.1, M3([side, sn.cross(side), sn]), 1.0), [1.05, 1.4, cfg.pick(0.52, 0.66)]));
    o.push(add(Cone(low + UP * 1.4 + sn * 0.6, low - UP * 1.7 + sn * 0.6, r, r), 0.05));
    o
}

/// Epaulette with its fringe at the point of the shoulder.
fn epaulette(cfg: &Cfg, t: &Local, s: f64, sh: V3, arm: V3) -> Vec<Op> {
    let out = (arm + t.dir(s, 0.0, 0.0) * 0.8).unit();
    let up = (UP - out * out.dot(UP)).unit();
    let side = out.cross(up);
    let c = sh + up * 1.05 + out * 0.35;
    let m = M3([side, out, up]);
    let mut o = vec![
        add(Ellipsoid(c, v(1.25, 1.1, 0.45), m), 0.08),
        add(Cone(c, t.p(s * 1.35, 0.15, 17.0), 0.55, 0.42), 0.1),
    ];
    for a in linspace(-75.0, 75.0, if cfg.fdm { 4 } else { 8 }) {
        let (n, k) = f64::to_radians(a).sin_cos();
        let p = c + side * (1.2 * n) + out * (1.1 * k);
        o.push(add(Cone(p, p - up * 1.05 + out * (0.25 * k) + side * (0.2 * n), cfg.pick(0.27, 0.5), cfg.pick(0.27, 0.48)), 0.04));
    }
    o
}

fn arms(cfg: &Cfg) -> Vec<Op> {
    let t = trunk();
    let mut o = Vec::new();
    let sleeve = |o: &mut Vec<Op>, s: f64, e: V3, w: V3| {
        let sh = t.p(s * 2.35, 0.15, 15.6);
        let d = (w - e).unit();
        o.push(add(union![0.4; Sphere(sh, 1.2), Cone(sh, e, 1.12, 1.0), Cone(e, mix(e, w, 0.6), 1.0, 0.92)], 0.3));
        // deep cuff with its buttons
        o.push(add(Disc(mix(e, w, 0.45), mix(e, w, 0.86), 1.22, 0.15), 0.06));
        o.push(add(hoop(mix(e, w, 0.46), d, 1.16, cfg.pick(0.28, 0.4)), 0.05));
        o.push(add(Cone(mix(e, w, 0.8), w, 0.72, 0.6), 0.05));
        o.push(add(hoop(mix(e, w, 0.93), d, 0.7, cfg.pick(0.28, 0.4)), 0.06)); // shirt cuff
        let n = basis(d, t.dir(s, -0.6, 0.3)).0[1];
        for u in [0.55, 0.76] {
            o.push(add(Sphere(mix(e, w, u) + n * 1.24, cfg.pick(0.27, 0.4)), 0.03));
        }
        o.extend(epaulette(cfg, &t, s, sh, (e - sh).unit()));
    };
    // right arm: the chart, flung out after the ship
    let (hand, ax) = chart_ends();
    let sh = t.p(-2.35, 0.15, 15.6);
    let back = (sh - hand).unit();
    let out = (back - ax * back.dot(ax)).unit();
    let rc = cfg.pick(0.78, 0.82);
    let (e, w) = two_bone(sh, hand + out * (rc + 0.75), 4.1, 4.0, v(-0.2, 0.7, -1.0));
    sleeve(&mut o, -1.0, e, w);
    o.push(add(Cone(w, hand + out * (rc + 0.35), 0.6, 0.55), 0.15));
    o.extend(grip(cfg, hand, ax, out, rc, 0.98, 1.0));
    let (a, z) = (hand - ax * 2.6, hand + ax * 4.6);
    o.push(add(Disc(a, z, rc, 0.08), 0.0));
    let m = basis(ax, out);
    // loose edge of the sheet, and the roll seen from its ends
    let q = m.0[1] * -0.55 + m.0[0] * -0.7;
    o.push(add(Cone(hand + ax * 1.6 + q, z - ax * 0.3 + q * 1.12, cfg.pick(0.3, 0.45), cfg.pick(0.34, 0.48)), 0.06));
    if !cfg.fdm {
        for (p, s) in [(a, -1.0), (z, 1.0)] {
            o.push(sub(hoop(p + ax * (0.02 * s), ax, 0.42, 0.1), 0.02));
            o.push(sub(Sphere(p + ax * (0.05 * s), 0.16), 0.03));
        }
    }
    o.push(add(hoop(hand + ax * 2.6, ax, rc, cfg.pick(0.24, 0.34)), 0.04)); // ribbon

    // left arm: clamps the spyglass against her ribs
    let (tail, front) = (t.p(3.25, 3.4, 13.3), t.p(3.1, -4.9, 12.0));
    let g = (front - tail).unit();
    let l = (front - tail).len();
    for (u0, u1, r) in [(0.0, 0.36, 0.7), (0.3, 0.68, 0.85), (0.6, 1.0, 1.02)] {
        o.push(add(Disc(tail + g * (l * u0), tail + g * (l * u1), r, 0.1), 0.03));
        o.push(add(hoop(tail + g * (l * u1 - 0.3), g, r, cfg.pick(0.24, 0.34)), 0.04));
    }
    o.push(add(hoop(tail + g * 0.25, g, 0.68, cfg.pick(0.26, 0.36)), 0.04));
    o.push(sub(Disc(front - g * 0.35, front + g, 0.68, 0.05), 0.05));
    let hold = tail + g * (l * 0.78);
    let dir = t.dir(1.0, 0.25, -0.15);
    let out = (dir - g * dir.dot(g)).unit();
    let sh = t.p(2.35, 0.15, 15.6);
    let (e, w) = two_bone(sh, hold + out * 1.6 - g * 0.5, 4.1, 4.0, t.dir(1.0, 0.7, -0.6));
    sleeve(&mut o, 1.0, e, w);
    o.push(add(Cone(w, hold + out * 1.35, 0.6, 0.55), 0.15));
    o.extend(grip(cfg, hold, g, out, 1.02, 0.98, 1.0));
    o
}

fn head_frame() -> Local {
    let t = trunk();
    Local(t.p(-0.15, -0.55, 19.9), stand().1 * rot(-5.0, -3.0, -20.0), 0.95)
}

/// Her face: narrow jaw, small nose, brows drawn together, mouth wide open. Same size and origin as `folk::face`.
fn shouting_face(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let mut o = vec![
        add(l.ell([0.0, 0.1, 0.35], [1.8, 2.0, 2.05]), 0.1),
        add(l.ell([0.0, -0.65, -0.75], [1.4, 1.35, 1.45]), 0.5),
        add(l.ell([0.0, -1.2, -1.95], [0.62, 0.6, 0.5]), 0.45), // chin, dropped
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.ell([s * 0.92, -1.4, -0.62], [0.55, 0.48, 0.42]), 0.35)); // cheek
        o.push(sub(l.ell([s * 0.7, -2.15, 0.1], [0.45, 0.32, 0.3]), 0.22));
        o.push(add(l.ell_r([s * 0.7, -1.68, 0.08], [0.42, 0.3, 0.27], rot(0.0, -s * 8.0, s * 14.0)), 0.03));
        // upper lid with its lashes, drawn out at the corner
        o.push(add(l.tube(&[[s * 0.27, -1.98, 0.1], [s * 0.65, -2.05, 0.4], [s * 1.12, -1.78, 0.28], [s * 1.36, -1.55, 0.34]], &[cfg.pick(0.13, 0.24)]), 0.05));
        if !cfg.fdm {
            o.push(sub(l.sphere([s * 0.7, -2.02, 0.1], 0.14), 0.03));
        }
        o.push(add(l.tube(&[[s * 0.28, -1.98, 0.68], [s * 0.75, -1.98, 0.92], [s * 1.35, -1.6, 0.85]], &[cfg.pick(0.17, 0.26), cfg.pick(0.12, 0.24)]), 0.08));
        o.push(add(l.sphere([s * 0.2, -2.12, -0.55], 0.17), 0.1)); // nostrils
    }
    o.push(add(l.cone([0.0, -1.85, 0.35], [0.0, -2.3, -0.42], 0.17, 0.2), 0.16));
    // open mouth: lips round a deep hollow
    o.push(add(l.ell([0.0, -1.45, -1.4], [0.72, 0.6, 0.72]), 0.2));
    let lips: Vec<[f64; 3]> = linspace(0.0, 2.0 * PI, 17).map(|a: f64| [0.5 * a.sin(), -2.0 + 0.12 * a.sin().abs() - 0.1 * (a.cos() - 1.0), -1.42 + 0.5 * a.cos()]).collect();
    o.push(add(l.tube(&lips, &[cfg.pick(0.16, 0.24)]), 0.08));
    o.push(sub(l.ell([0.0, -2.15, -1.42], [0.38, 0.7, 0.4]), 0.05));
    if !cfg.fdm {
        o.push(add(l.ell([0.0, -1.72, -1.08], [0.34, 0.25, 0.13]), 0.03)); // teeth
    }
    o
}

fn head(cfg: &Cfg) -> Vec<Op> {
    let t = trunk();
    let l = head_frame();
    let mut o = vec![add(Cone(t.p(0.0, 0.2, 16.6), l.p(0.0, 0.45, -1.2), 0.95, 0.9), 0.25)];
    o.extend(shouting_face(cfg, &l));
    for s in [-1.0, 1.0] {
        o.push(add(l.sphere([s * 1.98, -0.1, -1.0], cfg.pick(0.3, 0.42)), 0.05)); // earring
    }
    // high collar and neckcloth
    o.push(add(hoop(t.p(0.0, 0.2, 17.35), t.dir(0.0, -0.25, 1.0), 1.2, cfg.pick(0.42, 0.5)), 0.12));
    for (x, z) in [(-0.45, 15.5), (0.4, 15.2)] {
        o.push(add(t.tube(&[[0.0, -1.3, 17.0], [x * 0.6, -1.75, 16.3], [x, -1.75, z]], &[cfg.pick(0.38, 0.48), 0.5, 0.5]), 0.1));
    }
    // hair: pulled back under the hat, a queue with a bow streaming in the wind
    for a in linspace(80.0, 280.0, if cfg.fdm { 9 } else { 17 }) {
        let (s, c) = f64::to_radians(a).sin_cos();
        let q = |r: f64, z: f64| [r * s, 0.12 - 1.07 * r * c, z];
        o.push(add(l.tube(&[q(1.8, 1.4), q(2.02, 0.4), q(1.75, -0.6), [0.35 * s, 2.0, -1.25]], &[cfg.pick(0.4, 0.55)]), 0.08));
    }
    let nape = l.p(0.0, 2.05, -1.25);
    let wind = v(1.0, 0.5, 0.0).unit();
    let world = Local(nape, M3::ID, 1.0);
    for (dz, ph) in [(0.35, 0.0), (0.0, 1.5), (-0.35, 3.0f64)] {
        let p: Vec<[f64; 3]> = linspace(0.0, 1.0, 7).map(|u| {
            let q = wind * (6.0 * u) + UP * (dz * (PI * u).sin() * 1.7 - 1.6 * u + 0.5 * (5.0 * u + ph * 0.2).sin());
            [q[0], q[1], q[2]]
        }).collect();
        o.push(add(world.tube(&p, &[0.5, 0.6, 0.56, 0.5, cfg.pick(0.36, 0.5)]), 0.1));
    }
    let tie = nape + wind * 0.75 - UP * 0.05;
    o.push(add(hoop(tie, wind, 0.62, cfg.pick(0.34, 0.45)), 0.05));
    for s in [-1.0, 1.0] {
        let k = tie + v(-0.25, 0.6, 0.0);
        o.push(add(curve(&[k, k + v(-0.3, 0.5, s * 0.8), k + v(0.1, 0.45, s * 1.35), k + v(0.35, 0.2, s * 0.75), k], &[cfg.pick(0.32, 0.48)]), 0.06));
    }
    o.extend(hat(cfg, &l));
    o.extend(gull(cfg, &Local(l.p(0.15, 0.2, 4.75), rot(0.0, 0.0, -48.0), cfg.pick(1.12, 1.2))));
    o
}

/// Height of the top edge of the brim over x: high in the middle, down to the two points.
fn brim(x: f64) -> f64 {
    let u = (x / 4.0).abs().min(1.0);
    1.75 + 2.75 * (1.0 - u * u).powf(0.8)
}

/// Bicorne worn athwart, a point over each shoulder.
fn hat(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let m = *l;
    let flaps = move |p: V3| {
        let q = m.1.inv(p - m.0) / m.2;
        let u = (q[0] / 4.0).abs().min(1.0);
        let lo = 1.2 + 0.45 * u * u;
        let hi = brim(q[0]);
        let t = ((q[2] - lo) / (hi - lo).max(0.3)).clamp(0.0, 1.0);
        let w = (0.45 + 1.95 * (1.0 - u.powf(2.4)).sqrt()) * (1.0 - 0.62 * t) + 0.12 * t;
        let d = smax(smax((q[1] - 0.15).abs() - w, (q[2] - hi) * 0.7, 0.2), (lo - q[2]) * 0.9, 0.2);
        smax(d * 0.8, q[0].abs() - 4.0, 0.2) * m.2
    };
    let e = V3::splat(5.2);
    let mut o = vec![add(Func(flaps, l.0 - e, l.0 + e), 0.05)];
    // braid along the upper edge of both flaps
    for s in [-1.0, 1.0] {
        let p: Vec<[f64; 3]> = linspace(-3.75, 3.75, 15).map(|x| {
            let u: f64 = (x / 4.0f64).abs();
            [x, 0.15 + s * (0.38 * (0.45 + 1.95 * (1.0 - u.powf(2.4)).sqrt()) + 0.02), brim(x) - 0.12]
        }).collect();
        o.push(add(l.tube(&p, &[cfg.pick(0.3, 0.45)]), 0.05));
    }
    // cockade, its loop and button
    let c = l.p(-1.35, -1.72, 2.75);
    let n = l.dir(-0.15, -1.0, 0.45);
    o.push(add(Disc(c - n * 0.4, c + n * 0.22, 0.82, 0.12), 0.04));
    o.push(add(Sphere(c + n * 0.25, cfg.pick(0.34, 0.44)), 0.03));
    if !cfg.fdm {
        let w = basis(n, UP);
        for a in round(10, 0.0) {
            let d = w.0[0] * a.cos() + w.0[1] * a.sin();
            o.push(sub(Cone(c + n * 0.27 + d * 0.45, c + n * 0.27 + d * 0.95, 0.07, 0.1), 0.02));
        }
    }
    o.push(add(l.tube(&[[-1.35, -1.75, 2.6], [-1.25, -2.02, 2.0], [-1.2, -2.2, 1.45]], &[cfg.pick(0.3, 0.45)]), 0.04));
    o
}

/// Gull settled on the hat, head up, beak wide open. Origin at its feet, it faces -y.
fn gull(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let mut o = vec![
        add(union![0.5; l.ell_r([0.0, 0.1, 0.55], [1.1, 1.75, 1.0], rot(-10.0, 0.0, 0.0)), l.cone([0.0, -0.95, 0.95], [0.0, -1.3, 2.1], 0.72, 0.6)], 0.12),
        add(l.ell([0.0, -1.45, 2.4], [0.68, 0.8, 0.66]), 0.12),
        // tail
        add(l.ell_r([0.0, 2.2, 0.75], [0.62, 1.1, cfg.pick(0.3, 0.45)], rot(8.0, 0.0, 0.0)), 0.15),
        // beak
        add(l.cone([0.0, -1.95, 2.55], [0.0, -3.0, 3.0], 0.36, cfg.pick(0.25, 0.42)), 0.06),
        add(l.sphere([0.0, -3.08, 2.86], cfg.pick(0.24, 0.42)), 0.05),
        add(l.cone([0.0, -1.95, 2.2], [0.0, -2.75, 1.85], 0.33, cfg.pick(0.25, 0.42)), 0.06),
    ];
    for s in [-1.0, 1.0] {
        // folded wings, tips crossed over the tail
        o.push(add(l.ell_r([s * 0.92, 0.35, 0.8], [0.42, 1.55, 0.72], rot(-6.0, 0.0, s * 9.0)), 0.06));
        o.push(add(l.cone([s * 0.75, 1.2, 1.05], [s * 0.28, 2.9, 1.2], 0.42, cfg.pick(0.27, 0.45)), 0.08));
        if !cfg.fdm {
            for z in [0.45, 0.85] {
                o.push(sub(l.tube(&[[s * 1.33, -0.2, z], [s * 1.36, 0.6, z + 0.05], [s * 1.05, 1.5, z + 0.25]], &[0.09]), 0.04));
            }
        }
        o.push(add(l.sphere([s * 0.56, -1.72, 2.6], cfg.pick(0.17, 0.26)), 0.02));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let wear = Noise2::new(1.8, 1734);
    let mut ops = vec![ground(base_dims(DIAM).2, 2.2, move |x, y| quay(x, y) + 0.06 * wear.at(x, y))];
    ops.extend(scene(cfg));
    ops.extend(body(cfg));
    ops.extend(arms(cfg));
    ops.extend(head(cfg));
    Ok(finish(cfg, field(cfg, &ops, 0.12), DIAM)?.into())
}

//! Scorpion (#1094), Tiny beast on a 25 mm base: the reason to shake out your boots in the morning.
//!
//! An ordinary scorpion climbs out of a traveler's boot left standing in the camp overnight. Its front half leans over the
//! rim with both pincers open; the tail rises out of the shaft behind it and arches over its back. The boot has been walked
//! half to death: slumped shaft, tongue lolling, lace trailing in the sand, and a hole worn through at the toe.
//!
//! The animal is shown well over life size next to the boot so that its segments print. It faces -Y; x > 0 is its left side.
use crate::bases::base_dims;
use crate::geom::{M3, UP, V3, frame, interp, linspace, rot, v};
use crate::kits::place::{Disc, Union, finish};
use crate::kits::undead::{even, spline, taper};
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Func, Local, Ring, Sphere, rod, smax, smin};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::TAU;

/// Height of the base top.
const H: f64 = 3.2;
const X: V3 = V3([1.0, 0.0, 0.0]);

/// Point with z counted from the base top.
fn on(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, H + z)
}

/// Half width, half depth and axis (x, y) of the shaft at the height z.
fn shaft_at(z: f64) -> [f64; 4] {
    const ZS: [f64; 5] = [2.5, 5.5, 8.0, 10.5, 12.4];
    [[2.9, 2.95, 3.25, 3.6, 3.85], [3.3, 3.2, 3.4, 3.75, 4.1], [0.0, 0.1, 0.25, 0.1, 0.0], [3.6, 3.9, 4.1, 4.0, 3.8]]
        .map(|row| interp(z, &ZS, &row))
}

/// Outline of the sole seen from above.
fn sole(x: f64, y: f64, grow: f64) -> f64 {
    let heel = x.hypot(y - 4.6) - 2.75;
    let ball = (x + 0.35).hypot((y + 5.6) * 0.86) - 3.35;
    let t = ((4.6 - y) / 10.2).clamp(0.0, 1.0);
    let waist = (x + 0.35 * t).abs() - (2.2 + 0.5 * t);
    let mid = waist.max((y + 0.5).abs() - 5.0);
    smin(smin(heel, ball, 1.6), mid, 1.0) - grow
}

/// The old boot: slumped shaft, vamp, sole and heel, hollow inside, with a hole at the toe.
fn boot(cfg: &Cfg, f: &mut Field) {
    let n3 = Noise3::new(2.6, 41);
    let solid = |p: V3| {
        let (x, y, z) = (p[0], p[1], p[2] - H);
        let [rx, ry, cx, cy] = shaft_at(z);
        let a = x.atan2(-y);
        let rim = 12.4 + 0.5 * (a * 2.0 + 0.6).sin() + 0.35 * (a * 3.0).sin();
        let q = ((x - cx) / rx).hypot((y - cy) / ry);
        // slump folds round the ankle
        let fold = ((9.5 - z) / 2.5).clamp(0.0, 1.0) * ((z - 3.6) / 1.5).clamp(0.0, 1.0);
        let sh = (q - 1.0) * rx.min(ry) + 0.32 * (z * 2.5 + 0.7 * (a + 0.5).sin()).sin() * fold;
        let sh = (sh * 0.85).max(z - rim).max(1.4 - z);
        // vamp: rises from the toe to the ankle
        let toe = (1.0 - ((-y - 4.6).clamp(0.0, 9.0) / 4.6).powi(2)).clamp(0.0, 1.0).sqrt();
        let instep = if y > -5.4 { (1.0 - (y + 0.2).abs() / 5.2).clamp(0.0, 1.0) } else { 0.0 };
        let top = 1.5 + 3.7 * toe + 2.6 * instep;
        let up = ((z - 1.2) / (top - 1.2).max(0.2)).clamp(0.0, 1.6);
        let vamp = smax(sole(x, y, -0.35) + 2.6 * up.powf(3.2), (z - top) * 0.6, 0.8).max(1.2 - z);
        smin(sh, vamp, 1.0) + 0.09 * n3.at(p)
    };
    f.add(Func(solid, on(-5.5, -10.6, 1.0), on(5.5, 8.6, 14.2)), 0.0);
    // welt, sole and stacked heel
    let layer = |p: V3, z: f64, t: f64| (p[2] - H - z).abs() - t;
    let welt = |p: V3| smax(sole(p[0], p[1], 0.25), layer(p, 1.25, 0.45), 0.15) * 0.9;
    f.add(Func(welt, on(-5.0, -10.4, 0.6), on(5.0, 8.4, 2.0)), 0.05);
    let heel = |p: V3| smax(smax(sole(p[0], p[1], 0.0), 1.6 - p[1], 0.2), layer(p, 0.3, 0.8), 0.12) * 0.9;
    f.add(Func(heel, on(-4.0, 1.0, -0.7), on(4.0, 8.0, 1.3)), 0.03);
    let front = |p: V3| smax(smax(sole(p[0], p[1], -0.2), p[1] + 1.6, 0.2), layer(p, 0.2, 0.8), 0.12) * 0.9;
    f.add(Func(front, on(-5.0, -10.2, -0.7), on(5.0, 0.0, 1.3)), 0.03);
    if !cfg.fdm {
        // welt stitches
        for a in (0..40).map(|i| (9.0 * i as f64).to_radians()) {
            let d = v(a.sin(), -a.cos(), 0.0);
            let o = if a.cos() > 0.0 { on(-0.2, -5.4, 1.6) } else { on(0.0, 3.6, 1.6) };
            let t = linspace(0.0, 6.0, 200).find(|t| sole(o[0] + d[0] * t, o[1] + d[1] * t, 0.0) > 0.0).unwrap_or(0.0);
            let c = o + d * t;
            f.sub(rod(c - d * 0.12, c + d * 0.2, 0.1), 0.03);
        }
    }
    // opening: the shaft is hollow down to the ankle, leaving a wall
    let w = cfg.pick(0.95, 1.2);
    let hollow = |p: V3| {
        let z = p[2] - H;
        let [rx, ry, cx, cy] = shaft_at(z);
        let q = ((p[0] - cx) / (rx - w)).hypot((p[1] - cy) / (ry - w));
        smax((q - 1.0) * rx.min(ry) * 0.85, 8.6 - z, 0.8)
    };
    f.sub(Func(hollow, on(-4.0, -1.0, 8.0), on(4.0, 8.5, 14.5)), 0.15);
    // rolled top edge
    for (z0, r, inset) in [(12.3, 0.62_f64, 0.45), (10.9, 0.3, 0.02)] {
        let edge = |a: f64| {
            let z = z0 + 0.5 * (2.0 * a + 0.6).sin() + 0.35 * (3.0 * a).sin();
            let [rx, ry, cx, cy] = shaft_at(z);
            let k = 1.0 / (a.sin() / rx).hypot(a.cos() / ry) - inset;
            on(cx + a.sin() * k, cy - a.cos() * k, z)
        };
        f.add(even(&linspace(0.0, TAU, 49).map(edge).collect::<Vec<_>>(), cfg.pick(r, r.max(0.45))), 0.08);
    }
    // pull strap at the back
    for x in [[-0.2, -0.2, -0.1, 0.0], [0.5; 4]] {
        let line = [on(x[0], 7.6, 10.6), on(x[1], 8.6, 12.2), on(x[2], 8.3, 13.7), on(x[3], 7.2, 12.6)];
        f.add(even(&spline(&line, 6), 0.55), 0.1);
    }
    // toe worn open: a hole with a curling edge
    if let Some(q) = f.surface_point(on(0.9, -6.5, 2.4), v(0.35, -1.0, 0.75), 6.0) {
        let (a, b, c) = frame(v(0.35, -0.8, 0.8), UP);
        let m = M3([a, b, c]);
        f.sub(Ellipsoid(q, v(1.35, 0.9, 0.9), m), 0.1);
        let edge = |a: f64| q + m * v(1.4 * a.cos() * (1.0 + 0.1 * (3.0 * a).sin()), 0.98 * a.sin(), 0.0);
        f.add(even(&linspace(0.0, TAU, 25).map(edge).collect::<Vec<_>>(), cfg.pick(0.3, 0.42)), 0.1);
    }
    // seams of the stitched toe cap
    for y in [-5.0, -4.55] {
        let seam = linspace(-78.0, 78.0, 23)
            .map(f64::to_radians)
            .filter_map(|a| f.surface_point(on(-0.2, y + 0.9 * (1.0 - a.cos()), 1.8), v(a.sin(), 0.0, a.cos()), 5.5))
            .collect::<Vec<_>>();
        if seam.len() > 3 {
            f.sub(even(&seam, cfg.pick(0.12, 0.16)), 0.05);
        }
    }
}

/// Eyelets and a lace zigzagging up the instep, its ends hanging loose and trailing over the ground.
fn laces(cfg: &Cfg, f: &mut Field) -> Result<()> {
    let r = cfg.pick(0.36, 0.52);
    let rows = [
        (on(0.0, -2.6, 2.2), v(0.62, -0.25, 1.0)),
        (on(0.0, -0.2, 3.0), v(0.6, -0.5, 1.0)),
        (on(0.0, 2.6, 7.4), v(0.75, -1.4, 0.15)),
    ];
    let mut eyes = Vec::new(); // (left, right)
    for (o, d) in rows {
        let mut pair = [V3::default(); 2];
        for (eye, sx) in pair.iter_mut().zip([1.0, -1.0]) {
            let n = v(d[0] * sx, d[1], d[2]).unit();
            *eye = f.surface_point(o, n, 9.0).ok_or("no leather under an eyelet")?;
            f.add(Ring(*eye, n, 0.42, cfg.pick(0.24, 0.32)), 0.05);
        }
        eyes.push(pair);
    }
    for i in 0..3 {
        let q = (i + 1).min(2);
        let (o, d) = ((rows[i].0 + rows[q].0) / 2.0, (rows[i].1 + rows[q].1) / 2.0);
        let d = v(0.0, d[1], d[2]);
        let m = f.surface_point(o, d, 9.0).ok_or("no leather under the lace")? + d.unit() * 0.15;
        for (a, b) in [(eyes[i][0], eyes[q][1]), (eyes[i][1], eyes[q][0])] {
            f.add(even(&spline(&[a, m, b], 5), r), 0.05);
        }
    }
    let [l, rr] = eyes[2];
    let long = [
        l,
        l + v(1.2, -0.2, -1.2),
        on(4.3, -1.6, 3.0),
        on(5.2, -3.4, 0.8),
        on(7.4, -5.2, 0.45),
        on(8.6, -3.4, 0.45),
        on(7.2, -1.7, 0.45),
        on(6.7, 0.3, 0.45),
        on(8.9, 1.2, 0.45),
        on(10.2, -0.3, 0.45),
    ];
    f.add(even(&spline(&long, 6), r * 1.08), 0.06);
    f.add(rod(long[9], long[9] + v(0.5, -0.9, 0.0), r * 1.25), 0.04);
    let short = [rr, rr + v(-1.1, -0.2, -1.2), on(-3.6, -0.6, 3.9), on(-3.7, -1.4, 2.4)];
    f.add(even(&spline(&short, 6), r * 1.08), 0.06);
    Ok(())
}

/// The scorpion on the rim. Returns the height of the top of its tail above the base top.
fn scorpion(cfg: &Cfg, f: &mut Field) -> f64 {
    let pro = Local { c: on(0.0, -2.0, 15.2), r: rot(16.0, 0.0, 4.0), s: 1.0 };
    // mesosoma: overlapping plates curving up out of the boot and over the rim
    let c = spline(&[on(0.0, 5.4, 12.0), on(0.0, 3.6, 14.0), on(0.0, 1.6, 15.0), pro.p(v(0.0, 1.2, 0.0))], 8);
    for (i, w) in [1.7, 2.1, 2.45, 2.65, 2.75, 2.7, 2.55].into_iter().enumerate() {
        let j = 1 + i * (c.len() - 4) / 6;
        let t = (c[j + 1] - c[j - 1]).unit();
        let up = t.cross(X);
        let up = if up[2] > 0.0 { up } else { -up };
        let m = M3([X, up, t]);
        f.add(Ellipsoid(c[j], v(w, 1.25, 1.0), m), 0.12);
        f.add(Ellipsoid(c[j] - up * 0.45, v(w * 0.85, 1.1, 1.1), m), 0.25);
        for sx in [-1.0_f64, 0.0, 1.0] {
            // keels
            let a = c[j] + up * (1.2 - 0.18 * sx.abs()) + X * sx * w * 0.42;
            f.add(rod(a - t * 0.45, a + t * 0.4, cfg.pick(0.17, 0.26)), 0.08);
        }
    }
    // prosoma
    f.add(pro.ball(v(0.0, -0.4, 0.0), v(2.35, 2.35, 1.2)), 0.2);
    f.add(pro.ball(v(0.0, -1.6, -0.1), v(1.85, 1.5, 1.05)), 0.4);
    f.sub(pro.cone(v(0.0, -3.6, 0.6), v(0.0, -2.75, 0.5), 0.35, 0.2), 0.15); // notched front edge
    let groove = cfg.pick(0.13, 0.18);
    f.sub(pro.cone(v(0.0, -0.4, 1.35), v(0.0, 1.6, 1.3), groove, groove), 0.12);
    f.add(pro.ball(v(0.0, -1.1, 1.05), v(0.55, 0.6, 0.38)), 0.15);
    for sx in [-1.0, 1.0] {
        f.add(pro.sphere(v(sx * 0.38, -1.25, 1.3), cfg.pick(0.27, 0.42)), 0.03);
        if !cfg.fdm {
            for i in [0.0, 1.0, 2.0] {
                f.add(pro.sphere(v(sx * (1.2 + 0.18 * i), -2.45 + 0.3 * i, 0.45), 0.17), 0.03);
            }
        }
        // chelicerae
        f.add(pro.ball(v(sx * 0.6, -3.0, -0.35), v(0.55, 0.85, 0.5)), 0.12);
        let (a, b) = (v(sx * 0.75, -3.6, -0.3), v(sx * 0.4, -4.25, -0.5));
        f.add(pro.cone(a, b, cfg.pick(0.3, 0.5), cfg.pick(0.18, 0.46)), 0.06);
    }
    legs(cfg, f, &pro);
    for sx in [-1.0, 1.0] {
        palp(cfg, f, &pro, sx);
    }
    // metasoma: five keeled segments rising from the shaft and over the back, then the sting
    let p =
        [on(0.0, 5.6, 12.0), on(0.1, 7.4, 13.8), on(0.3, 8.3, 16.5), on(0.5, 8.1, 19.5), on(0.7, 6.3, 22.3), on(0.7, 3.0, 23.9)];
    for i in 0..5 {
        let (a, b) = (p[i], p[i + 1]);
        let t = (b - a).unit();
        let out = t.cross(X).unit();
        let m = M3([out.cross(t), out, t]);
        let ln = (b - a).len();
        let r = 1.32 - 0.07 * i as f64;
        let c = (a + b) / 2.0;
        let body = Ellipsoid(c + t * 0.1, v(r, r * 0.95, ln * 0.56), m);
        f.add(Union(vec![Box::new(body), Box::new(Cone(c, b - t * 0.55, r * 0.82, r * 0.9))], 0.3), 0.08);
        for ang in [35.0_f64, 145.0, 215.0, 325.0] {
            // keels
            let o = m * v(ang.to_radians().cos(), ang.to_radians().sin(), 0.0);
            f.add(rod(c - t * ln * 0.3 + o * r * 0.86, c + t * ln * 0.34 + o * r * 0.98, cfg.pick(0.2, 0.32)), 0.1);
        }
        f.sub(Ring(b, t, r * 1.02, 0.24), 0.12);
        f.add(Sphere(b, r * 0.62), 0.1);
    }
    let c = p[5] + v(0.0, -1.7, -0.1);
    f.add(Ellipsoid(c, v(1.35, 1.7, 1.3), rot(12.0, 0.0, 0.0)), 0.12);
    let sting = [c + v(0.0, -1.0, 0.1), c + v(0.0, -2.3, 0.0), c + v(0.0, -3.2, -0.9), c + v(0.0, -3.3, -2.1)];
    f.add(taper(&spline(&sting, 6), 0.75, cfg.pick(0.2, 0.46)), 0.15);
    f.add(Cone(c + v(0.0, -1.0, -0.9), c + v(0.0, -1.7, -1.45), 0.4, cfg.pick(0.24, 0.46)), 0.08);
    c[2] + 1.3 - H
}

/// Jointed limb: each segment swells to its far end and meets the next at a narrow joint.
fn limb(f: &mut Field, pts: &[V3], rs: &[f64]) {
    for (s, r) in pts.windows(2).zip(rs.iter().copied()) {
        let (a, b) = (s[0], s[1]);
        let m = a + (b - a) * 0.6;
        let upper = Cone(a, m, r * 0.78, r * 1.08);
        let lower = Cone(m, b - (b - a).unit() * 0.12, r * 1.08, r * 0.95);
        f.add(Union(vec![Box::new(upper), Box::new(lower)], 0.1), 0.06);
    }
}

/// Four legs a side, gripping the shaft of the boot.
fn legs(cfg: &Cfg, f: &mut Field, pro: &Local) {
    let r0 = cfg.pick(0.5, 0.62);
    // start on the prosoma; knee, shin and foot above the base top
    let legs = [
        [v(1.6, -1.4, -0.5), v(4.4, -2.9, 16.9), v(4.7, -3.2, 13.6), v(2.3, -0.2, 10.6)],
        [v(1.8, -0.4, -0.5), v(5.7, -1.3, 17.2), v(6.7, -1.2, 13.6), v(4.35, -0.2, 10.4)],
        [v(1.9, 0.6, -0.5), v(5.7, 1.5, 17.3), v(7.0, 2.2, 14.0), v(4.45, 2.6, 11.1)],
        [v(1.9, 1.5, -0.5), v(5.0, 4.6, 17.0), v(6.6, 5.6, 14.3), v(4.1, 5.6, 11.4)],
    ];
    for sx in [-1.0, 1.0] {
        for (i, [s, k, m, e]) in legs.into_iter().enumerate() {
            let side = |q: V3| on(q[0] * sx, q[1], q[2]);
            let odd = i % 2 == 1;
            let wob = v(0.0, if odd { 0.35 * sx } else { 0.0 }, if odd { 0.3 * sx } else { -0.3 * sx });
            let [_, _, cx, cy] = shaft_at(e[2]);
            let axis = on(cx, cy, e[2]);
            let (k, m, e) = (side(k + wob), side(m), side(e));
            let a = pro.p(v(s[0] * sx, s[1], s[2]));
            let e = f.surface_point(axis, e - axis, 9.0).unwrap_or(e);
            limb(f, &[a, a + (k - a) * 0.3 + UP * 0.2, k, m, e], &[r0 * 1.25, r0 * 1.2, r0 * 1.05, r0 * 0.9]);
            f.add(Sphere(e, r0 * 0.95), 0.1);
            if !cfg.fdm {
                // spurs
                let d = (e - m).unit();
                f.add(Cone(m + d * 0.4, m + d * 1.0 + v(sx * 0.35, 0.0, 0.0), 0.3, 0.12), 0.05);
            }
        }
    }
}

/// Pedipalp: arm segments and an open pincer with toothed fingers.
fn palp(cfg: &Cfg, f: &mut Field, pro: &Local, sx: f64) {
    let a = pro.p(v(sx * 1.5, -2.2, -0.1));
    let (el, wr, d, up) = if sx > 0.0 {
        (on(4.4, -4.6, 17.2), on(6.6, -3.5, 19.0), v(-0.1, -0.72, 0.62), v(-0.85, 0.0, 0.4))
    } else {
        (on(-4.4, -4.6, 15.4), on(-7.0, -4.4, 16.2), v(0.22, -0.95, 0.1), v(0.6, 0.0, 0.8))
    };
    limb(f, &[a, el, wr], &[0.85, 0.95]);
    f.add(Sphere(el, 0.78), 0.08);
    f.add(Sphere(wr, 0.78), 0.08);
    let d = d.unit();
    let up = (up - d * up.dot(d)).unit();
    let l = Local { c: wr, r: M3([up.cross(d), up, d]), s: 0.8 };
    let wrist = l.cone(v(0.0, 0.0, 0.2), v(0.0, 0.0, 1.2), 0.7, 1.05);
    let palm = l.ball(v(0.0, -0.05, 2.1), v(1.25, 1.6, 1.75));
    f.add(Union(vec![Box::new(wrist), Box::new(palm)], 0.4), 0.12);
    for x in [-0.6_f64, 0.0, 0.6] {
        // keels on the hand
        let line = [1.0_f64, 2.1, 3.0].map(|q| l.p(v(x, 1.45 - 0.55 * x.abs() - 0.55 * (q - 2.1).powi(2) * 0.5, q)));
        f.add(even(&line, cfg.pick(0.16, 0.26)), 0.1);
    }
    let r1 = cfg.pick(0.3, 0.55);
    let g = cfg.pick(0.0, 0.3); // FDM: thicker fingers, opened wider
    for (s, o) in [(1.0, g), (-1.0, 0.35 + g)] {
        // fixed and movable finger
        let ctrl = [[0.95, 2.9], [1.45 + o, 4.2], [1.2 + o, 5.7], [0.45 + o, 6.9]].map(|[y, z]| l.p(v(0.0, s * y, z)));
        let finger = spline(&ctrl, 6);
        f.add(taper(&finger, 0.72, r1), 0.12);
        if !cfg.fdm {
            for i in (5..17).step_by(2) {
                // teeth
                f.add(Cone(finger[i], finger[i] - up * s * (0.72 - 0.018 * i as f64), 0.24, 0.15), 0.05);
            }
        }
    }
    f.add(l.sphere(v(0.0, -1.15, 3.0), 0.62), 0.08);
}

/// Camp ground: rippled sand heaped against the boot, stones, spilled coins and a dropped knife.
fn ground(cfg: &Cfg, f: &mut Field, r_top: f64) {
    let (n1, n2, n3) = (Noise2::new(3.6, 15), Noise2::new(1.1, 16), Noise2::new(0.45, 17));
    let sand = |p: V3| {
        let (x, y) = (p[0], p[1]);
        let (r, wide) = (x.hypot(y), n1.at(x, y));
        let s = x * 0.45 + y + 0.9 * wide;
        let t = 0.36 + 0.13 * (s * 3.3).sin() + 0.12 * wide + 0.04 * n2.at(x, y) + cfg.pick(0.03, 0.0) * n3.at(x, y);
        let t = t + 0.35 * (-sole(x, y, 0.0).clamp(0.0, 9.0) / 0.7).exp(); // sand heaped against the boot
        let t = t * ((r_top - 0.2 - r) / 1.4).clamp(0.0, 1.0);
        (0.75 * (p[2] - H - t)).max(r - r_top - 1.0)
    };
    f.add(Func(sand, on(-r_top - 1.0, -r_top - 1.0, -0.7), on(r_top + 1.0, r_top + 1.0, 1.6)), 0.0);
    let mut rng = Rng::new(8);
    for (x, y, r) in [
        (-8.6, 5.2, 1.35),
        (-9.6, 2.8, 0.85),
        (-6.8, 7.3, 0.9),
        (5.4, -9.0, 0.8),
        (-6.5, -8.0, 0.7),
        (6.6, 7.9, 0.75),
        (0.8, 10.3, 0.8),
    ] {
        let turn = rot(rng.uniform(-20.0, 20.0), rng.uniform(-20.0, 20.0), rng.uniform(0.0, 180.0));
        f.add(Ellipsoid(on(x, y, 0.35 + r * 0.2), v(r * 1.15, r * 0.9, r * 0.75), turn), 0.1);
    }
    // coins spilled from the toe
    for (x, y, z, tx) in [(3.9, -9.4, 0.72, 6.0), (-3.6, -10.0, 0.7, -8.0), (-4.9, -8.9, 0.85, 24.0)] {
        let l = Local { c: on(x, y, z), r: rot(tx, -tx * 0.6, 0.0), s: 1.0 };
        let coin = Disc { a: l.p(v(0.0, 0.0, -0.35)), b: l.p(v(0.0, 0.0, 0.3)), ra: 1.05, rb: 1.05, ease: 0.12 };
        f.add(coin, 0.04);
        if !cfg.fdm {
            f.sub(Ring(l.p(v(0.0, 0.0, 0.36)), l.r.0[2], 0.72, 0.1), 0.03);
        }
    }
    // knife dropped on the sand
    let (a, b) = (on(-7.4, -4.6, 0.75), on(-9.0, 1.4, 0.75));
    let t = (b - a).unit();
    let s = t.cross(UP);
    let k = cfg.pick(0.0, 0.15);
    for w in [-0.35, 0.0, 0.35] {
        let ricasso = a + s * w + t * 1.0;
        f.add(Cone(ricasso, a - t * 1.4 + s * w * 0.3, 0.42 + k, 0.36 + k), 0.05);
        f.add(rod(ricasso, a + s * w + t * 2.4, 0.42 + k), 0.05);
    }
    f.add(rod(a + t * 2.6 - s * 1.3, a + t * 2.6 + s * 1.3, 0.5), 0.05);
    f.add(Cone(a + t * 2.8, a + t * 5.0, 0.52, 0.58), 0.05);
    for i in 0..cfg.choose(5, 0) {
        f.add(Ring(a + t * (3.2 + 0.42 * i as f64), t, 0.48, 0.2), 0.05);
    }
    f.add(Sphere(a + t * 5.3, 0.75), 0.06);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let diam = 25.0;
    let (r, _, r_top) = base_dims(diam);
    let mut f = Field::new(on(-r, -r, -0.7), on(r, r, 26.5), cfg.vox(0.12));
    ground(cfg, &mut f, r_top);
    boot(cfg, &mut f);
    laces(cfg, &mut f)?;
    let crown = scorpion(cfg, &mut f);
    let grow = cfg.pick(0.0, 0.03);
    f.map(|_, d| d - grow);
    figure(finish(cfg, f, diam)?, &[("crown", crown)])
}

//! Scorpion (#1094), Tiny beast on a 25 mm base: it climbs out of a traveler's boot left standing in the camp overnight,
//! both pincers open and the tail arched over its back. It is shown well over life size so that its segments print.
use crate::bases::base_dims;
use crate::geom::{M3, UP, V3, frame, interp, linspace, rot, v};
use crate::kits::common::arange;
use crate::kits::place::{Union, finish};
use crate::kits::undead::{even, spline, taper};
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Func, Local, Ring, Sphere, rod, smax, smin};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;

/// Point with z above the base top.
fn above(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, z + base_dims(DIAM).1)
}

/// Half axes (x, y) and center (x, y) of the boot's shaft at the height z.
fn shaft_at(z: f64) -> [f64; 4] {
    const Z: [f64; 5] = [2.5, 5.5, 8.0, 10.5, 12.4];
    let rows = [[2.9, 2.95, 3.25, 3.6, 3.85], [3.3, 3.2, 3.4, 3.75, 4.1], [0.0, 0.1, 0.25, 0.1, 0.0], [3.6, 3.9, 4.1, 4.0, 3.8]];
    rows.map(|r| interp(z, &Z, &r))
}

// ------------------------------------------------------------------ boot
/// Outline of the sole seen from above.
fn sole(x: f64, y: f64, grow: f64) -> f64 {
    let heel = x.hypot(y - 4.6) - 2.75;
    let ball = (x + 0.35).hypot((y + 5.6) * 0.86) - 3.35;
    let t = ((4.6 - y) / 10.2).clamp(0.0, 1.0);
    let waist = (x + 0.35 * t).abs() - (2.2 + 0.5 * t);
    let mid = waist.max((y + 0.5).abs() - 5.0);
    smin(smin(heel, ball, 1.6), mid, 1.0) - grow
}

/// Height of the shaft's uneven rim over z0, at the angle a from the front.
fn rim(z0: f64, a: f64) -> f64 {
    z0 + 0.5 * (2.0 * a + 0.6).sin() + 0.35 * (3.0 * a).sin()
}

fn boot(cfg: &Cfg, f: &mut Field, h: f64) {
    let n3 = Noise3::new(2.6, 41);
    let upper = move |p: V3| {
        let (x, y, z) = (p[0], p[1], p[2] - h);
        let [rx, ry, cx, cy] = shaft_at(z);
        let a = x.atan2(-y);
        let q = ((x - cx) / rx).hypot((y - cy) / ry);
        // slump folds round the ankle
        let folds = ((9.5 - z) / 2.5).clamp(0.0, 1.0) * ((z - 3.6) / 1.5).clamp(0.0, 1.0);
        let shaft = (q - 1.0) * rx.min(ry) + 0.32 * (z * 2.5 + 0.7 * (a + 0.5).sin()).sin() * folds;
        let shaft = (shaft * 0.85).max((z - rim(12.4, a)).max(1.4 - z));
        // vamp: rises from the toe to the ankle
        let instep = if y > -5.4 { 2.6 * (1.0 - (y + 0.2).abs() / 5.2).clamp(0.0, 1.0) } else { 0.0 };
        let toe = (1.0 - ((-y - 4.6).clamp(0.0, 9.0) / 4.6).powi(2)).clamp(0.0, 1.0).sqrt();
        let top = 1.5 + 3.7 * toe + instep;
        let up = ((z - 1.2) / (top - 1.2).max(0.2)).clamp(0.0, 1.6);
        let vamp = smax(sole(x, y, -0.35) + 2.6 * up.powf(3.2), (z - top) * 0.6, 0.8).max(1.2 - z);
        smin(shaft, vamp, 1.0) + 0.09 * n3.at(p)
    };
    f.add(Func(upper, above(-5.5, -10.6, 1.0), above(5.5, 8.6, 14.2)), 0.0);
    // welt, stacked heel and sole
    let welt = move |p: V3| smax(sole(p[0], p[1], 0.25), (p[2] - h - 1.25).abs() - 0.45, 0.15) * 0.9;
    f.add(Func(welt, above(-5.0, -10.4, 0.6), above(5.0, 8.4, 2.0)), 0.05);
    let heel = move |p: V3| smax(smax(sole(p[0], p[1], 0.0), 1.6 - p[1], 0.2), (p[2] - h - 0.3).abs() - 0.8, 0.12) * 0.9;
    f.add(Func(heel, above(-4.0, 1.0, -0.7), above(4.0, 8.0, 1.3)), 0.03);
    let tread = move |p: V3| smax(smax(sole(p[0], p[1], -0.2), p[1] + 1.6, 0.2), (p[2] - h - 0.2).abs() - 0.8, 0.12) * 0.9;
    f.add(Func(tread, above(-5.0, -10.2, -0.7), above(5.0, 0.0, 1.3)), 0.03);
    if !cfg.fdm {
        // welt stitches
        for a in arange(0.0, 360.0, 9.0).map(f64::to_radians) {
            let d = v(a.sin(), -a.cos(), 0.0);
            let o = if a.cos() > 0.0 { above(-0.2, -5.4, 1.6) } else { above(0.0, 3.6, 1.6) };
            let edge = linspace(0.0, 6.0, 200).find(|t| sole(o[0] + d[0] * t, o[1] + d[1] * t, 0.0) > 0.0);
            let c = o + d * edge.unwrap_or(0.0);
            f.sub(rod(c - d * 0.12, c + d * 0.2, 0.1), 0.03);
        }
    }
    // opening: the shaft is hollow down to the ankle, leaving a wall
    let w = cfg.pick(0.95, 1.2);
    let hollow = move |p: V3| {
        let z = p[2] - h;
        let [rx, ry, cx, cy] = shaft_at(z);
        let q = ((p[0] - cx) / (rx - w)).hypot((p[1] - cy) / (ry - w));
        smax((q - 1.0) * rx.min(ry) * 0.85, 8.6 - z, 0.8)
    };
    f.sub(Func(hollow, above(-4.0, -1.0, 8.0), above(4.0, 8.5, 14.5)), 0.15);
    // rolled top edge
    for (z0, r, inset) in [(12.3, cfg.pick(0.62, 0.62), 0.45), (10.9, cfg.pick(0.3, 0.45), 0.02)] {
        let ring = linspace(0.0, TAU, 49).map(|a| {
            let z = rim(z0, a);
            let [rx, ry, cx, cy] = shaft_at(z);
            let k = 1.0 / (a.sin() / rx).hypot(a.cos() / ry) - inset;
            above(cx + a.sin() * k, cy - a.cos() * k, z)
        });
        f.add(even(&ring.collect::<Vec<_>>(), r), 0.08);
    }
    // pull strap at the back
    for x in [[-0.2, -0.2, -0.1, 0.0], [0.5; 4]] {
        let pts = [above(x[0], 7.6, 10.6), above(x[1], 8.6, 12.2), above(x[2], 8.3, 13.7), above(x[3], 7.2, 12.6)];
        f.add(even(&spline(&pts, 6), 0.55), 0.1);
    }
    // toe worn open: a hole with a curling edge
    if let Some(q) = f.surface_point(above(0.9, -6.5, 2.4), v(0.35, -1.0, 0.75), 6.0) {
        let (a, b, c) = frame(v(0.35, -0.8, 0.8), UP);
        let m = M3([a, b, c]);
        f.sub(Ellipsoid(q, v(1.35, 0.9, 0.9), m), 0.1);
        let edge = linspace(0.0, TAU, 25).map(|a| q + m * v(1.4 * a.cos() * (1.0 + 0.1 * (3.0 * a).sin()), 0.98 * a.sin(), 0.0));
        f.add(even(&edge.collect::<Vec<_>>(), cfg.pick(0.3, 0.42)), 0.1);
    }
    // stitched toe cap seams
    for y in [-5.0, -4.55] {
        let seam = linspace(-78.0, 78.0, 23)
            .map(f64::to_radians)
            .filter_map(|a| f.surface_point(above(-0.2, y + 0.9 * (1.0 - a.cos()), 1.8), v(a.sin(), 0.0, a.cos()), 5.5));
        let seam = seam.collect::<Vec<_>>();
        if seam.len() > 3 {
            f.sub(even(&seam, cfg.pick(0.12, 0.16)), 0.05);
        }
    }
    laces(cfg, f);
}

/// Eyelets and a lace zigzagging up the instep, its ends hanging loose and trailing over the ground.
fn laces(cfg: &Cfg, f: &mut Field) {
    let r = cfg.pick(0.36, 0.52);
    let rows = [
        (above(0.0, -2.6, 2.2), v(0.62, -0.25, 1.0)),
        (above(0.0, -0.2, 3.0), v(0.6, -0.5, 1.0)),
        (above(0.0, 2.6, 7.4), v(0.75, -1.4, 0.15)),
    ];
    let holes = rows.map(|(o, d)| {
        [1.0, -1.0].map(|sx| {
            let n = v(d[0] * sx, d[1], d[2]).unit();
            let p = f.surface_point(o, n, 9.0).expect("an eyelet lies on the boot");
            f.add(Ring(p, n, 0.42, cfg.pick(0.24, 0.32)), 0.05);
            p
        })
    });
    for i in 0..3 {
        let q = (i + 1).min(2);
        let (o, d) = ((rows[i].0 + rows[q].0) / 2.0, (rows[i].1 + rows[q].1) / 2.0);
        let d = v(0.0, d[1], d[2]);
        let m = f.surface_point(o, d, 9.0).expect("the lace lies on the boot") + d.unit() * 0.15;
        for (a, b) in [(holes[i][0], holes[q][1]), (holes[i][1], holes[q][0])] {
            f.add(even(&spline(&[a, m, b], 5), r), 0.05);
        }
    }
    let [left, right] = holes[2];
    let trail = [
        left,
        left + v(1.2, -0.2, -1.2),
        above(4.3, -1.6, 3.0),
        above(5.2, -3.4, 0.8),
        above(7.4, -5.2, 0.45),
        above(8.6, -3.4, 0.45),
        above(7.2, -1.7, 0.45),
        above(6.7, 0.3, 0.45),
        above(8.9, 1.2, 0.45),
        above(10.2, -0.3, 0.45),
    ];
    f.add(even(&spline(&trail, 6), r * 1.08), 0.06);
    f.add(rod(trail[9], trail[9] + v(0.5, -0.9, 0.0), r * 1.25), 0.04);
    let short = [right, right + v(-1.1, -0.2, -1.2), above(-3.6, -0.6, 3.9), above(-3.7, -1.4, 2.4)];
    f.add(even(&spline(&short, 6), r * 1.08), 0.06);
}

// ------------------------------------------------------------------ scorpion
/// Frame of the prosoma, the shield of head and thorax.
fn prosoma() -> Local {
    Local { c: above(0.0, -2.0, 15.2), r: rot(16.0, 0.0, 4.0), s: 1.0 }
}

/// Returns the top of the tail.
fn scorpion(cfg: &Cfg, f: &mut Field) -> f64 {
    let pro = prosoma();
    // mesosoma: overlapping plates curving up out of the boot and over the rim
    let c = spline(&[above(0.0, 5.4, 12.0), above(0.0, 3.6, 14.0), above(0.0, 1.6, 15.0), pro.p(v(0.0, 1.2, 0.0))], 8);
    for (i, w) in [1.7, 2.1, 2.45, 2.65, 2.75, 2.7, 2.55].into_iter().enumerate() {
        let j = 1 + i * (c.len() - 4) / 6;
        let t = (c[j + 1] - c[j - 1]).unit();
        let u = v(1.0, 0.0, 0.0);
        let up = t.cross(u);
        let up = if up[2] > 0.0 { up } else { -up };
        let m = M3([u, up, t]);
        f.add(Ellipsoid(c[j], v(w, 1.25, 1.0), m), 0.12);
        f.add(Ellipsoid(c[j] - up * 0.45, v(w * 0.85, 1.1, 1.1), m), 0.25);
        for sx in [-1.0_f64, 0.0, 1.0] {
            // keels
            let a = c[j] + up * (1.2 - 0.18 * sx.abs()) + u * sx * w * 0.42;
            f.add(rod(a - t * 0.45, a + t * 0.4, cfg.pick(0.17, 0.26)), 0.08);
        }
    }
    f.add(pro.ball(v(0.0, -0.4, 0.0), v(2.35, 2.35, 1.2)), 0.2);
    f.add(pro.ball(v(0.0, -1.6, -0.1), v(1.85, 1.5, 1.05)), 0.4);
    f.sub(pro.cone(v(0.0, -3.6, 0.6), v(0.0, -2.75, 0.5), 0.35, 0.2), 0.15); // notched front edge
    let r = cfg.pick(0.13, 0.18);
    f.sub(pro.cone(v(0.0, -0.4, 1.35), v(0.0, 1.6, 1.3), r, r), 0.12);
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
        let (ra, rb) = (cfg.pick(0.3, 0.5), cfg.pick(0.18, 0.46));
        f.add(pro.cone(v(sx * 0.75, -3.6, -0.3), v(sx * 0.4, -4.25, -0.5), ra, rb), 0.06);
    }
    legs(cfg, f);
    for sx in [-1.0, 1.0] {
        palp(cfg, f, sx);
    }
    // metasoma: five keeled segments rising from the shaft and over the back, then the sting
    let p = [
        above(0.0, 5.6, 12.0),
        above(0.1, 7.4, 13.8),
        above(0.3, 8.3, 16.5),
        above(0.5, 8.1, 19.5),
        above(0.7, 6.3, 22.3),
        above(0.7, 3.0, 23.9),
    ];
    for i in 0..5 {
        let (a, b) = (p[i], p[i + 1]);
        let t = (b - a).unit();
        let up = t.cross(v(1.0, 0.0, 0.0)).unit();
        let m = M3([up.cross(t), up, t]);
        let ln = (b - a).len();
        let r = 1.32 - 0.07 * i as f64;
        let mid = (a + b) / 2.0;
        let body = Ellipsoid(mid + t * 0.1, v(r, r * 0.95, ln * 0.56), m);
        f.add(Union(vec![Box::new(body), Box::new(Cone(mid, b - t * 0.55, r * 0.82, r * 0.9))], 0.3), 0.08);
        for a in [35.0, 145.0, 215.0, 325.0].map(f64::to_radians) {
            // keels
            let o = m * v(a.cos(), a.sin(), 0.0);
            f.add(rod(mid - t * ln * 0.3 + o * r * 0.86, mid + t * ln * 0.34 + o * r * 0.98, cfg.pick(0.2, 0.32)), 0.1);
        }
        f.sub(Ring(b, t, r * 1.02, 0.24), 0.12);
        f.add(Sphere(b, r * 0.62), 0.1);
    }
    let c = p[5] + v(0.0, -1.7, -0.1);
    f.add(Ellipsoid(c, v(1.35, 1.7, 1.3), rot(12.0, 0.0, 0.0)), 0.12);
    let sting = [c + v(0.0, -1.0, 0.1), c + v(0.0, -2.3, 0.0), c + v(0.0, -3.2, -0.9), c + v(0.0, -3.3, -2.1)];
    f.add(taper(&spline(&sting, 6), 0.75, cfg.pick(0.2, 0.46)), 0.15);
    f.add(Cone(c + v(0.0, -1.0, -0.9), c + v(0.0, -1.7, -1.45), 0.4, cfg.pick(0.24, 0.46)), 0.08);
    c[2] + 1.3
}

/// Jointed limb: each segment swells to its far end and meets the next at a narrow joint.
fn jointed(f: &mut Field, pts: &[V3], rs: &[f64]) {
    for (w, r) in pts.windows(2).zip(rs) {
        let (a, b) = (w[0], w[1]);
        let m = a.lerp(b, 0.6);
        let (upper, lower) = (Cone(a, m, r * 0.78, r * 1.08), Cone(m, b - (b - a).unit() * 0.12, r * 1.08, r * 0.95));
        f.add(Union(vec![Box::new(upper), Box::new(lower)], 0.1), 0.06);
    }
}

fn legs(cfg: &Cfg, f: &mut Field) {
    let (pro, h) = (prosoma(), base_dims(DIAM).1);
    let r0 = cfg.pick(0.5, 0.62);
    // start on the prosoma, knee, shin, foot
    let pairs = [
        [v(1.6, -1.4, -0.5), above(4.4, -2.9, 16.9), above(4.7, -3.2, 13.6), above(2.3, -0.2, 10.6)],
        [v(1.8, -0.4, -0.5), above(5.7, -1.3, 17.2), above(6.7, -1.2, 13.6), above(4.35, -0.2, 10.4)],
        [v(1.9, 0.6, -0.5), above(5.7, 1.5, 17.3), above(7.0, 2.2, 14.0), above(4.45, 2.6, 11.1)],
        [v(1.9, 1.5, -0.5), above(5.0, 4.6, 17.0), above(6.6, 5.6, 14.3), above(4.1, 5.6, 11.4)],
    ];
    for sx in [-1.0, 1.0] {
        for (i, leg) in pairs.iter().enumerate() {
            let [s, k, m, e] = leg.map(|q| v(q[0] * sx, q[1], q[2]));
            let odd = i % 2 == 1;
            let k = k + v(0.0, if odd { 0.35 * sx } else { 0.0 }, 0.3 * sx * if odd { 1.0 } else { -1.0 });
            let a = pro.p(s);
            let [_, _, cx, cy] = shaft_at(e[2] - h);
            let axis = v(cx, cy, e[2]);
            let e = f.surface_point(axis, e - axis, 9.0).unwrap_or(e);
            jointed(f, &[a, a + (k - a) * 0.3 + UP * 0.2, k, m, e], &[r0 * 1.25, r0 * 1.2, r0 * 1.05, r0 * 0.9]);
            f.add(Sphere(e, r0 * 0.95), 0.1);
            if !cfg.fdm {
                let d = (e - m).unit();
                f.add(Cone(m + d * 0.4, m + d + v(sx * 0.35, 0.0, 0.0), 0.3, 0.12), 0.05); // spur
            }
        }
    }
}

/// Pedipalp: arm segments and an open pincer with toothed fingers.
fn palp(cfg: &Cfg, f: &mut Field, sx: f64) {
    let a = prosoma().p(v(sx * 1.5, -2.2, -0.1));
    let (elbow, wrist, d, up) = if sx > 0.0 {
        (above(4.4, -4.6, 17.2), above(6.6, -3.5, 19.0), v(-0.1, -0.72, 0.62), v(-0.85, 0.0, 0.4))
    } else {
        (above(-4.4, -4.6, 15.4), above(-7.0, -4.4, 16.2), v(0.22, -0.95, 0.1), v(0.6, 0.0, 0.8))
    };
    jointed(f, &[a, elbow, wrist], &[0.85, 0.95]);
    for p in [elbow, wrist] {
        f.add(Sphere(p, 0.78), 0.08);
    }
    let d = d.unit();
    let up = (up - d * up.dot(d)).unit();
    let l = Local { c: wrist, r: M3([up.cross(d), up, d]), s: 0.8 };
    let (palm, bulb) = (l.cone(v(0.0, 0.0, 0.2), v(0.0, 0.0, 1.2), 0.7, 1.05), l.ball(v(0.0, -0.05, 2.1), v(1.25, 1.6, 1.75)));
    f.add(Union(vec![Box::new(palm), Box::new(bulb)], 0.4), 0.12);
    for x in [-0.6_f64, 0.0, 0.6] {
        // keels on the hand
        let keel = [1.0_f64, 2.1, 3.0].map(|q| l.p(v(x, 1.45 - 0.55 * x.abs() - 0.275 * (q - 2.1).powi(2), q)));
        f.add(even(&keel, cfg.pick(0.16, 0.26)), 0.1);
    }
    let g = cfg.pick(0.0, 0.3); // FDM: thicker fingers, opened wider
    for (s, o) in [(1.0, g), (-1.0, 0.35 + g)] {
        // fixed and movable finger
        let q = [v(0.0, s * 0.95, 2.9), v(0.0, s * (1.45 + o), 4.2), v(0.0, s * (1.2 + o), 5.7), v(0.0, s * (0.45 + o), 6.9)];
        let q = spline(&q, 6).into_iter().map(|q| l.p(q)).collect::<Vec<_>>();
        f.add(taper(&q, 0.72, cfg.pick(0.3, 0.55)), 0.12);
        if !cfg.fdm {
            for i in (5..17).step_by(2) {
                // teeth
                f.add(Cone(q[i], q[i] - up * s * (0.72 - 0.018 * i as f64), 0.24, 0.15), 0.05);
            }
        }
    }
    f.add(l.sphere(v(0.0, -1.15, 3.0), 0.62), 0.08);
}

// ------------------------------------------------------------------ camp ground
fn ground(cfg: &Cfg, f: &mut Field, h: f64, r_top: f64) {
    let (n1, n2, n3) = (Noise2::new(3.6, 15), Noise2::new(1.1, 16), Noise2::new(0.45, 17));
    let grit = cfg.pick(0.03, 0.0);
    let sand = move |p: V3| {
        let (x, y) = (p[0], p[1]);
        let r = x.hypot(y);
        let s = x * 0.45 + y + 0.9 * n1.at(x, y);
        let t = 0.36 + 0.13 * (s * 3.3).sin() + 0.12 * n1.at(x, y) + 0.04 * n2.at(x, y) + grit * n3.at(x, y);
        let t = t + 0.35 * (-sole(x, y, 0.0).clamp(0.0, 9.0) / 0.7).exp(); // heaped against the boot
        let t = t * ((r_top - 0.2 - r) / 1.4).clamp(0.0, 1.0);
        (0.75 * (p[2] - h - t)).max(r - r_top - 1.0)
    };
    f.add(Func(sand, above(-r_top - 1.0, -r_top - 1.0, -0.7), above(r_top + 1.0, r_top + 1.0, 1.6)), 0.0);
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
        let m = rot(rng.uniform(-20.0, 20.0), rng.uniform(-20.0, 20.0), rng.uniform(0.0, 180.0));
        f.add(Ellipsoid(above(x, y, 0.35 + r * 0.2), v(r * 1.15, r * 0.9, r * 0.75), m), 0.1);
    }
    // coins spilled from the toe
    for (x, y, z, tx) in [(3.9, -9.4, 0.72, 6.0), (-3.6, -10.0, 0.7, -8.0), (-4.9, -8.9, 0.85, 24.0)] {
        let l = Local { c: above(x, y, z), r: rot(tx, -tx * 0.6, 0.0), s: 1.0 };
        let (a, b) = (l.p(v(0.0, 0.0, -0.35)), l.p(v(0.0, 0.0, 0.3)));
        let axis = l.r.0[2];
        let coin = move |p: V3| {
            let t = (p - a).dot(axis);
            smax((p - a - axis * t).len() - 1.05, (-t).max(t - 0.65), 0.12)
        };
        f.add(Func(coin, a.min(b) - V3::splat(1.05), a.max(b) + V3::splat(1.05)), 0.04);
        if !cfg.fdm {
            f.sub(Ring(l.p(v(0.0, 0.0, 0.36)), axis, 0.72, 0.1), 0.03);
        }
    }
    // knife dropped on the sand
    let (a, b) = (above(-7.4, -4.6, 0.75), above(-9.0, 1.4, 0.75));
    let t = (b - a).unit();
    let s = t.cross(UP);
    let k = cfg.pick(0.0, 0.15);
    for w in [-0.35, 0.0, 0.35] {
        f.add(Cone(a + s * w + t, a - t * 1.4 + s * w * 0.3, 0.42 + k, 0.36 + k), 0.05);
        f.add(rod(a + s * w + t, a + s * w + t * 2.4, 0.42 + k), 0.05);
    }
    f.add(rod(a + t * 2.6 - s * 1.3, a + t * 2.6 + s * 1.3, 0.5), 0.05);
    f.add(Cone(a + t * 2.8, a + t * 5.0, 0.52, 0.58), 0.05);
    for i in 0..cfg.choose(5, 0) {
        f.add(Ring(a + t * (3.2 + 0.42 * f64::from(i)), t, 0.48, 0.2), 0.05);
    }
    f.add(Sphere(a + t * 5.3, 0.75), 0.06);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (r, h, r_top) = base_dims(DIAM);
    let mut f = Field::new(above(-r, -r, -0.7), above(r, r, 26.5), cfg.vox(0.12));
    ground(cfg, &mut f, h, r_top);
    boot(cfg, &mut f, h);
    let crown = scorpion(cfg, &mut f) - h;
    let grow = cfg.pick(0.0, 0.03);
    f.map(|_, d| d - grow);
    figure(finish(cfg, f, DIAM)?, &[("crown", crown)])
}

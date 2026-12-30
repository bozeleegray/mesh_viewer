//! Giant Squid (#1093), Huge, 50 mm base: gnomes went down in a diving bell to look at a giant squid. The squid has come to look at gnomes. Its
//! eye is as large as their window. One of its long arms holds the chain, which no longer leads to the ship.
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::common::Blade;
use crate::kits::folk::{boulder, curve, face, Local, Mouth};
use crate::kits::legends::{eye, on, TOP, WIDE};
use crate::kits::sculpt::{self, disc};
use crate::kits::tentacle::Tentacle;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::TAU;

/// Middle of the bell on the sea bed, its radius, the height of its shoulder.
const BELL: V3 = on(0.0, -9.6, 0.4);
const R: f64 = 6.4;
const HIGH: f64 = 10.6;
/// Head of the squid, and the way its mantle goes.
const HEAD: V3 = on(0.0, 4.4, 22.0);
const SHACKLE: V3 = on(0.0, -9.6, 17.6);

fn mantle() -> [V3; 5] {
    [HEAD + v(0.0, 0.4, 1.6), HEAD + v(0.4, 2.2, 8.0), HEAD + v(1.6, 4.6, 15.6), HEAD + v(3.6, 6.6, 23.4), HEAD + v(6.2, 7.6, 30.6)]
}

/// Sand in waves, stones, shells, a weed.
fn bed(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![sculpt::ground(TOP, crate::bases::base_dims(WIDE).2, 1.1, move |x, y| 0.45 + 0.28 * (1.15 * y + 0.9 * (0.23 * x).sin() + 0.25 * x).sin())];
    for (i, (x, y, r)) in [(-17.6, -9.0, 2.2), (-19.0, 3.4, 1.5), (16.4, 9.6, 2.4), (11.0, 17.2, 1.6), (-9.0, 18.4, 1.9), (18.4, -9.6, 1.4)].into_iter().enumerate() {
        o.push(add(boulder(on(x, y, 0.5), v(1.2 * r, r, 0.8 * r), rot(0.0, 8.0, 47.0 * i as f64), 10931 + i as u64), 0.2));
    }
    for (x, y, h, k) in [(17.4, 9.8, 10.4, 0.0), (15.6, 10.6, 13.2, 1.7), (-9.6, 18.0, 9.6, 3.1), (-8.2, 18.8, 12.0, 0.8)] {
        let p: Vec<V3> = linspace(0.0, 1.0, 6).map(|t| on(x + 0.9 * (6.0 * t + k).sin() * t, y - 0.8 * (5.0 * t + k).cos() * t, 1.0 + h * t)).collect();
        o.push(add(Blade::new(&p, &[0.6, 1.1, 1.2, 1.1, 0.8, 0.3], cfg.pick(0.8, 1.05), v(0.4, -1.0, 0.0)), 0.1));
    }
    // starfish that takes no interest
    let c = on(-8.0, -18.2, 0.9);
    for i in 0..5 {
        let (s, k) = (TAU * f64::from(i) / 5.0 + 0.3).sin_cos();
        o.push(add(Cone(c, c + v(2.5 * s, 2.5 * k, -0.2), 0.8, cfg.pick(0.36, 0.48)), 0.2));
    }
    o
}

/// Bell of riveted bronze, a window in front, a gnome in the window.
fn bell(cfg: &Cfg) -> Vec<Op> {
    let l = Local(BELL, rot(0.0, 0.0, 0.0), 1.0);
    let mut o = vec![
        add(l.disc([0.0, 0.0, -0.8], [0.0, 0.0, HIGH], R, 0.9 * R, 0.3), 0.05),
        add(l.ell([0.0, 0.0, HIGH - 0.4], [0.9 * R, 0.9 * R, 4.6]), 0.1),
        add(l.disc([0.0, 0.0, -0.8], [0.0, 0.0, 0.9], R + 0.7, R + 0.7, 0.2), 0.08),
        add(l.disc([0.0, 0.0, HIGH - 0.6], [0.0, 0.0, HIGH + 0.5], 0.9 * R + 0.4, 0.9 * R + 0.4, 0.2), 0.08),
        add(l.cone([0.0, 0.0, HIGH + 3.4], [0.0, 0.0, HIGH + 5.0], 1.5, 1.1), 0.2),
        add(Ring(l.p(0.0, 0.0, HIGH + 5.9), v(0.0, 1.0, 0.0), 1.25, 0.55), 0.1),
    ];
    let k = cfg.choose(24, 16);
    for i in 0..k {
        let (s, c) = (TAU * f64::from(i) / f64::from(k)).sin_cos();
        for (z, r) in [(0.1, R + 0.75), (HIGH, 0.9 * R + 0.5)] {
            o.push(add(Sphere(l.p(r * s, r * c, z), cfg.pick(0.42, 0.55)), 0.05));
        }
    }
    for a in [55.0, 125.0, 180.0, 235.0, 305.0f64] {
        // upright bands
        let (s, c) = a.to_radians().sin_cos();
        o.push(add(l.tube(&[[R * s, -R * c, 0.0], [0.95 * R * s, -0.95 * R * c, 0.5 * HIGH], [0.9 * R * s, -0.9 * R * c, HIGH]], &[0.5]), 0.08));
    }
    // the window
    let w = Local(l.p(0.0, -0.95 * R, 6.0), rot(0.0, 0.0, 0.0), 1.0);
    o.push(add(disc(w.p(0.0, 1.0, 0.0), w.p(0.0, -0.7, 0.0), 3.6, 3.4, 0.2), 0.08));
    o.push(sub(disc(w.p(0.0, 2.6, 0.0), w.p(0.0, -2.0, 0.0), 2.55, 2.75, 0.1), 0.05));
    let f = Local(w.p(0.0, 2.5, 0.1), rot(6.0, 0.0, 0.0), 1.05);
    o.extend(face(cfg, &f, Mouth::Purse, (0.0, 0.2), (0.75, 0.5), 0.0));
    o.push(add(f.ell([0.0, 1.8, 0.0], [3.0, 1.6, 3.0]), 0.1));
    for s in [-1.0, 1.0] {
        // beard and the finger tips on the frame
        o.push(add(f.ell([s * 0.6, -1.5, -2.2], [0.75, 0.6, 0.7]), 0.12));
        for i in 0..3 {
            o.push(add(w.cone([s * (1.4 + 0.55 * f64::from(i)), -0.6, -2.4 + 0.45 * f64::from(i)], [s * (1.3 + 0.55 * f64::from(i)), 0.6, -2.0 + 0.45 * f64::from(i)], cfg.pick(0.34, 0.45), cfg.pick(0.34, 0.45)), 0.05));
        }
    }
    for i in 0..10 {
        let (s, c) = (TAU * (f64::from(i) + 0.5) / 10.0).sin_cos();
        o.push(add(w.sphere([3.1 * s, -0.75, 3.1 * c], cfg.pick(0.38, 0.5)), 0.05));
    }
    // three links of chain, the last one bent open
    for i in 0..3 {
        let z = HIGH + 6.9 + 1.5 * f64::from(i);
        let n = if i % 2 == 0 { v(1.0, 0.0, 0.0) } else { v(0.0, 1.0, 0.0) };
        o.push(add(Ring(l.p(0.0, 0.0, z), n, 0.95, cfg.pick(0.42, 0.52)), 0.06));
    }
    o
}

/// Head, eyes, mantle, fins, siphon.
fn squid(cfg: &Cfg) -> Vec<Op> {
    let m = mantle();
    let mut o = vec![
        add(curve(&m, &[4.3, 6.0, 5.9, 4.2, 1.0]), 0.0),
        add(Ellipsoid(HEAD - UP * 1.6, v(4.6, 4.3, 3.8), M3::ID), 0.8),
        add(Ellipsoid(HEAD + v(0.0, -0.8, -5.0), v(4.2, 3.8, 3.4), M3::ID), 1.0), // crown of the arms
    ];
    // edge of the mantle over the head
    let d = (m[1] - m[0]).unit();
    o.push(add(Ring(m[0] + d * 1.8, d, 4.7, 0.65), 0.4));
    // the fins, one leaf over the tip
    let (a, b) = (m[2].lerp(m[3], 0.3), m[4]);
    let q = (b - a).unit();
    let face_ = v(-0.2, -1.0, 0.35);
    o.push(add(Blade::new(&[a, a + q * 3.4, a + q * 7.0, a + q * 10.4, b + q * 0.6], &[2.6, 6.8, 7.6, 5.0, 0.6], cfg.pick(1.1, 1.35), face_), 0.5));
    let side = basis(q, face_).0[0];
    for s in [-1.0, 1.0] {
        for t in [3.2, 5.6, 8.0] {
            let e = a + q * t - basis(q, face_).0[1] * 0.0 + side * (s * 6.0);
            o.push(add(curve(&[a + q * (t - 1.0) + side * (s * 1.5), a + q * (t - 0.2) + side * (s * 3.6), e.lerp(a + q * t, 0.1)], &[0.62, 0.55, 0.45]), 0.2));
        }
        // eye: a wide lid, a pupil as big as the window of the bell would let in
        let l = Local(HEAD + v(s * 3.4, -1.9, -1.4), rot(-14.0, 0.0, s * 32.0), 1.0);
        o.push(add(l.ell([0.0, 0.2, 0.0], [2.9, 1.7, 2.9]), 0.4));
        o.extend(eye(cfg, &l, [0.0, -0.5, 0.0], 2.2, [0.0, -1.0, -0.25], [0.42, 0.42]));
        o.push(add(l.tube(&[[-2.4, -1.0, 0.5], [-1.4, -2.0, 1.7], [0.0, -2.4, 2.1], [1.4, -2.0, 1.7], [2.4, -1.0, 0.5]], &[0.5, 0.6, 0.62, 0.6, 0.5]), 0.15));
    }
    // siphon, and spots on the mantle
    o.push(add(Cone(HEAD + v(0.0, -3.4, 1.2), HEAD + v(0.0, -5.6, 2.0), 1.4, 1.1), 0.4));
    o.push(sub(Sphere(HEAD + v(0.0, -6.0, 2.1), 0.8), 0.1));
    for i in 0..22 {
        let t = 0.12 + 0.6 * f64::from(i) / 22.0;
        let k = t * 4.0;
        let n = (k as usize).min(3);
        let c = m[n].lerp(m[n + 1], k - n as f64);
        let u = basis(m[n + 1] - m[n], v(0.0, -1.0, 0.0));
        let (s, w) = (2.4 * f64::from(i)).sin_cos();
        let r = [4.3, 6.0, 5.9, 4.2, 1.0];
        let r = r[n] + (r[n + 1] - r[n]) * (k - n as f64);
        let z = u.0[0] * s + u.0[1] * w;
        o.push(add(Sphere(c + z * (r - 0.35), 0.8 + 0.3 * f64::from(i % 3)), 0.25));
    }
    o
}

/// Arm with a double row of suckers on the side that faces `inner`.
fn arm(cfg: &Cfg, p: &[V3], r: [f64; 2], inner: V3, from: f64) -> Vec<Op> {
    let make = || Tentacle::new(p, r[0], r[1], inner, (0.1, 1.3));
    let t = make();
    let (n, mut s) = (t.length(), from * t.length());
    let mut o = vec![add(make(), 0.5)];
    while s < n - 1.0 {
        let (q, d, u) = t.at_length(s);
        let k = t.radius(s);
        let e = (0.5 * k).max(cfg.pick(0.38, 0.5));
        let w = d.cross(u);
        for x in [-0.42, 0.42] {
            let m = (u + w * x).unit();
            o.push(add(Cone(q + m * (0.6 * k), q + m * (k + 0.25), 0.8 * e, e), 0.08));
            if !cfg.fdm && e > 0.55 {
                o.push(sub(Sphere(q + m * (k + 0.55), 0.55 * e), 0.05));
            }
        }
        s += 2.5 * e;
    }
    o
}

fn arms(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    let c = HEAD - UP * 6.4;
    let r = [2.05, cfg.pick(0.5, 0.62)];
    let b = |x: f64, y: f64, z: f64| BELL + v(x, y, z);
    let axis = BELL + UP * 7.0;
    for s in [-1.0, 1.0] {
        // over the shoulder of the bell and round its front, under the window
        o.extend(arm(cfg, &[c + v(s * 1.4, -2.2, 0.6), b(s * 4.6, 5.0, 15.6), b(s * 7.6, 0.4, 12.4), b(s * 6.8, -4.6, 9.4), b(s * 4.6, -7.2, 11.6), b(s * 2.4, -7.0, 13.0)], r, axis, 0.3));
        o.extend(arm(cfg, &[c + v(s * 2.8, -1.2, -0.2), b(s * 8.6, 7.0, 10.0), b(s * 8.8, -0.6, 5.6), b(s * 6.6, -5.8, 2.6), b(s * 2.6, -8.2, 1.5), b(s * 0.2, -9.0, 1.2 + 0.9 * s)], r, axis, 0.3));
        // on the sand, to the side
        o.extend(arm(cfg, &[c + v(s * 2.8, 0.6, -0.4), on(s * 9.4, 4.6, 8.0), on(s * 14.6, 2.4, 1.9), on(s * 19.0, -2.6, 1.3), on(s * 18.6, -7.4, 1.6), on(s * 15.0, -9.0, 2.2), on(s * 13.6, -6.4, 2.6)], r, on(s * 16.0, -4.0, 30.0), 0.35));
        // behind
        o.extend(arm(cfg, &[c + v(s * 1.4, 2.0, -0.4), on(s * 5.0, 9.4, 8.0), on(s * 8.0, 13.6, 2.0), on(s * 14.4, 15.0, 1.4), on(s * 18.4, 11.4, 2.6), on(s * 17.0, 7.8, 4.6)], r, on(s * 10.0, 10.0, 30.0), 0.35));
    }
    o
}

/// The two long arms with clubs: one has the chain, the other taps at the window.
fn tentacles(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    let c = HEAD - UP * 6.0;
    let ways = [
        (vec![c + v(-1.6, -2.6, 1.4), HEAD + v(-9.4, -5.0, -1.0), HEAD + v(-12.6, -9.6, 6.0), HEAD + v(-7.6, -13.4, 9.0), SHACKLE + v(-1.8, 0.2, 5.4)], SHACKLE + v(0.5, 0.0, 1.6)),
        (vec![c + v(1.6, -2.6, 1.4), HEAD + v(9.8, -5.6, -3.0), HEAD + v(13.6, -13.6, -3.4), HEAD + v(11.0, -20.4, -9.0), BELL + v(6.0, -10.2, 8.0)], BELL + v(3.3, -8.6, 7.0)),
    ];
    for (way, end) in ways {
        let r = cfg.pick(0.95, 1.05);
        o.push(add(Tentacle::new(&way, 1.35, r, HEAD, (0.0, 1.0)), 0.5));
        // the club: a leaf with suckers
        let a = way[way.len() - 1];
        let d = (end - a).unit();
        let m = basis(d, v(0.0, -1.0, 0.2));
        let len = (end - a).len();
        let mid = a + d * (0.5 * len);
        o.push(add(Ellipsoid(mid, v(1.6, 1.05, 0.5 * len + 1.2), m), 0.4));
        for i in 0..4 {
            let q = a + d * (len * (0.05 + 0.3 * f64::from(i)));
            for x in [-0.7, 0.7] {
                o.push(add(Sphere(q + m.0[0] * x + m.0[1] * 0.75, cfg.pick(0.5, 0.58)), 0.06));
            }
        }
    }
    o
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let mut o = bed(cfg);
    o.extend(bell(cfg));
    o.extend(squid(cfg));
    o.extend(arms(cfg));
    o.extend(tentacles(cfg));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let top = mantle()[4][2] + 1.6 - TOP;
    figure(sculpt::finish(cfg, WIDE, 0.14, 0.0, &parts(cfg))?, &[("top", top)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_piece() {
        crate::kits::gith::assert_whole(WIDE, parts);
    }

    /// No arm covers the face in the window.
    #[test]
    fn the_window_is_free() {
        let o = arms(&Cfg::default());
        for (x, z) in [(0.0, 6.0), (0.0, 7.6), (-1.6, 6.4), (1.6, 6.4), (0.0, 4.6)] {
            let p = BELL + v(x, -7.4, z);
            assert!(o.iter().filter(|q| !q.cut).all(|q| q.prim.at(p) > 0.2), "{p:?}");
        }
    }
}

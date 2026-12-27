//! Miller (#1687), Medium, 25 mm base: a broad man with a full sack on his left shoulder has stopped to rub a pinch of
//! flour between finger and thumb. He has not noticed the hole a mouse has chewed in the sack: the grain runs out behind
//! him, onto a heap where two mice eat. He stands on a worn millstone, its eye and dressed furrows in front of his feet.
use crate::bases::{base_dims, heightfield, Style};
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::folk::*;
use crate::noise::Noise2;
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Cuboid, Ellipsoid, Func, Op, Prim, Sphere};
use crate::{union, Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 25.0;
/// Top of the millstone above the base top.
const STONE: f64 = 1.75;
const STONE_R: f64 = 9.3;
const STONE_C: (f64, f64) = (-0.6, -1.6);

/// Where he stands, turned to his right so that the sack shows from the front.
fn stand() -> Local {
    Local(at(-0.9, 2.5, STONE), rot(0.0, 0.0, -20.0), 1.0)
}

/// Fingertips with the pinch of flour, hole in the sack, top of the heap below it.
fn pinch() -> V3 {
    stand().p(-3.3, -6.0, 13.6)
}
fn hole() -> V3 {
    stand().p(4.75, 5.3, 12.2)
}
fn heap() -> V3 {
    let h = hole();
    v(h[0] + 0.1, h[1] + 0.2, H + 0.5)
}

/// Millstone: iron-lined eye, furrows cut in harps, a chipped rim.
fn millstone(cfg: &Cfg) -> Vec<Op> {
    let c = at(STONE_C.0, STONE_C.1, 0.0);
    let (harps, pitch, wide, deep) = (cfg.pick(10.0, 8.0), cfg.pick(1.5, 2.1), cfg.pick(0.75, 0.95), cfg.pick(0.5, 0.55));
    let worn = Noise2::new(1.4, 1687);
    let f = move |p: V3| {
        let (x, y, z) = (p[0] - c[0], p[1] - c[1], p[2] - c[2]);
        let (r, a) = (x.hypot(y), y.atan2(x));
        let u = TAU / harps;
        // each furrow runs parallel to the edge of its harp, steep on one side and sloped on the other
        let w = r * (a.rem_euclid(u)).sin();
        let q = w.rem_euclid(pitch) / wide;
        let cut = if r > 2.45 && r < STONE_R + 1.0 { deep * (1.0 - q).clamp(0.0, 1.0) * (q * 2.6).min(1.0) } else { 0.0 };
        let top = STONE - cut + 0.05 * worn.at(p[0], p[1]);
        let rim = STONE_R + 0.12 * (7.0 * a).sin() + 0.1 * worn.at(p[0] * 0.7 + z, p[1] * 0.7);
        smax((r - rim) * 0.9, (z - top) * 0.8, 0.25)
    };
    let e = v(STONE_R + 0.6, STONE_R + 0.6, 0.0);
    let mut o = vec![add(Func(f, c - e - UP * 0.6, c + e + UP * (STONE + 0.3)), 0.0)];
    // iron band round the edge, and the eye with its bearing
    o.push(add(hoop(c + UP * 0.75, UP, STONE_R - 0.02, cfg.pick(0.34, 0.45)), 0.06));
    o.push(sub(Disc(c + UP * 0.45, c + UP * (STONE + 1.0), 1.45, 0.05), 0.08));
    o.push(add(hoop(c + UP * (STONE - 0.02), UP, 1.62, cfg.pick(0.27, 0.36)), 0.05));
    o.push(add(Cuboid(c + UP * (STONE - 0.4), v(1.6, 0.42, 0.35), 0.1, rot(0.0, 0.0, 35.0)), 0.04));
    o.push(add(Disc(c + UP * 0.3, c + UP * (STONE + 0.05), 0.62, 0.12), 0.05));
    // chips out of the rim
    for (deg, s) in [(-62.0f64, 0.9), (200.0, 1.1), (-10.0, 0.7)] {
        let (sn, cs) = deg.to_radians().sin_cos();
        o.push(sub(Ellipsoid(c + v(cs * (STONE_R + 0.2), sn * (STONE_R + 0.2), STONE + 0.15), v(s, s * 0.8, 0.55), rot(12.0, 0.0, deg)), 0.08));
    }
    o
}

fn grain(cfg: &Cfg, p: V3, turn: f64, tilt: f64) -> Op {
    let s = cfg.pick(1.0, 1.4);
    add(Ellipsoid(p, v(0.42, 0.25, 0.25) * s, rot(0.0, tilt, turn)), 0.03)
}

/// The grain running out of the sack, the heap under it, and the mice.
fn spill(cfg: &Cfg) -> Vec<Op> {
    let (top, foot) = (hole(), heap());
    let mut rng = Rng::new(87);
    let mut o = vec![
        add(union![0.6; Cone(foot + UP * 0.3, foot + UP * 3.0, 2.3, 0.75), Ellipsoid(foot + UP * 0.2, v(3.0, 2.7, 1.2), M3::ID)], 0.15),
        add(curve(&[top + UP * 0.5, mix(top, foot + UP * 2.6, 0.15) + v(0.1, 0.25, 0.0), mix(top, foot + UP * 2.6, 0.5) + v(0.05, 0.15, 0.0), foot + UP * 2.6], &[0.72, 0.6, 0.55, 0.62, 0.85]), 0.25),
    ];
    // single grains on the stream
    let n = if cfg.fdm { 14 } else { 42 };
    for i in 0..n {
        let t = (f64::from(i) + 0.5) / f64::from(n);
        let q = mix(top, foot + UP * 2.6, t) + v(0.05, 0.17 * (PI * t).sin(), 0.0);
        let a = f64::from(i) * 2.4;
        o.push(grain(cfg, q + v(a.cos(), a.sin(), 0.0) * 0.5, rng.uniform(0.0, 180.0), rng.uniform(55.0, 90.0)));
    }
    // and on the heap
    let n = if cfg.fdm { 40 } else { 110 };
    for i in 0..n {
        let u = ((f64::from(i) + 0.5) / f64::from(n)).sqrt();
        let (a, r) = (f64::from(i) * 2.4, 2.75 * u);
        let z = interp(r, &[(0.0, 3.2), (0.8, 2.75), (2.0, 1.4), (2.75, 0.75)]);
        let q = foot + v(r * a.cos(), r * a.sin(), z);
        if q[0].hypot(q[1]) < 10.7 {
            o.push(grain(cfg, q, rng.uniform(0.0, 180.0), rng.uniform(-35.0, 35.0)));
        }
    }
    // stray grains over the stone, in his track
    for (x, y) in [(6.9, 1.4), (6.0, -0.2), (7.2, -1.3), (5.4, -2.4), (6.6, -3.6), (4.6, -4.6), (5.6, -5.9), (3.0, -7.0), (-4.6, -6.4), (-6.8, -3.6), (-5.6, 3.4)] {
        o.push(grain(cfg, at(x, y, STONE + 0.08), rng.uniform(0.0, 180.0), 0.0));
    }
    let s = cfg.pick(1.38, 1.5);
    // one on the slope of the heap, one on the stone in front of him
    let m = Local(foot + v(1.75, -1.75, 1.05), rot(0.0, 0.0, 28.0), s);
    o.extend(mouse(cfg, &m, &[[0.0, 0.7, 0.25], [0.7, 1.0, 0.0], [1.4, 0.6, -0.35], [1.6, -0.3, -0.75]]));
    let m = Local(at(4.0, -6.6, STONE), rot(0.0, 0.0, 18.0), s);
    o.extend(mouse(cfg, &m, &[[0.0, 0.7, 0.3], [0.6, 1.2, 0.3], [1.5, 1.2, 0.28], [2.1, 0.6, 0.28]]));
    o
}

/// The sack over his left shoulder, tied neck to the front, and the mouse that made the hole looking out over the top.
fn sack(cfg: &Cfg) -> Vec<Op> {
    let b = stand();
    let bag = union![1.6;
        b.ell_r([4.0, -1.6, 16.6], [2.15, 2.4, 1.95], rot(-6.0, 0.0, 0.0)),
        b.ell([4.35, 1.6, 16.9], [2.5, 2.7, 2.2]),
        b.ell_r([4.6, 4.8, 14.9], [2.6, 2.35, 3.2], rot(12.0, 0.0, 0.0)),
    ];
    let (lo, hi) = bag.bbox();
    // creases fan out from where it folds over the shoulder
    let cloth = move |p: V3| {
        let q = b.1.inv(p - b.0) - v(4.5, 1.9, 14.2);
        let (r, a) = (q[1].hypot(q[2]), q[2].atan2(q[1]));
        bag.at(p) * 0.88 + 0.16 * (-((r - 1.2) / 1.5).powi(2)).exp() * (7.0 * a).cos() * (r / 1.2).min(1.0).powi(2)
    };
    let mut o = vec![add(Func(cloth, lo, hi), 0.12)];
    // neck, cord, ruffled mouth
    let (n0, n1) = (b.p(3.75, -3.4, 16.4), b.p(3.6, -5.0, 16.0));
    let d = (n1 - n0).unit();
    o.push(add(Cone(n0, n1, 1.3, 0.72), 0.5));
    let m = basis(d, UP);
    let (wave, dish) = (cfg.pick(0.09, 0.05), cfg.pick(0.4, 0.15));
    let flare = Func(
        move |p: V3| {
            // the cloth beyond the cord, opening like a trumpet in deep folds
            let q = m.inv(p - n1);
            let z = q[2].clamp(0.0, 2.0);
            let (a, r) = (q[1].atan2(q[0]), q[0].hypot(q[1]));
            let edge = 0.68 + 0.22 * z * z + z * wave * (6.0 * a).cos() * (r / 0.5).min(1.0);
            smax((r - edge) * 0.75, (q[2] - 1.85 - 0.9 * wave * (6.0 * a).cos() + dish * (1.0 - r / 0.9).max(0.0)).max(-q[2]), 0.12)
        },
        n1 + d - V3::splat(2.6),
        n1 + d + V3::splat(2.6),
    );
    o.push(add(flare, 0.05));
    for a in round(if cfg.fdm { 0 } else { 9 }, 0.2) {
        // gathers running back from the neck
        let out = m.0[0] * a.cos() + m.0[1] * a.sin();
        o.push(sub(curve(&[n1 - d * 0.7 + out * 1.05, n0 + out * 1.65, n0 - d * 1.5 + out * 2.25], &[0.14, 0.2, 0.08]), 0.16));
    }
    for t in [0.05, 0.42] {
        o.push(add(hoop(n1 + d * t, d, 0.72, cfg.pick(0.27, 0.4)), 0.05));
    }
    // seam along the outer side, a stitched patch
    let seam: Vec<[f64; 3]> = vec![[6.1, -2.0, 16.7], [6.83, 0.2, 16.9], [6.85, 2.0, 16.6], [6.85, 3.6, 15.4], [6.95, 4.5, 14.3]];
    o.push(add(b.tube(&seam, &[cfg.pick(0.25, 0.4)]), 0.1));
    let n = v(0.86, 0.33, 0.39).unit();
    let w = UP.cross(n).unit();
    let f = Local(b.p(6.8, 5.5, 16.4), b.1 * M3([w, n.cross(w), n]), 1.0);
    o.push(add(f.cuboid([0.0, 0.0, -0.4], [0.95, 0.85, 0.72], 0.12), 0.05));
    if !cfg.fdm {
        for x in linspace(-0.75, 0.75, 4) {
            for s in [-1.0, 1.0] {
                o.push(add(f.cone([x, s * 0.6, 0.3], [x, s * 1.1, 0.08], 0.22, 0.22), 0.03));
            }
        }
    }
    // the chewed hole: a torn lip round the running grain
    let (h, out) = (hole(), b.dir(0.15, 0.75, -0.55));
    let m = basis(out, UP);
    for (i, a) in round(8, 0.1).enumerate() {
        let q = h + (m.0[0] * a.cos() + m.0[1] * a.sin()) * 0.95 - out * 0.1;
        o.push(add(Cone(q - out * 0.4, q + out * if i % 2 == 0 { 0.55 } else { 0.2 }, cfg.pick(0.36, 0.48), cfg.pick(0.24, 0.46)), 0.08));
    }
    let m = Local(b.p(4.7, 3.4, 18.3), b.1 * rot(0.0, 0.0, 22.0), cfg.pick(1.38, 1.5));
    o.extend(mouse(cfg, &m, &[[0.0, 0.7, 0.25], [0.6, 1.2, -0.1], [1.2, 1.1, -0.7], [1.6, 0.4, -1.1]]));
    o
}

fn miller(cfg: &Cfg) -> Vec<Op> {
    let b = stand();
    let mut o = Vec::new();
    // legs: hose wrapped with bands, low shoes; the left foot forward
    for (s, ankle, toe) in [(1.0, [2.0, -1.5, 1.35], [0.3, -1.0, 0.0]), (-1.0, [-2.1, 1.0, 1.35], [-0.5, -1.0, 0.0])] {
        let (hip, a, f) = (b.p(s * 1.6, 0.1, 7.4), b.p(ankle[0], ankle[1], ankle[2]), b.dir(toe[0], toe[1], toe[2]));
        let (k, a) = two_bone(hip, a, 3.2, 3.2, f);
        let d = (a - k).unit();
        o.push(add(union![0.4; Cone(hip, k, 1.8, 1.4), Cone(k, a, 1.32, 0.95)], 0.2));
        for t in [0.35, 0.58, 0.8] {
            let tilt = if t > 0.5 { 0.25 } else { -0.25 };
            o.push(add(hoop(mix(k, a, t), (d + f * tilt).unit(), 1.3 - 0.32 * t, cfg.pick(0.27, 0.38)), 0.06));
        }
        o.extend(shoe(a, f, 1.05));
    }

    // smock to the knee: pleated below the belt, gathered on the chest
    let smock = Gown {
        rows: vec![[4.3, 4.15, 3.75, 0.0, 0.0], [6.2, 3.95, 3.65, 0.0, -0.1], [8.0, 3.7, 3.4, 0.0, -0.25], [10.0, 3.75, 3.45, 0.0, -0.45], [12.2, 3.55, 2.85, 0.0, -0.15], [13.9, 3.0, 2.1, 0.0, 0.15], [15.2, 1.5, 1.4, 0.0, 0.1]],
        folds: |a: f64, z: f64| {
            let skirt = ((7.6 - z) / 3.0).clamp(0.0, 1.0) * 0.27 * (11.0 * a + 0.7 * (2.0 * a).sin()).cos();
            skirt + 0.28 * (-((z - 8.6) / 0.6).powi(2)).exp()
        },
        frame: b,
    };
    let hem = smock.band(-180.0, 180.0, 4.65, 0.0, cfg.pick(0.27, 0.42));
    let belt: Vec<_> = [7.75, 8.15].iter().map(|&z| smock.band(-180.0, 180.0, z, 0.02, cfg.pick(0.36, 0.46))).collect();
    let mut trim = Vec::new();
    if !cfg.fdm {
        // smocking: honeycomb of gathers over the chest
        for i in -4..=4 {
            let a = f64::from(i) * 9.0;
            let line: Vec<(f64, f64)> = linspace(10.6, 13.3, 9).enumerate().map(|(j, z)| (a + if (j as i32 + i) % 2 == 0 { 2.6 } else { -2.6 }, z)).collect();
            trim.push(sub(curve(&smock.line(&line, 0.05), &[0.15]), 0.06));
        }
    }
    let yoke = smock.line(&[(-52.0, 13.6), (-25.0, 13.55), (0.0, 13.5), (25.0, 13.55), (52.0, 13.6)], 0.02);
    let (buckle, bn) = smock.on(0.0, 7.95, 0.25);
    let (hip, hn) = smock.on(-68.0, 7.9, 0.45);
    let (rag, rn) = smock.on(150.0, 7.9, 0.25);
    o.push(add(smock, 0.2));
    o.push(add(hem, 0.1));
    o.extend(belt.into_iter().map(|t| add(t, 0.08)));
    o.extend(trim);
    o.push(add(curve(&yoke, &[cfg.pick(0.25, 0.4)]), 0.08));
    let k = Local(buckle, M3([UP.cross(bn), bn, UP]), 1.0);
    o.push(add(k.cuboid([0.0, 0.0, 0.0], [0.95, 0.32, 0.72], 0.15), 0.04));
    o.push(sub(k.cuboid([0.0, 0.42, 0.0], [0.52, 0.28, 0.32], 0.05), 0.04));
    // collar
    o.push(add(hoop(b.p(0.0, -0.05, 15.0), b.dir(-0.05, -0.25, 1.0), 1.6, cfg.pick(0.42, 0.5)), 0.12));

    // wooden scoop in the belt at his right hip, bowl down
    let w = UP.cross(hn).unit();
    let c = Local(hip, M3([w, hn, UP]), 1.0);
    o.push(add(c.cone([0.0, 0.05, 1.9], [0.0, 0.1, -1.1], cfg.pick(0.38, 0.5), cfg.pick(0.38, 0.5)), 0.06));
    o.push(add(c.sphere([0.0, 0.05, 2.0], 0.58), 0.06));
    o.push(add(c.ell([0.0, 0.2, -2.5], [1.15, 0.72, 1.7]), 0.1));
    o.push(sub(c.ell([0.0, 0.95, -2.65], [0.78, 0.62, 1.3]), 0.06));
    // dust cloth tucked in at the back
    let w = UP.cross(rn).unit();
    for (i, x) in [-0.7, -0.23, 0.23, 0.7].into_iter().enumerate() {
        let len = 2.6 + 0.35 * (i % 2) as f64;
        o.push(add(curve(&[rag + UP * 0.6 + w * (x * 0.5), rag + rn * 0.3 + UP * 0.2 + w * (x * 0.7), rag + rn * 0.35 - UP * 1.2 + w * x, rag + rn * 0.5 - UP * len + w * (x * 1.2)], &[cfg.pick(0.38, 0.5)]), 0.12));
    }

    // left arm up to the neck of the sack
    let neck = b.p(3.63, -4.75, 16.05);
    let axis = b.dir(-0.09, -1.0, -0.24);
    let back = b.dir(0.55, 0.0, -0.9);
    let back = (back - axis * back.dot(axis)).unit();
    o.extend(sleeve(cfg, b.p(3.0, 0.1, 13.4), neck + back * 1.7 + b.dir(0.0, 1.0, -0.2) * 0.5, b.dir(0.9, -0.1, -1.0), neck + back * 1.0));
    o.extend(grip(cfg, neck, axis, back, 0.8, 1.15, -1.0));

    // right arm out, the flour between finger and thumb
    let tip = pinch();
    let fwd = b.dir(-0.1, -0.8, 0.55);
    let side = b.dir(1.0, 0.0, 0.0);
    let side = (side - fwd * side.dot(fwd)).unit(); // toward the thumb
    let palm = tip - fwd * 1.75 - UP * 0.35;
    let wrist = palm - fwd * 0.9 - UP * 0.35;
    o.extend(sleeve(cfg, b.p(-3.0, 0.2, 13.4), wrist, b.dir(-0.7, 0.5, -1.0), palm));
    o.extend(fingers(cfg, palm, tip, fwd, side));

    o.extend(head(cfg));
    o
}

/// Full sleeve gathered into a cuff at the wrist, bare from there to the hand.
fn sleeve(cfg: &Cfg, sh: V3, wrist: V3, pole: V3, hand: V3) -> Vec<Op> {
    let (e, w) = two_bone(sh, wrist, 4.1, 3.9, pole);
    let (d1, d2) = ((e - sh).unit(), (w - e).unit());
    let end = w - d2 * 0.75;
    let arm = union![0.6; Sphere(sh, 1.55), Cone(sh, e, 1.5, 1.38), Cone(e, mix(e, end, 0.6), 1.38, 1.35), Cone(mix(e, end, 0.6), end, 1.35, 0.95)];
    let (lo, hi) = arm.bbox();
    let along = (d1 + d2).unit();
    // creases round the elbow
    let cloth = move |p: V3| {
        let q = p - e;
        arm.at(p) * 0.9 + 0.13 * (-q.dot(q) / 7.0).exp() * (4.6 * q.dot(along)).cos()
    };
    vec![
        add(Func(cloth, lo, hi), 0.4),
        add(Cone(end, w, 0.8, 0.66), 0.08),
        add(Cone(w, hand, 0.66, 0.6), 0.2),
        add(hoop(end, d2, 0.82, cfg.pick(0.36, 0.46)), 0.08),
    ]
}

/// Right hand seen from the thumb side: forefinger and thumb meet at `tip`, the other fingers curl below.
fn fingers(cfg: &Cfg, palm: V3, tip: V3, fwd: V3, side: V3) -> Vec<Op> {
    let up = side.cross(fwd).unit();
    let up = if up[2] < 0.0 { up * -1.0 } else { up };
    let s = 1.15;
    let rf = cfg.pick(0.31, 0.48);
    let m = M3([side, up.cross(side), up]);
    let mut o = vec![add(Ellipsoid(palm, v(0.95, 1.1, 0.62) * s, m), 0.2)];
    let q = |x: f64, y: f64, z: f64| palm + side * (x * s) + fwd * (y * s) + up * (z * s);
    // forefinger arched over to the thumb
    o.push(add(curve(&[q(0.45, 0.75, 0.3), q(0.42, 1.35, 0.8), tip + up * 0.55 - fwd * 0.1, tip + up * 0.12], &[rf * 1.12, rf * 1.05, rf, rf * 0.95]), 0.05));
    o.push(add(curve(&[q(0.75, -0.2, -0.1), q(1.05, 0.5, -0.25), tip - up * 0.35 + side * 0.15 - fwd * 0.25, tip - up * 0.1], &[rf * 1.3, rf * 1.15, rf * 1.05, rf]), 0.06));
    let rest: &[(f64, f64)] = if cfg.fdm { &[(-0.25, 1.0), (-0.85, 0.85)] } else { &[(-0.02, 1.0), (-0.45, 0.94), (-0.85, 0.82)] };
    for &(x, l) in rest {
        o.push(add(curve(&[q(x, 0.75, 0.2), q(x * 1.25, 0.8 + 0.7 * l, 0.62), q(x * 1.5, 0.8 + 1.3 * l, 0.85 - 0.25 * x), q(x * 1.7, 0.8 + 1.8 * l, 0.7 - 0.5 * x)], &[rf * 1.1, rf, rf * 0.95, rf * 0.9]), 0.05));
    }
    o.push(add(Sphere(tip, cfg.pick(0.3, 0.42)), 0.06)); // the pinch
    o
}

/// Head bent toward the flour and away from the sack: one brow up, a beard caked in locks, a soft cap.
fn head(cfg: &Cfg) -> Vec<Op> {
    let b = stand();
    let l = Local(b.p(-0.75, -1.15, 17.9), b.1 * rot(9.0, -7.0, -20.0), 1.0);
    let mut o = vec![add(Cone(b.p(0.0, 0.1, 14.2), l.p(0.0, 0.3, -0.8), 1.45, 1.35), 0.35)];
    o.extend(face(cfg, &l, Mouth::Purse, (-0.06, -0.12), (0.4, 0.5), 0.0));
    for s in [-1.0, 1.0] {
        o.push(add(l.ell([s * 1.1, -1.4, -0.75], [0.62, 0.58, 0.5]), 0.25));
        let z = if s < 0.0 { 0.3 } else { 0.0 }; // the brow over the eye he tests with
        o.extend(lock(cfg, &l, &[[s * 0.28, -2.12, 0.62 + 0.5 * z], [s * 0.8, -2.14, 0.8 + z], [s * 1.45, -1.65, 0.6 + z]], [0.0, 0.0, 1.0], 0.13, 2, (0.27, 0.22), 0.07));
    }
    // beard: a full body with locks over it, then the moustache
    o.push(add(union![0.5; l.ell([0.0, -1.35, -2.1], [1.5, 1.05, 0.95]), l.ell([0.0, -1.6, -3.0], [1.15, 0.8, 1.05])], 0.2));
    for (row, (z, n)) in [(-1.25, 9), (-1.9, 8), (-2.55, 5)].into_iter().enumerate() {
        let n = if cfg.fdm { n * 2 / 3 } else { n };
        let wide = [82.0, 66.0, 44.0][row];
        for a in linspace(-wide, wide, n) {
            let (s, c) = f64::to_radians(a).sin_cos();
            let y = |r: f64| -0.45 - r * c;
            if row == 0 && a.abs() < 28.0 {
                continue; // the mouth
            }
            let p = [[1.72 * s, y(1.45), z], [1.75 * s, y(1.85), z - 0.7], [1.35 * s, y(1.9), z - 1.45], [1.05 * s, y(1.65), z - 1.9]];
            o.extend(lock(cfg, &l, &p, [c, s, 0.0], 0.2, 2, (0.29, 0.22), 0.08));
        }
    }
    for s in [-1.0, 1.0] {
        o.extend(lock(cfg, &l, &[[s * 0.12, -2.4, -0.98], [s * 0.7, -2.45, -1.15], [s * 1.25, -2.1, -1.6], [s * 1.65, -1.85, -1.55]], [0.0, 0.0, 1.0], 0.16, 2, (0.31, 0.22), 0.07));
        // sideburns
        o.extend(lock(cfg, &l, &[[s * 1.72, -0.85, 0.75], [s * 1.78, -0.9, 0.0], [s * 1.7, -0.95, -0.9]], [0.0, 1.0, 0.0], 0.2, 2, (0.3, 0.28), 0.08));
    }
    // hair below the cap
    for a in linspace(75.0, 285.0, if cfg.fdm { 9 } else { 14 }) {
        let (s, c) = f64::to_radians(a).sin_cos();
        let p = [[1.9 * s, 0.1 - 2.05 * c, 0.9], [2.0 * s, 0.15 - 2.2 * c, 0.0], [1.85 * s, 0.2 - 2.1 * c, -1.0], [1.9 * s, 0.25 - 2.25 * c, -1.6]];
        if s.abs() < 0.93 {
            o.extend(lock(cfg, &l, &p, [c, s, 0.0], 0.2, 2, (0.32, 0.25), 0.1));
        }
    }
    // cap: rolled band, the crown slumped away from the sack
    let ring: Vec<[f64; 3]> = linspace(0.0, TAU, 29).map(|a: f64| [2.0 * a.sin(), 0.12 - 2.15 * a.cos(), 1.3 + 0.12 * a.cos()]).collect();
    o.push(add(l.tube(&ring, &[cfg.pick(0.45, 0.52)]), 0.08));
    let crown = union![0.8; l.ell([0.0, 0.15, 1.6], [1.95, 2.1, 1.35]), l.ell_r([-0.7, 0.35, 2.3], [1.75, 1.8, 1.0], rot(0.0, -20.0, 0.0)), l.ell([-2.0, 0.45, 1.85], [0.9, 1.0, 0.8])];
    let (lo, hi) = crown.bbox();
    let folds = move |p: V3| {
        let q = l.1.inv(p - l.0);
        crown.at(p) * 0.88 + 0.12 * (3.4 * q[1] + 0.7 * q[0] + (1.3 * q[0]).sin()).cos() * ((q[2] - 1.4) / 0.8).clamp(0.0, 1.0)
    };
    o.push(add(Func(folds, lo, hi), 0.1));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let relief = heightfield(Style::Cobblestone, 1687);
    let mut ops = vec![ground(base_dims(DIAM).2, 1.2, move |x, y| relief(x, y))];
    ops.extend(millstone(cfg));
    ops.extend(miller(cfg));
    ops.extend(sack(cfg));
    ops.extend(spill(cfg));
    let top = stand().p(0.0, 0.0, 20.6)[2] - H;
    let mut f = field(cfg, &ops, 0.12);
    let fuller = cfg.pick(0.015, 0.045); // for the wall-thickness limit
    f.map(|_, d| d - fuller);
    let mut built: Built = finish(cfg, f, DIAM)?.into();
    built.info.push(("height", top));
    Ok(built)
}

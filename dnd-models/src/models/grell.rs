//! Grell, Medium, 25 mm base: a floating brain with a beak has dropped from the dark on a halfling torchbearer. It lifts
//! them off the floor, limp with its poison, and opens its beak over their head. Ten tentacles: one round the chest, one
//! round the wrist, two spread to strike, two round the stalagmite that carries the print, one lifted behind, three
//! down to the cave floor.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::figure::bone;
use crate::kits::limbs::limb;
use crate::kits::place::Disc;
use crate::kits::tentacle::Tentacle;
use crate::kits::undead::{spline, taper};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, smax, smin, sub, Cone, Cuboid, Displace, Ellipsoid, Field, Func, Op, Prim, Ring, Sphere, Tube};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 25.0;
const SEED: u64 = 1135;
/// How far the halfling's toes are off the floor, about.
const LIFT: f64 = 0.9;

fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The brain's own frame: x to its left, -y to the beak, z up.
#[derive(Clone, Copy)]
struct Brain {
    c: V3,
    r: M3,
}

/// Distance to an ellipsoid at the origin.
fn ell(q: V3, r: V3) -> f64 {
    Ellipsoid(V3::default(), r, M3::ID).at(q)
}

impl Brain {
    fn p(&self, x: f64, y: f64, z: f64) -> V3 {
        self.c + self.r * v(x, y, z)
    }
    fn dir(&self, x: f64, y: f64, z: f64) -> V3 {
        self.r * v(x, y, z)
    }

    /// Two hemispheres with a frontal and a temporal lobe each, covered in winding folds. The furrows are the zero lines
    /// of a sum of plane waves of one wavelength: they wander at an even spacing.
    fn prim(self, cfg: &Cfg) -> impl Prim + 'static {
        let mut rng = Rng::new(SEED + 7);
        let wave = cfg.pick(2.75, 4.0);
        let waves: Vec<(V3, f64)> = (0..26)
            .map(|_| (v(rng.normal(0.0, 1.0), rng.normal(0.0, 1.0), rng.normal(0.0, 1.0)).unit() * (TAU / wave), rng.uniform(0.0, TAU)))
            .collect();
        let deep = cfg.pick(0.86, 0.7);
        let at = move |p: V3| {
            let q = self.r.inv(p - self.c);
            let x = q[0].abs();
            let m = v(x, q[1], q[2]);
            let upper = smin(ell(m - v(2.6, 0.9, 0.5), v(3.9, 6.0, 4.7)), ell(m - v(2.3, -2.9, 0.1), v(3.2, 4.0, 3.9)), 0.8);
            let temple = ell(m - v(3.7, -0.6, -2.5), v(2.6, 4.6, 2.2));
            let lobes = smin(upper, temple, 0.15);
            let core = ell(q - v(0.0, 0.3, -0.4), v(3.6, 6.1, 4.1));
            let d = smin(lobes, core, 0.4);
            if d.abs() > 1.8 {
                return d;
            }
            let (mut w, mut g) = (0.0, V3::default());
            for (k, ph) in &waves {
                let (s, c) = (k.dot(p) + ph).sin_cos();
                w += c;
                g = g - *k * s;
            }
            // phase of the wave: 0 in a furrow, 1 on the crest of a fold, whose section is round
            let crest = w.abs().atan2(g.len() * wave / TAU + 0.3) / (PI / 2.0);
            let furrow = deep * (1.0 - (1.0 - (1.0 - crest).powi(2)).sqrt());
            // the long fissure and the one over the temporal lobe
            let long = (1.0 - x / 0.62).max(0.0) * 1.1 * smooth(-2.5, 0.0, q[2]);
            let side = (1.0 - (upper - temple).abs() / 0.55).max(0.0) * 0.7 * smooth(3.0, 4.2, x);
            d * 0.85 + smax(furrow, long.max(side), 0.3) - 0.45
        };
        let e = V3::splat(8.6);
        Func(at, self.c - e, self.c + e)
    }
}

/// Beak half: a horn along `line`, narrowed across `side`, with a keel along its back and growth lines (resin).
fn horn(line: &[V3], r0: f64, r1: f64, side: V3, back: V3, cfg: &Cfg) -> impl Prim + 'static {
    let pts = spline(line, 9);
    let rs: Vec<f64> = linspace(0.0, 1.0, pts.len()).map(|t| r1 + (r0 - r1) * (1.0 - t.powf(1.35))).collect();
    let tube = Tube::new(&pts, &rs, true);
    let (lo, hi) = tube.bbox();
    let (o, narrow) = (line[0], 0.84);
    let lines = cfg.pick(0.035, 0.0);
    let at = move |p: V3| {
        let t = (p - o).dot(side);
        let q = p + side * (t * (1.0 / narrow - 1.0));
        let d = tube.at(q) * narrow;
        let along = (p - o).dot(back.cross(side));
        d + lines * (TAU * along / 0.7).sin() * smooth(0.25, 0.6, t.abs()) * (1.0 - smooth(2.5, 6.0, along.abs()))
    };
    Func(at, lo - V3::splat(0.2), hi + V3::splat(0.2))
}

fn beak(o: &mut Vec<Op>, b: &Brain, cfg: &Cfg) {
    let side = b.dir(1.0, 0.0, 0.0);
    for k in 0..4 {
        // folds of skin round its root, each smaller than the one behind
        let k = f64::from(k);
        o.push(add(Ring(b.p(0.0, -5.3 - 0.6 * k, -1.2), b.dir(0.0, -1.0, -0.08).unit(), 2.75 - 0.22 * k, 0.55), 0.2));
    }
    o.push(add(Sphere(b.p(0.0, -5.2, -1.2), 2.7), 0.3));
    o.push(sub(Ellipsoid(b.p(0.0, -7.8, -1.9), v(1.45, 2.4, 1.3), b.r * rot(18.0, 0.0, 0.0)), 0.15));
    let up = [b.p(0.0, -5.2, 0.2), b.p(0.0, -8.3, 1.3), b.p(0.0, -11.0, 0.5), b.p(0.0, -12.3, -1.9), b.p(0.0, -12.0, -4.6)];
    let lo = [b.p(0.0, -5.2, -2.6), b.p(0.0, -7.2, -4.0), b.p(0.0, -8.8, -5.2), b.p(0.0, -9.9, -5.5)];
    o.push(add(horn(&up, 2.2, cfg.pick(0.26, 0.45), side, b.dir(0.0, 0.0, 1.0), cfg), 0.1));
    o.push(add(horn(&lo, 1.6, cfg.pick(0.3, 0.45), side, b.dir(0.0, 0.0, -1.0), cfg), 0.1));
    // the roof of the mouth, hollow behind the hook; the trough of the lower half
    o.push(sub(taper(&[b.p(0.0, -7.0, -0.9), b.p(0.0, -9.4, -0.9), b.p(0.0, -10.8, -1.7)], cfg.pick(0.75, 0.5), cfg.pick(0.35, 0.25)), 0.15));
    o.push(sub(taper(&[b.p(0.0, -6.8, -2.6), b.p(0.0, -8.6, -4.1)], cfg.pick(0.6, 0.45), cfg.pick(0.3, 0.2)), 0.15));
    let tongue = spline(&[b.p(0.0, -5.8, -2.2), b.p(0.0, -7.6, -2.3), b.p(0.0, -9.2, -3.1), b.p(0.0, -10.2, -3.0)], 6);
    o.push(add(taper(&tongue, 0.66, cfg.r_feature(0.3)), 0.1));
    for s in [-1.0, 1.0] {
        o.push(sub(Ellipsoid(b.p(s * 1.25, -8.3, 1.75), v(0.42, 0.62, 0.32), b.r * rot(0.0, s * 35.0, 0.0)), 0.08)); // nostrils
    }
}

/// Barbs in two rows along the inner side of the last part of a tentacle, and a claw at its end.
fn barbs(o: &mut Vec<Op>, t: &Tentacle, reach: f64, cfg: &Cfg) {
    let (l, step) = (t.length(), cfg.pick(1.2, 1.6));
    let r = cfg.pick(0.43, 0.55);
    let mut s = l - reach;
    while s < l - 0.5 {
        let (q, w, n) = t.at_length(s);
        let a = t.radius(s);
        for e in [-1.0, 1.0] {
            let d = (n * 0.75 + w.cross(n) * e * 0.8 - w * 0.25).unit();
            o.push(add(Cone(q + d * (a * 0.5), q + d * (a + cfg.pick(0.65, 0.5)), r, cfg.pick(0.3, 0.5)), 0.08));
        }
        s += step;
    }
    let (q, w, n) = t.at_length(l - 0.01);
    let a = t.radius(l);
    o.push(add(Tube::new(&[q, q + w * 0.8, q + w * 1.4 + n * 0.5], &[a, cfg.pick(0.42, 0.55), cfg.pick(0.3, 0.5)], true), 0.08));
}

/// Slack hand from the palm at c along `f`, the fingers bent toward `palm` by `curl` at each joint.
fn slack_hand(cfg: &Cfg, c: V3, f: V3, palm: V3, curl: f64) -> Vec<Op> {
    let m = basis(f, palm); // columns: across, palm, along
    let [x, n, f] = m.0;
    let (r, k, gap) = (cfg.pick(0.32, 0.5), cfg.pick(4.0, 2.0), cfg.pick(0.43, 0.8));
    let mut o = vec![add(Ellipsoid(c, v(0.85, cfg.pick(0.42, 0.52), 0.8), m), 0.15)];
    for i in 0..k as usize {
        let u = i as f64 - (k - 1.0) / 2.0;
        let long = 1.0 - 0.1 * u.abs();
        let a = c + x * (u * gap) + f * 0.5;
        let b = a + (f + n * (0.3 * curl)) * (0.6 * long);
        let d = b + (f + n * (1.6 * curl)).unit() * (0.5 * long);
        o.push(add(Tube::new(&[a, b, d, d + (f + n * (3.0 * curl)).unit() * (0.35 * long)], &[r, r, r * 0.95, r * 0.9], true), 0.04));
    }
    let t = c - x * 0.65 + n * 0.1;
    o.push(add(Tube::new(&[t, t - x * 0.35 + f * 0.45 + n * 0.25, t - x * 0.35 + f * 0.95 + n * 0.45], &[0.36, r * 1.05, r], true), 0.1));
    o
}

/// The halfling, hanging by chest and wrist: head on the shoulder, mouth open, knees and toes slack.
/// Returns (body, late details). z counts from the base top `h`.
fn halfling(cfg: &Cfg, h: f64) -> (Vec<Op>, Vec<Op>) {
    let h = h + LIFT;
    let a = |x: f64, y: f64, z: f64| v(x, y, h + z);
    let mut o = vec![
        add(Ellipsoid(a(0.0, -5.9, 8.7), v(1.7, 1.2, 1.5), rot(0.0, 4.0, 0.0)), 0.0),
        add(Ellipsoid(a(0.15, -6.05, 6.9), v(1.65, 1.35, 1.5), M3::ID), 0.5),
        add(Ellipsoid(a(0.25, -5.9, 5.7), v(1.6, 1.3, 1.1), M3::ID), 0.4),
        add(Cone(a(-0.1, -5.8, 9.4), a(-0.25, -6.0, 10.6), 0.72, 0.66), 0.3),
    ];
    let mut late = Vec::new();
    // cloak: a sheet round the back, in folds that open toward the ragged hem
    let thick = cfg.pick(0.32, 0.52);
    let cloak = move |p: V3| {
        let z = p[2] - h;
        let (x, y) = (p[0] - 0.1, p[1] + 5.9);
        let t = x.atan2(y); // 0 at the back
        let open = smooth(10.2, 2.0, z);
        let r = 1.5 + 1.15 * open + 0.2 * open * (7.0 * t + 0.5 * z).cos();
        let hem = 2.5 + 0.35 * (5.0 * t).sin();
        let shell = (x.hypot(y * 1.1) - r).abs() * 0.8 - thick;
        smax(smax(shell, (t.abs() - 1.75) * r, 0.25), (hem - z).max(z - 10.1), 0.2)
    };
    o.push(add(Func(cloak, a(-3.2, -7.4, 1.9), a(3.4, -2.6, 10.6)), 0.12));
    o.push(add(Ring(a(-0.1, -5.9, 9.95), v(-0.1, -0.25, 1.0).unit(), 0.98, 0.42), 0.15)); // rolled hood
    o.push(add(Sphere(a(-0.15, -7.05, 9.6), 0.42), 0.05)); // brooch
    // legs in breeches, bare calves, hairy feet with the toes down
    for (s, hip, knee, ankle, toe) in [
        (-1.0, a(-0.65, -5.95, 5.4), a(-1.0, -7.2, 3.9), a(-1.15, -6.3, 2.05), v(-0.25, -0.75, -0.62)),
        (1.0, a(1.0, -5.95, 5.4), a(1.35, -6.7, 3.55), a(1.65, -6.25, 1.75), v(0.35, -0.65, -0.62)),
    ] {
        o.push(add(limb(&[hip, (hip + knee) / 2.0, knee], &[1.0, 0.95, 0.72], 6), 0.25));
        o.push(add(Ring(knee + (ankle - knee) * 0.22, (ankle - knee).unit(), 0.5, 0.26), 0.05)); // cuff
        o.push(add(limb(&[knee, knee + (ankle - knee) * 0.45 + v(0.0, 0.12, 0.0), ankle], &[0.55, 0.62, 0.46], 6), 0.1));
        let f = toe.unit();
        let m = basis(f, v(0.0, -1.0, 1.0)); // columns: side, up of the foot, forward
        o.push(add(Sphere(ankle - f * 0.2, 0.5), 0.15));
        o.push(add(Ellipsoid(ankle + f * 0.75, v(0.62, 0.42, 1.15), m), 0.2));
        for i in 0..cfg.pick(5.0, 3.0) as usize {
            let u = i as f64 / cfg.pick(4.0, 2.0) * 2.0 - 1.0;
            let big = if u * s < -0.9 { 0.3 } else { 0.22 };
            let q = ankle + f * (1.65 - 0.14 * u.abs()) + m.0[0] * (0.48 * u);
            o.push(add(Sphere(q, cfg.pick(big, 0.5)), 0.05));
        }
        if !cfg.fdm {
            for i in 0..5 {
                let u = f64::from(i) / 4.0 * 2.0 - 1.0;
                let q = ankle + f * (0.45 + 0.3 * f64::from(i % 2)) + m.0[0] * (0.35 * u) + m.0[1] * 0.38;
                late.push(add(Cone(q, q + f * 0.4 + m.0[1] * 0.08, 0.26, 0.2), 0.04)); // tufts on the instep
            }
        }
    }
    // tunic: belt and buckle, buttons
    let belt: Vec<V3> = (0..=28).map(|i| TAU * f64::from(i) / 28.0).map(|t| a(0.2 + 1.72 * t.sin(), -5.97 - 1.42 * t.cos(), 6.05)).collect();
    late.push(add(Tube::new(&belt, &[cfg.r_feature(0.3); 29], false), 0.05));
    late.push(add(Cuboid(a(0.2, -7.45, 6.05), v(0.5, 0.25, 0.42), 0.1, M3::ID), 0.03));
    late.push(sub(Cuboid(a(0.2, -7.75, 6.05), v(0.26, 0.2, 0.2), 0.05, M3::ID), 0.02));
    // purse on the belt
    late.push(add(Ellipsoid(a(-1.35, -7.1, 5.3), v(0.6, 0.5, 0.72), rot(0.0, 8.0, 0.0)), 0.08));
    late.push(add(Ring(a(-1.32, -7.1, 5.85), UP, 0.3, 0.17), 0.05));

    // right arm hangs; the left is pulled up by the wrist, the hand slack over the coil
    let (sh, el, wr) = (a(-1.65, -5.9, 9.4), a(-2.75, -6.2, 7.3), a(-3.1, -7.1, 5.4));
    o.push(add(limb(&[sh, (sh + el) / 2.0, el], &[0.85, 0.78, 0.62], 6), 0.25));
    o.push(add(limb(&[el, (el + wr) / 2.0, wr], &[0.62, 0.62, 0.4], 6), 0.12));
    o.push(add(Ring(wr + v(0.0, 0.1, 0.25), (wr - el).unit(), 0.4, 0.24), 0.05));
    o.extend(slack_hand(cfg, wr + v(-0.05, -0.15, -0.55), v(-0.05, -0.25, -1.0), v(1.0, 0.2, 0.0), 0.35));
    let (sh, el, wr) = (a(1.6, -5.9, 9.6), a(3.6, -6.4, 9.7), a(4.75, -7.2, 12.5));
    o.push(add(limb(&[sh, (sh + el) / 2.0, el], &[0.85, 0.8, 0.66], 6), 0.25));
    o.push(add(limb(&[el, (el + wr) / 2.0, wr], &[0.66, 0.6, 0.42], 6), 0.12));
    o.extend(slack_hand(cfg, wr + v(0.1, -0.3, 0.7), v(0.2, -0.8, 0.55), v(0.0, -0.55, -0.8), 0.75));

    // head: round, fallen on the shoulder; eyes rolled up under heavy lids, mouth slack
    let s = 0.82;
    let r = rot(-10.0, 0.0, 0.0) * rot(0.0, -20.0, 0.0) * rot(0.0, 0.0, -10.0);
    let c = a(-0.6, -6.2, 12.1);
    let p = |x: f64, y: f64, z: f64| c + r * v(x, y, z) * s;
    let e = |x: f64, y: f64, z: f64, q: V3| Ellipsoid(p(x, y, z), q * s, r);
    o.push(add(e(0.0, 0.3, 0.2, v(1.85, 2.1, 2.05)), 0.2));
    o.push(add(e(0.0, -0.75, -0.8, v(1.5, 1.3, 1.25)), 0.45));
    o.push(add(e(0.0, -1.45, -1.95, v(0.62, 0.5, 0.42)), 0.3)); // chin
    for x in [-1.0, 1.0] {
        o.push(add(e(x * 0.98, -1.45, -0.75, v(0.62, 0.55, 0.55)), 0.2)); // cheeks
        late.push(sub(e(x * 0.7, -1.95, 0.0, v(0.52, 0.45, 0.42)), 0.12));
        late.push(add(e(x * 0.7, -1.62, -0.02, v(0.46, 0.4, 0.42)), 0.03)); // eyeball
        late.push(add(taper(&[p(x * 0.28, -1.95, 0.2), p(x * 0.7, -2.1, 0.16), p(x * 1.15, -1.78, -0.12)], 0.17 * s, 0.17 * s), 0.05)); // lid
        late.push(add(taper(&[p(x * 0.35, -1.95, 1.02), p(x * 0.8, -1.92, 0.86), p(x * 1.3, -1.58, 0.45)], cfg.pick(0.32, 0.36) * s, cfg.pick(0.27, 0.32) * s), 0.08)); // brow
        // ear: a pointed leaf with a hollow
        let m = r * rot(0.0, 0.0, -x * 25.0) * rot(0.0, x * 14.0, 0.0);
        late.push(add(Ellipsoid(p(x * 1.95, 0.25, -0.1), v(cfg.pick(0.36, 0.6), 0.6, 0.95) * s, m), 0.1));
        late.push(add(Cone(p(x * 2.05, 0.4, 0.4), p(x * 2.45, 0.6, 1.25), 0.4 * s, cfg.r_feature(0.2 * s)), 0.1));
        late.push(sub(Ellipsoid(p(x * 2.25, 0.0, -0.05), v(0.2, 0.3, 0.55) * s, m), 0.06));
    }
    late.push(add(Cone(p(0.0, -1.95, 0.25), p(0.0, -2.3, -0.4), 0.2 * s, 0.32 * s), 0.12));
    late.push(add(e(0.0, -2.3, -0.5, v(0.46, 0.36, 0.33)), 0.08)); // nose
    late.push(add(e(0.0, -1.8, -1.42, v(0.7, 0.42, 0.68)), 0.12)); // lips round the open mouth
    late.push(sub(e(0.0, -2.25, -1.42, v(0.42, 0.75, 0.42)), 0.05));
    // curls: a cap of small coils that leaves the face and the ears free
    let n = cfg.pick(46.0, 26.0) as usize;
    for i in 0..n {
        let z = 1.0 - 1.45 * (i as f64 + 0.5) / n as f64;
        let t = i as f64 * 2.399963;
        let q = v(t.cos() * (1.0 - z * z).sqrt(), t.sin() * (1.0 - z * z).sqrt(), z);
        if (q[1] < -0.55 && q[2] < 0.62) || (q[0].abs() > 0.8 && q[2] < 0.25 && q[1] < 0.45) {
            continue;
        }
        let at = p(1.85 * q[0], 0.35 + 2.2 * q[1], 0.25 + 2.15 * q[2]);
        let g = r * q;
        late.push(add(Ellipsoid(at, v(0.5, 0.5, 0.42) * (s * cfg.pick(1.0, 1.3)), basis(g, UP)), 0.05));
    }
    (o, late)
}

/// Rock that has grown from the floor: stacked skirts with flutes from a to b.
fn stalagmite(a: V3, b: V3, r0: f64, r1: f64, step: f64, seed: u64) -> impl Prim + 'static {
    let nz = Noise3::new(2.2, seed);
    let ax = b - a;
    let at = move |p: V3| {
        let t = ((p[2] - a[2]) / ax[2]).clamp(0.0, 1.0);
        let c = a + ax * t;
        let (x, y) = (p[0] - c[0], p[1] - c[1]);
        let n = nz.at(p);
        let w = (p[2] - a[2] + 1.1 * n + 0.3 * (3.0 * y.atan2(x) + 1.0).sin()) / step;
        let w = w - w.floor();
        let r = r1 + (r0 - r1) * (1.0 - t).powf(1.7);
        let skirt = 0.2 * r.min(1.6) * (1.0 - w).powi(2) * smooth(0.0, 0.35, w);
        let flute = 0.04 * r * (7.0 * y.atan2(x) + 4.0 * n).sin();
        smax((x.hypot(y) - r - skirt - flute - 0.3 * n) * 0.75, p[2] - b[2], 0.6 * r1)
    };
    let e = v(1.4 * r0 + 0.3, 1.4 * r0 + 0.3, 0.0);
    Func(at, a.min(b) - e, a.max(b) + e)
}

fn skull(o: &mut Vec<Op>, c: V3, r: M3, s: f64, cfg: &Cfg) {
    let p = |x: f64, y: f64, z: f64| c + r * v(x, y, z) * s;
    let e = |x: f64, y: f64, z: f64, q: V3| Ellipsoid(p(x, y, z), q * s, r);
    o.push(add(e(0.0, 0.3, 0.2, v(1.4, 1.7, 1.35)), 0.05));
    o.push(add(e(0.0, -0.95, -0.75, v(0.95, 0.75, 0.75)), 0.25));
    for x in [-1.0, 1.0] {
        o.push(add(Cone(p(x * 0.95, -0.95, -0.45), p(x * 1.25, 0.1, -0.5), 0.3 * s, 0.25 * s), 0.1));
        o.push(sub(e(x * 0.55, -1.5, 0.05, v(0.42, 0.55, 0.4)), 0.06));
    }
    o.push(sub(e(0.0, -1.7, -0.6, v(0.2, 0.4, 0.3)), 0.05));
    if !cfg.fdm {
        for i in 0..5 {
            let x = (f64::from(i) - 2.0) * 0.28;
            o.push(add(Cone(p(x, -1.5 + 0.25 * x * x, -1.1), p(x, -1.5 + 0.25 * x * x, -1.55), 0.15 * s, 0.14 * s), 0.02));
        }
    }
}

/// Cave floor: the stalagmites, the halfling's torch still burning, their lost short sword, an older meal.
fn floor(cfg: &Cfg, h: f64) -> Vec<Op> {
    let a = |x: f64, y: f64, z: f64| v(x, y, h + z);
    let mut o = vec![
        add(stalagmite(a(0.8, 5.0, -0.3), a(0.5, 4.3, 12.6), 3.1, 1.1, 2.3, SEED), 0.0),
        add(stalagmite(a(4.6, 7.4, -0.3), a(4.9, 7.6, 4.6), 1.9, 0.5, 1.15, SEED + 1), 0.4),
        add(stalagmite(a(-2.6, 8.4, -0.3), a(-2.8, 8.6, 3.0), 1.6, 0.5, 0.95, SEED + 2), 0.4),
    ];
    // torch: haft, bound head, tongues of flame
    let (q0, q1) = (a(-1.2, -10.3, 0.6), a(-6.3, -8.3, 0.95));
    let d = (q1 - q0).unit();
    o.push(add(Cone(q0, q1, 0.46, 0.55), 0.08));
    o.push(add(Disc::new(q1 - d * 0.9, q1 + d * 0.7, 0.78, 0.95), 0.05));
    for t in [-0.65, -0.05, 0.5] {
        o.push(add(Ring(q1 + d * t, d, 0.82, cfg.r_feature(0.2)), 0.04));
    }
    for (x, y, z, r, ln, lean) in [(-6.9, -8.1, 1.2, 0.95, 3.6, 0.5), (-7.8, -7.3, 0.7, 0.75, 2.5, -0.3), (-6.2, -8.9, 0.9, 0.6, 1.9, 0.6)] {
        let q = a(x, y, z);
        let line = spline(&[q, q + v(-0.35, 0.1, 0.3 * ln), q + v(0.25 * lean - 0.2, 0.1, 0.65 * ln), q + v(lean, 0.0, ln)], 7);
        let n = line.len() as f64 - 1.0;
        let rs: Vec<f64> = (0..line.len()).map(|i| i as f64 / n).map(|t| r * (1.0 - t).powf(0.8) * (1.0 + 0.9 * t) + cfg.tip(0.14) * t).collect();
        o.push(add(Tube::new(&line, &rs, true), 0.25));
    }
    // short sword
    let (g, tip) = (a(3.3, -10.2, 0.75), a(8.3, -7.0, 0.55));
    let d = (tip - g).unit();
    o.push(add(Cone(g, g + d * 1.3, 0.42, 0.4), 0.03));
    o.push(add(Sphere(g - d * 0.2, 0.6), 0.04));
    o.push(add(Cuboid(g + d * 1.5, v(0.28, 1.2, 0.36), 0.12, M3([d, UP.cross(d).unit(), UP])), 0.04));
    let blade = move |p: V3| {
        let q = v((p - g).dot(d), (p - g).dot(UP.cross(d).unit()), p[2] - g[2] + (p - g).dot(d) * 0.035);
        let w = 0.72 * (1.0 - smooth(4.3, 6.0, q[0]));
        let edge = q[1].abs() - w;
        smax(((edge * 0.45 + q[2] - 0.1) * 0.9).max(edge), (q[0] - 6.0).max(1.3 - q[0]), 0.05)
    };
    o.push(add(Func(blade, g - V3::splat(1.0) + d, g + d * 6.0 + V3::splat(1.0)), 0.02));
    // an older meal
    skull(&mut o, a(-7.0, 5.6, 1.25), rot(-8.0, 10.0, 205.0), 0.95, cfg);
    bone(cfg, &mut o, a(6.6, 3.9, 0.55), a(8.6, 1.6, 0.55), cfg.pick(0.42, 0.55));
    bone(cfg, &mut o, a(-8.9, 2.8, 0.5), a(-9.0, 5.8, 0.5), cfg.pick(0.42, 0.55));
    let nz = std::sync::Arc::new(Noise3::new(1.1, SEED + 5));
    for (x, y, r) in [(9.6, -3.6, 1.0), (-9.9, -4.4, 0.95), (-9.4, 1.0, 0.7), (1.4, 10.2, 0.85), (7.7, 6.8, 0.8), (1.6, -10.6, 0.5), (4.2, -3.6, 0.9), (-3.6, -3.0, 0.8)] {
        let nz = nz.clone();
        o.push(add(Displace(Ellipsoid(a(x, y, 0.0), v(r, 0.8 * r, 0.75 * r), rot(0.0, 0.0, 50.0 * x)), move |p: V3| 0.3 * nz.at(p), 0.3), 0.15));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, r_top) = base_dims(DIAM);
    let a = |x: f64, y: f64, z: f64| v(x, y, h + z);
    let b = Brain { c: a(0.3, 2.7, 23.3), r: rot(0.0, 0.0, 4.0) * rot(19.0, 0.0, 0.0) * rot(0.0, 5.0, 0.0) };

    let mut o = floor(cfg, h);
    let (body, mut late) = halfling(cfg, h);
    // ---- tentacles
    let (ra, rb) = (cfg.pick(1.05, 1.05), cfg.pick(0.5, 0.62));
    let fold = (cfg.pick(0.11, 0.0), 0.62);
    let root = |deg: f64| {
        let (y, x) = f64::to_radians(deg).sin_cos();
        b.p(3.3 * x, 0.5 + 3.5 * y, -4.2)
    };
    let low = |deg: f64| root(deg) + b.dir(0.0, 0.0, -1.0) * 1.6;
    let mut arms = Vec::new();
    let mut arm = |deg: f64, pts: &[V3], inner: V3, spiny: f64, r: (f64, f64)| {
        let mut p = vec![root(deg), low(deg)];
        p.extend(pts);
        let t = Tentacle::new(&p, r.0, r.1, inner, fold);
        if spiny > 0.0 {
            barbs(&mut late, &t, spiny, cfg);
        }
        arms.push(add(t, 0.12));
    };
    // round the chest and the hanging arm, from behind, twice
    let coil = |t0: f64, turns: f64, n: usize, z0: f64, z1: f64| -> Vec<V3> {
        linspace(0.0, 1.0, n)
            .map(|u| {
                let t = t0 + TAU * turns * u;
                a(-0.35 + 3.0 * t.sin(), -5.75 - 2.2 * t.cos(), LIFT + z0 + (z1 - z0) * u)
            })
            .collect()
    };
    let mut pts = vec![a(2.4, -1.6, 14.2), a(2.9, -2.4, 11.9)];
    pts.extend(coil(0.72 * PI, 1.62, 15, 8.9, 6.9));
    arm(-60.0, &pts, a(0.0, -5.9, 8.0), 0.0, (ra, rb + 0.08));
    // up to the wrist and round it
    let w = a(4.35, -7.0, 11.35 + LIFT);
    let wd = v(0.4, -0.3, 0.87).unit();
    let m = basis(wd, UP);
    let mut pts = vec![a(6.4, -2.2, 14.9), a(7.4, -4.6, 13.4)];
    pts.extend(linspace(0.0, 1.0, 12).map(|u| {
        let t = -0.6 + TAU * 1.5 * u;
        w + wd * (0.45 - 1.55 * u) + (m.0[0] * t.cos() + m.0[1] * t.sin()) * (0.5 + rb)
    }));
    arm(-22.0, &pts, w, 0.0, (ra, rb));
    // spread to strike: right of the prey, and high on the left
    arm(-125.0, &[a(-4.6, -4.2, 13.6), a(-7.3, -6.2, 11.4), a(-8.4, -7.2, 13.0), a(-8.4, -7.6, 16.0), a(-7.2, -8.2, 18.0)], a(-5.0, -8.0, 13.0), 4.6, (ra, rb + 0.05));
    arm(5.0, &[a(6.6, 1.2, 14.0), a(9.2, 0.0, 14.6), a(10.6, -2.0, 17.2), a(10.0, -3.8, 20.0), a(8.6, -4.9, 21.6)], a(6.0, -4.0, 17.0), 4.6, (ra, rb + 0.05));
    // two down the stalagmite
    for (deg, turn, end) in [(70.0f64, 1.0, 1.6), (110.0, -1.0, 3.6)] {
        let axis = |z: f64| a(0.8 - 0.3 * z / 12.6, 5.0 - 0.7 * z / 12.6, z);
        let n = 13;
        let pts: Vec<V3> = linspace(0.0, 1.0, n)
            .map(|u| {
                let z = 13.6 + (end - 13.6) * u;
                let k = 1.1 + 2.0 * (1.0 - (z / 12.9).min(1.0)).powf(1.7) + cfg.pick(0.5, 0.4) - 0.5 * smooth(12.0, 13.6, z);
                let t = deg.to_radians() + turn * TAU * 1.15 * u;
                axis(z) + v(t.cos(), t.sin(), 0.0) * k
            })
            .collect();
        arm(deg, &pts, axis(6.0), 0.0, (ra, rb));
    }
    // four to the floor
    let c = a(0.0, 0.0, 8.0);
    arm(30.0, &[a(6.4, 4.2, 12.0), a(8.4, 3.4, 6.0), a(8.2, 0.4, 1.8), a(8.0, -2.8, 0.75), a(6.2, -4.9, 0.75), a(4.6, -4.9, 1.3)], c, 3.4, (ra, rb));
    arm(180.0, &[a(-5.0, 2.2, 13.0), a(-7.6, 1.8, 8.0), a(-7.8, 0.2, 2.8), a(-7.6, -2.0, 0.8), a(-6.4, -4.4, 0.75), a(-4.7, -4.8, 1.3)], c, 3.4, (ra, rb));
    arm(145.0, &[a(-4.4, 6.6, 12.5), a(-6.3, 8.2, 7.0), a(-5.2, 8.8, 2.4), a(-5.6, 8.4, 0.8), a(-4.2, 9.6, 0.75), a(-1.8, 10.4, 0.9)], c, 3.0, (ra, rb));
    arm(48.0, &[a(4.8, 7.2, 12.5), a(6.4, 9.2, 8.6), a(8.0, 8.6, 7.0), a(8.9, 7.0, 7.6), a(8.7, 6.0, 9.2)], a(7.0, 7.0, 9.0), 3.0, (ra, rb));

    o.extend(body);
    o.extend(arms);
    // ---- the brain on its disc, the cerebellum behind
    o.push(add(Ellipsoid(b.p(0.0, 0.5, -4.0), v(4.7, 5.1, 1.5), b.r), 0.7));
    o.push(add(b.prim(cfg), 0.25));
    let ridges = cfg.pick(0.15, 0.17);
    let pitch = cfg.pick(0.62, 1.15);
    for s in [-1.0, 1.0] {
        let lobe = Ellipsoid(b.p(s * 1.7, 5.6, -3.0), v(2.2, 2.2, 1.9), b.r);
        let f = move |p: V3| {
            let q = b.r.inv(p - b.c);
            ridges * (1.0 - 2.0 * (PI * (q[2] - 0.25 * q[1] + 0.05 * q[0] * q[0]) / pitch).sin().abs().sqrt())
        };
        o.push(add(Displace(lobe, f, 0.2), 0.1));
    }
    beak(&mut o, &b, cfg);
    o.extend(late);

    let mut f = Field::from_ops(&o, cfg.vox(0.134), 0.6);
    f.map(|p, d| {
        let low = if p[2] < h + 0.45 { p[0].hypot(p[1]) - (r_top - 0.2) } else { f64::NEG_INFINITY };
        d.max(h - 0.6 - p[2]).max(low)
    });
    f.fill_voids();
    let crown = f.surface_point(b.p(2.5, 0.5, 0.0), UP, 9.0).map_or(0.0, |p| p[2] - h);
    let solid = textured_base(DIAM, Style::Rocky, SEED, cfg)?.union(&f.to_solid()?);
    let mut parts = solid.decompose();
    if parts.len() > 1 {
        parts.retain(|p| p.volume() > 1.0);
    }
    Ok(Built { pieces: vec![("", Manifold::batch_union(&parts))], info: vec![("height", crown)] })
}

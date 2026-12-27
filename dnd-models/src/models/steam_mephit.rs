//! Steam Mephit, Small, 25 mm base: it boils over out of a cook's cauldron, one foot on the rim, the lid for a shield
//! and the ladle for a mace, and whistles steam out of both ears. The lobster that was meant for the pot gets away past
//! the hat the cook lost.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{basis, linspace, rot, smoothstep, v, M3, UP, V3};
use crate::kits::limbs::{limb, FlatCone};
use crate::kits::membrane::Sheet;
use crate::kits::undead::{even, spline, taper};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, smax, smin, sub, Cone, Ellipsoid, Field, Func, Op, Ring, RoundCone, Sphere, Tube};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 25.0;
const SEED: u64 = 1995;

/// Axis of the cauldron; its belly (radius, middle, half height), rim (radius, height) and water level over the base.
const POT: (f64, f64) = (0.0, 0.9);
const BELLY: (f64, f64, f64) = (5.3, 5.0, 3.9);
const RIM: (f64, f64) = (4.5, 8.75);
const WATER: f64 = 8.35;

/// Radius of the belly at height z over the base.
fn belly(z: f64) -> f64 {
    BELLY.0 * (1.0 - ((z - BELLY.1) / BELLY.2).powi(2)).max(0.0).sqrt()
}

/// Point at angle a, distance r from the cauldron's axis and height z over the base (h).
fn round(h: f64, a: f64, r: f64, z: f64) -> V3 {
    v(POT.0 + r * a.cos(), POT.1 + r * a.sin(), h + z)
}

// ---------------------------------------------------------------- cauldron and fire

/// The iron pot: hammered belly, riveted band, thick rim, two ring handles, three feet. It is full to the brim.
fn cauldron(o: &mut Vec<Op>, h: f64, cfg: &Cfg) {
    let nz = Noise3::new(0.9, SEED + 1);
    let (dent, band) = (cfg.pick(0.14, 0.08), cfg.pick(0.24, 0.3));
    let shell = move |p: V3| {
        let (x, y, z) = (p[0] - POT.0, p[1] - POT.1, p[2] - h);
        let r = x.hypot(y);
        let e = v(r / BELLY.0, (z - BELLY.1) / BELLY.2, 0.0);
        let k = e.len();
        let egg = k * (k - 1.0) / v(e[0] / BELLY.0, e[1] / BELLY.2, 0.0).len().max(1e-6);
        let neck = (r - 4.15).max(z - RIM.1).max(5.0 - z);
        let hoop = (r - belly(6.75) - band).max((z - 6.75).abs() - 0.42);
        smin(smin(egg, neck, 0.5) + dent * nz.at(p), hoop, 0.08) * 0.85
    };
    let c = v(POT.0, POT.1, h);
    o.push(add(Func(shell, c + v(-5.7, -5.7, 0.8), c + v(5.7, 5.7, 9.0)), 0.0));
    o.push(add(Ring(c + UP * RIM.1, UP, RIM.0, 0.52), 0.1));
    for i in 0..12 {
        let a = TAU / 12.0 * (f64::from(i) + 0.5);
        o.push(add(Sphere(round(h, a, belly(6.75) + band, 6.75), cfg.pick(0.27, 0.34)), 0.03));
    }
    for s in [-1.0, 1.0] {
        let lug = c + v(s * 5.25, 0.0, 7.0);
        o.push(add(Ellipsoid(lug, v(0.62, 0.75, 0.62), M3::ID), 0.12));
        o.push(add(Ring(c + v(s * 5.55, 0.0, 5.7), v(1.0, 0.0, 0.0), 1.25, cfg.pick(0.36, 0.5)), 0.05));
    }
    for a in [0.75, 2.4, 4.71] {
        o.push(add(Tube::new(&[round(h, a, 3.0, 2.2), round(h, a, 4.1, 1.0), round(h, a, 4.4, -0.2)], &[0.95, 0.75, 0.85], true), 0.25));
    }
}

/// Boiling water: a flat surface under the rim, bubbles, and foam that runs over and down the side.
fn water(o: &mut Vec<Op>, h: f64, cfg: &Cfg) {
    let mut g = Rng::new(SEED + 2);
    let top = move |p: V3| {
        let r = (p[0] - POT.0).hypot(p[1] - POT.1);
        smax(r - 4.02, h + WATER + 0.08 * (2.3 * r + 1.2).sin() - p[2], 0.1)
    };
    let c = v(POT.0, POT.1, h + WATER);
    o.push(sub(Func(top, c - v(4.1, 4.1, 0.2), c + v(4.1, 4.1, 1.2)), 0.0));
    for _ in 0..cfg.choose(46, 24) {
        let (a, r) = (g.uniform(0.0, TAU), g.uniform(1.6, 3.9));
        o.push(add(Sphere(round(h, a, r, WATER), g.uniform(cfg.pick(0.26, 0.4), 0.6)), 0.03));
    }
    for (a, low, w) in [(-0.8, 4.6, 0.62), (-2.45, 5.6, 0.5), (0.62, 5.2, 0.55), (2.5, 4.4, 0.6)] {
        let out = |z: f64| belly(z).max(if z > 7.0 { 4.2 } else { 0.0 }) + 0.14;
        let mut run = vec![round(h, a, 3.6, WATER + 0.2), round(h, a, RIM.0, RIM.1 + 0.42), round(h, a, RIM.0 + 0.5, RIM.1 - 0.1)];
        run.extend(linspace(7.6, low, 5).map(|z| round(h, a + 0.05 * (3.0 * z).sin(), out(z), z)));
        let line = spline(&run, 4);
        let n = line.len() - 1;
        let rs: Vec<f64> = (0..=n).map(|i| w * (1.0 - 0.45 * i as f64 / n as f64)).collect();
        o.push(add(Tube::new(&line, &rs, true), 0.18));
        o.push(add(Sphere(line[n], w * 0.85), 0.12)); // the drop at its end
        for i in (2..n).step_by(cfg.choose(2, 4)) {
            let side = v(-a.sin(), a.cos(), 0.0) * (w * g.uniform(-0.9, 0.9));
            o.push(add(Sphere(line[i] + side, g.uniform(cfg.pick(0.24, 0.36), 0.44)), 0.03));
        }
    }
}

/// A split log with bark and a ringed end.
fn log(o: &mut Vec<Op>, a: V3, b: V3, r: f64, cfg: &Cfg) {
    let (m, len) = (basis(b - a, UP), (b - a).len());
    let nz = Noise3::new(1.1, SEED + 3);
    let bark = cfg.pick(0.09, 0.07);
    let at = move |p: V3| {
        let q = m.inv(p - a);
        let (rad, t) = (q[0].hypot(q[1]), q[1].atan2(q[0]));
        let rough = bark * (7.0 * t + 3.0 * nz.at(v(q[0], q[1], q[2] * 0.4))).sin();
        let rings = 0.045 * (rad * TAU / 0.42).cos() * smoothstep(r, r - 0.25, rad);
        smax(rad - r + rough, (q[2] - len / 2.0).abs() - len / 2.0 + rings, 0.12) * 0.75
    };
    let e = V3::splat(r + 0.3);
    o.push(add(Func(at, a.min(b) - e, a.max(b) + e), 0.05));
}

/// Logs under the pot, flames that lick up its sides, embers.
fn fire(o: &mut Vec<Op>, h: f64, cfg: &Cfg) {
    o.push(add(Ellipsoid(v(POT.0, POT.1, h), v(5.9, 5.9, 1.7), M3::ID), 0.3)); // ash
    let mut g = Rng::new(SEED + 4);
    for (a, far) in [(-0.25, 9.3), (0.95, 9.0), (2.0, 8.6), (3.15, 8.9), (4.05, 8.6)] {
        log(o, round(h, a, 1.5, 1.35), round(h, a + 0.06, far, 0.62), 0.95, cfg);
    }
    let n = 15;
    for i in 0..n {
        let a = TAU / f64::from(n) * f64::from(i) + g.uniform(-0.06, 0.06);
        let tall = if i % 2 == 0 { g.uniform(4.6, 5.9) } else { g.uniform(3.0, 3.9) };
        let sway = if i % 3 == 0 { -0.8 } else { 0.8 };
        let tip = cfg.pick(0.37, 0.62);
        // a tongue bent over the belly: broad below its middle, drawn out to a point, with a ridge along it
        let tongue = move |p: V3| {
            let (x, y, z) = (p[0] - POT.0, p[1] - POT.1, p[2] - h + 0.4);
            let t = (z / tall).clamp(0.0, 1.0);
            let r = x.hypot(y);
            let turn = (y.atan2(x) - a + PI).rem_euclid(TAU) - PI;
            let s = turn * r - sway * (t * (TAU * t + 0.4).sin());
            let q = r - belly((z - 0.4).max(3.9)) - 0.3 - 0.4 * t * t;
            let wide = tip + 1.2 * (1.0 - t).powf(1.1) * (0.45 + 0.75 * (PI * (1.6 * t).min(1.0)).sin());
            let deep = tip + (0.85 - tip) * (1.0 - t) - 0.16 * (1.0 - t) * (s / wide * 4.0).sin().abs();
            let over = (z - tall).max(0.0);
            ((v(s / wide, q / deep, over / tip).len() - 1.0) * wide.min(deep)) * 0.7
        };
        let (lo, hi) = (round(h, a, 5.2, -0.4), round(h, a, 5.2, tall));
        o.push(add(Func(tongue, lo.min(hi) - v(2.4, 2.4, 0.2), lo.max(hi) + v(2.4, 2.4, 0.4)), 0.08));
    }
    for _ in 0..22 {
        let (a, r) = (g.uniform(0.0, TAU), g.uniform(5.4, 7.4));
        let s = g.uniform(0.35, 0.7);
        o.push(add(Ellipsoid(round(h, a, r, 0.2), v(s * 1.3, s, s * 0.9), rot(0.0, 20.0, a.to_degrees() * 3.0)), 0.04));
    }
}

// ---------------------------------------------------------------- steam

/// Rolling steam along a line: heads of cloud on a core, small ones on the large ones, with sharp creases between.
fn billow(o: &mut Vec<Op>, line: &[V3], r: impl Fn(f64) -> f64, seed: u64, cfg: &Cfg) {
    let mut g = Rng::new(seed);
    let n = line.len();
    let at = |i: usize| i as f64 / (n - 1) as f64;
    let core: Vec<f64> = (0..n).map(|i| r(at(i)) * 0.86).collect();
    o.push(add(Tube::new(line, &core, true), 0.05));
    let (mut turn, mut gone, mut last) = (0.0, 1e9, line[0]);
    for (i, &c) in line.iter().enumerate() {
        gone += (c - last).len();
        last = c;
        let big = r(at(i));
        if gone < 0.6 * big {
            continue;
        }
        gone = 0.0;
        let d = (line[(i + 1).min(n - 1)] - line[i.saturating_sub(1)]).unit();
        let m = basis(d, v(0.3, 1.0, 0.1));
        turn += 0.95; // heads of one row stand between those of the last
        for k in 0..3 {
            let a = turn + TAU / 3.0 * f64::from(k) + g.uniform(-0.3, 0.3);
            let out = m.0[0] * a.cos() + m.0[1] * a.sin();
            let s = big * g.uniform(0.5, 0.74);
            let q = c + out * (big * 0.52);
            o.push(add(Sphere(q, s), 0.12));
            for _ in 0..cfg.choose(4, 2) {
                let e = (out * 1.1 + d * 0.25 + g.normal3(0.0, 0.62)).unit();
                o.push(add(Sphere(q + e * (s * 0.66), (s * g.uniform(0.45, 0.7)).max(cfg.pick(0.3, 0.5))), 0.1));
            }
        }
    }
}

/// A wisp that ends in a curl about the axis n.
fn curl(o: &mut Vec<Op>, start: &[V3], n: V3, r: (f64, f64), size: f64, turns: f64) {
    let m = start.len();
    let d = (start[m - 1] - start[m - 2]).unit();
    let side = n.perp(d).cross(d);
    let c = start[m - 1] + side * size;
    let mut pts = spline(start, 8);
    pts.extend(linspace(0.05, 1.0, 26).map(|t| {
        let (a, s) = (TAU * turns * t, size * (1.0 - 0.62 * t));
        c + d * (s * a.sin()) - side * (s * a.cos())
    }));
    o.push(add(taper(&pts, r.0, r.1), 0.12));
}

// ---------------------------------------------------------------- the mephit

/// Arm or leg of two bones with a swelling muscle on each and a bony joint.
fn bones(o: &mut Vec<Op>, a: V3, b: V3, c: V3, r: [f64; 4], cfg: &Cfg) {
    let bend = ((b - a).unit() + (b - c).unit()).unit(); // the way the joint points
    let r = r.map(|r| r.max(cfg.pick(0.44, 0.52)));
    o.push(add(limb(&[a, a.lerp(b, 0.4) - bend * 0.12, b], &[r[0], r[1], r[2] * 0.88], 6), 0.3));
    o.push(add(limb(&[b, b.lerp(c, 0.35) - bend * 0.1, c], &[r[2] * 0.88, r[2] * 1.15, r[3]], 6), 0.12));
    o.push(add(Ellipsoid(b + bend * 0.2, v(0.75, 0.75, 0.85) * r[2], M3::ID), 0.12));
    let s = (c - b).cross(bend).unit();
    for q in [-1.0, 1.0] {
        let cord = [a.lerp(b, 0.3) + s * (q * r[1] * 0.55), b + s * (q * r[2] * 0.62), b.lerp(c, 0.4) + s * (q * r[2] * 0.75)];
        o.push(add(taper(&cord, 0.3, 0.2), 0.16));
    }
}

/// Fist round a rod of radius r through c along `axis`; the arm comes from `wrist`.
fn fist(o: &mut Vec<Op>, c: V3, axis: V3, wrist: V3, r: f64, cfg: &Cfg) {
    let ax = axis.unit();
    let u = (wrist - c).perp(ax).unit();
    let w = ax.cross(u);
    let t = cfg.pick(0.37, 0.5);
    let rr = r + t * 0.72;
    let at = |s: f64, a: f64, k: f64| c + ax * s + (u * a.cos() + w * a.sin()) * (rr * k);
    o.push(add(Ellipsoid(c + u * (rr + 0.12), v(0.8, 0.55, 1.0), basis(ax, u)), 0.18));
    o.push(add(Cone(wrist, c + u * (rr + 0.1), t * 1.25, t * 1.6), 0.2));
    for i in [-1.0, 0.0, 1.0] {
        let s = 0.68 * i;
        let arc: Vec<V3> = linspace(0.35, 3.5, 9).map(|a| at(s, a, 1.0)).collect();
        o.push(add(Tube::new(&arc, &linspace(t * 1.12, t * 0.95, 9).collect::<Vec<_>>(), true), 0.05));
        o.push(add(Sphere(at(s, 1.35, 1.14), t * 1.14), 0.05)); // knuckle
        o.push(add(Tube::new(&[at(s, 3.45, 1.0), at(s, 4.0, 1.05), at(s, 4.5, 1.05)], &[t * 0.95, t * 0.85, cfg.pick(0.3, 0.5)], true), 0.02));
    }
    let thumb = [at(0.75, -0.3, 1.1), at(0.95, -1.2, 1.12), at(0.7, -2.2, 1.05)];
    o.push(add(Tube::new(&thumb, &[t * 1.2, t * 1.1, cfg.pick(0.34, 0.54)], true), 0.08));
}

/// Wing: root, elbow, wrist, the tips of three fingers, and where the skin meets the back.
fn wing(o: &mut Vec<Op>, root: V3, el: V3, wr: V3, tips: [V3; 3], low: V3, cfg: &Cfg) {
    let t = cfg.pick(0.34, 0.54);
    o.push(add(limb(&[root, root.lerp(el, 0.5) + UP * 0.35, el], &[0.85, 0.72, 0.55], 5), 0.25));
    o.push(add(limb(&[el, el.lerp(wr, 0.5) + v(0.0, 0.25, 0.0), wr], &[0.55, 0.55, 0.45f64.max(t)], 5), 0.12));
    o.push(add(Sphere(el, 0.66), 0.12));
    o.push(add(Sphere(wr, 0.6), 0.12));
    let up = (wr - el).unit();
    let spur = [wr, wr + up * 0.8 - v(0.0, 0.35, 0.0), wr + up * 1.3 - v(0.0, 1.1, 0.0)];
    o.push(add(Tube::new(&spur, &[0.5, 0.42, cfg.pick(0.26, 0.5)], true), 0.08));
    let back = v(0.0, 1.0, 0.0);
    let ribs = tips.map(|tp| spline(&[wr, wr.lerp(tp, 0.5) + back * 0.75 + UP * 0.45, tp], 7));
    for f in &ribs {
        o.push(add(taper(f, 0.45f64.max(t), cfg.pick(0.33, 0.5)), 0.08));
        for i in [5, 10] {
            o.push(add(Sphere(f[i], cfg.pick(0.44, 0.56)), 0.12));
        }
    }
    let sag = back * 0.7;
    for w in ribs.windows(2) {
        o.push(add(Sheet::new(&w[0], &w[1], 0.26, sag, t), 0.06));
    }
    // the skin between the last finger and the body hangs from the arm
    let last = &ribs[2];
    let mid = spline(&[el, el.lerp(last[14], 0.5), last[14]], 7);
    o.push(add(Sheet::new(&mid, &spline(&[root, root.lerp(low, 0.5) + back * 0.2, low], 7), 0.3, sag, t), 0.06));
    o.push(add(Sheet::new(last, &mid, 0.0, sag * 0.2, t), 0.06));
}

/// The head, -y of `r` to the front: jaws wide open, eyes starting out, steam out of the ears.
fn head(o: &mut Vec<Op>, late: &mut Vec<Op>, smoke: &mut Vec<Op>, c: V3, r: M3, cfg: &Cfg) {
    let p = |x: f64, y: f64, z: f64| c + r * v(x, y, z);
    let e = |x: f64, y: f64, z: f64, q: V3, t: M3| Ellipsoid(p(x, y, z), q, r * t);
    let id = M3::ID;
    o.push(add(e(0.0, 0.4, 0.65, v(1.85, 1.9, 1.55), id), 0.4));
    o.push(add(e(0.0, -0.95, -0.05, v(1.3, 1.25, 0.72), id), 0.35)); // upper jaw
    o.push(add(e(0.0, -0.8, -2.05, v(1.22, 1.5, cfg.pick(0.7, 0.8)), rot(24.0, 0.0, 0.0)), 0.3)); // lower jaw
    o.push(add(Tube::new(&[p(0.0, -1.55, -2.45), p(0.0, -2.1, -2.95), p(0.0, -2.65, -3.05)], &[0.6, 0.45, cfg.pick(0.3, 0.5)], true), 0.2)); // chin
    late.push(sub(e(0.0, -1.65, -1.1, v(1.0, 1.55, 0.72), rot(12.0, 0.0, 0.0)), 0.1));
    late.push(add(e(0.0, -1.15, -1.62, v(0.55, 1.05, 0.34), rot(16.0, 0.0, 0.0)), 0.1)); // tongue
    late.push(sub(taper(&[p(0.0, -0.6, -1.22), p(0.0, -2.1, -1.75)], 0.12, 0.1), 0.05));
    for (i, t) in linspace(-1.0, 1.0, cfg.choose(7, 4)).enumerate() {
        let (x, y) = (1.02 * (1.15 * t).sin(), -0.85 - 1.2 * (1.15 * t).cos());
        let long = if cfg.fdm || i % 3 == 1 { 0.72 } else { 0.5 };
        let w = cfg.pick(0.27, 0.48);
        late.push(add(Cone(p(x, y, -0.38), p(x * 0.95, y - 0.05, -0.38 - long), w, cfg.pick(0.14, 0.36)), 0.03));
        let (x, y) = (0.92 * (1.15 * t).sin(), -0.75 - 1.2 * (1.15 * t).cos());
        late.push(add(Cone(p(x, y, -1.98 + 0.42 * y.abs() - 0.75), p(x, y - 0.05, -2.3 + 0.42 * y.abs() + 0.15 * (i % 2) as f64), w, cfg.pick(0.14, 0.36)), 0.03));
    }
    for s in [-1.0, 1.0] {
        o.push(add(Tube::new(&[p(s * 1.5, 0.1, -0.1), p(s * 1.45, -0.3, -1.0), p(s * 1.1, -0.4, -1.8)], &[0.62, 0.42, 0.55], true), 0.25)); // cheek stretched between the jaws
        // round eye that starts out of its socket
        let (q, look) = (p(s * 0.8, -1.4, 0.75), r * v(s * 0.15, -1.0, 0.02).unit());
        late.push(sub(Sphere(q + look * 0.15, 0.86), 0.1));
        late.push(add(Sphere(q, 0.72), 0.02));
        late.push(sub(Sphere(q + look * 0.8, 0.27), 0.0));
        let fold = linspace(-1.0, 1.0, 9).map(|t| p(s * 0.82 + 0.75 * t, -1.85 + 0.45 * t * t, 0.1 + 0.35 * t * t)).collect::<Vec<_>>();
        late.push(add(even(&fold, cfg.pick(0.2, 0.25)), 0.14));
        let brow = spline(&[p(s * 0.1, -2.15, 0.95), p(s * 0.75, -2.0, 1.7), p(s * 1.45, -1.3, 1.95), p(s * 2.0, -0.4, 2.3)], 5);
        late.push(add(taper(&brow, cfg.pick(0.38, 0.54), cfg.pick(0.32, 0.52)), 0.22));
        // ear: long, cupped, laid back by the pressure
        let (e0, e1, e2) = (p(s * 1.5, 0.4, 0.1), p(s * 2.75, 0.95, 0.0), p(s * 4.1, 1.7, 0.45));
        let th = cfg.pick(0.85, 1.35);
        late.push(add(FlatCone::new(e0, e1, 0.65, 0.95, th, r * UP).rounded(0.26), 0.25));
        late.push(add(FlatCone::new(e1, e2, 0.95, cfg.pick(0.3, 0.5), th, r * UP).rounded(0.26), 0.1));
        let cup = r * v(s * 0.35, -1.0, 0.0).unit() * (th * 0.55 + 0.12);
        late.push(sub(RoundCone(e0.lerp(e1, 0.55) + cup, e1.lerp(e2, 0.6) + cup, 0.5, 0.2), 0.1));
        // the jet out of it
        let jet = spline(&[p(s * 1.75, 0.0, 0.35), p(s * 2.45, 0.05, 1.35), p(s * 3.15, 0.25, 2.65), p(s * 3.5, 0.6, 4.1)], 8);
        billow(smoke, &jet, |t| 0.42 + 0.8 * t.powf(0.8), SEED + 20 + s as u64 * 3, cfg);
        // short horn, back and up, ringed
        let horn = spline(&[p(s * 0.85, -0.45, 1.75), p(s * 1.15, 0.15, 2.7), p(s * 1.15, 1.15, 3.25), p(s * 0.85, 2.1, 3.3)], 7);
        let n = horn.len();
        let w = |i: usize| 0.6 + (cfg.pick(0.24, 0.52) - 0.6) * (i as f64 / (n - 1) as f64).powf(1.2);
        late.push(add(Tube::new(&horn, &(0..n).map(w).collect::<Vec<_>>(), true), 0.12));
        if !cfg.fdm {
            for i in (3..17).step_by(2) {
                late.push(add(Ring(horn[i], (horn[i + 1] - horn[i - 1]).unit(), w(i) - 0.05, 0.15), 0.06));
            }
        }
        // creases up the nose
        for k in [0.0, 1.0] {
            late.push(sub(taper(&[p(s * 0.18, -2.42 + 0.12 * k, 0.42 + 0.3 * k), p(s * 0.55, -2.05, 0.3 + 0.3 * k)], 0.1, 0.07), 0.05));
        }
    }
    // hooked snout, turned up
    late.push(add(Tube::new(&[p(0.0, -1.6, 0.8), p(0.0, -2.35, 0.55), p(0.0, -2.9, 0.62)], &[0.36, 0.5, cfg.pick(0.34, 0.48)], true), 0.15));
    for s in [-1.0, 1.0] {
        late.push(add(Sphere(p(s * 0.42, -2.35, 0.32), 0.34), 0.1));
        late.push(sub(Sphere(p(s * 0.36, -2.72, 0.18), 0.15), 0.04));
    }
}

/// The ladle: from its hooked end to the bowl, which opens toward `open`.
fn ladle(o: &mut Vec<Op>, end: V3, top: V3, open: V3, cfg: &Cfg) {
    let d = (top - end).unit();
    let n = open.perp(d).unit();
    let r = cfg.pick(0.42, 0.6);
    o.push(add(Tube::new(&spline(&[end - d * 0.2 + n * 0.75, end - d * 0.65 + n * 0.3, end, end.lerp(top, 0.6), top], 5), &[r; 21], true), 0.03));
    let c = top + d * 1.0 + n * 0.45;
    let (wide, hollow, off) = cfg.choose((1.65, 1.0, 0.3), (1.8, 0.8, 0.5));
    let bowl = move |p: V3| {
        let q = p - c;
        smax(smax(q.len() - wide, hollow - (q - n * off).len(), 0.05), q.dot(n) - 0.42, 0.15)
    };
    o.push(add(Func(bowl, c - V3::splat(1.9), c + V3::splat(1.9)), 0.1));
}

/// The lid held as a shield: c its middle, n the way it faces.
fn lid(o: &mut Vec<Op>, c: V3, n: V3, cfg: &Cfg) {
    let m = basis(n, UP);
    let big = 3.35;
    let nz = Noise3::new(0.9, SEED + 7);
    let (half, dent) = (cfg.pick(0.42, 0.55), cfg.pick(0.1, 0.05));
    let plate = move |p: V3| {
        let q = m.inv(p - c);
        let r = q[0].hypot(q[1]);
        let dome = 0.95 * (1.0 - (r / big).powi(2)) + 0.16 * smoothstep(2.15, 1.95, r) + dent * nz.at(p);
        smax((q[2] - dome).abs() - half, r - big, 0.12) * 0.8
    };
    let e = V3::splat(big + 0.6);
    o.push(add(Func(plate, c - e, c + e), 0.03));
    o.push(add(Ring(c, m.0[2], big - 0.05, cfg.pick(0.46, 0.55)), 0.06));
    o.push(add(Cone(c + n * 0.9, c + n * 1.75, 0.5, 0.45), 0.12));
    o.push(add(Ellipsoid(c + n * 2.05, v(0.85, 0.85, 0.6), m), 0.06));
    for i in 0..8 {
        let a = TAU / 8.0 * (f64::from(i) + 0.3);
        o.push(add(Sphere(c + (m.0[0] * a.cos() + m.0[1] * a.sin()) * 2.65 + n * 0.75, cfg.pick(0.26, 0.34)), 0.03));
    }
}

struct Mephit {
    skin: Vec<Op>,
    late: Vec<Op>,
    smoke: Vec<Op>,
    head: V3,
}

fn mephit(cfg: &Cfg, h: f64) -> Mephit {
    let j = |x: f64, y: f64, z: f64| v(x, y, h + z);
    let (mut o, mut late, mut smoke) = (Vec::new(), Vec::new(), Vec::new());
    // trunk: lean, chest thrown out over the rim
    o.push(add(Ellipsoid(j(0.1, 0.9, 9.0), v(1.7, 1.5, 1.4), M3::ID), 0.1));
    o.push(add(Ellipsoid(j(0.1, 0.45, 10.7), v(1.45, 1.35, 1.5), rot(12.0, 0.0, 0.0)), 0.5));
    o.push(add(Ellipsoid(j(0.05, -0.1, 12.8), v(1.9, 1.4, 1.65), rot(10.0, 0.0, 0.0)), 0.5));
    late.push(sub(Sphere(j(0.1, -1.0, 10.35), 0.26), 0.12));
    for s in [-1.0, 1.0] {
        o.push(add(Ellipsoid(j(0.05 + s * 0.85, -1.15, 13.2), v(0.92, 0.48, 0.62), rot(10.0, s * 14.0, s * 12.0)), 0.16));
        for (i, z) in [12.35, 11.8, 11.3].into_iter().enumerate() {
            let w = 1.72 - 0.12 * i as f64;
            let rib: Vec<V3> = linspace(0.55, 1.9, 7).map(|t| j(0.05 + s * w * t.sin(), 0.1 + 0.15 * i as f64 - 1.4 * t.cos(), z + 0.4 * (t - 0.6))).collect();
            o.push(add(taper(&rib, cfg.pick(0.2, 0.3), cfg.pick(0.24, 0.3)), cfg.pick(0.1, 0.3)));
        }
        for (i, z) in [10.9, 10.2].into_iter().enumerate() {
            o.push(add(Ellipsoid(j(0.1 + s * 0.42, -0.72 + 0.22 * i as f64, z), v(0.42, 0.34, 0.36), M3::ID), 0.12)); // belly muscle
        }
        o.push(add(taper(&[j(0.05 + s * 0.2, -1.15, 14.0), j(0.05 + s * 1.1, -0.9, 14.25), j(0.05 + s * 1.9, -0.1, 14.15)], 0.24, 0.24), 0.14));
    }
    let hc = j(-0.15, -1.55, 16.9);
    o.push(add(limb(&[j(0.05, 0.1, 13.6), j(0.0, -0.3, 14.9), hc + v(0.05, 0.6, -0.4)], &[1.15, 0.88, 1.05], 5), 0.35));
    for i in 0..6 {
        // spines down the back
        let t = f64::from(i) / 5.0;
        let q = spline(&[j(0.0, 0.75, 15.2), j(0.05, 1.5, 13.0), j(0.1, 1.85, 9.6)], 10)[(t * 20.0) as usize];
        late.push(add(Cone(q - v(0.0, 0.35, 0.0), q + v(0.0, 0.6, 0.35), 0.5, cfg.pick(0.32, 0.5)), 0.12));
    }

    // right foot up on the rim
    let (hip, knee, ankle) = (j(-0.95, 0.4, 9.4), j(-3.1, -2.35, 12.2), j(-1.95, -2.75, 9.75));
    bones(&mut o, hip, knee, ankle, [1.15, 1.1, 0.76, 0.5], cfg);
    late.push(add(Ellipsoid(ankle + v(-0.05, -0.55, -0.15), v(0.72, 0.95, 0.48), rot(-8.0, 0.0, 12.0)), 0.2));
    late.push(add(Cone(ankle, ankle + v(0.15, 0.95, -0.35), 0.45, cfg.pick(0.3, 0.52)), 0.1));
    for i in [-1.0, 0.0, 1.0] {
        let t = cfg.pick(0.42, 0.58);
        let (x, y) = (ankle[0] - 0.12 + i * 0.66, POT.1 - (RIM.0.powi(2) - (ankle[0] - 0.12 + i * 0.66).powi(2)).sqrt());
        let toe = [v(ankle[0] + i * 0.35, ankle[1] - 0.6, ankle[2] - 0.2), v(x, y, h + RIM.1 + 0.75), v(x * 1.05, y - 0.7, h + RIM.1 + 0.3), v(x * 1.07, y - 0.85, h + RIM.1 - 0.45)];
        late.push(add(Tube::new(&toe, &[t * 1.15, t * 1.1, t, cfg.pick(0.3, 0.56)], true), 0.06));
        late.push(add(Sphere(toe[1] + UP * 0.05, t * 1.2), 0.06));
    }
    // left leg still in the water
    o.push(add(limb(&[j(1.1, 0.5, 9.4), j(2.0, -0.6, 9.2), j(2.3, -1.2, 7.8)], &[1.15, 1.1, 0.85], 5), 0.3));

    // right arm: the ladle swung back over the head
    let (sh, el, wr) = (j(-1.8, -0.1, 13.6), j(-4.6, 0.75, 13.7), j(-5.7, -0.75, 15.9));
    o.push(add(Sphere(sh, 1.0), 0.3));
    bones(&mut o, sh, el, wr, [0.88, 0.85, 0.64, 0.46], cfg);
    let d = v(-0.2, -0.28, 1.0).unit();
    let grip = wr + v(0.05, -0.95, 0.55);
    fist(&mut late, grip, d, wr, cfg.pick(0.42, 0.6), cfg);
    ladle(&mut late, grip - d * 1.7, grip + d * 4.0, v(0.35, -1.0, 0.0), cfg);
    // left arm: the lid
    let (sh, el, wr) = (j(1.85, -0.1, 13.5), j(4.6, 0.5, 12.6), j(4.95, -2.0, 12.4));
    o.push(add(Sphere(sh, 1.0), 0.3));
    bones(&mut o, sh, el, wr, [0.88, 0.85, 0.64, 0.46], cfg);
    let n = v(0.42, -0.9, 0.16).unit();
    let c = wr + n * 1.95 + v(0.1, 0.0, 0.0);
    let bar = c - n * 0.75;
    let along = UP.perp(n).unit();
    fist(&mut late, bar, along, wr, 0.4, cfg);
    late.push(add(even(&[c + along * 1.7 + n * 0.3, bar + along * 1.35, bar - along * 1.35, c - along * 1.7 + n * 0.3], cfg.pick(0.4, 0.5)), 0.05));
    lid(&mut late, c, n, cfg);

    let r = rot(0.0, 0.0, -10.0) * rot(-8.0, 0.0, 0.0) * rot(0.0, -6.0, 0.0);
    head(&mut o, &mut late, &mut smoke, hc, r, cfg);

    // tail over the rim and down the side of the pot
    let tail = spline(&[j(0.4, 1.9, 9.0), j(1.9, 3.3, 9.35), j(3.3, 4.4, 9.9), j(4.3, 5.1, 8.9), j(4.9, 4.9, 6.9), j(5.9, 4.0, 5.6), j(7.4, 2.8, 5.8)], 7);
    o.push(add(taper(&tail, 0.8, cfg.pick(0.44, 0.52)), 0.3));
    let k = tail.len();
    let (t0, d) = (tail[k - 1], (tail[k - 1] - tail[k - 3]).unit());
    let (wide, th) = (UP.perp(d).unit(), cfg.pick(0.8, 1.2));
    late.push(add(FlatCone::new(t0 + d * 0.3, t0 + d * 2.1, 0.95, cfg.pick(0.3, 0.5), th, wide).rounded(0.22), 0.1));
    for s in [-1.0, 1.0] {
        late.push(add(FlatCone::new(t0 + d * 0.4 + wide * (0.5 * s), t0 - d * 0.5 + wide * (1.2 * s), 0.42, cfg.pick(0.3, 0.5), th, wide).rounded(0.22), 0.1));
    }
    // wings: the left one thrown up, the right one down behind the arm
    wing(&mut late, j(1.1, 1.1, 13.3), j(4.8, 2.9, 16.0), j(6.5, 3.2, 19.6), [j(10.7, 1.9, 20.6), j(11.3, 3.0, 15.8), j(8.9, 4.4, 11.9)], j(1.5, 1.7, 10.6), cfg);
    wing(&mut late, j(-1.0, 1.1, 13.3), j(-4.8, 3.3, 15.4), j(-7.5, 3.8, 18.2), [j(-11.4, 2.6, 17.2), j(-11.0, 3.9, 12.6), j(-7.8, 5.0, 9.8)], j(-1.4, 1.7, 10.6), cfg);
    Mephit { skin: o, late, smoke, head: hc }
}

// ---------------------------------------------------------------- on the kitchen floor

/// The lobster, up on its legs, claws open. +y of `r` is forward.
fn lobster(o: &mut Vec<Op>, c: V3, r: M3, cfg: &Cfg) {
    let p = |x: f64, y: f64, z: f64| c + r * v(x, y, z);
    let e = |x: f64, y: f64, z: f64, q: V3, t: M3| Ellipsoid(p(x, y, z), q, r * t);
    o.push(add(e(0.0, 0.75, 1.25, v(0.92, 1.7, 0.82), rot(12.0, 0.0, 0.0)), 0.1));
    o.push(add(Cone(p(0.0, 2.0, 1.75), p(0.0, 2.85, 2.1), 0.45, cfg.pick(0.27, 0.5)), 0.12)); // beak of the shell
    o.push(sub(Ring(p(0.0, 0.35, 1.2), r * v(0.0, 1.0, 0.2).unit(), 0.98, 0.13), 0.06));
    for i in 0..5 {
        let t = f64::from(i) / 4.0;
        let (y, z) = (-0.75 - 2.3 * t, 1.05 - 0.45 * t + 0.25 * (PI * t).sin());
        o.push(add(e(0.0, y, z, v(0.86 - 0.2 * t, 0.46, 0.68 - 0.16 * t), rot(14.0, 0.0, 0.0)), 0.02));
        for s in [-1.0, 1.0] {
            o.push(add(Cone(p(s * (0.7 - 0.18 * t), y, z - 0.15), p(s * (0.95 - 0.2 * t), y - 0.2, z - 0.55), 0.3, cfg.pick(0.27, 0.45)), 0.04));
        }
    }
    for a in [-52.0f64, -26.0, 0.0, 26.0, 52.0] {
        let d = r * v(a.to_radians().sin(), -a.to_radians().cos(), 0.0);
        let q = p(0.0, -3.1, 0.5);
        o.push(add(Ellipsoid(q + d * 0.75, v(0.4, cfg.pick(0.32, 0.55), 0.85), basis(d, UP)), 0.02));
    }
    let leg = cfg.pick(0.34, 0.58);
    for s in [-1.0, 1.0] {
        for (i, y) in cfg.choose(vec![1.35, 0.6, -0.15], vec![1.2, -0.1]).into_iter().enumerate() {
            let f = 0.5 - 0.6 * i as f64;
            o.push(add(even(&[p(s * 0.6, y, 1.0), p(s * 1.6, y + 0.4 * f, 1.3), p(s * 2.05, y + f, 0.0)], leg), 0.05));
        }
        // claw: arm, palm, two fingers apart
        let (a, b, w) = (p(s * 0.65, 1.7, 1.3), p(s * 1.75, 2.3, 1.7), p(s * 1.65, 2.7, 2.75));
        let t = cfg.pick(0.4, 0.6);
        o.push(add(Tube::new(&[a, b, w], &[t, t, t * 1.1], true), 0.08));
        let up = r * v(s * 0.12, 0.35, 1.0).unit();
        let side = (r * v(1.0, 0.0, 0.0)).perp(up).unit();
        let m = basis(up, r * v(0.0, 1.0, 0.0));
        let big = if s > 0.0 { 1.12 } else { 0.95 };
        o.push(add(Ellipsoid(w + up * 0.8 * big, v(0.78, 0.5, 1.0) * big, m), 0.08));
        let f = w + up * (1.4 * big);
        let tip = cfg.pick(0.32, 0.58);
        for q in [-1.0, 1.0] {
            let k = if cfg.fdm { 0.58 } else if q * s > 0.0 { 0.44 } else { 0.38 };
            let line = [f + side * (0.42 * q * big), f + (up * 0.85 + side * (cfg.pick(0.75, 0.98) * q)) * big, f + (up * 1.55 + side * (cfg.pick(0.3, 0.55) * q)) * big];
            o.push(add(Tube::new(&line, &[k * big, k * big, tip], true), 0.05));
        }
        // eye on its stalk, and a feeler that lies back along the shell
        o.push(add(Sphere(p(s * 0.55, 2.15, 2.0), cfg.pick(0.32, 0.42)), 0.05));
        if cfg.fdm {
            continue;
        }
        let feeler = spline(&[p(s * 0.3, 2.3, 1.75), p(s * 0.62, 1.5, 1.9), p(s * 0.72, 0.5, 1.68), p(s * 0.66, -0.7, 1.35), p(s * 0.55, -1.8, 1.05)], 5);
        o.push(add(taper(&feeler, 0.27, 0.24), 0.1));
    }
}

/// The cook's hat: band and a slumped, pleated crown.
fn hat(o: &mut Vec<Op>, c: V3, r: M3, cfg: &Cfg) {
    let m = c + r * v(0.0, 0.0, 1.2);
    let (n, deep) = cfg.choose((13.0, 0.13), (8.0, 0.1));
    let band = move |p: V3| {
        let q = r.inv(p - c);
        smax(q[0].hypot(q[1]) - 1.6 - 0.12 * smoothstep(0.55, 0.4, q[2]), (q[2] - 0.8).abs() - 1.0, 0.12)
    };
    o.push(add(Func(band, m - V3::splat(2.6), m + V3::splat(2.6)), 0.0));
    let puff = move |p: V3| {
        let q = r.inv(p - c) - v(0.25, 0.1, 2.6);
        let a = q[1].atan2(q[0]);
        let e = v(q[0] / 1.95, q[1] / 1.85, (q[2] + 0.25 * q[0]) / 1.3);
        (e.len() - 1.0) * 1.05 + deep * (n * a + 1.4 * q[2]).cos() * smoothstep(0.35, 1.1, q[0].hypot(q[1])) * smoothstep(1.2, 0.5, q[2]) - 0.12 * (2.0 * a + 1.0).sin()
    };
    o.push(add(Func(puff, m - V3::splat(3.2), m + V3::splat(3.2)), 0.06));
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, r_top) = base_dims(DIAM);
    let mut set = Vec::new();
    cauldron(&mut set, h, cfg);
    water(&mut set, h, cfg);
    fire(&mut set, h, cfg);
    lobster(&mut set, v(-1.6, -8.4, h + 0.25), rot(0.0, 0.0, -80.0), cfg);
    hat(&mut set, v(6.6, -5.9, h + 0.15), rot(7.0, -7.0, 0.0), cfg);
    let Mephit { skin, late, mut smoke, head } = mephit(cfg, h);
    let c = |x: f64, y: f64, z: f64| v(x, y, h + z);
    // out of the pot behind it, up between the wings
    billow(&mut smoke, &spline(&[c(-1.8, 3.2, 8.4), c(-2.6, 4.2, 10.4), c(-1.7, 4.6, 12.8), c(-0.3, 4.3, 15.2), c(0.5, 3.6, 17.6)], 12), |t| 1.25 + 0.5 * (PI * t).sin() - 0.45 * t, SEED + 5, cfg);
    curl(&mut smoke, &[c(0.3, 3.7, 17.0), c(0.6, 3.6, 18.6), c(0.4, 3.5, 20.0)], v(0.0, 1.0, 0.0), (0.7, cfg.pick(0.32, 0.5)), 0.85, 1.0);
    // low steam that rolls over the rim
    billow(&mut smoke, &spline(&[c(2.6, 2.4, 8.9), c(3.7, 0.6, 9.3), c(4.5, -1.0, 8.9)], 8), |t| 0.95 - 0.3 * t, SEED + 6, cfg);
    billow(&mut smoke, &spline(&[c(-2.9, 2.2, 9.0), c(-4.2, 1.3, 9.3), c(-5.2, 0.4, 8.4)], 8), |t| 0.95 - 0.3 * t, SEED + 7, cfg);

    let (lo, hi) = (v(-r_top - 1.0, -r_top - 0.3, h - 1.0), v(r_top + 1.0, r_top + 0.3, h + 26.5));
    let mut f = Field::new(lo, hi, cfg.vox(0.125));
    f.apply_ops(&set);
    let mut b = Field::new(lo, hi, cfg.vox(0.125));
    b.apply_ops(&skin);
    // scalded skin: soft swellings, and blisters on trunk and limbs
    let a = Noise3::new(0.6, SEED + 11);
    let amp = cfg.pick(0.06, 0.03);
    b.ripple(0.5, move |p| amp * a.at(p));
    let mut g = Rng::new(SEED + 12);
    let mut spots = Vec::new();
    for (q, n) in [(c(0.05, -0.1, 12.8), 26), (c(0.1, 0.5, 10.5), 12), (c(-2.2, -1.2, 11.0), 12), (c(-3.4, 0.4, 13.7), 8), (c(3.4, 0.3, 13.1), 8), (head + v(0.0, 0.6, 0.8), 14)] {
        for _ in 0..cfg.choose(n, n / 3) {
            let d = g.normal3(0.0, 1.0).unit();
            if let Some(s) = b.surface_point(q, d, 2.4) {
                spots.push(add(Sphere(s - d * 0.05, g.uniform(cfg.pick(0.16, 0.3), cfg.pick(0.3, 0.4))), 0.05));
            }
        }
    }
    b.apply_ops(&spots);
    b.apply_ops(&late);
    b.apply_ops(&smoke);
    f.d.iter_mut().zip(&b.d).for_each(|(a, b)| *a = smin(f64::from(*a), f64::from(*b), 0.06) as f32);
    f.map(|p, d| d.max(h - 0.6 - p[2]).max(if p[2] < h + 5.0 { p[0].hypot(p[1]) - (r_top - 0.3) } else { -1e3 }));
    f.fill_voids();
    let crown = f.surface_point(head + v(0.0, 0.3, 0.0), UP, 2.6).map_or(0.0, |p| p[2] - h);
    let mut parts = textured_base(DIAM, Style::Flagstone, SEED, cfg)?.union(&f.to_solid()?).decompose();
    if parts.len() > 1 {
        parts.sort_by(|a, b| b.volume().total_cmp(&a.volume()));
        parts.retain(|p| p.volume() > 0.5);
    }
    Ok(Built { pieces: vec![("", Manifold::batch_union(&parts))], info: vec![("height", crown)] })
}

//! Quasit, Tiny, 25 mm base: a summoner's binding jar has failed. The demon squeezes out of its neck, one foot kicked
//! through the wall, and tears up its contract with its teeth; the lid with the seal is swung up in its left hand.
use crate::bases::{base_dims, bevel_base, heightfield, Style};
use crate::geom::{basis, interp, linspace, rot, smoothstep, v, M3, UP, V3};
use crate::kits::limbs::{limb, FlatCone};
use crate::kits::undead::{even, spline, taper};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, smax, smin, sub, Cone, Displace, Ellipsoid, Field, Func, Op, Ring, RoundCone, Sphere, Tube};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::{PI, TAU};
use std::sync::Arc;

const DIAM: f64 = 25.0;
const SEED: u64 = 1986;

// ---------------------------------------------------------------- jar

/// Radius of the jar at heights over its foot.
const JAR_Z: [f64; 12] = [0.0, 0.5, 1.2, 2.4, 3.6, 4.6, 5.6, 6.5, 7.2, 7.8, 8.3, 8.9];
const JAR_R: [f64; 12] = [3.0, 3.05, 3.7, 4.7, 5.15, 5.2, 4.85, 4.1, 3.35, 3.0, 3.15, 3.35];

/// The binding jar: a turned pot, its foot at `c`. Angles run from the front (-Y), positive to +X.
#[derive(Clone, Copy)]
struct Jar {
    c: V3,
}

impl Jar {
    fn on(&self, t: f64, z: f64, out: f64) -> V3 {
        let r = interp(z, &JAR_Z, &JAR_R) + out;
        self.c + v(r * t.sin(), -r * t.cos(), z)
    }
    fn dir(t: f64) -> V3 {
        v(t.sin(), -t.cos(), 0.0)
    }

    /// The pot with its hole, cracks, painted band and lip.
    fn ops(self, o: &mut Vec<Op>, hole: (f64, f64), cfg: &Cfg) {
        let c = self.c;
        let clay = Noise3::new(1.4, SEED + 3);
        let lip = cfg.choose((8.55, 0.38), (8.4, 0.52));
        let wall = move |p: V3| {
            let q = p - c;
            // smooth profile: the mean of three samples of the table
            let r = (interp(q[2] - 0.25, &JAR_Z, &JAR_R) + interp(q[2], &JAR_Z, &JAR_R) + interp(q[2] + 0.25, &JAR_Z, &JAR_R)) / 3.0;
            let band = |z: f64, w: f64| smoothstep(w + 0.07, w - 0.07, (q[2] - z).abs());
            let turned = 0.035 * (q[2] * TAU / 0.62).sin() + 0.05 * clay.at(p);
            let relief = 0.2 * band(6.15, 0.78) + 0.22 * band(1.35, 0.24) + 0.3 * band(lip.0, lip.1) - turned;
            smax((q[0].hypot(q[1]) - r - relief) * 0.8, (q[2] - 4.4).abs() - 4.5, 0.25)
        };
        o.push(add(Func(wall, c - v(6.0, 6.0, 0.2), c + v(6.0, 6.0, 9.2)), 0.1));
        // signs in the band
        let w = cfg.pick(0.16, 0.2);
        for i in (0..12).filter(|i| *i != 9 && *i != 10 || !cfg.fdm) {
            let t0 = TAU * (f64::from(i) + 0.5) / 12.0;
            for s in SIGNS[i as usize % SIGNS.len()] {
                let at = |x: f64, y: f64| self.on(t0 + 0.12 * x, 6.15 + 0.46 * y, 0.24);
                let m = |k: f64| at(s[0] + (s[2] - s[0]) * k, s[1] + (s[3] - s[1]) * k);
                o.push(sub(even(&[m(0.0), m(0.5), m(1.0)], w), 0.03));
            }
        }
        // hole: ragged, straight into the dark, so that no thin edge is left
        let (t, z) = hole;
        let (m, n) = (self.on(t, z, 0.0), Jar::dir(t));
        let f = basis(n, UP);
        let jag = cfg.pick(0.38, 0.2);
        let ragged = move |p: V3| {
            let q = f.inv(p - m);
            let a = q[1].atan2(q[0]);
            let saw = |k: f64, ph: f64| ((a * k + ph) / TAU).rem_euclid(1.0);
            let r = 1.85 + jag * (2.0 * (saw(5.0, 0.7) - 0.5)).abs() + 0.2 * (2.0 * (saw(2.0, 2.0) - 0.5)).abs();
            smax((q[0].hypot(q[1]) - r) * 0.75, q[2].abs() - 3.4, 0.3)
        };
        o.push(sub(Func(ragged, m - V3::splat(4.6), m + V3::splat(4.6)), cfg.pick(0.28, 0.45)));
        // cracks that run from the hole
        let cw = cfg.pick(0.17, 0.2);
        let paths: [&[(f64, f64)]; 5] = [
            &[(0.35, 0.9), (0.55, 1.5), (0.5, 2.1), (0.75, 2.7), (0.68, 3.6)],
            &[(0.4, -0.4), (0.75, -0.2), (0.95, -0.9), (1.35, -0.7), (1.6, -1.3)],
            &[(-0.4, 0.7), (-0.65, 0.6), (-0.8, 1.4), (-1.15, 1.6), (-1.3, 2.3)],
            &[(-0.35, -0.8), (-0.6, -1.0), (-0.7, -1.6), (-1.0, -1.8)],
            &[(0.75, 2.7), (1.0, 3.0), (1.1, 3.7)],
        ];
        for path in paths {
            let pts: Vec<V3> = path.windows(2).flat_map(|w| linspace(0.0, 0.8, 5).map(|k| self.on(t + w[0].0 + (w[1].0 - w[0].0) * k, z + w[0].1 + (w[1].1 - w[0].1) * k, 0.1)).collect::<Vec<_>>()).collect();
            o.push(sub(taper(&pts, cw * 1.15, cw * 0.8), 0.06));
        }
    }
}

/// Strokes of the summoner's signs in a square from -1 to 1.
type Stroke = [f64; 4];
const SIGNS: [&[Stroke]; 6] = [
    &[[0.0, -1.0, 0.0, 1.0], [-0.8, 0.3, 0.0, 1.0], [0.0, 1.0, 0.8, 0.3]],
    &[[-0.7, -1.0, 0.7, -1.0], [-0.7, -1.0, 0.0, 1.0], [0.0, 1.0, 0.7, -1.0]],
    &[[-0.7, -1.0, -0.7, 1.0], [-0.7, 1.0, 0.7, 0.2], [0.7, 0.2, -0.7, -0.2]],
    &[[-0.8, 1.0, 0.8, -1.0], [-0.8, -1.0, 0.8, 1.0]],
    &[[-0.7, 1.0, 0.7, 1.0], [0.7, 1.0, -0.7, -1.0], [-0.7, -1.0, 0.7, -1.0]],
    &[[-0.6, -1.0, -0.6, 1.0], [0.6, -1.0, 0.6, 1.0], [-0.6, 0.0, 0.6, 0.0]],
];

/// Link of a chain: a loop of wire at c, long along `d`, its flat side along `n`.
fn link(o: &mut Vec<Op>, c: V3, d: V3, n: V3, cfg: &Cfg) {
    let d = d.unit();
    let s = n.perp(d).cross(d);
    let (a, b, r) = (cfg.pick(0.7, 0.9), cfg.pick(0.48, 0.6), cfg.pick(0.29, 0.46));
    let pts: Vec<V3> = linspace(0.0, TAU, 15).map(|t| c + d * (a * t.cos()) + s * (b * t.sin())).collect();
    o.push(add(even(&pts, r), 0.02));
}

/// The chain that held the jar shut: round the belly, snapped at the hole, a padlock on the loose end.
fn chain(o: &mut Vec<Op>, jar: &Jar, from: f64, to: f64, cfg: &Cfg) {
    let run: Vec<V3> = linspace(from, to, 90).map(|t| jar.on(t, 4.15 - 0.22 * (3.0 * t).cos(), 0.18)).collect();
    let mut line = spline(&[jar.on(from - 0.06, 1.0, 0.75), jar.on(from - 0.02, 2.5, 0.45), run[0]], 12);
    line.extend(&run[1..]);
    line.extend(&spline(&[run[89], jar.on(to + 0.06, 3.0, 0.4), jar.on(to + 0.1, 1.7, 0.85)], 10)[1..]);
    let pitch = cfg.pick(1.02, 1.4);
    let (mut gone, mut i) = (pitch, 0);
    for w in line.windows(2) {
        gone += (w[1] - w[0]).len();
        if gone >= pitch {
            gone -= pitch;
            let out = (w[0] - jar.c).perp(UP);
            let d = w[1] - w[0];
            link(o, w[0], d, if i % 2 == 0 { out + d.unit().cross(out) * 0.35 } else { d.unit().cross(out) + out * 0.35 }, cfg);
            i += 1;
        }
    }
    let q = line[0];
    let n = Jar::dir(from - 0.06);
    let m = basis(n, UP);
    o.push(add(crate::sdf::Cuboid(q - UP * 0.35, v(0.95, 0.8, 0.5), 0.15, m), 0.03));
    o.push(add(even(&linspace(0.0, PI, 9).map(|t| q + m.0[0] * (0.6 * t.cos()) + UP * (0.35 + 0.75 * t.sin())).collect::<Vec<_>>(), cfg.pick(0.3, 0.48)), 0.03));
    o.push(sub(Sphere(q + n * 0.55 - UP * 0.25, 0.22), 0.03));
    o.push(sub(Cone(q + n * 0.55 - UP * 0.25, q + n * 0.55 - UP * 0.65, 0.13, 0.17), 0.03));
}

// ---------------------------------------------------------------- the demon

/// Three-toed or three-fingered claw: the palm at c, the digits along `fwd` bent toward `palm` by `curl` (radians) at
/// each joint, hooked nails; the thumb on the side `thumb` (0: none).
#[allow(clippy::too_many_arguments)]
fn claw(o: &mut Vec<Op>, c: V3, fwd: V3, palm: V3, s: f64, curl: f64, spread: f64, thumb: f64, cfg: &Cfg) {
    let m = basis(fwd, palm);
    let [x, n, f] = m.0;
    o.push(add(Ellipsoid(c, v(0.82, 0.5, 0.9) * s, m), 0.2));
    let r = cfg.pick(0.37, 0.52) * s.max(0.95);
    let mut digit = |a: V3, d0: V3, ln: f64, curl: f64| {
        let turn = |k: f64| d0 * (k * curl).cos() + n * (k * curl).sin();
        let b = a + turn(0.0) * (0.95 * ln);
        let e = b + turn(1.0) * (0.75 * ln);
        let t = e + turn(2.0) * (0.95 * ln);
        o.push(add(Tube::new(&[a, b, e], &[r * 1.12, r, r * 0.92], true), 0.1));
        o.push(add(Sphere(b - n * 0.05, r * 1.24), 0.08)); // knuckles
        o.push(add(Sphere(e - n * 0.03, r * 1.12), 0.05));
        let mid = e.lerp(t, 0.5) - n * (0.12 * ln * if curl > 0.0 { 1.0 } else { 0.0 });
        o.push(add(Tube::new(&[e + turn(1.5) * 0.12, mid, t], &[r * 0.98, r * cfg.pick(0.8, 0.97), cfg.pick(0.235, 0.52)], true), 0.02));
    };
    for i in [-1.0, 0.0, 1.0] {
        let ln = s * if i == 0.0 { 1.08 } else { 0.95 };
        digit(c + x * (0.56 * i * s) + f * (0.45 * s), (f + x * (spread * i)).unit(), ln, curl);
    }
    if thumb != 0.0 {
        digit(c + x * (0.6 * thumb * s) - f * (0.2 * s), (x * thumb + f * 0.55 + n * 0.35).unit(), 0.78 * s, curl.max(0.25));
    }
}

/// Size of the head.
const K: f64 = 1.18;

/// Head of the quasit, -y of `r` to the front: long ears, ridged horns, a grin of needles clenched on the parchment.
fn head(o: &mut Vec<Op>, late: &mut Vec<Op>, c: V3, r: M3, cfg: &Cfg) {
    let p = |x: f64, y: f64, z: f64| c + r * v(x, y, z) * K;
    let e = |x: f64, y: f64, z: f64, q: V3, t: M3| Ellipsoid(p(x, y, z), q * K, r * t);
    let id = M3::ID;
    o.push(add(e(0.0, 0.35, 0.55, v(1.95, 1.9, 1.5), id), 0.5)); // skull
    o.push(add(e(0.0, -0.95, -0.2, v(1.75, 1.35, 0.85), id), 0.4)); // upper jaw
    o.push(add(e(0.0, -0.7, -1.3, v(1.65, 1.6, 0.7), rot(6.0, 0.0, 0.0)), 0.3)); // lower jaw
    o.push(add(Cone(p(0.0, -1.9, -1.55), p(0.0, -2.35, -2.05), 0.5, cfg.pick(0.3, 0.45)), 0.35)); // chin
    // mouth: from ear to ear, corners high
    let lip = |t: f64, out: f64| p((1.95 + out) * t, -2.3 - out + 1.5 * t * t, -0.82 + 0.62 * t * t);
    let line: Vec<V3> = linspace(-1.0, 1.0, 15).map(|t| lip(t, 0.0)).collect();
    let open: Vec<f64> = linspace(-1.0, 1.0, 15).map(|t: f64| K * (0.12 + cfg.pick(0.44, 0.36) * (1.0 - t * t).sqrt())).collect();
    late.push(sub(Tube::new(&line, &open, true), 0.05));
    late.push(sub(e(0.0, -1.45, -0.8, v(1.5, 1.05, 0.4), id), 0.05));
    // needles, those above between those below
    let n = cfg.choose(9, 4);
    for i in 0..n {
        let t = -0.8 + 1.6 * f64::from(i) / f64::from(n - 1);
        let up = if i % 2 == 0 { 1.0 } else { -1.0 };
        let long = if i % 4 == 0 { 1.12 } else { 0.92 };
        let q = lip(t, -0.12) + r * UP * (up * 0.6 * K * (1.0 - 0.45 * t * t));
        late.push(add(Cone(q, q - r * UP * (up * long * K * (1.0 - 0.4 * t * t)), cfg.pick(0.345, 0.58), cfg.pick(0.22, 0.55)), 0.02));
    }
    // lips and the fold of the cheek behind the corner
    for s in [-1.0, 1.0] {
        let fold: Vec<V3> = [(-1.75, 0.0), (-1.35, -0.12), (-0.75, -0.3), (-0.35, -0.8), (-0.5, -1.35)].map(|(y, z)| p(s * interp(y, &[-2.0, -1.5, -0.3], &[0.7, 1.45, 1.75]), y, z)).to_vec();
        late.push(add(taper(&spline(&fold, 5), 0.2, 0.3), 0.4));
        // eye: a slit pupil under a brow that runs up and out like a flame
        let c = p(s * 0.98, -1.52, 0.6);
        late.push(sub(Sphere(c + r * v(0.0, -0.25, 0.0), cfg.pick(0.82, 0.72) * K), 0.06));
        late.push(add(Sphere(c + r * v(0.0, 0.0, 0.0), 0.66 * K), 0.02));
        let slit = linspace(-0.5, 0.42, 5).map(|a| c + r * v(s * 0.12, -a.cos() * 0.79, a.sin() * 0.79 - 0.05)).collect::<Vec<_>>();
        late.push(sub(even(&slit, cfg.pick(0.24, 0.27)), 0.0));
        let brow = spline(&[p(s * 0.2, -1.95, 0.72), p(s * 0.65, -1.95, 1.12), p(s * 1.15, -1.5, 1.5), p(s * 1.42, -0.65, 1.6)], 5);
        late.push(add(taper(&brow, 0.42, cfg.pick(0.3, 0.42)), 0.3));
        // ear: long, cupped, torn once
        let (e0, e1, e2) = (p(s * 1.55, 0.35, 0.25), p(s * 3.0, 0.65, 0.95), p(s * 4.7, 1.25, 1.85));
        let thick = cfg.pick(0.92, 1.45);
        late.push(add(FlatCone::new(e0, e1, 0.7, 1.05, thick, r * UP).rounded(0.28), 0.25));
        late.push(add(FlatCone::new(e1, e2, 1.05, cfg.pick(0.32, 0.52), thick, r * UP).rounded(0.28), 0.1));
        late.push(sub(RoundCone(e0.lerp(e1, 0.45) + r * v(0.0, -0.45 - thick * 0.37, 0.0), e1.lerp(e2, 0.6) + r * v(0.0, -0.1 - thick * 0.5, 0.0), 0.58, 0.22), 0.12));
        if !cfg.fdm {
            late.push(sub(Cone(e1.lerp(e2, 0.35) - r * UP * 1.35, e1.lerp(e2, 0.3) - r * UP * 0.75, 0.3, 0.14), 0.05));
        }
        // horn: back, up and in, with growth rings
        let horn = spline(&[p(s * 0.85, -0.45, 1.55), p(s * 1.45, 0.05, 2.75), p(s * 1.6, 0.95, 3.75), p(s * 1.05, 1.5, 4.7)], 7);
        let rs = |i: usize| 0.68 + (cfg.pick(0.22, 0.54) - 0.68) * (i as f64 / (horn.len() - 1) as f64).powf(1.15);
        late.push(add(Tube::new(&horn, &(0..horn.len()).map(rs).collect::<Vec<_>>(), true), 0.12));
        if !cfg.fdm {
            for i in (3..17).step_by(2) {
                late.push(add(Ring(horn[i], (horn[i + 1] - horn[i - 1]).unit(), rs(i) - 0.06, 0.15), 0.06));
            }
        }
    }
    // nose: short, hooked, slit nostrils
    late.push(add(Tube::new(&[p(0.0, -1.7, 0.95), p(0.0, -2.35, 0.35), p(0.0, -2.5, -0.05)], &[0.32, 0.48, 0.34], true), 0.18));
    for s in [-1.0, 1.0] {
        late.push(add(Sphere(p(s * 0.36, -2.15, 0.08), 0.34), 0.12));
        late.push(sub(Cone(p(s * 0.24, -2.62, 0.0), p(s * 0.42, -2.35, -0.12), cfg.pick(0.12, 0.16), 0.12), 0.03));
    }
}

/// Torn half of the contract: hangs from its upper edge at c; r: x across, -y the written side, z up.
struct Page {
    c: V3,
    r: M3,
    half: f64,
    long: f64,
    /// How far the sheet waves out along its length.
    wave: f64,
    /// Which edge is torn: -1 or 1.
    torn: f64,
}

impl Page {
    fn op(self, cfg: &Cfg) -> Op {
        let (t, dip) = (cfg.pick(0.42, 0.66), cfg.pick(0.12, 0.11));
        let tear = cfg.pick(0.32, 0.2);
        let reach = self.half + self.long + 1.0;
        let c = self.c;
        let at = move |p: V3| {
            let q = self.r.inv(p - self.c);
            let w = -q[2];
            let bow = self.wave * (w * 1.35).sin() * (w / self.long).clamp(0.0, 1.2) + 0.1 * q[0] * q[0];
            let zig = |u: f64, a: f64| a * (2.0 * ((u / 1.1).rem_euclid(1.0) - 0.5)).abs() + 0.5 * a * (2.0 * ((u / 0.63 + 0.3).rem_euclid(1.0) - 0.5)).abs();
            let side = q[0] * self.torn;
            // the tear slants across the sheet
            let edge = (side - self.half + zig(w, tear) + 0.16 * w).max(-side - self.half).max(-w - 0.3).max(w - self.long + zig(q[0], 0.5 * tear));
            let row = ((w / 0.72).rem_euclid(1.0) - 0.5).abs() * 0.72;
            let ink = smoothstep(0.17, 0.09, row) * smoothstep(-0.32, -0.5, edge) * smoothstep(0.35, 0.6, w);
            let n = q[1] - bow;
            smax((n.abs() - t + if n < 0.0 { dip * ink } else { 0.0 }) * 0.8, edge * 0.85, 0.2)
        };
        add(Func(at, c - V3::splat(reach), c + V3::splat(reach)), 0.03)
    }
}

/// The lid: a turned disc with the seal of the summoner on top, a rim below, ends of the cord. `n`: its upper side.
fn lid(o: &mut Vec<Op>, c: V3, m: M3, cfg: &Cfg) {
    let rad = 3.0;
    let star: Vec<V3> = (0..5).map(|i| v(0.0, 1.0, 0.0) * (1.72 * (TAU * 0.4 * f64::from(i)).cos()) + v(1.0, 0.0, 0.0) * (1.72 * (TAU * 0.4 * f64::from(i)).sin())).collect();
    let chip = m * v(-0.75, 0.75, 0.0).unit();
    let (half, up) = (cfg.pick(0.46, 0.6), cfg.pick(0.2, 0.24));
    let lw = cfg.pick(0.17, 0.27);
    let at = move |p: V3| {
        let q = m.inv(p - c);
        let r = q[0].hypot(q[1]);
        let flat = v(q[0], q[1], 0.0);
        let mut d = (r - 2.0).abs().min((r - 2.62).abs() - 0.08);
        for i in 0..5 {
            let (a, b) = (star[i], star[(i + 1) % 5]);
            let k = ((flat - a).dot(b - a) / (b - a).dot(b - a)).clamp(0.0, 1.0);
            d = d.min((flat - a - (b - a) * k).len());
        }
        let raised = up * smoothstep(lw + 0.1, lw - 0.1, d);
        // the plug that sat in the neck is on the other side
        let plate = smax((r - rad) * 0.9, smax(q[2] - half - raised, -q[2] - half, 0.0), 0.15);
        let plug = smax((r - 2.35) * 0.9, (q[2] + half + 0.3).abs() - 0.45, 0.15);
        smin(plate, plug, 0.05) * 0.9
    };
    let e = V3::splat(3.6);
    o.push(add(Func(at, c - e, c + e), 0.02));
    // a piece is broken out of the rim
    o.push(sub(Sphere(c + chip * 3.55, 0.95), 0.03));
    if !cfg.fdm {
        o.push(sub(Sphere(c + chip * 3.1 + chip.cross(m.0[2]) * 0.8, 0.5), 0.03));
    }
}

/// The demon. Returns skin parts, sharp parts that go on after the warts, and the middle of the head.
fn demon(cfg: &Cfg, jar: &Jar, hole: (f64, f64), h: f64) -> (Vec<Op>, Vec<Op>, V3) {
    let j = |x: f64, y: f64, z: f64| jar.c + v(x, y, z);
    let (mut o, mut late) = (Vec::new(), Vec::new());
    // trunk: the paunch wells over the lip, the back is hunched
    o.push(add(Ellipsoid(j(0.0, 0.0, 9.0), v(2.75, 2.6, 1.5), M3::ID), 0.1));
    o.push(add(Ellipsoid(j(-0.1, -0.65, 10.0), v(2.75, 2.6, 1.75), rot(12.0, 0.0, 0.0)), 0.5));
    o.push(add(Ellipsoid(j(-0.1, 0.1, 12.2), v(2.05, 1.65, 1.9), rot(16.0, 0.0, 0.0)), 0.8));
    o.push(add(Ellipsoid(j(-0.1, 0.35, 13.3), v(2.35, 1.4, 1.15), rot(24.0, 0.0, 0.0)), 0.5));
    late.push(sub(Sphere(j(-0.1, -3.25, 9.75), 0.3), 0.15));
    for s in [-1.0, 1.0] {
        o.push(add(Ellipsoid(j(-0.1 + s * 0.95, -1.35, 12.55), v(1.0, 0.5, 0.65), rot(18.0, s * 16.0, 0.0)), 0.25));
        // ribs
        for (i, z) in [11.75, 11.1, 10.55].into_iter().enumerate() {
            let w = 1.95 + 0.17 * i as f64;
            let rib: Vec<V3> = linspace(0.55, 2.0, 7).map(|t| j(-0.1 + s * w * t.sin(), -0.25 - (1.55 + 0.32 * i as f64) * t.cos(), z + 0.42 * (t - 0.5))).collect();
            o.push(add(taper(&rib, cfg.pick(0.22, 0.3), 0.27), 0.12));
        }
        // shoulder blade
        o.push(add(Ellipsoid(j(-0.1 + s * 1.15, 1.55, 13.0), v(0.7, 0.4, 0.95), rot(0.0, s * -20.0, 0.0)), 0.3));
    }
    // knobs down the spine
    for (i, (y, z)) in [(-0.25, 15.15), (0.85, 14.5), (1.65, 13.6), (2.0, 12.55), (2.1, 11.45), (2.35, 10.4)].into_iter().enumerate() {
        let d = v(0.0, 0.8, 0.9 - 0.22 * i as f64).unit();
        late.push(add(Cone(j(-0.1, y - 0.25, z - 0.1), j(-0.1, y, z) + d * 0.6, 0.62, cfg.pick(0.27, 0.5)), 0.12));
    }
    let hc = j(-0.15, -2.25, 15.3);
    o.push(add(limb(&[j(-0.1, 0.35, 13.3), j(-0.1, -0.7, 14.5), hc], &[1.35, 1.15, 1.3], 5), 0.4));

    // left leg: over the lip, the foot clawed into the shoulder of the jar
    let foot = jar.on(1.15, 6.55, 0.55);
    let (hip, knee) = (j(1.5, 0.0, 9.5), j(5.5, -0.9, 11.5));
    let ankle = foot + v(0.35, 0.3, 0.75);
    o.push(add(limb(&[hip, hip.lerp(knee, 0.5) + UP * 0.35, knee], &[1.45, 1.35, 0.85], 6), 0.35));
    o.push(add(limb(&[knee, knee.lerp(ankle, 0.35) + v(0.35, 0.35, 0.0), ankle], &[0.85, 0.92, 0.55], 6), 0.12));
    o.push(add(Ellipsoid(knee + v(0.15, -0.2, 0.1), v(0.82, 0.85, 0.9), M3::ID), 0.2));
    let down = (jar.on(1.0, 5.6, 0.0) - jar.on(1.12, 6.6, 0.0)).unit();
    claw(&mut o, foot, down, -(Jar::dir(1.1) + UP * 0.5), 1.05, 0.28, 0.5, 0.0, cfg);
    late.push(add(Cone(ankle + v(0.25, 0.4, 0.0), ankle + v(0.5, 1.25, 0.25), 0.42, cfg.pick(0.29, 0.54)), 0.12)); // heel spur

    // right leg: through the wall, down on the floor
    let m = jar.on(hole.0, hole.1, 0.0);
    let n = Jar::dir(hole.0);
    let (knee, ankle) = (m - n * 0.2 + UP * 0.5, m + n * 2.05 + v(-0.25, 0.0, h + 1.15 - m[2]));
    o.push(add(limb(&[m - n * 6.4 + UP * 1.6, m - n * 3.0 + UP * 1.0, knee], &[1.5, 1.4, 1.0], 4), 0.1));
    o.push(add(Ellipsoid(knee + n * 0.25, v(0.95, 0.95, 0.95), M3::ID), 0.2));
    o.push(add(limb(&[knee, knee.lerp(ankle, 0.45) + n * 0.45, ankle], &[0.95, 0.88, 0.58], 6), 0.12));
    let toe = (n + v(-0.12, -0.2, -0.1)).unit();
    claw(&mut o, ankle + toe * 0.55 - UP * 0.42, toe, -UP, 1.18, 0.16, 0.55, 0.0, cfg);
    late.push(add(Cone(ankle - n * 0.3 - UP * 0.2, ankle - n * 1.15 - UP * 0.35, 0.42, cfg.pick(0.29, 0.54)), 0.12));

    // left arm: up, the lid by its rim
    let (sh, el, wr) = (j(1.95, 0.35, 13.5), j(5.0, 1.2, 14.0), j(5.95, 0.0, 17.0));
    let arm = |o: &mut Vec<Op>, sh: V3, el: V3, wr: V3| {
        o.push(add(Sphere(sh, 1.12), 0.35));
        o.push(add(limb(&[sh, sh.lerp(el, 0.45), el], &[0.98, 0.95, 0.68], 6), 0.25));
        o.push(add(limb(&[el, el.lerp(wr, 0.35), wr], &[0.7, 0.84, cfg.pick(0.5, 0.56)], 6), 0.12));
        let back = ((el - sh).unit() + (el - wr).unit()).unit();
        o.push(add(Cone(el, el + back * 1.15, 0.52, cfg.pick(0.29, 0.54)), 0.12)); // spur
        // sinew on the forearm
        let side = (wr - el).cross(back).unit();
        o.push(add(taper(&[el.lerp(wr, 0.12) + side * 0.5, el.lerp(wr, 0.5) + side * 0.62, el.lerp(wr, 0.95) + side * 0.3], 0.24, 0.18), 0.12));
    };
    arm(&mut o, sh, el, wr);
    let tilt = rot(0.0, 16.0, 0.0) * rot(72.0, 0.0, 0.0); // the seal to the front, a little up
    let palm = wr + v(0.1, -0.15, 0.75);
    let up = tilt.0[1];
    claw(&mut late, palm, up, -tilt.0[2], 1.08, 0.12, 0.42, -1.0, cfg);
    lid(&mut late, palm + up * 3.35 - tilt.0[2] * cfg.pick(0.75, 0.95), tilt, cfg);

    // right arm: hauls half of the contract away from the teeth
    let (sh, el, wr) = (j(-2.15, 0.2, 13.4), j(-5.1, 0.6, 12.0), j(-5.7, -2.9, 13.1));
    arm(&mut o, sh, el, wr);
    let fist = wr + v(-0.05, -0.75, 0.1);
    let across = v(0.75, -0.55, -0.25).unit();
    claw(&mut late, fist, v(0.1, -1.0, 0.1), -UP, 1.05, 0.72, 0.25, 1.0, cfg);
    late.push(Page { c: fist + v(0.05, -1.05, -0.25), r: M3([across.perp(UP), UP.cross(across.perp(UP)), UP]) * rot(8.0, 12.0, 0.0), half: 1.5, long: 4.0, wave: 0.5, torn: 1.0 }.op(cfg));

    // head cocked toward the hand that pulls
    let r = rot(0.0, 0.0, -9.0) * rot(-7.0, 0.0, 0.0) * rot(0.0, 9.0, 0.0);
    head(&mut o, &mut late, hc, r, cfg);
    let bite = hc + r * v(1.05, -1.9, -0.62) * K;
    late.push(Page { c: bite, r: r * rot(4.0, 6.0, 22.0), half: 1.25, long: 4.3, wave: 0.4, torn: -1.0 }.op(cfg));

    // tail: over the lip behind, round the shoulder of the jar, the barb out to the left
    let tail = spline(&[j(0.3, 1.6, 9.6), jar.on(2.9, 8.7, 0.9), jar.on(2.55, 7.2, 0.75), jar.on(2.1, 5.2, 0.7), jar.on(1.75, 3.6, 0.9), jar.on(1.45, 2.7, 1.3), jar.on(1.12, 2.7, 1.5)], 7);
    o.push(add(taper(&tail, 1.0, cfg.pick(0.42, 0.52)), 0.3));
    let (t0, d) = (tail[tail.len() - 1], (tail[tail.len() - 1] - tail[tail.len() - 3]).unit());
    let wide = UP.perp(d);
    let t = cfg.pick(0.8, 1.2);
    late.push(add(FlatCone::new(t0 + d * 0.3, t0 + d * 2.3, 1.0, cfg.pick(0.27, 0.5), t, wide).rounded(0.22), 0.1));
    for s in [-1.0, 1.0] {
        late.push(add(FlatCone::new(t0 + d * 0.4 + wide * (0.55 * s), t0 - d * 0.55 + wide * (1.35 * s), 0.42, cfg.pick(0.27, 0.5), t, wide).rounded(0.22), 0.1));
    }
    (o, late, hc)
}

// ---------------------------------------------------------------- scene

/// Points and heights of the five candles on the circle (angle in degrees from the front, height).
const CANDLES: [(f64, f64); 4] = [(62.0, 3.4), (128.0, 4.6), (-162.0, 3.0), (-98.0, 4.0)];
const CIRCLE: f64 = 9.55;

fn candle(o: &mut Vec<Op>, foot: V3, up: V3, tall: f64, lit: bool, seed: u64, cfg: &Cfg) {
    let up = up.unit();
    let m = basis(up, v(0.3, 1.0, 0.2));
    let r = cfg.pick(0.72, 0.8);
    o.push(add(Cone(foot, foot + up * tall, r * 1.06, r), 0.1));
    o.push(sub(Sphere(foot + up * (tall + 1.0), 0.75), 0.05));
    let mut g = Rng::new(seed);
    for i in 0..5 {
        let a = TAU * f64::from(i) / 5.0 + g.uniform(-0.4, 0.4);
        let q = foot + (m.0[0] * a.cos() + m.0[1] * a.sin()) * (r * 0.98);
        let ln = g.uniform(0.35, 0.95) * tall;
        o.push(add(RoundCone(q + up * (tall + 0.1), q + up * (tall - ln), 0.2, 0.32), 0.06));
    }
    if lit {
        let q = foot + up * (tall + 0.5);
        o.push(add(Tube::new(&[q - up * 0.5, q + up * 0.35, q + up * 1.1 + v(0.12, 0.0, 0.0), q + up * 1.9 + v(0.0, 0.1, 0.0)], &[0.4, 0.56, cfg.pick(0.42, 0.52), cfg.pick(0.28, 0.5)], true), 0.04));
    } else {
        o.push(add(Cone(foot + up * tall, foot + up * (tall + 0.9) + v(0.1, 0.0, 0.05), 0.24, 0.24), 0.05));
    }
}

/// The floor: flagstones with the painted circle, whose lines follow the relief.
fn floor(h: f64, r_top: f64, cfg: &Cfg) -> Op {
    let stones = heightfield(Style::Flagstone, SEED);
    let mut lines: Vec<(V3, V3)> = Vec::new();
    for i in 0..20 {
        let t = TAU * (f64::from(i) + 0.5) / 20.0;
        let (out, side) = (Jar::dir(t), v(t.cos(), t.sin(), 0.0));
        for s in SIGNS[(i as usize * 5 + 2) % SIGNS.len()] {
            let at = |x: f64, y: f64| out * (CIRCLE + 0.02 + 0.55 * y) + side * (0.55 * x);
            lines.push((at(s[0], s[1]), at(s[2], s[3])));
        }
    }
    let (lw, rise) = (cfg.pick(0.17, 0.24), cfg.pick(0.2, 0.26));
    let signs = !cfg.fdm;
    let at = move |p: V3| {
        let r = p[0].hypot(p[1]);
        let top = -0.15 + (stones(p[0], p[1]) + 0.15) * ((r_top - 0.15 - r) / 0.9).clamp(0.0, 1.0);
        let q = v(p[0], p[1], 0.0);
        let mut d = ((r - CIRCLE - 1.05).abs()).min((r - CIRCLE + 1.05).abs()) - 0.05;
        if signs && (r - CIRCLE).abs() < 1.0 {
            for (a, b) in &lines {
                let k = ((q - *a).dot(*b - *a) / (*b - *a).dot(*b - *a)).clamp(0.0, 1.0);
                d = d.min((q - *a - (*b - *a) * k).len());
            }
        }
        let paint = rise * smoothstep(lw + 0.1, lw - 0.1, d);
        smax((p[2] - h - top - paint) * 0.75, r - r_top + 0.15, 0.1)
    };
    let e = v(r_top, r_top, 0.0);
    add(Func(at, -e + UP * (h - 0.6), e + UP * (h + 1.0)), 0.0)
}

/// Shard of the jar lying on the floor: a bent plate with broken edges.
fn shard(o: &mut Vec<Op>, c: V3, r: M3, s: f64, seed: u64, cfg: &Cfg) {
    let mut g = Rng::new(seed);
    let cut: Vec<(f64, f64)> = (0..5).map(|i| (TAU * (f64::from(i) + g.uniform(-0.28, 0.28)) / 5.0, s * g.uniform(0.6, 1.05))).collect();
    let half = cfg.pick(0.36, 0.56);
    let at = move |p: V3| {
        let q = r.inv(p - c);
        let edge = cut.iter().map(|(a, d)| q[0] * a.cos() + q[1] * a.sin() - d).fold(f64::NEG_INFINITY, f64::max);
        let bow = 0.1 * (q[0] * q[0] + 0.4 * q[1] * q[1]);
        smax((q[2] + bow).abs() - half, edge, 0.08)
    };
    let e = V3::splat(1.8 * s + 0.6);
    o.push(add(Func(at, c - e, c + e), 0.05));
}

/// The hat of the summoner: a crumpled cone, a limp brim, a band with a buckle, stars.
fn hat(o: &mut Vec<Op>, c: V3, r: M3, cfg: &Cfg) {
    let p = |x: f64, y: f64, z: f64| c + r * v(x, y, z);
    let felt = Arc::new(Noise3::new(1.1, SEED + 8));
    let half = cfg.pick(0.34, 0.52);
    let brim = move |q: V3| {
        let q = r.inv(q - c);
        let a = q[1].atan2(q[0]);
        let rr = q[0].hypot(q[1]);
        let bow = (rr / 2.8).powi(2) * (0.32 * (2.0 * a + 0.6).sin() + 0.18 * (3.0 * a).cos());
        smax((q[2] - bow).abs() * 0.85 - half, rr - 2.7 - 0.1 * (3.0 * a + 1.0).sin(), 0.2)
    };
    o.push(add(Func(brim, c - V3::splat(3.4), c + V3::splat(3.4)), 0.06));
    let cone = spline(&[p(0.0, 0.0, 0.1), p(0.05, 0.05, 1.5), p(0.35, 0.2, 2.8), p(1.25, 0.45, 3.7), p(2.2, 0.45, 3.55), p(2.65, 0.4, 2.7)], 6);
    let n = cone.len();
    let rs: Vec<f64> = (0..n).map(|i| interp(i as f64 / (n - 1) as f64, &[0.0, 0.2, 0.4, 0.6, 0.8, 1.0], &[1.7, 1.42, 1.1, 0.82, 0.58, cfg.pick(0.36, 0.55)])).collect();
    let nz = felt.clone();
    o.push(add(Displace(Tube::new(&cone, &rs, true), move |q| 0.12 * nz.at(q), 0.12), 0.18));
    // creases where the cone is bent
    for (i, s) in [(9, 1.0), (13, -1.0), (16, 1.0), (20, 1.0)] {
        let d = (cone[i + 1] - cone[i]).unit();
        let m = basis(d, UP);
        let pts: Vec<V3> = linspace(-1.1, 1.3, 8).map(|t| cone[i] + (m.0[0] * (t.sin() * s) + m.0[1] * t.cos()) * (rs[i] + 0.05) + d * (0.25 * t)).collect();
        o.push(sub(taper(&pts, 0.2, 0.12), 0.12));
    }
    let band: Vec<V3> = linspace(0.0, TAU, 25).map(|t| p(1.62 * t.cos(), 1.62 * t.sin(), 0.62)).collect();
    o.push(add(even(&band, cfg.pick(0.27, 0.34)), 0.04));
    let q = p(-0.55, -1.62, 0.65);
    let m = basis((q - p(0.0, 0.0, 0.65)).unit(), r * UP);
    let corner = |x: f64, y: f64| q + m.0[0] * (0.52 * x) + m.0[1] * (0.45 * y) + m.0[2] * 0.12;
    o.push(add(even(&[corner(-1.0, -1.0), corner(1.0, -1.0), corner(1.0, 1.0), corner(-1.0, 1.0), corner(-1.0, -1.0)], cfg.pick(0.24, 0.42)), 0.02));
}

/// The scene round the jar.
fn scene(cfg: &Cfg, h: f64) -> Vec<Op> {
    let a = |x: f64, y: f64, z: f64| v(x, y, h + z);
    let mut o = Vec::new();
    for (i, (deg, tall)) in CANDLES.into_iter().enumerate() {
        let q = Jar::dir(f64::to_radians(deg)) * CIRCLE;
        o.push(add(Ellipsoid(a(q[0], q[1], 0.25), v(1.35, 1.2, 0.4), rot(0.0, 0.0, 40.0 * i as f64)), 0.1)); // spilled wax
        candle(&mut o, a(q[0], q[1], 0.2), UP + v(0.02, 0.03, 0.0), tall, true, SEED + 20 + i as u64, cfg);
    }
    // the fifth, kicked over
    let d = v(-0.9, 0.38, 0.0).unit();
    candle(&mut o, a(-6.1, -7.6, 0.85), d, 2.6, false, SEED + 30, cfg);
    // shards, thrown out from the hole
    for (i, (x, y, z, s, rx, ry, rz)) in [
        (-0.9, -6.2, 0.55, 1.35, 12.0, -8.0, 20.0),
        (-1.7, -9.3, 0.5, 1.0, -10.0, 6.0, 70.0),
        (-7.6, -3.4, 0.6, 1.25, 8.0, 18.0, 130.0),
        (1.3, -8.4, 0.45, 0.75, 6.0, -10.0, 200.0),
        (-9.0, -5.6, 0.45, cfg.pick(0.7, 0.95), -8.0, 8.0, 260.0),
    ]
    .into_iter()
    .enumerate()
    {
        shard(&mut o, a(x, y, z), rot(rx, ry, rz), s, SEED + 40 + i as u64, cfg);
    }
    hat(&mut o, a(5.2, -6.2, 1.2), rot(0.0, 0.0, -28.0) * rot(7.0, 9.0, 0.0), cfg);
    // the wand, snapped
    let r = cfg.pick(0.34, 0.5);
    for (p, q) in [(a(1.2, -10.4, 0.6), a(3.9, -9.9, 0.6)), (a(-3.0, -10.6, 0.6), a(0.4, -10.9, 0.55))] {
        o.push(add(Cone(p, q, r * 0.9, r * 1.05), 0.04));
    }
    o.push(add(Sphere(a(3.9, -9.9, 0.7), 0.6), 0.05));
    o
}

/// Warts of a toad: low domes, most of them small, set on the surface of the field.
fn warts(f: &mut Field, spots: &[(V3, V3, f64)], cfg: &Cfg) {
    let mut g = Rng::new(SEED + 60);
    let mut ops = Vec::new();
    for &(c, e, n) in spots {
        for _ in 0..n as usize {
            let d = g.normal3(0.0, 1.0).unit();
            let r = cfg.pick(0.15, 0.3) + cfg.pick(0.24, 0.16) * g.unit().powi(3);
            let from = c + e * g.uniform(-1.0, 1.0);
            if let Some(q) = f.surface_point(from, d, 3.0) {
                ops.push(add(Sphere(q - d * (0.5 * r), r), 0.1));
            }
        }
    }
    f.apply_each(&ops);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, r_top) = base_dims(DIAM);
    let jar = Jar { c: v(0.3, 2.5, h + 0.1) };
    let hole = (-0.62, 3.8);
    let mut set = vec![floor(h, r_top, cfg)];
    set.extend(scene(cfg, h));
    let mut pot = Vec::new();
    jar.ops(&mut pot, hole, cfg);
    chain(&mut pot, &jar, 0.18, TAU - 1.3, cfg);
    set.extend(pot);
    let (skin, late, head) = demon(cfg, &jar, hole, h);

    // three fields on one grid: the scene, the demon with its warts, then both
    let (lo, hi) = (v(-r_top - 0.4, -r_top - 0.4, h - 1.2), v(r_top + 0.4, r_top + 0.4, h + 25.0));
    let mut f = Field::new(lo, hi, cfg.vox(0.115));
    f.apply_ops(&set);
    let mut b = Field::new(lo, hi, cfg.vox(0.115));
    b.apply_ops(&skin);
    let j = |x: f64, y: f64, z: f64| jar.c + v(x, y, z);
    let few = cfg.pick(1.0, 0.45);
    let spots = [
        (j(-0.1, 0.4, 12.6), v(1.2, 0.3, 0.6), 80.0 * few),
        (j(-0.1, -0.4, 10.0), v(1.6, 0.5, 0.3), 60.0 * few),
        (head + v(0.0, 0.5, 0.8), v(0.8, 0.4, 0.2), 60.0 * few),
        (j(3.6, -0.4, 10.6), v(1.4, -0.3, 0.7), 40.0 * few),
        (j(3.4, 0.8, 13.7), v(1.2, 0.3, 0.2), 26.0 * few),
        (j(5.5, 0.5, 15.5), v(0.4, 0.5, 1.0), 14.0 * few),
        (j(-3.3, -4.4, 2.4), v(0.4, 0.6, 0.6), 22.0 * few),
        (j(5.2, -0.8, 9.2), v(0.2, 0.2, 1.0), 16.0 * few),
        (j(3.2, 5.2, 6.5), v(1.6, 0.5, 1.8), 30.0 * few),
        (j(-3.5, 0.3, 12.7), v(1.2, -0.2, 0.5), 26.0 * few),
    ];
    warts(&mut b, &spots, cfg);
    b.apply_ops(&late);
    f.d.iter_mut().zip(&b.d).for_each(|(a, b)| *a = smin(f64::from(*a), f64::from(*b), 0.05) as f32);
    f.map(|p, d| d.max(h - 0.6 - p[2]).max(p[0].hypot(p[1]) - (r_top - 0.15)));
    f.fill_voids();
    let crown = f.surface_point(head, UP, 8.0).map_or(0.0, |p| p[2] - h);
    let solid = bevel_base(DIAM, cfg).union(&f.to_solid()?);
    let mut parts = solid.decompose();
    if parts.len() > 1 {
        parts.retain(|p| p.volume() > 1.0);
    }
    Ok(Built { pieces: vec![("", Manifold::batch_union(&parts))], info: vec![("height", crown)] })
}

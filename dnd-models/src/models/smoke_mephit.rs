//! Smoke Mephit, Small, 25 mm base: the idler among the mephits. It lounges on a chimney stack, its back against the
//! pot, one hand behind its head, a stolen pipe in the other, and blows a smoke ring. The sweep has fled: his brush
//! leans on the stack, his hat lies on the tiles, and his cat arches its back on the ridge.
use crate::bases::{base_dims, bevel_base};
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
const SEED: u64 = 1990;

/// Ridge of the roof: its y and its height over the base; the slope of both sides.
const RIDGE: (f64, f64) = (2.0, 3.0);
const SLOPE: f64 = 0.2;
/// Chimney stack: center, half widths, height over the base.
const STACK: (f64, f64) = (0.3, 2.6);
const HALF: (f64, f64) = (3.8, 3.4);
const TOP: f64 = 8.2;
/// Chimney pot: center and height of its rim over the base.
const POT: (f64, f64, f64) = (0.7, 4.3, 13.0);

/// Repeatable value from 0 to 1 for a tile or brick.
fn chance(i: f64, j: f64) -> f64 {
    ((i * 12.9898 + j * 78.233 + 3.1).sin() * 43758.5453).rem_euclid(1.0)
}

/// Height of the bare roof at y.
fn roof_z(y: f64) -> f64 {
    RIDGE.1 - SLOPE * (y - RIDGE.0).abs()
}

// ---------------------------------------------------------------- roof and chimney

/// Courses of round-ended tiles, each lapping over the one below.
fn roof(h: f64, r_top: f64, cfg: &Cfg) -> Op {
    let (len, wide) = cfg.choose((2.15, 2.0), (2.7, 2.6));
    let (groove, eaves, round) = (cfg.pick(0.2, 0.1), cfg.pick(0.22, 0.05), cfg.pick(0.12, 0.4));
    let (lift, soft) = (cfg.pick(0.5, 0.36), cfg.pick(0.16, 0.4));
    let at = move |p: V3| {
        let t = (p[1] - RIDGE.0).abs();
        let side = if p[1] > RIDGE.0 { 40.0 } else { 0.0 };
        let mut top = 0.0f64;
        let n0 = (t / len).floor();
        for n in [n0 - 1.0, n0] {
            let a = p[0] / wide + 0.5 * n.rem_euclid(2.0) + 0.21;
            let col = a.round();
            let (u, c) = (a - col, chance(n + side, col));
            let slip = if c > 0.93 { 0.55 } else { 0.22 * (c - 0.5) };
            let s = t - n * len - slip;
            let end = len + 0.45 - 1.05 * (1.0 - (1.0 - (2.0 * u).powi(2)).max(0.0).sqrt());
            let edge = smoothstep(0.0, soft, end - s) * smoothstep(0.0, 0.45 * soft, 0.485 - u.abs());
            let z = 0.1 + lift * (s / len).clamp(0.0, 1.3) + 0.12 * (chance(col, n + side + 9.0) - 0.5) - 0.12 * (2.0 * u).powi(2);
            top = top.max(z * edge);
        }
        let r = p[0].hypot(p[1]);
        let fall = smoothstep(r_top - 0.1, r_top - 0.7, r);
        // under the tiles, the brick wall of the house
        let row = ((p[2] - h) / 0.95).floor();
        let a = p[1].atan2(p[0]) * r_top / 2.2 + 0.5 * row.rem_euclid(2.0);
        let joint = ((a - a.round()).abs() * 2.2).min(((p[2] - h) / 0.95 - ((p[2] - h) / 0.95).round()).abs() * 0.95);
        let eave = smoothstep(0.35, 0.55, roof_z(p[1]) + h - p[2]);
        let wall = r - r_top + 0.15 + eave * (eaves + groove * smoothstep(0.24, 0.1, joint));
        smax((p[2] - h - roof_z(p[1]) - top * fall) * 0.7, wall * 0.9, round)
    };
    let e = v(r_top, r_top, 0.0);
    add(Func(at, -e + UP * (h - 0.6), e + UP * (h + RIDGE.1 + 1.0)), 0.0)
}

/// Half-round tiles along the ridge, each end over the next.
fn ridge(o: &mut Vec<Op>, h: f64, r_top: f64) {
    let mut x = -r_top - 1.0;
    let mut i = 0.0;
    while x < r_top {
        let dy = 0.16 * (chance(i, 5.0) - 0.5);
        let z = h + RIDGE.1 + 0.02;
        o.push(add(Cone(v(x + 0.75, RIDGE.0 + dy, z - 0.12), v(x + 2.1, RIDGE.0, z), 0.72, 0.95), 0.0));
        o.push(add(Ring(v(x + 2.35, RIDGE.0, z), v(1.0, 0.0, 0.0), 0.82, 0.25), 0.05));
        x += 2.55;
        i += 1.0;
    }
}

/// The stack: bricks in stretcher bond, two courses that step out at the top.
fn stack(h: f64, cfg: &Cfg) -> Op {
    let (course, long) = cfg.choose((1.02, 2.3), (1.45, 3.0));
    let (gap, deep, soft) = (cfg.pick(0.13, 0.14), cfg.pick(0.2, 0.22), cfg.pick(0.12, 0.32));
    let nz = Noise3::new(0.7, SEED + 1);
    let at = move |p: V3| {
        let q = v(p[0] - STACK.0, p[1] - STACK.1, p[2] - h);
        let below = (TOP - q[2]) / course;
        let row = below.floor();
        let out = if row < 1.0 { 0.55 } else if row < 2.0 { 0.28 } else { 0.0 };
        let (dx, dy) = (q[0].abs() - HALF.0, q[1].abs() - HALF.1);
        // the face the point is in front of, and the place along it
        let (u, face) = if dx > dy { (q[1], 1.0 + q[0].signum()) } else { (q[0], 4.0 + q[1].signum()) };
        let a = u / long + 0.5 * row.rem_euclid(2.0) + 0.12 * face;
        let brick = a.floor();
        let joint = ((a - brick).min(1.0 - a + brick) * long).min((below - row).min(1.0 - below + row) * course);
        let c = chance(brick + 7.0 * face, row);
        let relief = deep * smoothstep(gap + soft, gap - 0.04, joint) - 0.17 * (c - 0.5) + if c > 0.94 { 0.22 } else { 0.0 } + 0.05 * nz.at(p);
        let wall = smax(dx, dy, 1.25 * soft) - out;
        // on top the joints run between the bricks of the cap
        let seam = (0.35 * smoothstep(gap + 0.12, gap - 0.04, ((q[0] / 1.9 + 0.3).rem_euclid(1.0) - 0.5).abs() * 1.9)) * deep;
        smax((wall + relief) * 0.8, (q[2] - TOP + seam + 0.05 * nz.at(p * 1.3)) * 0.9, 0.18)
    };
    let e = v(HALF.0 + 0.9, HALF.1 + 0.9, 0.0);
    let c = v(STACK.0, STACK.1, h);
    add(Func(at, c - e - UP * 0.6, c + e + UP * (TOP + 0.4)), 0.12)
}

/// The clay pot, open at the top.
fn pot(o: &mut Vec<Op>, h: f64, cfg: &Cfg) {
    let c = |z: f64| v(POT.0, POT.1, h + z);
    o.push(add(Cone(c(TOP - 0.2), c(POT.2 - 0.6), 2.15, 1.75), 0.1));
    o.push(add(Ring(c(TOP + 0.25), UP, 2.1, 0.45), 0.25)); // mortar
    o.push(add(Ring(c(POT.2 - 1.6), UP, 1.72, cfg.pick(0.27, 0.35)), 0.08));
    o.push(sub(Sphere(c(POT.2 + 2.2), 1.95), 0.05));
    o.push(add(Ring(c(POT.2 - 0.1), UP, 1.65, 0.48), 0.1));
}

// ---------------------------------------------------------------- smoke

/// Billowing smoke along a line: heads of cloud on a core, small ones on the large ones, with sharp creases between.
pub(crate) fn billow(o: &mut Vec<Op>, line: &[V3], r: impl Fn(f64) -> f64, seed: u64, cfg: &Cfg) {
    let mut g = Rng::new(seed);
    let n = line.len();
    let at = |i: usize| i as f64 / (n - 1) as f64;
    let core: Vec<f64> = (0..n).map(|i| r(at(i)) * 0.74).collect();
    o.push(add(Tube::new(line, &core, true), 0.05));
    let mut turn = 0.0;
    let (mut gone, mut last) = (1e9, line[0]);
    for (i, &c) in line.iter().enumerate() {
        gone += (c - last).len();
        last = c;
        let big = r(at(i));
        if gone < 0.55 * big {
            continue;
        }
        gone = 0.0;
        let d = (line[(i + 1).min(n - 1)] - line[i.saturating_sub(1)]).unit();
        let m = basis(d, v(0.3, 1.0, 0.1));
        turn += 0.95; // heads of one row stand between those of the last
        for k in 0..3 {
            let a = turn + TAU / 3.0 * f64::from(k) + g.uniform(-0.3, 0.3);
            let out = m.0[0] * a.cos() + m.0[1] * a.sin();
            let s = big * g.uniform(0.46, 0.66);
            let q = c + out * (big * 0.66);
            o.push(add(Sphere(q, s), 0.09));
            for _ in 0..cfg.choose(3, 2) {
                let e = (out * 1.1 + d * 0.25 + g.normal3(0.0, 0.62)).unit();
                let t = (s * g.uniform(0.5, 0.72)).max(cfg.pick(0.32, 0.5));
                o.push(add(Sphere(q + e * (s * 0.66), t), 0.07));
            }
        }
    }
}

/// A wisp that ends in a curl. `n`: the axis it curls about.
fn curl(o: &mut Vec<Op>, start: &[V3], n: V3, r0: f64, r1: f64, size: f64, turns: f64, k: f64) {
    let m = start.len();
    let d = (start[m - 1] - start[m - 2]).unit();
    let n = n.perp(d);
    let side = n.cross(d);
    let c = start[m - 1] + side * size;
    let mut pts = spline(start, 8);
    pts.extend(linspace(0.05, 1.0, 26).map(|t| {
        let (a, s) = (TAU * turns * t, size * (1.0 - 0.62 * t));
        c + d * (s * a.sin()) - side * (s * a.cos())
    }));
    o.push(add(taper(&pts, r0, r1), k));
}

// ---------------------------------------------------------------- the mephit

/// Hand or foot of three clawed digits: the palm at c, digits along `fwd`, bent toward `palm` by `bend` at each joint.
#[allow(clippy::too_many_arguments)]
pub(crate) fn claw(o: &mut Vec<Op>, c: V3, fwd: V3, palm: V3, s: f64, bend: f64, spread: f64, thumb: f64, cfg: &Cfg) {
    let m = basis(fwd, palm);
    let [x, n, f] = m.0;
    o.push(add(Ellipsoid(c, v(0.8, 0.5, 0.92) * s, m), 0.2));
    let r = cfg.pick(0.35, 0.52);
    let mut digit = |a: V3, d: V3, ln: f64, bend: f64| {
        let to = |k: f64| d * (k * bend).cos() + n * (k * bend).sin();
        let b = a + to(0.0) * (0.95 * ln);
        let e = b + to(1.0) * (0.8 * ln);
        let t = e + to(2.1) * (0.9 * ln);
        o.push(add(Tube::new(&[a, b, e], &[r * 1.1, r, r * 0.92], true), 0.1));
        o.push(add(Sphere(b - n * 0.06, r * 1.2), 0.08));
        o.push(add(Sphere(e - n * 0.04, r * 1.1), 0.05));
        o.push(add(Tube::new(&[e, e.lerp(t, 0.5) - n * 0.1, t], &[r * 0.98, r * cfg.pick(0.82, 0.97), cfg.pick(0.24, 0.5)], true), 0.02));
    };
    for i in [-1.0, 0.0, 1.0] {
        digit(c + x * (0.54 * i * s) + f * (0.45 * s), (f + x * (spread * i)).unit(), s * if i == 0.0 { 1.08 } else { 0.95 }, bend);
    }
    if thumb != 0.0 {
        digit(c + x * (0.55 * thumb * s) - f * (0.2 * s), (x * thumb + f * 0.5 + n * 0.5).unit(), 0.75 * s, bend.max(0.3));
    }
}

/// Arm or leg of two bones with a swelling muscle on each and a bony joint.
pub(crate) fn bones(o: &mut Vec<Op>, a: V3, b: V3, c: V3, r: [f64; 4], cfg: &Cfg) {
    let bend = ((b - a).unit() + (b - c).unit()).unit(); // the way the joint points
    let r = r.map(|r| r.max(cfg.pick(0.42, 0.52)));
    o.push(add(limb(&[a, a.lerp(b, 0.4) - bend * 0.12, b], &[r[0], r[1], r[2] * 0.88], 6), 0.3));
    o.push(add(limb(&[b, b.lerp(c, 0.35) - bend * 0.1, c], &[r[2] * 0.88, r[2] * 1.12, r[3]], 6), 0.12));
    o.push(add(Ellipsoid(b + bend * 0.2, v(0.75, 0.75, 0.85) * r[2], M3::ID), 0.12));
    let s = (c - b).cross(bend).unit();
    for q in [-1.0, 1.0] {
        o.push(add(taper(&[a.lerp(b, 0.3) + s * (q * r[1] * 0.55), b + s * (q * r[2] * 0.62), b.lerp(c, 0.4) + s * (q * r[2] * 0.75)], 0.3, 0.2), 0.16));
    }
}

/// Wing: root, elbow, wrist, the tips of three fingers, and where the skin meets the back.
pub(crate) fn wing(o: &mut Vec<Op>, root: V3, el: V3, wr: V3, tips: [V3; 3], low: V3, cfg: &Cfg) {
    let t = cfg.pick(0.31, 0.5);
    o.push(add(limb(&[root, root.lerp(el, 0.5) + UP * 0.35, el], &[0.85, 0.72, 0.55], 5), 0.25));
    o.push(add(limb(&[el, el.lerp(wr, 0.5) + v(0.0, 0.25, 0.0), wr], &[0.55, 0.55, 0.45f64.max(t)], 5), 0.12));
    o.push(add(Sphere(el, 0.66), 0.12));
    o.push(add(Sphere(wr, 0.6), 0.12));
    let up = (wr - el).unit();
    o.push(add(Tube::new(&[wr, wr + up * 0.8 - v(0.0, 0.35, 0.0), wr + up * 1.3 - v(0.0, 1.1, 0.0)], &[0.5, 0.42, cfg.pick(0.26, 0.5)], true), 0.08));
    let back = v(0.0, 1.0, 0.0);
    let finger = |tp: V3| spline(&[wr, wr.lerp(tp, 0.5) + back * 0.75 + UP * 0.45, tp], 7);
    let mut ribs: Vec<Vec<V3>> = tips.iter().map(|&t| finger(t)).collect();
    for f in &ribs {
        o.push(add(taper(f, 0.45f64.max(t), cfg.pick(0.32, 0.5)), 0.08));
        for i in [5, 10] {
            o.push(add(Sphere(f[i], cfg.pick(0.44, 0.56)), 0.12));
        }
    }
    ribs.push(spline(&[wr, el, root.lerp(low, 0.5) + back * 0.3, low], 5));
    for (i, w) in ribs.windows(2).enumerate() {
        let sag = back * 0.7;
        if i == 2 {
            // the skin between the last finger and the body hangs from the arm
            let (a, b) = (spline(&[el, el.lerp(w[0][14], 0.5), w[0][14]], 7), spline(&[root, root.lerp(low, 0.5) + back * 0.2, low], 7));
            o.push(add(Sheet::new(&a, &b, 0.3, sag, t), 0.06));
            o.push(add(Sheet::new(&w[0], &spline(&[el, el.lerp(w[0][14], 0.5), w[0][14]], 7), 0.0, sag * 0.2, t), 0.06));
        } else {
            o.push(add(Sheet::new(&w[0], &w[1], 0.26, sag, t), 0.06));
        }
    }
}

/// The head, -y of `r` to the front: cheeks blown up, lips pushed out round the smoke, lids half shut.
fn head(o: &mut Vec<Op>, late: &mut Vec<Op>, c: V3, r: M3, cfg: &Cfg) {
    let p = |x: f64, y: f64, z: f64| c + r * v(x, y, z);
    let e = |x: f64, y: f64, z: f64, q: V3, t: M3| Ellipsoid(p(x, y, z), q, r * t);
    let id = M3::ID;
    o.push(add(e(0.0, 0.35, 0.6, v(1.85, 1.95, 1.6), id), 0.4));
    o.push(add(e(0.0, -0.75, -0.55, v(1.35, 1.3, 1.1), id), 0.4)); // muzzle
    o.push(add(Tube::new(&[p(0.0, -0.9, -1.3), p(0.0, -1.75, -1.75), p(0.0, -2.35, -1.95)], &[0.85, 0.6, cfg.pick(0.42, 0.52)], true), 0.3)); // chin
    // lips round the O
    let m = p(0.0, -2.15, -0.75);
    let f = r * v(0.0, -1.0, 0.12).unit();
    late.push(add(Cone(p(0.0, -1.2, -0.75), m, 1.0, 0.72), 0.35));
    late.push(add(Ring(m + f * 0.18, f, 0.55, cfg.pick(0.32, 0.46)), 0.12));
    late.push(sub(Cone(m - f * 0.7, m + f * 1.0, 0.3, cfg.pick(0.46, 0.38)), 0.06));
    for s in [-1.0, 1.0] {
        o.push(add(Sphere(p(s * 1.2, -0.95, -0.55), 0.88), 0.22)); // blown-up cheek
        // eye: a sleepy ball, slit pupil, heavy upper lid, bag below
        let (q, look) = (p(s * 0.82, -1.3, 0.55), r * v(s * 0.12, -1.0, -0.12).unit());
        late.push(sub(Sphere(q + look * 0.2, 0.78), 0.1));
        late.push(add(Sphere(q, 0.68), 0.02));
        late.push(sub(Cone(q + look * 0.66 + r * UP * 0.1, q + look * 0.6 - r * UP * 0.42, 0.2, 0.17), 0.0));
        let up = r * v(s * 0.1, -0.35, 1.0).unit();
        let lid = move |x: V3| smax((x - q).len() - 0.92, 0.02 - (x - q).dot(up), 0.08);
        late.push(add(Func(lid, q - V3::splat(1.0), q + V3::splat(1.0)), 0.06));
        let bag = linspace(-1.0, 1.0, 9).map(|t| p(s * 0.82 + 0.72 * t, -1.78 + 0.35 * t * t, 0.0 + 0.28 * t * t)).collect::<Vec<_>>();
        late.push(add(even(&bag, 0.2), 0.14));
        let brow = spline(&[p(s * 0.2, -1.95, 0.95), p(s * 0.75, -1.8, 1.55), p(s * 1.4, -1.2, 1.6), p(s * 1.9, -0.4, 1.95)], 5);
        late.push(add(taper(&brow, 0.36, cfg.pick(0.3, 0.45)), 0.25));
        // ear: long, cupped, swept back
        let (e0, e1, e2) = (p(s * 1.55, 0.35, 0.25), p(s * 2.7, 0.85, 0.7), p(s * 4.0, 1.7, 1.35));
        let th = cfg.pick(0.85, 1.35);
        late.push(add(FlatCone::new(e0, e1, 0.65, 0.95, th, r * UP).rounded(0.26), 0.25));
        late.push(add(FlatCone::new(e1, e2, 0.95, cfg.pick(0.3, 0.5), th, r * UP).rounded(0.26), 0.1));
        let cup = r * v(s * 0.35, -1.0, 0.0).unit() * (th * 0.55 + 0.12);
        late.push(sub(RoundCone(e0.lerp(e1, 0.55) + cup, e1.lerp(e2, 0.6) + cup, 0.5, 0.2), 0.1));
        // horn: out of the brow, back and up, ringed
        let horn = spline(&[p(s * 0.95, -0.55, 1.7), p(s * 1.5, 0.0, 2.75), p(s * 1.75, 1.05, 3.45), p(s * 1.45, 2.1, 3.65)], 7);
        let n = horn.len();
        let w = |i: usize| 0.62 + (cfg.pick(0.24, 0.52) - 0.62) * (i as f64 / (n - 1) as f64).powf(1.2);
        late.push(add(Tube::new(&horn, &(0..n).map(w).collect::<Vec<_>>(), true), 0.12));
        if !cfg.fdm {
            for i in (3..17).step_by(2) {
                late.push(add(Ring(horn[i], (horn[i + 1] - horn[i - 1]).unit(), w(i) - 0.05, 0.15), 0.06));
            }
        }
    }
    // a long hooked nose
    late.push(add(Tube::new(&[p(0.0, -1.55, 0.85), p(0.0, -2.5, 0.45), p(0.0, -2.95, -0.1), p(0.0, -2.85, -0.4)], &[0.34, 0.46, 0.44, cfg.pick(0.28, 0.45)], true), 0.15));
    for s in [-1.0, 1.0] {
        late.push(add(Sphere(p(s * 0.36, -2.45, -0.02), 0.32), 0.1));
    }
}

/// The body on the stack. Returns skin, sharp parts, smoke, and the middle of the head.
fn mephit(cfg: &Cfg, h: f64) -> (Vec<Op>, Vec<Op>, Vec<Op>, V3) {
    let j = |x: f64, y: f64, z: f64| v(x, y, h + z);
    let (mut o, mut late, mut smoke) = (Vec::new(), Vec::new(), Vec::new());
    // trunk: sunk into itself, a pot belly
    o.push(add(Ellipsoid(j(0.1, 0.75, 9.35), v(1.95, 1.7, 1.3), M3::ID), 0.1));
    o.push(add(Ellipsoid(j(0.1, 0.55, 10.7), v(1.75, 1.65, 1.6), rot(-15.0, 0.0, 0.0)), 0.5));
    o.push(add(Ellipsoid(j(0.1, 1.55, 12.8), v(1.95, 1.3, 1.7), rot(-14.0, 0.0, 0.0)), 0.6));
    late.push(sub(Sphere(j(0.05, -1.12, 10.75), 0.26), 0.12));
    for s in [-1.0, 1.0] {
        o.push(add(Ellipsoid(j(0.1 + s * 0.88, 0.5, 13.3), v(0.95, 0.5, 0.62), rot(-14.0, s * 14.0, 0.0)), 0.18));
        for (i, z) in [12.45, 11.85, 11.3].into_iter().enumerate() {
            let w = 1.75 + 0.05 * i as f64;
            let rib: Vec<V3> = linspace(0.6, 1.9, 7).map(|t| j(0.1 + s * w * t.sin(), 1.35 - 0.2 * i as f64 - 1.45 * t.cos(), z + 0.45 * (t - 0.6))).collect();
            o.push(add(taper(&rib, cfg.pick(0.2, 0.3), cfg.pick(0.24, 0.3)), cfg.pick(0.1, 0.3)));
        }
        // collar bone
        o.push(add(taper(&[j(0.1 + s * 0.2, 0.55, 14.0), j(0.1 + s * 1.1, 0.75, 14.15), j(0.1 + s * 1.9, 1.5, 14.1)], 0.24, 0.24), 0.14));
    }
    let hc = j(-0.25, 0.75, 16.7);
    o.push(add(limb(&[j(0.1, 1.6, 13.6), j(0.0, 1.35, 14.8), hc + v(0.1, 0.4, -0.4)], &[1.15, 0.85, 1.0], 5), 0.35));

    // right leg hangs down the front of the stack
    let (hip, knee, ankle) = (j(-0.95, 0.3, 9.5), j(-1.7, -3.1, 10.0), j(-1.75, -2.35, 5.9));
    bones(&mut o, hip, knee, ankle, [1.2, 1.12, 0.78, 0.48], cfg);
    claw(&mut o, ankle + v(-0.05, -0.45, -0.6), v(-0.12, -0.75, -0.65), v(0.0, 0.65, -0.75), 0.92, 0.3, 0.5, 0.0, cfg);
    late.push(add(Cone(ankle + v(0.0, 0.2, -0.1), ankle + v(0.0, 0.85, -0.45), 0.45, cfg.pick(0.3, 0.52)), 0.1));
    // left leg crossed over it
    let (hip, knee, ankle) = (j(1.2, 0.3, 9.6), j(3.3, -2.5, 11.3), j(-1.0, -3.5, 11.35));
    bones(&mut o, hip, knee, ankle, [1.2, 1.12, 0.78, 0.48], cfg);
    claw(&mut o, ankle + v(-0.75, -0.25, 0.1), v(-0.85, -0.35, 0.4), v(-0.4, -0.35, -0.85), 0.92, 0.3, 0.5, 0.0, cfg);
    late.push(add(Cone(ankle + v(0.1, -0.1, -0.1), ankle + v(0.35, -0.75, -0.35), 0.45, cfg.pick(0.3, 0.52)), 0.1));

    // left hand behind the head
    let (sh, el, wr) = (j(1.95, 1.75, 13.7), j(5.0, 1.6, 15.3), j(2.75, 2.5, 17.1));
    o.push(add(Sphere(sh, 0.98), 0.3));
    bones(&mut o, sh, el, wr, [0.85, 0.82, 0.62, 0.45], cfg);
    claw(&mut late, wr + v(-0.6, 0.15, 0.1), v(-1.0, 0.15, 0.15), v(-0.1, -1.0, 0.0), 0.95, 0.3, 0.3, 0.0, cfg);
    // right hand with the pipe
    let (sh, el, wr) = (j(-1.75, 1.55, 13.6), j(-4.6, 0.9, 12.0), j(-5.6, -1.75, 12.7));
    o.push(add(Sphere(sh, 0.98), 0.3));
    bones(&mut o, sh, el, wr, [0.85, 0.82, 0.62, 0.45], cfg);
    let (tip, bowl) = (j(-2.35, -3.3, 15.2), j(-7.6, -3.6, 12.9));
    let along = (bowl - tip).unit();
    let grip = tip.lerp(bowl, 0.68);
    // the palm lies under the stem, the fingers close over it from the front
    let over = UP.perp(along);
    let to = v(0.0, -1.0, 0.0).perp(along).perp(over);
    claw(&mut late, grip - to * 0.75 - over * 0.72, to, over, 0.85, 1.12, 0.12, 0.0, cfg);
    late.push(add(Tube::new(&[grip - to * 0.9 - over * 0.5 - along * 0.6, grip - to * 0.85 + over * 0.25 - along * 0.8, grip - to * 0.1 + over * 0.7 - along * 0.75], &[0.45, 0.42, cfg.pick(0.3, 0.5)], true), 0.1)); // thumb
    let r = cfg.pick(0.34, 0.5);
    late.push(add(taper(&spline(&[tip, tip.lerp(bowl, 0.5) - UP * 0.15, bowl - UP * 0.3], 6), r, r * 1.25), 0.05));
    late.push(add(Sphere(tip, r * 1.25), 0.05));
    late.push(add(Tube::new(&[bowl - UP * 0.45, bowl + UP * 0.4, bowl + UP * 1.35], &[0.72, 0.98, 0.9], true), 0.12));
    late.push(add(Ring(bowl + UP * 1.75, UP, 0.8, cfg.pick(0.3, 0.36)), 0.06));

    // head turned to its right, chin up
    let r = rot(0.0, 0.0, -20.0) * rot(-10.0, 0.0, 0.0) * rot(0.0, 7.0, 0.0);
    head(&mut o, &mut late, hc, r, cfg);
    // hair of smoke: locks that sweep back and end in curls
    for (x, y, z, dx, dz, s) in [(0.0, -0.75, 2.0, 0.0, 1.0, 0.7), (-0.75, 0.1, 1.95, -0.35, 0.65, 0.6), (0.75, 0.1, 1.95, 0.4, 0.75, 0.6), (0.1, 1.2, 1.8, 0.05, 0.4, 0.65)] {
        let q = |a: f64, b: f64, c: f64| hc + r * v(a, b, c);
        curl(&mut smoke, &[q(x, y, z - 0.6), q(x + dx * 0.5, y + 0.4, z + 0.5), q(x + dx, y + 1.3, z + 0.9 * dz + 0.2)], r * v(1.0, 0.0, 0.0), 0.62, cfg.pick(0.3, 0.5), s, 0.9, 0.12);
    }
    // the ring, blown up and away, and the wisp from the bowl that carries it
    let c = j(-5.5, -4.0, 19.3);
    let f = (c - (hc + r * v(0.0, -2.3, -0.7))).unit();
    let m = basis(f, UP);
    let fat = cfg.pick(0.5, 0.6);
    let ring = move |p: V3| {
        let q = m.inv(p - c);
        let a = q[1].atan2(q[0]);
        (q[0].hypot(q[1]) - 1.75).hypot(q[2]) - fat - 0.09 * (3.0 * a + 1.1 * (2.0 * a).sin() + 1.5 * q[2]).sin()
    };
    smoke.push(add(Func(ring, c - V3::splat(2.7), c + V3::splat(2.7)), 0.05));
    let b = bowl + UP * 1.6;
    let low = c - m.0[1] * 1.8;
    smoke.push(add(Tube::new(&spline(&[b, b + v(-0.5, -0.1, 0.9), b.lerp(low, 0.65) + v(0.35, 0.0, 0.0), low], 7), &linspace(0.75, cfg.pick(0.42, 0.55), 22).collect::<Vec<_>>(), true), 0.15));
    curl(&mut smoke, &[b + v(-0.2, 0.0, 0.5), b + v(-0.9, 0.2, 1.5), b + v(-1.1, 0.3, 2.5)], v(0.1, 1.0, 0.0), 0.5, cfg.pick(0.32, 0.5), 0.6, 0.9, 0.12);

    // tail over the edge of the stack and down its side
    let x = STACK.0 + HALF.0;
    let tail = spline(&[j(1.2, 1.2, 9.0), j(3.2, 0.9, 8.95), j(x + 0.7, 1.2, 8.3), j(x + 0.75, 1.9, 6.6), j(x + 0.6, 3.0, 5.2), j(x + 1.3, 3.3, 4.2), j(x + 2.6, 2.5, 4.5)], 7);
    o.push(add(taper(&tail, 0.8, cfg.pick(0.42, 0.52)), 0.3));
    let n = tail.len();
    let (t0, d) = (tail[n - 1], (tail[n - 1] - tail[n - 3]).unit());
    let (wide, th) = (UP.perp(d), cfg.pick(0.8, 1.2));
    late.push(add(FlatCone::new(t0 + d * 0.3, t0 + d * 2.1, 0.95, cfg.pick(0.3, 0.5), th, wide).rounded(0.22), 0.1));
    for s in [-1.0, 1.0] {
        late.push(add(FlatCone::new(t0 + d * 0.4 + wide * (0.5 * s), t0 - d * 0.5 + wide * (1.2 * s), 0.42, cfg.pick(0.3, 0.5), th, wide).rounded(0.22), 0.1));
    }
    // wings: the left one up, the right one let down over the roof
    wing(&mut late, j(1.2, 2.6, 13.3), j(5.0, 4.3, 16.6), j(6.6, 4.4, 20.6), [j(10.6, 2.9, 21.4), j(11.2, 4.2, 16.6), j(8.9, 5.6, 12.4)], j(1.9, 3.0, 10.6), cfg);
    wing(&mut late, j(-1.0, 2.6, 13.3), j(-4.8, 4.2, 15.6), j(-7.4, 4.3, 18.3), [j(-11.3, 2.9, 17.2), j(-11.0, 4.3, 12.6), j(-7.8, 5.4, 9.6)], j(-1.6, 3.0, 10.6), cfg);
    (o, late, smoke, hc)
}

// ---------------------------------------------------------------- things on the roof

fn hat(o: &mut Vec<Op>, c: V3, r: M3, cfg: &Cfg) {
    let p = |z: f64| c + r * v(0.0, 0.0, z);
    let half = cfg.pick(0.32, 0.6);
    let brim = move |q: V3| {
        let q = r.inv(q - c);
        smax((q[2] - 0.06 * (q[0] * q[0] - 0.4 * q[1] * q[1])).abs() * 0.9 - half, (q[0].hypot(q[1] * 1.12)) - 2.25, 0.2)
    };
    o.push(add(Func(brim, c - V3::splat(2.9), c + V3::splat(2.9)), 0.05));
    let crown = move |q: V3| {
        let q = r.inv(q - c);
        let a = q[1].atan2(q[0]);
        let dent = 0.13 * (3.0 * q[2] + 2.0 * a).sin() * smoothstep(0.9, 1.6, q[2]);
        let rim = q[0].hypot(q[1]) - (1.32 + 0.09 * q[2] + dent) - 0.14 * smoothstep(0.95, 0.85, q[2]); // band
        smax(rim * 0.85, smax(q[2] - 2.75 + 0.22 * smoothstep(1.1, 0.7, q[0].hypot(q[1])), -q[2], 0.0), 0.16)
    };
    o.push(add(Func(crown, p(1.3) - V3::splat(2.6), p(1.3) + V3::splat(2.6)), 0.06));
}

/// The sweep's brush: a rod with a wheel of bristles.
fn brush(o: &mut Vec<Op>, foot: V3, top: V3, cfg: &Cfg) {
    let d = (top - foot).unit();
    let m = basis(d, UP);
    o.push(add(Cone(foot, top + d * 1.0, cfg.pick(0.4, 0.52), cfg.pick(0.4, 0.52)), 0.06));
    o.push(add(Sphere(top + d * 1.0, 0.55), 0.05));
    let (n, big) = cfg.choose((15.0, 2.0), (9.0, 1.95));
    let wheel = move |p: V3| {
        let q = m.inv(p - top);
        let r = q[0].hypot(q[1]);
        let a = q[1].atan2(q[0]);
        let ray = (n * a + 1.3 * q[2]).cos();
        let bow = q[2] - 0.12 * r * r;
        smax((bow.abs() - 0.5 - 0.12 * r + 0.07 * (1.0 - ray)) * 0.7, (r - big + 0.13 * (1.0 - ray) - 0.12 * (5.0 * a).sin()) * 0.75, 0.25)
    };
    o.push(add(Func(wheel, top - V3::splat(2.6), top + V3::splat(2.6)), 0.05));
}

/// The sweep's cat, back arched, tail straight up, hissing. Its nose along +x of `r`.
fn cat(o: &mut Vec<Op>, c: V3, r: M3, cfg: &Cfg) {
    let p = |x: f64, y: f64, z: f64| c + r * v(x, y, z);
    let leg = cfg.pick(0.38, 0.52);
    let back = spline(&[p(-1.35, 0.0, 1.75), p(-0.7, 0.0, 2.6), p(0.1, 0.0, 2.75), p(0.9, 0.0, 2.1), p(1.45, 0.0, 1.95)], 5);
    let rs = linspace(0.0, 1.0, back.len()).map(|t| 0.62 + 0.2 * (PI * t).sin()).collect::<Vec<_>>();
    o.push(add(Tube::new(&back, &rs, true), 0.05));
    for s in [-1.0, 1.0] {
        o.push(add(Tube::new(&[p(-1.25, s * 0.35, 1.7), p(-1.7, s * 0.42, 0.95), p(-1.3, s * 0.38, 0.1)], &[0.58, leg, leg], true), 0.15));
        o.push(add(Tube::new(&[p(1.05, s * 0.35, 1.75), p(1.05, s * 0.42, 0.9), p(1.2, s * 0.38, 0.1)], &[0.52, leg, leg], true), 0.15));
        o.push(add(Sphere(p(-1.1, s * 0.38, 0.1), leg * 1.12), 0.08));
        o.push(add(Sphere(p(1.4, s * 0.38, 0.1), leg * 1.12), 0.08));
    }
    let k = p(2.0, 0.0, 2.2);
    o.push(add(Ellipsoid(k, v(0.8, 0.76, 0.7), r), 0.12));
    o.push(add(Ellipsoid(k + r * v(0.6, 0.0, -0.1), v(0.42, 0.42, 0.3), r), 0.1));
    o.push(add(Ellipsoid(k + r * v(0.45, 0.0, -0.55), v(0.42, 0.34, cfg.pick(0.2, 0.36)), r * rot(0.0, 20.0, 0.0)), 0.06));
    if !cfg.fdm {
        o.push(sub(Ellipsoid(k + r * v(0.85, 0.0, -0.4), v(0.4, 0.27, 0.13), r), 0.03));
    }
    for s in [-1.0, 1.0] {
        o.push(add(Cone(k + r * v(-0.1, s * 0.42, 0.4), k + r * v(-0.35, s * 0.62, 1.05), cfg.pick(0.4, 0.52), cfg.pick(0.24, 0.5)), 0.05));
        o.push(sub(Sphere(k + r * v(0.62, s * 0.36, 0.2), 0.17), 0.02));
    }
    // tail like a bottle brush
    let t = spline(&[p(-1.4, 0.0, 1.95), p(-2.1, 0.0, 2.7), p(-2.05, 0.0, 3.8), p(-1.75, 0.0, 4.7)], 6);
    let rs = (0..t.len()).map(|i| [0.42, 0.52][i % 2] + 0.12 * (PI * i as f64 / (t.len() - 1) as f64).sin()).collect::<Vec<_>>();
    o.push(add(Tube::new(&t, &rs, true), 0.05));
    // fur on end along the back
    for (i, q) in back.iter().enumerate().skip(2).step_by(2) {
        let e = (*q - p(0.0, 0.0, 1.0)).unit();
        o.push(add(Cone(*q + e * 0.4, *q + e * (1.0 + 0.05 * (i % 3) as f64) - r * v(0.25, 0.0, 0.0), 0.42, cfg.pick(0.24, 0.45)), 0.06));
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, r_top) = base_dims(DIAM);
    let mut set = vec![roof(h, r_top, cfg)];
    ridge(&mut set, h, r_top);
    set.push(stack(h, cfg));
    pot(&mut set, h, cfg);
    let lie = |x: f64, y: f64, z: f64| v(x, y, h + roof_z(y) + z);
    let pitch = SLOPE.atan().to_degrees();
    hat(&mut set, lie(-5.2, -6.6, 0.75), rot(pitch + 3.0, -6.0, 0.0), cfg);
    brush(&mut set, lie(8.3, -5.6, 0.4), v(5.1, -0.6, h + 9.0), cfg);
    cat(&mut set, v(-8.0, RIDGE.0, h + RIDGE.1 + 0.72), rot(0.0, 0.0, -5.0), cfg);
    let (skin, late, mut smoke, hc) = mephit(cfg, h);
    // out of the pot, up behind the head, blown to the left
    let c = |x: f64, y: f64, z: f64| v(POT.0 + x, POT.1 + y, h + z);
    let line = spline(&[c(0.0, 0.0, POT.2 - 1.5), c(0.0, 0.2, 14.5), c(-0.5, 0.7, 17.0), c(-0.2, 1.0, 19.6), c(0.9, 0.7, 21.8), c(1.9, 0.2, 23.0)], 14);
    billow(&mut smoke, &line, |t| 1.15 + 1.0 * (t * 1.25).min(1.0) - 0.55 * smoothstep(0.75, 1.0, t), SEED + 5, cfg);

    let (lo, hi) = (v(-r_top - 0.5, -r_top - 0.5, h - 1.2), v(r_top + 0.5, r_top + 0.5, h + 27.0));
    let mut f = Field::new(lo, hi, cfg.vox(0.115));
    f.apply_ops(&set);
    let mut b = Field::new(lo, hi, cfg.vox(0.115));
    b.apply_ops(&skin);
    // leathery, sooty skin
    let (a, n) = (Noise3::new(0.55, SEED + 11), Noise3::new(1.3, SEED + 12));
    let amp = cfg.pick(0.055, 0.03);
    b.ripple(0.5, move |p| amp * a.at(p) - amp * smoothstep(0.12, 0.0, n.at(p).abs()));
    b.apply_ops(&late);
    b.apply_ops(&smoke);
    f.d.iter_mut().zip(&b.d).for_each(|(a, b)| *a = smin(f64::from(*a), f64::from(*b), 0.06) as f32);
    f.map(|p, d| d.max(h - 0.6 - p[2]).max(if p[2] < h + 5.0 { p[0].hypot(p[1]) - (r_top - 0.15) } else { -1e3 }));
    f.fill_voids();
    let crown = f.surface_point(hc + v(-0.4, -0.6, 0.0), UP, 3.0).map_or(0.0, |p| p[2] - h);
    let solid = bevel_base(DIAM, cfg).union(&f.to_solid()?);
    let mut parts = solid.decompose();
    if parts.len() > 1 {
        parts.sort_by(|a, b| b.volume().total_cmp(&a.volume()));
        parts.retain(|p| p.volume() > 0.5);
    }
    Ok(Built { pieces: vec![("", Manifold::batch_union(&parts))], info: vec![("height", crown)] })
}

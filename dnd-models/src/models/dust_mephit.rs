//! Dust Mephit, Small, 25 mm base: spring cleaning in a ruin. It stands on a carpet thrown over a fallen column, a
//! wicker carpet beater swung up in one claw, and points with the other at the fennec fox that sneezes in the dust.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{basis, linspace, rot, smoothstep, v, M3, UP, V3};
use crate::kits::limbs::{limb, FlatCone};
use crate::kits::mephit::{bones, claw, wing};
use crate::kits::undead::{even, spline, taper};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, smax, smin, sub, Cone, Cuboid, Ellipsoid, Field, Func, Op, Ring, RoundCone, Sphere, Tube};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 25.0;
const SEED: u64 = 1327;

/// Fallen column, lying along x: its axis (y, height over the base) and radius.
const AXIS: (f64, f64) = (1.3, 2.0);
const RADIUS: f64 = 2.6;
/// Carpet: middle and half width along the column.
const RUG: (f64, f64) = (-0.9, 4.9);

// ---------------------------------------------------------------- the ruin

/// Sand in wind ripples, drifted against the column.
fn sand(h: f64, r_top: f64, cfg: &Cfg) -> Op {
    let nz = Noise3::new(2.6, SEED + 1);
    let amp = cfg.pick(0.17, 0.2);
    let at = move |p: V3| {
        let wave = (TAU * (p[1] + 0.35 * p[0] + 1.3 * nz.at(v(p[0], p[1], 0.0))) / 2.3).sin();
        let drift = 0.9 * smoothstep(3.6, 0.0, (p[1] - AXIS.0 - 1.8).abs()) * smoothstep(10.5, 7.0, p[0].abs());
        // the ripples die out toward the rim of the base
        let inside = r_top - 0.15 - p[0].hypot(p[1]);
        let top = h - 0.15 + (0.37 + amp * (1.0 - 2.0 * (1.0 - wave.abs()).powi(2)) + drift) * (inside / 0.9).clamp(0.0, 1.0);
        ((p[2] - top) * 0.8).max(-inside)
    };
    add(Func(at, v(-r_top, -r_top, h - 0.6), v(r_top, r_top, h + 2.0)), 0.1)
}

/// A drum of a fluted column: from `a` to `b`, its ends broken.
fn drum(a: V3, b: V3, r: f64, seed: u64, cfg: &Cfg) -> Op {
    let m = basis(b - a, UP);
    let len = (b - a).len();
    let nz = Noise3::new(0.9, seed);
    let deep = cfg.pick(0.2, 0.24);
    let at = move |p: V3| {
        let q = m.inv(p - a);
        let flute = deep * (7.0 * q[1].atan2(q[0])).cos().abs().powf(0.6);
        let side = q[0].hypot(q[1]) - (r - flute) - 0.06 * nz.at(p);
        let broken = 0.45 * nz.at(p * 0.8);
        smax(side, (-q[2] + broken).max(q[2] - len + broken) * 0.8, 0.16)
    };
    let e = V3::splat(r + 0.6);
    add(Func(at, a.min(b) - e, a.max(b) + e), 0.12)
}

/// The carpet: over the column and down both sides to the sand, fringed at both ends, with a woven border and diamonds.
fn carpet(h: f64, cfg: &Cfg) -> Op {
    let half = cfg.pick(0.27, 0.45);
    let big = RADIUS + half - 0.05;
    let (raise, line) = (cfg.pick(0.14, 0.18), cfg.pick(0.19, 0.32));
    let tooth = cfg.pick(1.3, 1.6);
    let fold = Noise3::new(1.9, SEED + 2);
    let at = move |p: V3| {
        let (u, w) = (p[1] - AXIS.0, p[2] - h - AXIS.1);
        // distance to the cloth, outward positive, and the way along it from the crest
        let (off, s) = if w >= 0.0 {
            (u.hypot(w) - big, big * u.atan2(w))
        } else {
            let down = -w;
            let hang = big + 0.22 * down + 0.3 * smoothstep(0.0, 1.4, down) * ((2.1 * p[0]).sin() + fold.at(v(p[0], 0.0, 0.0)));
            ((u.abs() - hang) * 0.9, u.signum() * (big * PI / 2.0 + down))
        };
        let x = p[0] - RUG.0;
        let saw = ((s / tooth).rem_euclid(1.0) - 0.5).abs() * 2.0;
        // only the cloth is fringed, not what it covers
        let end = x.abs() - (RUG.1 + 0.5 * smoothstep(0.85, 0.35, saw) * smoothstep(-0.7, -0.4, off));
        let groove = |d: f64| smoothstep(line + 0.12, line - 0.04, d.abs());
        let border = groove(x.abs() - (RUG.1 - 0.55)).max(groove(x.abs() - (RUG.1 - 1.65)));
        let lattice = ((x / 2.9 + 0.5).rem_euclid(1.0) - 0.5).abs() + ((s / 3.1 + 0.5).rem_euclid(1.0) - 0.5).abs();
        let field = smoothstep(RUG.1 - 1.8, RUG.1 - 2.1, x.abs());
        let weave = border.max(field * groove((lattice - 0.36) * 2.0));
        let relief = if off > 0.0 { raise * weave } else { 0.0 };
        // solid under the cloth: no thin skin over the flutes
        smax(off - relief - half, end, 0.14)
    };
    let lo = v(RUG.0 - RUG.1 - 1.0, AXIS.0 - big - 1.6, h - 0.3);
    add(Func(at, lo, v(RUG.0 + RUG.1 + 1.0, AXIS.0 + big + 1.6, h + AXIS.1 + big + 0.6)), 0.08)
}

/// The front of the carpet, run out over the sand: the same weave, and a fringe of tassels.
fn flap(o: &mut Vec<Op>, h: f64, cfg: &Cfg) {
    let (near, far) = (AXIS.0 - RADIUS - 0.4, -6.0);
    let (raise, line) = (cfg.pick(0.14, 0.18), cfg.pick(0.19, 0.32));
    let top = h + 0.95;
    let at = move |p: V3| {
        let x = p[0] - RUG.0;
        let groove = |d: f64| smoothstep(line + 0.12, line - 0.04, d.abs());
        let border = groove(x.abs() - (RUG.1 - 0.55)).max(groove(x.abs() - (RUG.1 - 1.65))).max(groove(p[1] - far - 0.55)).max(groove(p[1] - far - 1.6));
        let lattice = ((x / 2.9 + 0.5).rem_euclid(1.0) - 0.5).abs() + (((p[1] - far) / 3.1).rem_euclid(1.0) - 0.5).abs();
        let field = smoothstep(RUG.1 - 1.8, RUG.1 - 2.1, x.abs()) * smoothstep(far + 1.7, far + 2.0, p[1]);
        let weave = border.max(field * groove((lattice - 0.36) * 2.0));
        let wave = 0.12 * (1.6 * p[0] + 0.9 * p[1]).sin();
        let out = (x.abs() - RUG.1).max(far - p[1]).max(p[1] - near);
        smax(p[2] - top - wave - raise * weave, out, 0.2).max(h - 0.5 - p[2])
    };
    o.push(add(Func(at, v(RUG.0 - RUG.1 - 0.4, far - 0.4, h - 0.5), v(RUG.0 + RUG.1 + 0.4, near + 0.4, h + 1.6)), 0.1));
    let n = cfg.choose(12, 8);
    for x in linspace(-RUG.1 + 0.4, RUG.1 - 0.4, n) {
        let a = v(RUG.0 + x, far + 0.2, h + 0.55);
        o.push(add(Cone(a, a + v(0.08 * (x * 5.0).sin(), -1.05, -0.1), cfg.pick(0.32, 0.5), cfg.pick(0.24, 0.45)), 0.08));
    }
}

/// A cloud of dust along a line: large rounded heads that run into one another, with a few small ones on them.
fn cloud(o: &mut Vec<Op>, line: &[V3], r: impl Fn(f64) -> f64, seed: u64) {
    let mut g = Rng::new(seed);
    let n = line.len();
    let at = |i: usize| i as f64 / (n - 1) as f64;
    let core: Vec<f64> = (0..n).map(|i| r(at(i)) * 0.78).collect();
    o.push(add(Tube::new(line, &core, true), 0.1));
    let (mut gone, mut last, mut turn) = (1e9, line[0], 0.0);
    for (i, &c) in line.iter().enumerate() {
        gone += (c - last).len();
        last = c;
        let big = r(at(i));
        if gone < 0.95 * big {
            continue;
        }
        gone = 0.0;
        turn += 2.3;
        let m = basis(line[(i + 1).min(n - 1)] - line[i.saturating_sub(1)], v(0.3, 1.0, 0.1));
        for k in 0..2 {
            let a = turn + PI * f64::from(k) + g.uniform(-0.5, 0.5);
            let out = m.0[0] * a.cos() + m.0[1] * a.sin();
            let q = c + out * (big * 0.5);
            let s = big * g.uniform(0.62, 0.8);
            o.push(add(Sphere(q, s), 0.22));
            for _ in 0..3 {
                let e = (out + g.normal3(0.0, 0.7)).unit();
                o.push(add(Sphere(q + e * (s * 0.72), s * g.uniform(0.45, 0.58)), 0.1));
            }
        }
    }
}

// ---------------------------------------------------------------- the mephit

/// The wicker beater: a cane grip and a flat knot of three loops. `grip` in the fist, `top` the middle of the knot.
fn beater(o: &mut Vec<Op>, grip: V3, top: V3, cfg: &Cfg) {
    let d = (top - grip).unit();
    let m = basis(v(0.0, -1.0, 0.0).perp(d), d);
    // columns of m: across, along the handle, out of the knot's plane
    let (x, y) = (m.0[0], m.0[1]);
    let p = |a: f64, b: f64| top + x * a + y * b;
    let r = cfg.pick(0.36, 0.5);
    o.push(add(Cone(grip - d * 1.5, top - d * 2.1, cfg.pick(0.46, 0.55), cfg.pick(0.42, 0.52)), 0.06));
    o.push(add(Sphere(grip - d * 1.55, 0.66), 0.1));
    o.push(add(Ring(top - d * 2.15, d, 0.42, 0.34), 0.1)); // binding
    let neck = p(0.0, -2.1);
    for (cx, cy, rad) in [(0.0, 1.25, 1.15), (-1.3, -0.35, 1.1), (1.3, -0.35, 1.1)] {
        let loop_: Vec<V3> = linspace(0.0, TAU, 25).map(|t| p(cx + rad * t.cos(), cy + rad * t.sin())).collect();
        o.push(add(even(&loop_, r), 0.08));
    }
    for s in [-1.0, 1.0] {
        o.push(add(even(&spline(&[neck, p(s * 0.85, -1.2), p(s * 0.2, 0.3), p(-s * 0.55, 1.2)], 7), r), 0.08));
    }
}

/// The head, -y of `r` to the front: thrown back in a cackle.
fn head(o: &mut Vec<Op>, late: &mut Vec<Op>, c: V3, r: M3, cfg: &Cfg) {
    let p = |x: f64, y: f64, z: f64| c + r * v(x, y, z);
    let e = |x: f64, y: f64, z: f64, q: V3, t: M3| Ellipsoid(p(x, y, z), q, r * t);
    let id = M3::ID;
    o.push(add(e(0.0, 0.3, 0.55, v(2.0, 1.95, 1.75), id), 0.4));
    o.push(add(e(0.0, -0.7, -0.35, v(1.85, 1.25, 0.95), id), 0.4)); // broad upper jaw
    o.push(add(e(0.0, -0.55, -1.85, v(1.5, 1.35, 0.6), rot(14.0, 0.0, 0.0)), 0.2)); // dropped jaw
    for s in [-1.0, 1.0] {
        o.push(add(Tube::new(&[p(s * 1.55, -0.35, -0.55), p(s * 1.4, -0.45, -1.5)], &[0.55, 0.5], true), 0.3)); // jaw hinge
    }
    // the open grin and its teeth
    late.push(sub(e(0.0, -1.85, -1.15, v(1.4, 1.45, 0.6), id), 0.1));
    let tooth = cfg.pick(0.24, 0.36);
    for (x, len) in [(-0.95, 0.75), (-0.36, 0.45), (0.36, 0.45), (0.95, 0.75)] {
        let y = -1.95 + 0.3 * x * x;
        late.push(add(Cone(p(x, y + 0.15, -0.6), p(x, y, -0.6 - len), tooth, cfg.tip(0.22)), 0.05));
        if len > 0.5 {
            late.push(add(Cone(p(x * 0.6, y + 0.3, -1.7), p(x * 0.6, y + 0.15, -1.25), tooth, cfg.tip(0.25)), 0.05));
        }
    }
    late.push(add(Tube::new(&[p(0.0, -0.8, -1.55), p(0.0, -1.7, -1.55), p(0.15, -2.15, -1.8)], &[0.5, 0.45, 0.34], true), 0.1)); // tongue
    for s in [-1.0, 1.0] {
        o.push(add(Sphere(p(s * 1.3, -0.95, -0.35), 0.72), 0.25)); // cheek, pushed up by the grin
        // eye: a bulging ball with a round pupil under a brow that rises outward
        let (q, look) = (p(s * 0.8, -1.3, 0.65), r * v(s * 0.1, -1.0, -0.1).unit());
        late.push(sub(Sphere(q + look * 0.15, 0.82), 0.1));
        late.push(add(Sphere(q, 0.7), 0.02));
        late.push(sub(Sphere(q + look * 0.76, cfg.pick(0.24, 0.32)), 0.02));
        let brow = spline(&[p(s * 0.2, -1.92, 1.25), p(s * 0.85, -1.9, 1.5), p(s * 1.45, -1.35, 1.55)], 5);
        late.push(add(taper(&brow, cfg.pick(0.36, 0.52), cfg.pick(0.32, 0.5)), 0.2));
        let under = linspace(-1.0, 1.0, 9).map(|t| p(s * 0.82 + 0.75 * t, -1.82 + 0.35 * t * t, -0.02 + 0.22 * t * t)).collect::<Vec<_>>();
        late.push(add(even(&under, 0.2), 0.14));
        // ear: wide and ragged, out to the side
        let (e0, e1, e2) = (p(s * 1.7, 0.4, 0.1), p(s * 2.9, 0.8, 0.35), p(s * 3.9, 1.3, 1.2));
        let th = cfg.pick(0.75, 1.2);
        late.push(add(FlatCone::new(e0, e1, 0.7, 1.0, th, r * UP).rounded(0.24), 0.25));
        late.push(add(FlatCone::new(e1, e2, 1.0, cfg.pick(0.24, 0.5), th, r * UP).rounded(0.24), 0.1));
        late.push(sub(Sphere(e1 + r * v(s * 0.3, 0.0, -1.15), 0.5), 0.08)); // nick
        let cup = r * v(0.0, -1.0, 0.0) * (th * 0.55 + 0.14);
        late.push(sub(RoundCone(e0.lerp(e1, 0.5) + cup, e1.lerp(e2, 0.5) + cup, 0.5, 0.2), 0.1));
        // ram's horn: up from the brow, back, down and forward again
        let horn: Vec<V3> = linspace(0.0, 1.0, 26)
            .map(|t| {
                let (a, rad) = (0.55 + 4.4 * t, 1.5 - 0.7 * t);
                p(s * (1.25 + 1.9 * t), 0.65 - rad * a.cos(), 1.35 + rad * a.sin())
            })
            .collect();
        let n = horn.len();
        let w = |i: usize| 0.68 + (cfg.pick(0.24, 0.5) - 0.68) * (i as f64 / (n - 1) as f64);
        late.push(add(Tube::new(&horn, &(0..n).map(w).collect::<Vec<_>>(), true), 0.1));
        if !cfg.fdm {
            for i in (3..21).step_by(3) {
                late.push(add(Ring(horn[i], (horn[i + 1] - horn[i - 1]).unit(), w(i) - 0.04, 0.14), 0.05));
            }
        }
    }
    // a stub of a nose
    late.push(add(e(0.0, -1.95, -0.05, v(0.55, 0.5, 0.42), id), 0.2));
    for s in [-1.0, 1.0] {
        late.push(sub(Sphere(p(s * 0.24, -2.45, -0.15), 0.16), 0.03));
    }
    // a whirl of grit for a topknot
    let whirl: Vec<V3> = linspace(0.0, 1.0, 22)
        .map(|t| {
            let (a, rad) = (TAU * 1.4 * t, 0.75 * (1.0 - 0.55 * t));
            p(rad * a.cos() - 0.75 + 0.3 * t, 0.2 + rad * a.sin(), 2.0 + 1.7 * t)
        })
        .collect();
    late.push(add(taper(&whirl, 0.62, cfg.pick(0.3, 0.5)), 0.2));
}

/// The body on the carpet. Returns the skin, the sharp parts, the wings, the holes in them, and the middle of the head.
fn mephit(cfg: &Cfg, h: f64) -> (Vec<Op>, Vec<Op>, Vec<Op>, Vec<Op>, V3) {
    let j = |x: f64, y: f64, z: f64| v(x, y, h + z);
    let (mut o, mut late) = (Vec::new(), Vec::new());
    // trunk: gaunt, the ribs showing, leaning into the swing
    o.push(add(Ellipsoid(j(0.0, 1.45, 8.5), v(1.65, 1.35, 1.2), M3::ID), 0.1));
    o.push(add(Ellipsoid(j(0.0, 1.35, 9.8), v(1.25, 1.15, 1.45), rot(-5.0, 0.0, 0.0)), 0.5));
    o.push(add(Ellipsoid(j(-0.1, 1.1, 11.6), v(1.95, 1.4, 1.65), rot(8.0, -8.0, 0.0)), 0.6));
    late.push(sub(Sphere(j(0.0, 0.1, 9.7), 0.22), 0.12));
    for s in [-1.0, 1.0] {
        o.push(add(Ellipsoid(j(s * 0.85, 0.05, 12.05), v(0.9, 0.45, 0.6), rot(8.0, s * 14.0, 0.0)), 0.18));
        for (i, z) in [11.2, 10.55].into_iter().enumerate() {
            let w = 1.65 - 0.2 * i as f64;
            let rib: Vec<V3> = linspace(0.55, 1.8, 7).map(|t| j(s * w * t.sin(), 1.15 - 1.3 * t.cos(), z + 0.45 * (t - 0.55))).collect();
            o.push(add(taper(&rib, cfg.pick(0.2, 0.3), cfg.pick(0.22, 0.3)), cfg.pick(0.1, 0.3)));
        }
    }
    let hc = j(0.25, 0.15, 15.2);
    o.push(add(limb(&[j(0.0, 1.2, 12.5), j(0.1, 0.8, 13.6), hc + v(0.0, 0.4, -0.5)], &[1.05, 0.85, 1.0], 5), 0.35));

    // legs planted wide on the carpet, knees out
    let top = AXIS.1 + RADIUS + cfg.pick(0.5, 0.75);
    for s in [-1.0, 1.0] {
        let hip = j(s * 1.0, 1.4, 8.3);
        let knee = j(s * 2.9, -0.3, 7.7);
        let ankle = j(s * 2.35, 1.1, top + 1.05);
        bones(&mut o, hip, knee, ankle, [1.1, 1.0, 0.72, 0.5], cfg);
        claw(&mut o, ankle + v(s * 0.15, -0.6, -0.75), v(s * 0.2, -1.0, -0.12), v(0.0, -0.1, -1.0), 0.9, 0.22, 0.5, 0.0, 1.0, cfg);
    }

    // right arm: the beater swung up
    let (sh, el, wr) = (j(-1.8, 1.1, 12.5), j(-4.6, 1.3, 12.8), j(-5.55, -0.2, 15.2));
    o.push(add(Sphere(sh, 0.95), 0.3));
    bones(&mut o, sh, el, wr, [0.82, 0.8, 0.62, 0.48], cfg);
    let grip = wr + v(-0.35, -0.35, 1.0);
    let knot = j(-7.7, -0.9, 20.6);
    let d = (knot - grip).unit();
    let front = v(0.0, -1.0, 0.0).perp(d);
    let across = front.cross(d);
    claw(&mut late, grip - across * 0.75 - front * 0.25, across, front, 0.85, 1.15, 0.1, 0.0, 1.0, cfg);
    late.push(add(Sphere(grip, 0.95), 0.2));
    late.push(add(Tube::new(&[wr, grip - across * 0.6], &[0.55, 0.65], true), 0.2));
    beater(&mut late, grip, knot, cfg);

    // left arm: pointing down at the fox
    let (sh, el, wr) = (j(1.75, 1.1, 12.4), j(4.3, 0.2, 11.2), j(5.3, -2.3, 10.3));
    o.push(add(Sphere(sh, 0.95), 0.3));
    bones(&mut o, sh, el, wr, [0.82, 0.8, 0.62, 0.48], cfg);
    let aim = v(0.35, -1.0, -0.75).unit();
    claw(&mut late, wr + aim * 0.6, aim, v(-0.7, 0.0, -0.7), 0.8, 1.35, 0.1, 0.0, 1.0, cfg);
    let base = wr + aim * 0.8 + v(-0.2, 0.0, 0.45);
    late.push(add(Tube::new(&[base, base + aim * 1.3, base + aim * 2.5], &[0.5, 0.42, cfg.pick(0.26, 0.5)], true), 0.1));
    late.push(add(Sphere(base + aim * 1.3, cfg.pick(0.46, 0.55)), 0.05));

    // head tipped back and turned toward the fox
    let r = rot(0.0, 0.0, 14.0) * rot(-7.0, 0.0, 0.0) * rot(0.0, 9.0, 0.0);
    head(&mut o, &mut late, hc, r, cfg);

    // wings, half open behind
    let mut wings = Vec::new();
    wing(&mut wings, j(1.0, 2.3, 12.3), j(3.9, 4.2, 15.0), j(5.2, 4.3, 18.4), [j(9.0, 3.0, 19.3), j(9.6, 4.2, 15.0), j(7.4, 5.1, 10.8)], j(1.2, 2.6, 9.2), cfg);
    wing(&mut wings, j(-1.0, 2.3, 12.3), j(-3.3, 4.6, 14.6), j(-3.6, 5.0, 18.2), [j(-7.0, 4.6, 19.0), j(-8.4, 5.2, 14.6), j(-6.4, 5.4, 10.4)], j(-1.2, 2.6, 9.2), cfg);
    // tail down the back of the carpet, ending in a little dust devil
    let tail = spline(&[j(0.3, 2.3, 8.2), j(1.6, 4.0, 7.2), j(3.3, 4.9, 5.4), j(5.4, 5.2, 4.2), j(6.9, 4.0, 4.6)], 7);
    o.push(add(taper(&tail, 0.75, cfg.pick(0.45, 0.55)), 0.3));
    let tip = tail[tail.len() - 1];
    let devil: Vec<V3> = linspace(0.0, 1.0, 30)
        .map(|t| {
            let (a, rad) = (TAU * 1.9 * t, 0.2 + 1.0 * t);
            tip + v(rad * a.cos() - 0.2, rad * a.sin(), 3.0 * t)
        })
        .collect();
    late.push(add(taper(&devil, cfg.pick(0.42, 0.52), cfg.pick(0.55, 0.65)), 0.15));
    // worn through in places
    // (not in the FDM wings: their torn edges would not print)
    let worn: &[(f64, f64, f64, f64)] = cfg.choose(&[(6.6, 4.6, 14.2, 1.0), (-5.6, 5.3, 13.2, 0.85)], &[]);
    let holes = worn.iter().map(|&(x, y, z, k)| sub(Ellipsoid(j(x, y, z), v(k, 2.0, k * 0.8), rot(0.0, 30.0, 0.0)), 0.3)).collect();
    (o, late, wings, holes, hc)
}

// ---------------------------------------------------------------- the fox

/// A fennec in the middle of a sneeze: sat back, eyes screwed shut, mouth open, its great ears flung out. It faces -y
/// of `r`; `c` is the ground under it.
fn fox(o: &mut Vec<Op>, c: V3, r: M3, cfg: &Cfg) {
    let p = |x: f64, y: f64, z: f64| c + r * v(x, y, z);
    let leg = cfg.pick(0.4, 0.52);
    o.push(add(Ellipsoid(p(0.0, 0.7, 1.25), v(1.25, 1.35, 1.2), r), 0.1));
    o.push(add(Ellipsoid(p(0.0, -0.1, 2.0), v(0.95, 0.9, 1.45), r * rot(-18.0, 0.0, 0.0)), 0.4));
    for s in [-1.0, 1.0] {
        o.push(add(Ellipsoid(p(s * 0.95, 0.6, 0.85), v(0.55, 0.95, 0.85), r), 0.15)); // haunch
        o.push(add(Tube::new(&[p(s * 1.05, 0.5, 0.4), p(s * 1.15, -0.6, 0.3)], &[leg * 1.1, leg * 1.2], true), 0.15));
        o.push(add(Tube::new(&[p(s * 0.5, -0.5, 2.2), p(s * 0.58, -1.05, 1.2), p(s * 0.62, -1.15, 0.3)], &[0.55, leg, leg], true), 0.15));
        o.push(add(Sphere(p(s * 0.62, -1.3, 0.3), leg * 1.2), 0.08));
    }
    // head
    let k = p(0.0, -0.75, 3.7);
    let t = r * rot(18.0, 0.0, 0.0); // muzzle down
    let q = |x: f64, y: f64, z: f64| k + t * v(x, y, z);
    o.push(add(Ellipsoid(k, v(1.15, 1.05, 0.95), t), 0.2));
    o.push(add(Cone(q(0.0, -0.5, -0.1), q(0.0, -1.9, -0.25), 0.68, cfg.pick(0.42, 0.5)), 0.2)); // muzzle
    o.push(add(Sphere(q(0.0, -2.0, -0.2), cfg.pick(0.45, 0.52)), 0.05)); // nose
    o.push(add(Tube::new(&[q(0.0, -0.4, -0.85), q(0.0, -1.45, -1.15)], &[0.52, cfg.pick(0.38, 0.48)], true), 0.08)); // jaw
    for s in [-1.0, 1.0] {
        o.push(add(Ellipsoid(q(s * 0.72, -0.25, -0.3), v(0.62, 0.5, 0.48), t * rot(0.0, s * 25.0, 0.0)), 0.3)); // ruff
        let shut = [q(s * 0.22, -1.02, 0.38), q(s * 0.55, -0.98, 0.22), q(s * 0.9, -0.78, 0.42)];
        o.push(sub(even(&shut, cfg.pick(0.18, 0.22)), 0.03));
        let brow = [q(s * 0.18, -0.95, 0.72), q(s * 0.6, -0.9, 0.62), q(s * 1.0, -0.6, 0.75)];
        o.push(add(even(&brow, cfg.pick(0.2, 0.26)), 0.1));
        let (e0, e1, e2) = (q(s * 0.65, 0.15, 0.55), q(s * 1.6, 0.35, 1.55), q(s * 2.8, 0.75, 2.15));
        let th = cfg.pick(0.95, 1.35);
        o.push(add(FlatCone::new(e0, e1, 0.55, 0.95, th, t * v(1.0, 0.0, -0.8)).rounded(0.22), 0.15));
        o.push(add(FlatCone::new(e1, e2, 0.95, cfg.pick(0.34, 0.5), th, t * v(1.0, 0.0, -0.8)).rounded(0.22), 0.08));
        let cup = t * v(0.0, -1.0, 0.0) * (th * 0.5 + 0.24);
        o.push(sub(RoundCone(e0.lerp(e1, 0.6) + cup, e1.lerp(e2, 0.55) + cup, 0.48, 0.16), 0.06));
    }
    // bushy tail curled round to the front
    let tail = spline(&[p(0.3, 1.7, 0.8), p(1.9, 1.5, 0.6), p(2.4, 0.2, 0.55), p(2.0, -1.0, 0.6)], 7);
    let n = tail.len();
    let rs: Vec<f64> = (0..n).map(|i| 0.4 + 0.45 * (PI * (0.15 + 0.8 * i as f64 / (n - 1) as f64)).sin()).collect();
    o.push(add(Tube::new(&tail, &rs, true), 0.1));
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, r_top) = base_dims(DIAM);
    let j = |x: f64, y: f64, z: f64| v(x, y, h + z);
    let col = |x: f64| j(x, AXIS.0, AXIS.1);
    let mut set = vec![sand(h, r_top, cfg)];
    set.push(drum(col(-10.0), col(6.4), RADIUS, SEED + 3, cfg));
    // the capital end has broken off and rolled a little away
    set.push(drum(j(7.3, 1.2, 1.7), j(10.1, 0.2, 1.3), 2.3, SEED + 4, cfg));
    set.push(add(Cuboid(j(10.2, 0.15, 1.3), v(cfg.pick(0.55, 0.7), 2.5, 2.3), 0.25, rot(0.0, 9.0, -20.0)), 0.1));
    set.push(carpet(h, cfg));
    flap(&mut set, h, cfg);
    // the stump it stood on, and rubble
    set.push(drum(j(5.6, 7.3, -0.4), j(5.9, 7.5, 3.8), 1.9, SEED + 5, cfg));
    let mut g = Rng::new(SEED + 6);
    for (x, y, r) in [(-9.6, -4.2, 0.8), (-2.4, -8.6, 0.65), (-1.1, -9.1, 0.45), (-7.4, 6.6, 1.05), (1.2, 8.8, 0.7), (10.0, -3.4, 0.6)] {
        let turn = rot(g.uniform(-25.0, 25.0), g.uniform(-25.0, 25.0), g.uniform(0.0, 180.0));
        set.push(add(Cuboid(j(x, y, 0.3), v(r * 1.2, r, r * 0.7), 0.18, turn), 0.08));
    }
    let mut pet = Vec::new();
    fox(&mut pet, j(5.4, -6.0, 0.25), rot(0.0, 0.0, -8.0), cfg);
    let (skin, late, wings, holes, hc) = mephit(cfg, h);

    // dust knocked out of the carpet: up behind on the right, and along the sand in front
    let mut dust = Vec::new();
    let line = spline(&[j(-4.8, 3.6, 2.6), j(-7.0, 4.5, 4.2), j(-8.4, 3.6, 6.6), j(-7.8, 3.4, 9.0), j(-6.3, 3.7, 9.7)], 12);
    cloud(&mut dust, &line, |t| 1.8 - 1.0 * smoothstep(0.3, 1.0, t), SEED + 7);
    let line = spline(&[j(-5.4, -1.8, 1.5), j(-7.5, -3.2, 1.3), j(-7.6, -5.0, 1.0), j(-6.7, -5.9, 0.7)], 12);
    cloud(&mut dust, &line, |t| 1.55 - 0.9 * t, SEED + 8);

    let (lo, hi) = (v(-r_top - 0.6, -r_top - 0.6, h - 1.2), v(r_top + 0.6, r_top + 0.6, h + 26.0));
    let mut f = Field::new(lo, hi, cfg.vox(0.105));
    f.apply_ops(&set);
    let mut puffs = Field::new(lo, hi, cfg.vox(0.105));
    puffs.apply_ops(&dust);
    let billow = Noise3::new(1.1, SEED + 13);
    puffs.ripple(0.6, move |p| 0.16 * billow.at(p));
    let mut pet_field = Field::new(lo, hi, cfg.vox(0.105));
    pet_field.apply_ops(&pet);
    let mut b = Field::new(lo, hi, cfg.vox(0.105));
    b.apply_ops(&skin);
    // skin in worn strata, as wind leaves sandstone, and pitted
    let (warp, pit) = (Noise3::new(1.5, SEED + 11), Noise3::new(0.42, SEED + 12));
    let (amp, band) = cfg.choose((0.085, 0.8), (0.045, 1.25));
    let pits = cfg.pick(0.03, 0.01);
    b.ripple(0.5, move |p| {
        let layer = ((p[2] + 0.25 * p[0] + 0.7 * warp.at(p)) / band).rem_euclid(1.0);
        amp * smoothstep(0.3, 0.0, (layer - 0.5).abs()) - pits * pit.at(p).abs()
    });
    b.apply_ops(&late);
    // the membranes a little thicker than the Smoke Mephit's, so that the worn holes print
    let mut skins = Field::new(lo, hi, cfg.vox(0.105));
    skins.apply_ops(&wings);
    let grow = cfg.pick(0.07, 0.18);
    skins.map(|_, d| d - grow);
    skins.apply_ops(&holes);
    for other in [&puffs, &pet_field, &b, &skins] {
        f.d.iter_mut().zip(&other.d).for_each(|(a, b)| *a = smin(f64::from(*a), f64::from(*b), 0.06) as f32);
    }
    f.map(|p, d| d.max(h - 0.6 - p[2]).max(if p[2] < h + 5.0 { p[0].hypot(p[1]) - (r_top - 0.15) } else { -1e3 }));
    f.fill_voids();
    let crown = f.surface_point(hc + v(0.5, -0.6, 0.0), UP, 3.0).map_or(0.0, |p| p[2] - h);
    let solid = bevel_base(DIAM, cfg).union(&f.to_solid()?);
    let mut parts = solid.decompose();
    if parts.len() > 1 {
        parts.sort_by(|a, b| b.volume().total_cmp(&a.volume()));
        parts.retain(|p| p.volume() > 0.5);
    }
    Ok(Built { pieces: vec![("", Manifold::batch_union(&parts))], info: vec![("height", crown)] })
}

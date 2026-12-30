//! Elemental Cataclysm (#1125), Gargantuan at the reduced scale of the library, 50 mm base: a storm with four heads, of earth, fire,
//! water and air. It has taken the roof of a cottage and somebody's cow; at its feet a weather prophet stands by the forecast.
use crate::bases::{Style, base_dims};
use crate::geom::{M3, UP, V3, basis, linspace, rot, v};
use crate::kits::common::on_base;
use crate::kits::elemental::{Vortex, blade_ops, catmull, crag, crystal, crystal_cluster, ribbon_ease, rock, tube_ops};
use crate::kits::flame::Flame;
use crate::kits::props::bolt;
use crate::mesh::corners;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Local, Op, Prim, Ring, Sphere, Tube, add, rod, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 50.0;
const SEED: u64 = 1125;
/// Height of the funnel over the ground; the clouds and the necks rise above it.
const TOP: f64 = 30.0;
const FRONT: V3 = v(0.0, -1.0, 0.0);

/// Mean radius of the funnel at the height z over the ground: a skirt of dust, a waist, a wide head.
fn girth(z: f64) -> f64 {
    let t = (z / TOP).clamp(0.0, 1.0);
    4.8 + 7.4 * t.powf(1.3) + 5.0 * (-z / 2.2).exp()
}

/// Point beside the funnel: angle in degrees (0 = +x, 270 = front), height over the ground, distance from its mean surface.
/// Also the direction outward and the one along the wind.
fn beside(h: f64, deg: f64, z: f64, lift: f64) -> (V3, V3, V3) {
    let (s, c) = deg.to_radians().sin_cos();
    let o = v(c, s, 0.0);
    (o * (girth(z) + lift) + UP * (h + z), o, v(-s, c, 0.0))
}

/// Frame of a head at c that looks along d: x to its left, y backward, z up.
fn look(c: V3, d: V3, s: f64) -> Local {
    let y = d.unit() * -1.0;
    let z = UP.perp(y).unit();
    Local { c, r: M3([y.cross(z), y, z]), s }
}

/// A part, cragged like rock if amp > 0.
fn skin(p: impl Prim + 'static, amp: f64, seed: u64, k: f64) -> Op {
    if amp > 0.0 { add(Displace(p, crag(seed, 1.5), amp), k) } else { add(p, k) }
}

/// Dragon-like head with its mouth open: about 9 long and 5 wide in local units, looking along -y. The neck joins at the origin.
fn head(cfg: &Cfg, l: &Local, amp: f64, seed: u64) -> Vec<Op> {
    let mut o = vec![
        skin(l.ball(v(0.0, 0.4, 0.7), v(2.6, 3.2, 2.3)), amp, seed, 0.8),
        skin(l.cone(v(0.0, -1.0, 0.8), v(0.0, -6.2, 0.2), 2.0, 1.3), amp, seed + 1, 0.8),
        // the lower jaw hangs open
        skin(l.cone(v(0.0, 0.2, -1.2), v(0.0, -5.0, -4.0), 1.6, 0.95), amp, seed + 2, 0.5),
        add(l.ball(v(0.0, -5.4, -4.0), v(0.9, 0.9, 0.9)), 0.3),
        // throat and gape
        sub(l.cone(v(0.0, -1.2, -1.0), v(0.0, -7.6, -2.3), 0.45, 1.0), 0.3),
    ];
    let tip = cfg.pick(0.2, 0.34);
    for s in [-1.0, 1.0] {
        o.extend([
            add(l.cone(v(s * 0.7, -3.2, 2.1), v(s * 2.2, -0.2, 2.9), 0.55, 0.8), 0.35),
            add(l.cone(v(s * 2.2, -0.2, 2.9), v(s * 2.7, 2.0, 2.6), 0.8, 0.4), 0.35),
            add(l.cone(v(s * 1.6, -2.6, 0.1), v(s * 2.5, 0.0, -0.3), 0.5, 0.8), 0.4),
            add(l.sphere(v(s * 0.75, -6.7, 1.1), 0.6), 0.3),
            sub(l.sphere(v(s * 0.85, -7.3, 1.2), 0.3), 0.1),
            sub(l.ball(v(s * 1.95, -1.9, 1.45), v(0.85, 1.0, 0.7)), 0.15),
            add(l.sphere(v(s * 1.6, -1.8, 1.4), 0.62), 0.05),
        ]);
        for (y, len) in [(-6.4, 1.5), (-5.0, 1.0), (-3.6, 0.9)] {
            let x = s * (0.95 + 0.12 * (y + 6.4));
            o.push(add(l.cone(v(x, y, -0.5), v(x, y - 0.2, -1.2 - len * 0.8), 0.45, tip), 0.1));
        }
        for (y, z) in [(-5.4, -3.6), (-4.1, -2.9)] {
            o.push(add(l.cone(v(s * 0.7, y, z), v(s * 0.75, y - 0.2, z + 1.6), 0.42, tip), 0.1));
        }
    }
    o
}

/// Neck along a smooth curve, its radius from r0 to r1.
fn neck(pts: &[V3], r0: f64, r1: f64) -> (Vec<V3>, Tube) {
    let line = catmull(pts, 7);
    let n = line.len();
    let r = linspace(r0, r1, n).collect::<Vec<_>>();
    let t = Tube::new(&line, &r, true);
    (line, t)
}

/// Head of earth, low on the right: boulders, crystal horns, a beard of stone.
fn earth(cfg: &Cfg, h: f64, rng: &mut Rng) -> Vec<Op> {
    let g = |x: f64, y: f64, z: f64| v(x, y, h + z);
    let (line, t) = neck(&[g(4.0, 0.0, 15.0), g(11.0, 0.0, 16.0), g(16.4, -2.0, 19.6), g(15.2, -7.0, 23.0)], 4.4, 2.7);
    let mut o = vec![add(t, 1.2)];
    for i in (5..line.len() - 2).step_by(3) {
        let d = (line[i + 1] - line[i - 1]).unit();
        let q = v(rng.uniform(2.3, 2.9), rng.uniform(2.7, 3.2), rng.uniform(2.6, 3.2));
        let m = M3([d, UP.perp(d).unit().cross(d), UP.perp(d).unit()]) * rot(rng.uniform(-30.0, 30.0), 0.0, rng.uniform(-14.0, 14.0));
        o.push(add(rock(line[i], q, m, SEED + i as u64, 1.1, 2.2), 0.25));
    }
    let l = look(g(14.8, -9.2, 24.0), v(-0.02, -1.0, -0.12), 1.08);
    o.extend(head(cfg, &l, 0.55, SEED + 40));
    for s in [-1.0, 1.0] {
        // horns of crystal, a row of smaller ones down the cheek
        for (q, d, len, r) in [
            (v(s * 1.5, 1.4, 1.8), v(s * 0.45, 0.7, 1.0), 6.6, 1.0),
            (v(s * 2.2, 1.4, 0.8), v(s * 0.9, 0.9, 0.35), 4.4, 0.8),
            (v(s * 1.7, 1.0, -1.0), v(s * 0.7, 0.8, -0.6), 3.2, 0.7),
        ] {
            o.push(add(crystal(l.p(q), l.r * d, len, r, 0.3, 20.0), 0.12));
        }
    }
    for (y, len) in [(-4.6, 2.4), (-3.0, 2.0)] {
        o.push(add(crystal(l.p(v(0.0, y, -3.4 - 0.5 * (y + 3.0) * -0.9)), v(0.0, 0.25, -1.0), len, 0.7, 0.4, 0.0), 0.12));
    }
    // crystals burst from the back of the neck
    let up = (line[14] - line[13]).unit();
    let n = UP.perp(up).unit();
    o.extend(crystal_cluster(cfg, line[14] + n * 2.2, (n + v(0.5, 0.4, 0.0)).unit(), rng, 4, (3.2, 5.0), (0.7, 1.0)));
    o
}

/// Head of fire, front left: a mane of flame down the neck and fire in the mouth.
fn fire(cfg: &Cfg, h: f64) -> Vec<Op> {
    let g = |x: f64, y: f64, z: f64| v(x, y, h + z);
    let (line, t) = neck(&[g(-4.0, -1.0, 23.0), g(-10.0, -1.6, 25.0), g(-15.0, -2.6, 29.6), g(-13.2, -6.4, 34.4)], 4.0, 2.4);
    let mut o = vec![add(t, 1.6)];
    let l = look(g(-12.6, -8.6, 35.8), v(-0.12, -1.0, -0.1), 1.0);
    o.extend(head(cfg, &l, 0.0, 0));
    for (i, len) in [(9, 5.4), (12, 6.4), (15, 7.0), (18, 6.4)] {
        let d = (line[i + 1] - line[i - 1]).unit();
        let n = UP.perp(d).unit();
        let x = d.cross(n);
        for (s, k) in [(0.0, 1.0), (-1.0, 0.76), (1.0, 0.76)] {
            let out = (n + x * (0.8 * s) - d * 0.3).unit();
            let sway = x * (if i % 2 == 0 { 0.9 } else { -0.9 }) - d * 0.5;
            o.extend(blade_ops(cfg, line[i] + out * 1.0, out + UP * 0.35, len * k, 1.5, sway, x + n * (0.5 * s), 0.35, 5, 0.42));
        }
    }
    // the crown
    for (q, d, len, w) in [
        (v(0.0, 1.0, 2.0), v(0.0, 0.6, 1.0), 9.0, 1.7),
        (v(-1.4, 1.2, 1.6), v(-0.4, 0.8, 0.9), 7.4, 1.5),
        (v(1.4, 1.2, 1.6), v(0.4, 0.8, 0.9), 7.4, 1.5),
        (v(-2.0, 1.4, 0.4), v(-0.9, 1.0, 0.4), 5.6, 1.3),
        (v(2.0, 1.4, 0.4), v(0.9, 1.0, 0.4), 5.6, 1.3),
    ] {
        o.extend(blade_ops(cfg, l.p(q), l.r * d, len, w, l.r * v(0.0, 0.9, -0.2), l.r * v(1.0, 0.0, 0.25), 0.35, 6, 0.42));
    }
    // fire on the tongue
    let p = [v(0.0, -0.8, -1.8), v(0.0, -3.4, -2.5), v(0.3, -5.8, -2.6), v(-0.2, -7.4, -1.6)].map(|q| l.p(q));
    o.push(add(Flame::new(cfg, &p, l.r * v(1.0, 0.0, 0.0), 0.85, 0.7), 0.25));
    o
}

/// Head of water, back right: a wave for a crest, fins, icicles under the neck.
fn water(cfg: &Cfg, h: f64) -> Vec<Op> {
    let g = |x: f64, y: f64, z: f64| v(x, y, h + z);
    let pts = [g(3.0, 4.0, 27.0), g(9.6, 7.8, 30.0), g(14.2, 8.6, 36.0), g(12.4, 5.0, 41.6)];
    let (line, _) = neck(&pts, 4.0, 2.4);
    // three strands of water twist round each other
    let mut o = Vec::new();
    let n = line.len();
    for j in 0..3 {
        let strand = (0..n).map(|i| {
            let t = i as f64 / (n - 1) as f64;
            let d = (line[(i + 1).min(n - 1)] - line[i.saturating_sub(1)]).unit();
            let u = UP.perp(d).unit();
            let (s, c) = (TAU * j as f64 / 3.0 + 4.4 * t).sin_cos();
            line[i] + (u * c + d.cross(u) * s) * (1.5 - 0.6 * t)
        });
        let r = linspace(2.8, 1.75, n).collect::<Vec<_>>();
        o.push(add(Tube::new(&strand.collect::<Vec<_>>(), &r, true), if j == 0 { 1.4 } else { 0.35 }));
    }
    let l = look(g(11.4, 2.6, 43.0), v(0.3, -1.0, -0.16), 1.0);
    o.extend(head(cfg, &l, 0.0, 0));
    // crest: tongues that roll over forward
    for (q, k) in [(v(0.0, 1.4, 1.6), 1.0), (v(-1.3, 2.0, 1.0), 0.78), (v(1.3, 2.0, 1.0), 0.78)] {
        let p = [v(0.0, 0.0, 0.0), v(0.0, 1.6, 2.6), v(0.0, 1.4, 5.4), v(0.0, -0.8, 6.8), v(0.0, -2.6, 5.8)].map(|a| l.p(q + a * k));
        o.push(add(Flame::new(cfg, &p, l.r * v(1.0, 0.0, 0.0), 1.7 * k, 0.9), 0.4));
    }
    for s in [-1.0, 1.0] {
        // fins behind the jaw
        for (a, k) in [(0.5, 1.0), (-0.2, 0.9), (-0.9, 0.7)] {
            let p = [v(s * 1.6, 0.8, 0.0), v(s * 3.4, 1.4, a), v(s * 4.6, 3.0, 1.9 * a), v(s * 5.0, 4.8, 3.0 * a)];
            let p = p.map(|q| l.p(q * k + v(s * 1.6, 0.8, 0.0) * (1.0 - k)));
            o.push(add(Flame::new(cfg, &p, l.r * v(0.0, 0.3, 1.0), 1.0, 0.5), 0.3));
        }
    }
    // icicles
    for (i, len) in [(8, 4.4), (11, 5.4), (14, 4.6), (17, 3.4)] {
        let p = line[i] - UP * 1.6;
        o.push(add(Cone(p, p - UP * (len + 1.4), 1.05, cfg.pick(0.22, 0.36)), 0.3));
    }
    o
}

/// Head of air, the highest: a thunderhead with bolts for horns and a bolt from its mouth down into the storm.
fn air(cfg: &Cfg, h: f64, rng: &mut Rng) -> Vec<Op> {
    let g = |x: f64, y: f64, z: f64| v(x, y, h + z);
    let (line, t) = neck(&[g(-1.0, 3.0, 29.0), g(-4.4, 7.6, 36.6), g(-6.0, 7.0, 44.6), g(-3.8, 2.6, 50.4)], 4.6, 2.5);
    let mut o = vec![add(t, 1.8)];
    // billows along the back of the neck
    for i in (4..line.len() - 1).step_by(2) {
        let d = (line[i + 1] - line[i - 1]).unit();
        let u = v(0.0, 1.0, 0.0).perp(d).unit();
        for s in [-1.0, 1.0] {
            let w = d.cross(u);
            let r = rng.uniform(1.5, 2.2);
            o.push(add(Sphere(line[i] + u * rng.uniform(1.4, 2.2) + w * (s * rng.uniform(1.0, 1.9)), r), 0.3));
        }
    }
    let l = look(g(-3.4, 0.2, 52.2), v(-0.08, -1.0, -0.24), 1.12);
    o.extend(head(cfg, &l, 0.0, 0));
    for [x, y, z, r] in [[0.0, 2.6, 1.6, 2.1], [-1.9, 2.4, 0.4, 1.7], [1.9, 2.4, 0.4, 1.7], [0.0, 1.0, 2.6, 1.5], [-1.4, 1.8, -1.6, 1.5], [1.4, 1.8, -1.6, 1.5]] {
        o.push(add(l.sphere(v(x, y, z), r), 0.3));
    }
    for s in [-1.0, 1.0] {
        let p = [v(s * 1.4, 1.4, 1.8), v(s * 3.0, 2.4, 4.4), v(s * 2.5, 2.9, 5.2), v(s * 4.4, 4.4, 8.6)].map(|q| l.p(q));
        o.push(add(bolt(cfg, &p, &[1.3, 1.1, 0.95, 0.45], l.r * v(0.0, 1.0, -0.4), 0.55, [1.15, 0.85]), 0.1));
    }
    // the bolt between the other heads, thick enough to stand
    let p = [l.p(v(0.0, -2.0, -1.8)), g(-1.8, -7.4, 45.6), g(-3.8, -7.0, 43.6), g(0.6, -7.2, 38.0), g(-1.4, -7.0, 36.4), g(0.4, -6.0, 29.0)];
    o.push(add(bolt(cfg, &p, &[1.0, 1.3, 1.25, 1.35, 1.3, 1.1], FRONT, 0.6, [1.12, 0.9]), 0.15));
    o
}

/// The funnel, its clouds and the streaks of wind round it.
fn storm(cfg: &Cfg, h: f64, rng: &mut Rng) -> Vec<Op> {
    let nz = Noise3::new(2.2, SEED);
    let mut o = vec![add(
        Vortex {
            z: (h - 0.8, h + TOP),
            radius: move |z: f64| girth(z - h),
            axis: |_| (0.0, 0.0),
            lobes: 8.0,
            amp: move |_, z: f64| 0.07 + 0.05 * ((z - h) / TOP).clamp(0.0, 1.0),
            twist: 0.13,
            noise: move |p: V3| nz.at(v(p[0], p[1], p[2] * 0.45)),
            namp: 0.25,
            rmax: 14.5,
            lip: 0.6,
        },
        0.0,
    )];
    o.push(add(Ellipsoid(v(0.0, 0.0, h + TOP - 0.4), v(11.4, 11.4, 4.4), M3::ID), 1.2));
    for k in 0..11 {
        let (s, c) = (TAU * k as f64 / 11.0 + rng.uniform(-0.12, 0.12)).sin_cos();
        let (q, r) = (rng.uniform(8.4, 9.6), rng.uniform(2.9, 3.9));
        o.push(add(Sphere(v(q * c, q * s, h + TOP + rng.uniform(-0.8, 1.2)), r), 0.4));
    }
    // flat streaks climb the funnel and leave it at the end
    for (a, z0, z1, w) in [(20.0, 2.0, 13.0, 1.5), (140.0, 3.0, 17.0, 1.7), (255.0, 1.6, 12.0, 1.5), (70.0, 13.0, 24.0, 1.8), (190.0, 15.0, 25.0, 1.7), (300.0, 17.0, 25.5, 1.8)] {
        let p = linspace(0.0, 1.0, 8).map(|t| beside(h, a + 165.0 * t, z0 + (z1 - z0) * t, 0.3 + 2.2 * t.powi(4)).0).collect::<Vec<_>>();
        o.extend(ribbon_ease(cfg, &p, (w, 0.7), (1.1, cfg.pick(0.45, 0.55)), UP, 5, 0.4, 0.6));
    }
    o
}

/// Gable roof torn off the cottage, in the frame l: ridge along x, open below. The chimney went with it.
fn torn_roof(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let t = cfg.pick(0.45, 0.6);
    let mut o = Vec::new();
    for s in [-1.0, 1.0] {
        let m = rot(-s * 42.0, 0.0, 0.0);
        let at = |x: f64, a: f64, z: f64| v(x, 0.0, 2.6) + m * v(0.0, s * a, z);
        o.push(add(l.cuboid(at(0.0, 2.1, -t), v(4.0, 2.3, t), 0.1, m), 0.0));
        for j in 0..3 {
            // courses of shingles
            let a = 0.9 + 1.4 * j as f64;
            o.push(add(l.cuboid(at(0.0, a, 0.12), v(4.0 - 0.3 * f64::from(j == 2), 0.6, 0.26), 0.05, m * rot(s * -9.0, 0.0, 0.0)), 0.0));
        }
    }
    o.push(add(l.cone(v(-4.0, 0.0, 2.7), v(4.0, 0.0, 2.7), 0.5, 0.5), 0.0));
    o.push(add(l.cuboid(v(1.9, 1.1, 2.9), v(0.75, 0.75, 1.9), 0.08, M3::ID), 0.0));
    o.push(add(l.cuboid(v(1.9, 1.1, 4.7), v(0.98, 0.98, 0.3), 0.05, M3::ID), 0.0));
    o
}

/// A cow of 6 mm on its way up, in the frame l: head to -x, back up. It takes this calmly.
fn cow(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let r = cfg.pick(0.38, 0.5);
    let mut o = vec![
        add(l.ball(v(0.0, 0.0, 0.0), v(2.5, 1.4, 1.5)), 0.0),
        add(l.ball(v(1.5, 0.0, 0.2), v(1.3, 1.3, 1.4)), 0.4),
        add(l.cone(v(-1.8, 0.0, 0.5), v(-3.1, 0.0, 1.2), 1.0, 0.8), 0.4),
        add(l.cone(v(-3.1, 0.0, 1.3), v(-4.5, 0.0, 0.6), 0.85, 0.65), 0.2),
        add(l.sphere(v(0.9, 0.0, -1.3), 0.75), 0.3),
        add(l.cone(v(2.7, 0.0, 0.8), v(4.0, 0.0, 2.0), r, r), 0.15),
        add(l.sphere(v(4.1, 0.0, 2.2), r + 0.2), 0.15),
    ];
    for s in [-1.0, 1.0] {
        o.extend([
            add(l.cone(v(-1.5, s * 0.8, -0.7), v(-2.7, s * 1.0, -2.6), 0.62, r), 0.2),
            add(l.cone(v(1.7, s * 0.8, -0.6), v(2.8, s * 1.0, -2.5), 0.68, r), 0.2),
            add(l.cone(v(-3.0, s * 0.6, 1.7), v(-3.2, s * 1.4, 2.7), r, r * 0.8), 0.1),
            add(l.cone(v(-2.8, s * 0.7, 1.3), v(-2.5, s * 1.7, 1.2), r, r), 0.1),
        ]);
    }
    o
}

/// Things that the wind carries, each held by a streak of wind from the funnel.
fn debris(cfg: &Cfg, h: f64, rng: &mut Rng) -> Vec<Op> {
    let mut o = Vec::new();
    let hold = |deg: f64, z: f64, lift: f64, r: f64| {
        let (a, ..) = beside(h, deg - 24.0, z - 1.6, -2.4);
        let (b, ..) = beside(h, deg, z, lift);
        add(Cone(a, b, r * 1.3, r), 0.4)
    };
    // roof, front left, over the cottage
    let (c, out, along) = beside(h, 214.0, 13.6, 2.6);
    let up = (UP + out * 0.5 + along * 0.3).unit();
    o.push(hold(214.0, 13.6, 2.8, 1.5));
    o.extend(torn_roof(cfg, &Local { c, r: basis(up, out), s: 0.95 }));
    // cow, front
    let (c, out, along) = beside(h, 283.0, 16.6, 2.6);
    o.push(hold(283.0, 16.6, 2.2, 1.0));
    let x = (along * -1.0 - UP * 0.35).unit();
    let y = (out * -1.0).perp(x).unit();
    o.extend(cow(cfg, &Local { c, r: M3([x, y, x.cross(y)]), s: 0.95 }));
    // cart wheel, right back
    let (c, out, _) = beside(h, 48.0, 9.0, 1.9);
    o.push(hold(48.0, 9.0, 1.9, 0.9));
    let n = (out + UP * 0.5).unit();
    let m = basis(n, UP);
    o.push(add(Ring(c, n, 2.9, cfg.pick(0.5, 0.62)), 0.1));
    o.push(add(Sphere(c, 0.95), 0.1));
    for k in 0..3 {
        let (s, q) = (PI * k as f64 / 3.0).sin_cos();
        let d = m * v(q, s, 0.0) * 2.9;
        o.push(add(rod(c - d, c + d, cfg.r_haft(0.42)), 0.1));
    }
    // uprooted tree, back left
    let (c, out, along) = beside(h, 140.0, 13.0, 2.0);
    o.push(hold(140.0, 13.0, 2.0, 1.0));
    let d = (along + UP * 0.45 + out * 0.15).unit();
    o.push(add(Cone(c - d * 3.4, c + d * 3.2, 0.95, 0.7), 0.3));
    let (a, b) = (UP.perp(d).unit(), UP.perp(d).unit().cross(d));
    for k in 0..5 {
        let (s, q) = (TAU * k as f64 / 5.0).sin_cos();
        let e = c - d * 3.0;
        let w = a * q + b * s;
        o.push(add(Cone(e, e - d * 1.7 + w * 1.6, 0.6, cfg.pick(0.3, 0.42)), 0.2));
    }
    for (t, q, r) in [(3.6, 0.0, 1.9), (2.8, 1.5, 1.5), (3.0, -1.5, 1.5), (5.0, 0.4, 1.4)] {
        o.push(add(Displace(Sphere(c + d * t + a * q, r), crag(SEED + 90, 1.0), 0.5), 0.25));
    }
    // stones and planks
    for (k, (deg, z)) in [(255.0, 8.0), (318.0, 8.6), (350.0, 5.6), (95.0, 17.5), (172.0, 7.4), (240.0, 20.6), (20.0, 20.8), (110.0, 5.4)].into_iter().enumerate() {
        let lift = 0.7;
        let (p, out, along) = beside(h, deg, z, lift);
        o.push(hold(deg, z, lift, 0.8));
        if k % 2 == 0 {
            let q = v(rng.uniform(1.2, 1.7), rng.uniform(1.0, 1.4), rng.uniform(1.0, 1.3));
            o.push(add(rock(p, q, rot(0.0, 0.0, rng.uniform(0.0, 90.0)), SEED + 60 + k as u64, 0.7, 1.2), 0.2));
        } else {
            let x = (along + UP * rng.uniform(0.2, 0.8)).unit();
            let z = out.perp(x).unit();
            o.push(add(Cuboid(p, v(2.7, 0.75, cfg.pick(0.38, 0.5)), 0.08, M3([x, z.cross(x), z])), 0.12));
        }
    }
    o
}

/// Cottage without its roof: four walls with timbers, a door, two windows, a bed under the open sky.
fn cottage(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let (a, b, t, z) = (3.9, 3.0, cfg.pick(0.5, 0.65), 4.4);
    let mut o = vec![add(l.cuboid(v(0.0, 0.0, z / 2.0 - 0.6), v(a, b, z / 2.0 + 0.6), 0.05, M3::ID), 0.0)];
    // hollow down to its floor
    o.push(sub(l.cuboid(v(0.0, 0.0, 4.0), v(a - 2.0 * t, b - 2.0 * t, 3.4), 0.05, M3::ID), 0.0));
    // the wall heads are broken
    for (x, y, r) in [(-2.4, -b, 1.0), (a, 0.6, 1.1), (1.0, b, 1.3), (-a, 1.6, 0.8)] {
        o.push(sub(l.sphere(v(x, y, z + 0.5), r), 0.0));
    }
    let r = 0.3;
    for (x, y) in [(-a, -b), (a, -b), (-a, b), (a, b), (-0.9, -b), (1.0, -b)] {
        o.push(add(l.cuboid(v(x, y, 1.8), v(r + 0.05, r + 0.05, 2.7), 0.05, M3::ID), 0.0));
    }
    for s in [-1.0, 1.0] {
        o.push(add(l.cuboid(v(0.0, s * b, 0.2), v(a, r, r), 0.05, M3::ID), 0.0));
        o.push(add(l.cuboid(v(s * a, 0.0, 0.2), v(r, b, r), 0.05, M3::ID), 0.0));
        o.push(add(l.cuboid(v(s * a, -0.8, 2.9), v(r, 1.9, r), 0.05, M3::ID), 0.0));
        o.push(sub(l.cuboid(v(s * 2.45, -b, 2.3), v(0.65, 0.42, 0.65), 0.05, M3::ID), 0.0));
    }
    o.push(sub(l.cuboid(v(0.05, -b, 1.3), v(0.62, 0.42, 1.5), 0.05, M3::ID), 0.0));
    // bed with a pillow
    o.push(add(l.cuboid(v(1.4, 0.7, 1.0), v(1.3, 0.9, 0.7), 0.15, M3::ID), 0.0));
    o.push(add(l.ball(v(2.3, 0.7, 1.8), v(0.45, 0.75, 0.4)), 0.05));
    o
}

/// The weather prophet, 6.5 mm: beard and robe blown aside, an umbrella turned inside out in one hand, in the other the
/// board with the forecast, a sun.
fn prophet(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let r = cfg.pick(0.42, 0.52);
    let mut o = vec![
        add(l.cone(v(0.15, 0.0, 0.2), v(0.0, 0.0, 3.6), 1.35, 0.8), 0.0),
        add(l.cone(v(0.6, 0.1, 0.5), v(2.0, 0.4, 0.7), 0.9, 0.4), 0.4),
        add(l.cone(v(-0.85, 0.0, 3.7), v(0.85, 0.0, 3.7), 0.62, 0.62), 0.3),
        add(l.sphere(v(0.0, -0.15, 5.0), 0.85), 0.12),
        add(l.cone(v(0.0, -0.7, 4.6), v(1.1, -1.0, 3.5), 0.55, r * 0.7), 0.15),
        add(l.ball(v(0.0, -0.95, 5.0), v(0.25, 0.25, 0.3)), 0.05),
        // brim and crown of the hat
        add(l.ball(v(0.0, 0.0, 5.55), v(1.35, 1.35, 0.36)), 0.05),
        add(l.cone(v(0.0, 0.1, 5.7), v(0.6, 0.4, 7.0), 0.75, r * 0.7), 0.1),
        // arms
        add(l.cone(v(0.85, -0.1, 3.7), v(1.9, -0.7, 4.4), 0.5, r), 0.15),
        add(l.cone(v(-0.85, -0.1, 3.7), v(-1.9, -0.8, 3.0), 0.5, r), 0.15),
        // staff of the umbrella
        add(l.cone(v(1.8, -0.7, 3.6), v(2.5, -0.7, 8.0), r, r), 0.05),
        // post of the board stands on the ground
        add(l.cone(v(-2.2, -0.9, -0.4), v(-2.2, -0.9, 4.4), r, r), 0.05),
        add(l.cuboid(v(-2.2, -1.1, 4.6), v(1.75, cfg.pick(0.38, 0.5), 1.45), 0.08, M3::ID), 0.05),
        add(l.ball(v(-2.2, -1.5, 4.6), v(0.6, 0.35, 0.6)), 0.0),
    ];
    for k in 0..8 {
        let (s, c) = (TAU * k as f64 / 8.0).sin_cos();
        let y = -1.1 - cfg.pick(0.4, 0.5);
        o.push(add(l.cone(v(-2.2 + 0.8 * c, y, 4.6 + 0.8 * s), v(-2.2 + 1.15 * c, y, 4.6 + 1.15 * s), 0.18, 0.16), 0.0));
    }
    // the umbrella: a cup of six ribs
    let top = l.p(v(2.4, -0.7, 7.2));
    let m = l.r * rot(0.0, 9.0, 0.0);
    let cup = cfg.pick(0.5, 0.65);
    o.push(add(Ellipsoid(top + m * v(0.0, 0.0, 1.5) * l.s, v(2.5, 2.5, 1.5) * l.s, m), 0.1));
    o.push(sub(Ellipsoid(top + m * v(0.0, 0.0, 1.5 + 2.0 * cup) * l.s, v(2.7 - cup, 2.7 - cup, 1.6) * l.s, m), 0.0));
    for k in 0..6 {
        let (s, c) = (TAU * k as f64 / 6.0).sin_cos();
        let p = |r: f64, z: f64| top + m * v(r * c, r * s, z) * l.s;
        o.extend(tube_ops(&[p(0.2, 0.1), p(1.4, 0.35), p(2.3, 1.1), p(2.7, 2.0)], r * 0.9, r * 0.75, 3, 0.05, 1.0));
    }
    o
}

/// Where the storm touches the ground, each element breaks out on its own side.
fn ground(cfg: &Cfg, h: f64, rng: &mut Rng) -> Vec<Op> {
    let g = |x: f64, y: f64, z: f64| v(x, y, h + z);
    let mut o = Vec::new();
    for j in 0..4 {
        // ridges of dust
        let a0 = 0.5 + j as f64 * PI / 2.0;
        let p = linspace(0.0, 1.0, 6).map(|t| {
            let (s, c) = (a0 + 1.7 * t).sin_cos();
            let r = 9.0 + 11.6 * t;
            g(r * c, r * s, 0.25 - 0.3 * t)
        });
        o.extend(tube_ops(&p.collect::<Vec<_>>(), 1.5, 0.6, 6, 0.4, 1.0));
    }
    // earth, right
    for [x, y, a, b, c] in [[18.6, -5.2, 2.8, 2.3, 2.2], [15.4, -11.2, 2.2, 1.9, 1.7], [20.4, 0.8, 1.7, 1.5, 1.3], [12.4, -16.6, 1.5, 1.3, 1.1]] {
        let m = rot(0.0, 0.0, rng.uniform(0.0, 90.0));
        o.push(add(rock(g(x, y, 0.3), v(a, b, c), m, SEED + (x * 7.0) as u64, 1.0, 1.8), 0.3));
    }
    o.extend(crystal_cluster(cfg, g(17.6, -7.6, 0.4), v(0.35, -0.1, 1.0), rng, 5, (4.0, 6.4), (0.8, 1.2)));
    // fire, left
    for (x, y, len, w) in [(-17.6, -0.6, 7.0, 1.7), (-15.4, 2.4, 9.0, 1.9), (-19.0, 3.2, 5.6, 1.5), (-16.4, 6.4, 6.4, 1.6), (-13.8, -2.2, 5.2, 1.4)] {
        o.push(add(Ellipsoid(g(x, y, 0.0), v(1.9, 1.7, 0.9), M3::ID), 0.4));
        let out = v(x, y, 0.0).unit();
        o.extend(blade_ops(cfg, g(x, y, -0.3), v(0.0, 0.0, 1.0) - out * 0.1, len, w, v(-y, x, 0.0).unit() * 1.1, out, 0.35, 6, 0.45));
    }
    // water, back right: a wave that breaks along the wind
    for (deg, r, k) in [(36.0f64, 17.4, 0.8), (50.0, 17.8, 1.0), (64.0, 17.8, 1.15), (78.0, 17.6, 0.95)] {
        let (s, c) = deg.to_radians().sin_cos();
        let (a, w) = (v(c, s, 0.0), v(-s, c, 0.0));
        let at = |u: f64, z: f64| a * r + w * (u * k) + UP * (h + z * k);
        let p = [at(-3.4, -0.2), at(-1.4, 1.6), at(-0.4, 4.0), at(1.2, 5.6), at(3.0, 4.8), at(3.2, 3.4)];
        o.push(add(Flame::new(cfg, &p, a, 2.5 * k, 1.1), 0.5));
        o.push(add(Ellipsoid(at(-0.6, 0.0), v(3.2, 3.2, 0.9) * k, M3::ID), 0.6));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, r) = base_dims(DIAM);
    let mut rng = Rng::new(SEED);
    let parts = [
        storm(cfg, h, &mut rng),
        earth(cfg, h, &mut rng),
        fire(cfg, h),
        water(cfg, h),
        air(cfg, h, &mut rng),
        debris(cfg, h, &mut rng),
        ground(cfg, h, &mut rng),
        cottage(cfg, &Local { c: v(-12.6, -13.6, h + 0.2), r: rot(0.0, 0.0, -34.0), s: 1.0 }),
        prophet(cfg, &Local { c: v(3.4, -18.6, h + 0.2), r: rot(0.0, 0.0, 6.0), s: 1.0 }),
    ];
    let mut f = Field::new(v(-r, -r, h - 0.7), v(r, r, h + 66.0), cfg.vox(0.165));
    // each part in its own order: its cuts reach what came before, so the parts that cut stand clear of the others
    for p in &parts {
        f.apply_ops(p);
    }
    let m = on_base(cfg, f, DIAM, Style::Rocky, SEED)?;
    let top = corners(&m).iter().map(|p| p[2]).fold(0.0, f64::max);
    figure(m, &[("top", top - h)])
}

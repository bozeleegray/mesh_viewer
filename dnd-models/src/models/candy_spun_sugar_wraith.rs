//! Spun-Sugar Wraith, Medium, 25 mm base: what is left when a fairground closes in the wrong season. A hooded specter
//! of cotton candy boils up out of its paper cone, with nothing in the hood but two burnt-sugar embers and a small round
//! mouth. Raccoons wash their food, and cotton candy dissolves in water: one has caught the wraith's sleeve and washes it
//! in a goldfish bowl from the fair, looking the other way. The goldfish comes up for the sugar; the wraith snatches at
//! the thief. Base: piped frosting with sprinkles, a strip of tickets, a pennant on a candy cane.
use crate::bases::base_dims;
use crate::geom::{interp, linspace, modulo, rot, v, M3, UP, V3};
use crate::kits::candy::{self, stout, TwistTube};
use crate::kits::limbs::limb;
use crate::kits::undead::spline;
use crate::noise::{bubbles, Noise3};
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Cuboid, Ellipsoid, Field, Func, Local, Op, Prim, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::TAU;

/// Axes of something that faces along f: x to its left, y backward, z up.
fn facing(f: V3) -> M3 {
    let back = -f.unit();
    let left = back.cross(UP).unit();
    M3([left, back, left.cross(back)])
}

/// A raccoon on its haunches in the frame b, the head turned toward `look`, its paws together in front of it.
fn raccoon(cfg: &Cfg, b: Local, look: V3, seed: u64) -> Field {
    // left, forward, up
    let q = |a: f64, f: f64, u: f64| v(a, -f, u);
    let thin = |r: f64| cfg.r_feature(r * b.s) / b.s;
    let hd = Local { c: b.p(q(0.0, 0.9, 6.5)), r: facing(look), s: b.s };

    // furry parts: body, haunches, arms, head with its ruff
    let mut fur = vec![
        add(b.ball(q(0.0, -0.5, 2.1), v(2.0, 1.9, 2.3)), 0.0),
        add(b.ball(q(0.0, 0.2, 4.1), v(1.55, 1.4, 1.9)), 0.7),
        add(hd.ball(q(0.0, 0.0, 0.0), v(1.6, 1.4, 1.35)), 0.35),
    ];
    for s in [-1.0, 1.0] {
        fur.push(add(b.ball(q(1.5 * s, 0.3, 1.3), v(0.95, 1.45, 1.35)), 0.2));
        let arm = [b.p(q(1.2 * s, 0.6, 4.7)), b.p(q(1.75 * s, 1.7, 3.4)), b.p(q(0.65 * s, 3.0, 3.6))];
        fur.push(add(limb(&arm, &[0.75 * b.s, 0.62 * b.s, 0.5 * b.s], 8), 0.2));
        fur.push(add(hd.ball(q(1.2 * s, 0.1, -0.4), v(0.85, 0.65, 0.8)), 0.25));
    }
    // tail round its left side, thicker at the dark rings
    let line = [q(0.0, -1.7, 0.9), q(0.6, -3.1, 0.9), q(2.0, -3.8, 1.1), q(3.2, -3.3, 1.5), q(3.7, -2.3, 2.3)];
    let tail = spline(&line.map(|p| b.p(p)), 12);
    let radii: Vec<f64> = linspace(0.0, 1.0, tail.len())
        .map(|u| {
            let taper = if u < 0.6 { 0.75 + 0.45 * u } else { 1.02 - 1.2 * (u - 0.6) };
            b.s * (taper + 0.13 * (3.0 * (TAU * 5.0 * u).sin()).clamp(-1.0, 1.0))
        })
        .collect();
    fur.push(add(Tube::new(&tail, &radii, false), 0.2));
    let mut f = candy::open_field(cfg, &fur, b.c[2], 0.09, 1.6);
    let hair = Noise3::new(0.55, seed);
    // tufts, each of them combed downward
    f.ripple(0.6, |p| {
        let tuft = hair.at(v(0.6 * p[0], 0.6 * p[1], 0.25 * p[2]));
        0.15 * hair.at(v(p[0], p[1], 0.4 * p[2])) + 0.16 * (1.0 - (tuft / 0.3).abs()).max(0.0)
    });

    // face: raised mask, eyes, pointed muzzle, ears
    let ear = thin(cfg.fdm_min(0.36, 0.58));
    let mut late = vec![
        add(hd.cone(q(0.0, 0.9, -0.3), q(0.0, 2.2, -0.45), 0.78, 0.42), 0.15),
        add(hd.sphere(q(0.0, 2.55, -0.36), 0.38), 0.04),
    ];
    for s in [-1.0, 1.0] {
        late.push(add(hd.ell(q(0.8 * s, 1.0, 0.2), v(0.72, 0.42, 0.42), rot(0.0, 20.0 * s, 0.0)), 0.05));
        late.push(add(hd.sphere(q(0.62 * s, 1.38, 0.26), 0.3), 0.03));
        late.push(add(hd.ell(q(1.05 * s, -0.1, 1.3), v(0.62, ear, 0.78), rot(0.0, 18.0 * s, 0.0)), 0.12));
        if !cfg.fdm {
            late.push(sub(hd.ell(q(1.08 * s, 0.32, 1.42), v(0.36, 0.2, 0.46), rot(0.0, 18.0 * s, 0.0)), 0.06));
        }
        if !cfg.fdm {
            // whisker pads and toes
            late.push(add(hd.ell(q(0.3 * s, 2.05, -0.55), v(0.34, 0.42, 0.3), M3::ID), 0.08));
            for t in [-0.3, 0.0, 0.3] {
                late.push(add(b.sphere(q((2.32 + t) * s, 2.85 - 0.5 * t.abs(), 0.3), 0.26), 0.05));
            }
        }
        // long hind foot beside the bowl; the hand closes on the floss with three fingers
        late.push(add(b.cone(q(1.7 * s, 0.8, 0.35), q(2.3 * s, 2.5, 0.35), 0.55, 0.45), 0.1));
        late.push(add(b.sphere(q(0.65 * s, 3.05, 3.6), 0.52), 0.08));
        for t in [-0.32, 0.0, 0.32] {
            let (a, e) = (q(0.65 * s, 3.2, 3.6 + t), q(0.1 * s, 3.75, 3.55 + 1.3 * t));
            late.push(add(b.cone(a, e, thin(0.27), thin(0.22)), 0.04));
        }
    }
    candy::stout_ops(cfg, &mut late);
    f.apply_ops(&late);
    f
}

/// Goldfish bowl standing on c, full to just below its lip, with rings on the water and the goldfish's head coming up on
/// the side `out`, mouth open.
fn fish_bowl(cfg: &Cfg, c: V3, out: V3) -> Vec<Op> {
    let glass = Ellipsoid(c + UP * 1.6, v(2.05, 2.05, 1.75), M3::ID);
    let filled = move |p: V3| {
        let q = (p[0] - c[0]).hypot(p[1] - c[1]);
        glass.at(p).max(p[2] - c[2] - 2.45 - 0.09 * (6.0 * q).cos())
    };
    let (lo, hi) = glass.bbox();
    let at = c + out.unit() * 0.8;
    let side = out.cross(UP).unit();
    let mut ops = vec![
        add(Func(filled, lo, hi), 0.1),
        add(Ring(c + UP * 2.75, UP, 1.6, cfg.r_feature(0.33)), 0.05),
        add(Cone(at + UP * 2.2, at + UP * 3.35, 0.5, 0.42), 0.05),
        sub(Sphere(at + UP * 3.85, 0.3), 0.04),
    ];
    ops.extend([-1.0, 1.0].map(|s| add(Sphere(at + UP * 3.1 + side * (0.46 * s), 0.24), 0.03)));
    ops
}

/// Strip of tickets lying buckled on an arc of radius r round the axis, z high, from the angle a0 on (degrees).
fn tickets(cfg: &Cfg, r: f64, z: f64, a0: f64, n: usize) -> Vec<Op> {
    const LONG: f64 = 2.1;
    let step = (LONG / r).to_degrees();
    let at = |r: f64, a: f64, z: f64| v(r * a.to_radians().cos(), r * a.to_radians().sin(), z);
    let thick = cfg.r_feature(0.32);
    let (mut ops, mut holes) = (Vec::new(), Vec::new());
    for i in 0..n {
        let a = a0 + step * i as f64;
        let m = rot(0.0, if i % 2 == 0 { 9.0 } else { -9.0 }, a + 90.0);
        let c = at(r, a, z);
        ops.push(add(Cuboid(c, v(0.55 * LONG, 0.85, thick), 0.12, m), 0.03));
        // a number stamped into it, and the notches where it tears off
        holes.push(sub(Cuboid(c + m * v(0.0, 0.0, thick), v(0.5, 0.32, 0.16), 0.08, m), 0.04));
        if i + 1 < n {
            for side in [-0.85, 0.85] {
                let e = at(r + side, a + 0.5 * step, z);
                holes.push(sub(Cone(e - UP, e + UP, 0.3, 0.3), 0.04));
            }
        }
    }
    ops.extend(holes);
    ops
}

/// Three-cornered pennant of half thickness t, waving: `deep` along its staff from `top` down, `long` in the direction d.
fn pennant(top: V3, d: V3, deep: f64, long: f64, t: f64) -> impl Prim {
    let d = d.unit();
    let across = UP.cross(d).unit();
    let slope = 0.5 * deep / long;
    let at = move |p: V3| {
        let l = p - top;
        let (u, w) = (l.dot(d), (l[2] + 0.5 * deep).abs());
        let n = l.dot(across) - 0.3 * (1.5 * u).sin();
        let edge = (w - slope * (long - u)) / (1.0 + slope * slope).sqrt();
        smax((n.abs() - t) * 0.9, edge.max(-u), 0.15)
    };
    let (a, e) = (top - UP * deep, top + d * long);
    let m = V3::splat(t + 0.5);
    Func(at, a.min(e) - m, top.max(e) + m)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 4820;
    let (_, h, r_top) = base_dims(DIAM);
    let z = |x: f64, y: f64, z: f64| v(x, y, h + z);
    let tube = |pts: &[V3], rs: &[f64]| Tube::new(pts, &rs.iter().map(|&r| stout(cfg, r)).collect::<Vec<_>>(), false);

    // the hood is bent down and a little to its right
    let bent = rot(18.0, 0.0, -6.0);

    // floss: trunk swaying up from the cone, shoulders, hood
    let mut ops = vec![
        add(Ellipsoid(z(0.0, 1.4, 10.2), v(4.3, 4.0, 3.0), M3::ID), 0.0),
        add(Ellipsoid(z(0.9, 1.2, 13.6), v(3.6, 3.2, 3.6), M3::ID), 1.4),
        add(Ellipsoid(z(0.4, 0.8, 18.4), v(4.3, 3.3, 4.0), M3::ID), 1.6),
        add(Ellipsoid(z(0.0, 0.6, 21.4), v(5.4, 3.0, 2.3), M3::ID), 1.4),
        add(Ellipsoid(z(-0.2, -1.5, 25.5), v(3.5, 3.7, 4.2), bent), 1.3),
        add(Cone(z(-0.2, 1.4, 28.0), z(0.8, 5.0, 29.6), 2.0, stout(cfg, 0.5)), 1.2),
    ];
    // billows: rings of (height, radius, puffs)
    let mut rng = Rng::new(SEED);
    for (up, rad, count) in [(9.4, 3.7, 9), (12.4, 3.0, 7), (16.0, 3.2, 8), (19.4, 4.0, 9), (22.0, 4.4, 7)] {
        for i in 0..count {
            let a = TAU * (i as f64 + rng.uniform(-0.3, 0.3)) / count as f64;
            if up > 21.0 && a.sin() < -0.2 {
                continue; // the face stays clear
            }
            let r = rng.uniform(1.25, 1.9);
            ops.push(add(Sphere(z(0.4 + rad * a.cos(), 1.1 + 0.82 * rad * a.sin(), up + rng.uniform(-0.8, 0.8)), r), 0.5));
        }
    }
    // arms with wide trailing sleeves
    let arms = [
        (-1.0, [z(-4.2, 0.4, 21.0), z(-7.2, 0.6, 17.2), z(-5.8, -4.2, 19.6)]),
        (1.0, [z(4.2, 0.4, 21.0), z(8.2, 0.8, 20.4), z(7.8, -1.6, 25.0)]),
    ];
    for (sx, q) in arms {
        ops.push(add(limb(&q, &[2.1, 1.7, 1.5], 8), 0.8));
        for (u, l) in [(0.45, 4.6), (0.7, 5.6), (0.92, 4.2)] {
            let p = if u > 0.5 { q[1] + (q[2] - q[1]) * u } else { q[0] + (q[1] - q[0]) * (2.0 * u) };
            let c = spline(&[p, p + v(sx * 0.4, 0.7, -0.5 * l), p + v(sx * 0.1, 1.9, -l)], 5);
            ops.push(add(tube(&c, &linspace(1.25, 0.42, c.len()).collect::<Vec<_>>()), 0.6));
            // the floss is melting: a bead of syrup at every tip
            ops.push(add(Sphere(c[c.len() - 1], stout(cfg, 0.58)), 0.15));
        }
    }
    let mut f = candy::open_field(cfg, &ops, h, 0.106, 4.0);

    // fibers: ridges winding up the body, broken by noise, and finer ones across them; where the sugar did not spin, it
    // stands in grains
    let grain = bubbles(1.5, 0.2, (0.22, 0.4), SEED);
    let (n1, n2) = (Noise3::new(1.6, SEED), Noise3::new(0.6, SEED + 1));
    f.map(|p, d| {
        if d.abs() >= 0.9 {
            return d;
        }
        let a = (p[1] - 1.0).atan2(p[0] - 0.3);
        let w = n1.at(v(p[0], p[1], p[2] * 0.6));
        let fiber = (5.0 * a + 1.15 * (p[2] - h) + 2.4 * w).sin().abs();
        let cross = (11.0 * a - 2.3 * (p[2] - h) + 3.1 * w + 1.2 * n2.at(p * 0.5)).sin().abs().sqrt();
        d + 0.30 * (0.5 - fiber.sqrt()) + 0.11 * (0.6 - cross) + 0.11 * n2.at(p) + 0.3 * w - 0.2 * grain(p)
    });

    // hood opening with two embers and a small round mouth, then crisp parts
    let m = bent;
    let p = |x: f64, y: f64, up: f64| z(-0.2, -1.7, 25.2) + m * v(x, y, up);
    let mut late = vec![
        sub(Ellipsoid(p(0.0, -3.0, -0.3), v(2.15, 2.8, 2.9), m), 0.35),
        add(Ellipsoid(p(0.0, -0.6, -0.4), v(1.7, 1.1, 2.3), m), 0.3),
        sub(Ellipsoid(p(0.0, -1.7, -1.25), v(0.5, 0.6, 0.72), m), 0.08),
    ];
    let rim: Vec<V3> = linspace(0.0, TAU, 25).map(|t| p(2.35 * t.cos(), -2.6 - 0.35 * t.sin(), -0.3 + 3.1 * t.sin())).collect();
    late.push(add(tube(&rim, &linspace(0.0, TAU, 25).map(|t| 0.62 + 0.12 * (3.0 * t).sin()).collect::<Vec<_>>()), 0.35));
    let reach = cfg.pick(1.0, 0.86); // thicker fingertips stay inside the base
    for (sx, q) in arms {
        late.push(add(Ellipsoid(p(sx * 0.75, -1.75, 0.35), v(0.58, 0.5, 0.42), m * rot(0.0, sx * 26.0, 0.0)), 0.05));
        let hand = q[2];
        let fw = if sx < 0.0 { v(0.2, -0.85, -0.5) } else { v(0.1, -0.5, 1.0) }.unit();
        let side = fw.cross(v(0.0, 0.3, 1.0)).unit();
        let up = side.cross(fw);
        late.push(add(Sphere(hand + fw * 1.3, 0.95), 0.4));
        for t in [-0.8, -0.25, 0.3, 0.85] {
            let d = (fw + side * (t * 0.75)).unit();
            let k = hand + fw * 1.5 + side * (t * 0.8);
            let finger = [k, k + d * 1.7 + up * 0.45, k + d * (3.0 * reach) - up * 0.1, k + d * (3.8 * reach) - up];
            late.push(add(tube(&finger, &[0.5, 0.42, 0.36, cfg.tip(0.15)]), 0.12));
        }
        let t = hand + fw - side * (sx * 0.6);
        late.push(add(tube(&[t, t + up + fw * 0.8, t + up * 1.1 + fw * 2.0], &[0.48, 0.4, cfg.tip(0.2)]), 0.12));
    }
    // threads that have come loose from the billows and bow out, both ends still in the floss
    for i in 0..cfg.choose(20, 9) {
        let (k, a) = (i as f64, 2.4 * i as f64);
        let up = 9.6 + 12.0 * (k * 0.618).fract();
        if up > 19.0 && a.sin() < 0.0 {
            continue; // not over the chest, where the hands and the hood are
        }
        let rad = interp(up, &[9.0, 13.0, 18.0, 22.0], &[4.6, 3.7, 4.6, 5.0]);
        let on = |a: f64, up: f64, out: f64| z(0.4 + (rad + out) * a.cos(), 1.1 + 0.8 * (rad + out) * a.sin(), up);
        let (da, rise) = (0.5 + 0.25 * k.sin(), 2.2 + (1.7 * k).cos());
        let line = [on(a, up, -0.9), on(a + 0.3 * da, up + 0.35 * rise, 1.1), on(a + 0.75 * da, up + 0.8 * rise, 1.15), on(a + da, up + rise, -0.9)];
        late.push(add(tube(&spline(&line, 5), &[0.31; 16]), 0.15));
    }
    // the edge of the hood is fraying: strings hang across the opening
    for (x0, x1, z0, z1) in [(-1.7, -2.0, 1.7, -0.6), (1.2, 2.05, 2.2, 0.2), (0.3, 1.5, 2.5, 1.9)] {
        let line = [p(x0, -2.75, z0), p(0.5 * (x0 + x1), -3.0, 0.5 * (z0 + z1) - 0.5), p(x1, -2.7, z1)];
        late.push(add(tube(&spline(&line, 5), &[0.36, 0.33, 0.31, 0.3, 0.3, 0.3, 0.3, 0.3, 0.31, 0.33, 0.36]), 0.15));
    }
    // curling wisps
    for (q, r) in [
        ([z(0.6, 4.4, 29.4), z(1.6, 6.2, 30.0), z(2.0, 7.4, 28.6), z(1.2, 7.4, 27.6)], 0.95),
        ([z(-3.4, 2.6, 13.0), z(-6.2, 4.4, 13.4), z(-7.2, 4.0, 15.4), z(-6.0, 3.6, 16.2)], 1.0),
        ([z(3.8, 3.2, 14.0), z(6.6, 4.6, 13.0), z(8.0, 3.8, 14.6), z(7.0, 3.2, 15.8)], 1.0),
    ] {
        let c = spline(&q, 6);
        late.push(add(tube(&c, &linspace(r, 0.42, c.len()).collect::<Vec<_>>()), 0.4));
    }
    // paper cone: rolled, with the free edge of the paper as a spiral step and stripes printed round it
    let paper = move |p: V3| {
        let (x, y, up) = (p[0], p[1] - 1.4, p[2] - h);
        let a = y.atan2(x);
        let turn = modulo((a - 0.42 * up) / TAU, 1.0);
        // creased by the fist that held it, soft with the syrup that ran down
        let crease = 0.09 * n1.at(p * 1.3) + 0.12 * (1.0 - (n1.at(p * 0.7 + V3::splat(9.0)) / 0.07).abs()).max(0.0);
        let print = crease + 0.1 * (3.0 * (5.0 * a + 0.9 * up).sin()).clamp(-1.0, 1.0);
        let d = (x.hypot(y) - (1.35 + 0.265 * up.clamp(0.0, 12.0) + 0.32 * turn + print)) * 0.9;
        smax(d, up - 9.6 - 0.25 * (3.0 * a).sin(), 0.3)
    };
    late.push(add(Func(paper, v(-5.0, -3.6, h - 0.8), v(5.0, 6.4, h + 10.2)), 0.08));
    f.apply_ops(&late);

    // the thief in front, side on, its face to the viewer; the bowl between its feet
    let (rx, ry) = (2.8, -6.0);
    let f_dir = v(-0.85, -0.53, 0.0).unit();
    let thief = Local { c: z(rx, ry, 0.3), r: facing(f_dir), s: 0.88 };
    let bowl = z(rx, ry, 0.3) + f_dir * 3.3;
    let beast = raccoon(cfg, thief, v(-0.25, -0.92, 0.22), SEED + 2);
    // floss pulled out of the right sleeve, through the paws and into the water
    let paws = thief.p(v(0.0, -3.1, 3.6));
    let [_, elbow, wrist] = arms[0].1;
    let line = [elbow.lerp(wrist, 0.7), z(-5.0, -4.7, 14.0), z(-2.5, -6.7, 8.2), paws, bowl + UP * 2.2 - f_dir * 0.75];
    let strand = TwistTube::tapered(&line, &[1.15, 0.9, 0.75, stout(cfg, 0.55), 0.65], 4, 0.18, 4.5);
    let stolen = candy::figure_field(cfg, &[add(strand, 0.0)], h, 0.09);

    let coil: Vec<V3> = linspace(0.0, 12.5, 60)
        .map(|t| z(4.0 * t.cos() * (1.0 - t / 26.0), 1.4 + 3.9 * t.sin() * (1.0 - t / 26.0), 1.0 + 0.09 * t))
        .collect();
    let mut ground = vec![
        candy::frosting(h, r_top, SEED, 0.6, 1.0),
        add(Ellipsoid(z(0.0, 1.4, 0.4), v(4.8, 4.6, 2.3), M3::ID), 0.6),
        add(Tube::new(&coil, &[0.75; 60], false), 0.2),
    ];
    ground.extend(fish_bowl(cfg, bowl, f_dir));
    // what the fair left behind
    ground.extend(tickets(cfg, 8.4, h + 0.85, 150.0, 5));
    let (cx, cy) = (7.2, 3.6);
    ground.push(candy::cane(cfg, &[z(cx, cy, 0.0), z(cx + 0.15, cy, 4.0), z(cx + 0.4, cy + 0.1, 8.2)], 0.6));
    ground.push(add(pennant(z(cx + 0.35, cy + 0.1, 7.8), v(-0.45, 0.89, 0.0), 2.8, 4.6, cfg.r_feature(0.35)), 0.06));
    let mut clear = vec![(0.0, 1.4, 5.6), (rx, ry, 3.2), (bowl[0], bowl[1], 2.6), (6.4, -6.8, 2.0), (cx, cy, 1.4)];
    clear.extend([150.0f64, 164.0, 179.0, 193.0, 207.0].map(|a| (8.4 * a.to_radians().cos(), 8.4 * a.to_radians().sin(), 1.7)));
    ground.extend(candy::sprinkles(cfg, h, r_top, 26, SEED, &clear, 0.6));
    Ok(candy::assemble(cfg, DIAM, SEED, vec![f, beast, stolen], &ground, 0.106)?.into())
}

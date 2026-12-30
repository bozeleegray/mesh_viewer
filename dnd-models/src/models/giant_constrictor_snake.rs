//! Giant Constrictor Snake (#1092), Huge, on the 50 mm base of the other Huge figures: which of the two is the statue? It
//! has squeezed the stone warrior and found no give in it. The expedition's cook stands on a broken column in the same
//! pose, with a pot for a helmet, a lid for a shield and a spoon for a sword, and does not breathe while the snake's tongue
//! tries his cheek. The bird on the spoon believes him.
use crate::bases::{base_dims, stones};
use crate::geom::{interp, linspace, rot, smoothstep, v, M3, UP, V3};
use crate::kits::limbs::FlatCone;
use crate::kits::place::facing;
use crate::kits::sculpt::{boulder, bump, disc, finish, ground, vine};
use crate::kits::sweep::{scales, Sweep};
use crate::noise::Noise2;
use crate::rng::Rng;
use crate::sdf::{add, rod, sub, Cone, Func, Local, Op, Prim, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 50.0;
const SEED: u64 = 10925;
/// Top of the base.
const H: f64 = 3.6;
/// The statue: foot of its plinth, radius and height of the plinth, scale of the warrior on it.
const STATUE: [f64; 2] = [4.0, 7.0];
const PLINTH: [f64; 2] = [5.4, 6.0];
const STONE: f64 = 1.62;
/// The drum of a column under the cook: x, y, radius, height.
const DRUM: [f64; 4] = [-12.5, -9.5, 4.3, 4.2];
/// Back of the snake's head, over the base top, and the way it points.
const HEAD: V3 = v(2.9, -9.6, 17.4);
const TOWARD: V3 = v(-0.985, -0.07, -0.14);

fn a(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, H + z)
}

/// `vine` in the frame b.
fn line(b: &Local, pts: &[V3], radii: &[f64]) -> Tube {
    vine(&pts.iter().map(|q| b.p(*q)).collect::<Vec<_>>(), &radii.iter().map(|r| r * b.s).collect::<Vec<_>>())
}

/// A distance function in the coordinates of the frame b, valid within `reach` of the point c.
fn shape(b: Local, c: V3, reach: f64, f: impl Fn(V3) -> f64 + Send + Sync + 'static) -> impl Prim {
    let (m, e) = (b.p(c), V3::splat(reach * b.s));
    Func(move |p: V3| b.s * f(b.inv(p)), m - e, m + e)
}

// ------------------------------------------------------------------ the snake

/// From the tip of the tail over the pavement, up round plinth and statue, to the back of the head.
fn snake() -> Sweep {
    let mut pts = vec![(a(17.5, -14.5, 0.5), UP), (a(19.6, -9.6, 0.9), UP), (a(16.2, -5.2, 1.6), UP), (a(10.4, -3.6, 2.1), v(0.1, -0.35, 1.0))];
    // two and three quarter turns, each lying on the one below
    let n = 30;
    for i in 0..=n {
        let u = f64::from(i) / f64::from(n);
        let (s, c) = (-90.0 - 990.0 * u).to_radians().sin_cos();
        let r = interp(u, &[0.0, 0.42, 0.62, 0.8, 1.0], &[7.7, 7.6, 6.5, 6.1, 5.7]);
        pts.push((a(STATUE[0] + r * c, STATUE[1] + r * s, 2.5 + 13.5 * u), v(c, s, 0.12 + 0.3 * u.powi(4))));
    }
    let d = TOWARD.unit();
    pts.extend([
        (a(11.7, 0.5, 18.3), v(0.6, -0.1, 1.0)),
        (a(10.8, -5.2, 19.6), v(0.35, -0.3, 1.0)),
        (a(7.2, -8.8, 19.0), v(0.1, -0.15, 1.0)),
        (HEAD + UP * H, UP.perp(d)),
    ]);
    let sec = [
        [0.0, 0.48, 0.48], [0.05, 1.15, 1.1], [0.12, 2.05, 1.95], [0.2, 2.5, 2.35], [0.35, 2.6, 2.45], [0.75, 2.58, 2.45], [0.87, 2.4, 2.3], [0.94, 2.05, 2.0],
        [1.0, 2.0, 1.9],
    ];
    Sweep::new(&pts, &sec, [0.5, 1.2])
}

/// The body with scales, belly plates and a row of dark saddles, each with a raised edge.
fn body(o: &mut Vec<Op>, t: &Sweep, cfg: &Cfg) {
    let (n, t) = (t.len(), t.clone());
    let (deep, edge) = (cfg.pick(0.17, 0.19), cfg.pick(0.17, 0.2));
    let small = !cfg.fdm;
    let (lo, hi) = t.bbox();
    let skin = move |p: V3| {
        let d = Prim::at(&t, p);
        if d.abs() > 0.7 {
            return d;
        }
        let q = t.round_coords(p);
        let r = Sweep::at(&t, q.0).2[0];
        let belly = smoothstep(-0.55, -0.72, q.2);
        let plate = smoothstep(0.5, 0.36, ((q.0 / 1.2).rem_euclid(1.0) - 0.5).abs());
        let scale = if small { scales(q, 26.0, 0.78) } else { scales(q, 16.0, 1.25) };
        // saddles with a pinched middle
        let u = ((q.0 / 5.4).rem_euclid(1.0) - 0.5) * 5.4;
        let w = q.1.atan2(q.2) * r;
        let spot = (u / (1.15 + 0.35 * (w / r).abs())).hypot(w / (0.95 * r));
        let (ring, inside) = (smoothstep(0.26, 0.1, (spot - 1.0).abs()), smoothstep(1.0, 0.85, spot));
        let back = 0.07 - deep * scale * (1.0 - 0.45 * inside.max(ring)) + edge * ring - 0.13 * inside;
        // smooth toward the head and on the thin end of the tail
        let fade = smoothstep(n, n - 1.5, q.0) * smoothstep(0.4, 1.4, r);
        d + fade * (belly * (0.05 - 0.15 * plate) + (1.0 - belly) * back)
    };
    o.push(add(Func(skin, lo - V3::splat(0.3), hi + V3::splat(0.3)), 0.12));
}

/// Half width of the snake's head at y.
fn lip(y: f64) -> f64 {
    interp(-y, &[0.0, 1.5, 3.2, 4.8, 6.2], &[1.9, 2.15, 1.8, 1.4, 0.95])
}

/// The head, mouth shut, one brow up; the tongue feels the cook's cheek.
fn head(o: &mut Vec<Op>, cheek: V3, cfg: &Cfg) {
    let k = Local { c: HEAD + UP * H, r: facing(TOWARD, UP), s: 1.5 };
    let rows = [
        [1.5, 0.0, 1.35, 1.27], [0.0, 0.0, 1.9, 1.35], [-1.5, 0.05, 2.15, 1.3], [-3.2, 0.0, 1.8, 1.15], [-4.8, -0.05, 1.4, 0.95], [-6.2, -0.1, 0.95, 0.75],
    ];
    let pts: Vec<_> = rows.iter().map(|r| (k.p(v(0.0, r[0], r[1])), k.r * UP)).collect();
    let sec: Vec<_> = rows.iter().map(|r| [(1.5 - r[0]) / 7.7, r[2] * k.s, r[3] * k.s]).collect();
    o.push(add(Sweep::new(&pts, &sec, [1.0, 1.05]), 0.5));
    for s in [-1.0, 1.0] {
        o.push(add(k.ell(v(1.35 * s, -0.3, -0.2), v(0.95, 1.7, 1.05), rot(0.0, 0.0, 8.0 * s)), 0.5)); // jaw muscle
        // big shields between the eyes and along the snout
        o.push(add(k.ball(v(0.55 * s, -2.7, 0.98), v(0.5, 1.0, 0.25)), 0.08));
        o.push(add(k.ball(v(0.42 * s, -4.5, 0.78), v(0.38, 0.75, 0.22)), 0.08));
        let c = v(1.3 * s, -3.4, 0.6);
        let look = v(0.72 * s, -0.62, 0.22).unit();
        o.push(add(k.sphere(c, 0.85), 0.12));
        // slit pupil
        let (m, w) = (c + look * 0.88, UP.perp(look));
        o.push(sub(k.cone(m - w * 0.42, m + w * 0.42, cfg.pick(0.15, 0.2), cfg.pick(0.15, 0.2)), 0.03));
        // brow: the one toward the viewer goes up, the other one down
        let z = if s > 0.0 { 0.42 } else { -0.02 };
        o.push(add(line(&k, &[v(0.75 * s, -4.55, 0.8 + 0.4 * z), v(1.2 * s, -3.9, 1.12 + z), v(1.62 * s, -3.0, 1.12 + z), v(1.75 * s, -2.0, 0.75)], &[0.24, 0.3, 0.32, 0.24]), 0.12));
        // the mouth, drawn up at the corner; heat pits in the lip above it, nostril
        let mut lips: Vec<V3> = linspace(0.3, -6.2, 12).map(|y| v(s * 0.96 * lip(y), y, -0.42 + 0.5 * smoothstep(-1.8, 0.3, y))).collect();
        lips.extend([v(0.55 * s, -6.7, -0.42), v(0.0, -6.88, -0.42)]);
        o.push(sub(line(&k, &lips, &[cfg.pick(0.13, 0.17)]), 0.05));
        for y in cfg.choose(&[-3.5, -4.2, -4.9, -5.6][..], &[-3.7, -4.7, -5.7][..]) {
            o.push(sub(k.sphere(v(s * 1.02 * lip(*y), *y, 0.0), cfg.pick(0.17, 0.21)), 0.04));
        }
        o.push(sub(k.sphere(v(0.62 * s, -6.35, 0.38), cfg.pick(0.18, 0.21)), 0.04));
    }
    // forked tongue, both ends on the cheek
    let from = k.p(v(0.0, -6.1, -0.45));
    let fork = from.lerp(cheek, 0.68) - UP * 0.35;
    let r = cfg.pick(0.44, 0.55);
    o.push(add(vine(&[from, from.lerp(cheek, 0.4) - UP * 0.35, fork], &[r + 0.1, r, r]), 0.08));
    for s in [-1.0, 1.0] {
        let end = cheek + v(-0.2, 0.55 * s, 0.75 * s);
        o.push(add(vine(&[fork, fork.lerp(end, 0.5) + v(0.0, 0.2 * s, 0.15 * s), end], &[r, r - 0.03, r - 0.08]), 0.06));
    }
}

// ------------------------------------------------------------------ the statue and the cook

/// Head of the warrior on a stump of neck: stone with a crested helmet, or the cook in his pot.
fn face(o: &mut Vec<Op>, b: Local, cook: bool, cfg: &Cfg) {
    let c = v(0.0, -0.2, 11.7);
    o.push(add(b.cone(v(0.0, 0.1, 9.2), v(0.0, 0.0, 10.9), 0.95, 0.9), 0.15));
    o.push(add(b.ball(c, v(1.5, 1.55, 1.65)), 0.15));
    for s in [-1.0, 1.0] {
        o.push(add(b.ball(c + v(1.5 * s, 0.1, -0.2), v(0.35, 0.5, 0.6)), 0.1)); // ears
        let eye = v(0.62 * s, -1.42, 11.95);
        o.push(add(b.sphere(eye, if cook { 0.52 } else { 0.42 }), 0.05));
        if cook {
            // nothing moves but the eyes
            o.push(sub(b.sphere(eye + v(0.78, -0.6, 0.12).unit() * 0.55, cfg.pick(0.24, 0.3)), 0.02));
        }
    }
    if !cook {
        o.push(add(b.cone(v(0.0, -1.5, 12.2), v(0.0, -1.85, 11.6), 0.3, 0.4), 0.1)); // the end of the nose is gone
        o.push(sub(line(&b, &[v(-0.5, -1.55, 10.75), v(0.0, -1.68, 10.82), v(0.5, -1.55, 10.75)], &[0.14]), 0.04));
        // helmet with cheek pieces and a crest
        o.push(add(b.ball(v(0.0, 0.0, 12.75), v(1.78, 1.85, 1.5)), 0.05));
        o.push(add(Ring(b.p(v(0.0, 0.0, 12.5)), b.r * UP, 1.72 * b.s, 0.24 * b.s), 0.06));
        for s in [-1.0, 1.0] {
            o.push(add(FlatCone::new(b.p(v(1.5 * s, -0.7, 12.4)), b.p(v(1.05 * s, -1.25, 10.7)), 0.62 * b.s, 0.35 * b.s, 0.45 * b.s, b.r * v(0.0, 1.0, 0.0)).rounded(0.15), 0.08));
        }
        let teeth = cfg.pick(0.09, 0.12);
        let crest = move |p: V3| {
            let q = p - v(0.0, 0.0, 12.3);
            let (r, w) = (q[1].hypot(q[2]), q[1].atan2(q[2])); // 0 up, positive to the back
            let hair = teeth * (0.5 + 0.5 * (w * 14.0).cos()) * smoothstep(2.0, 2.3, r);
            0.9 * ((q[0].abs() - 0.42 + hair).max((r - 2.3).abs() - 0.75).max((w - 0.75).abs() * r - 1.5 * r))
        };
        o.push(add(shape(b, v(0.0, 0.3, 12.3), 3.6, crest), 0.05));
        return;
    }
    o.push(add(b.ball(v(0.0, -1.85, 11.5), v(0.42, 0.5, 0.42)), 0.1));
    for s in [-1.0, 1.0] {
        // moustache, brows as high as they go, chin strap
        o.push(add(line(&b, &[v(0.1 * s, -1.75, 11.05), v(0.85 * s, -1.6, 10.95), v(1.45 * s, -1.2, 11.2)], &[0.38, 0.42, cfg.pick(0.28, 0.38)]), 0.08));
        o.push(add(line(&b, &[v(0.25 * s, -1.55, 12.62), v(0.7 * s, -1.5, 12.78), v(1.15 * s, -1.2, 12.6)], &[cfg.pick(0.24, 0.32)]), 0.05));
        o.push(add(line(&b, &[v(1.72 * s, -0.3, 12.8), v(1.5 * s, -0.55, 11.3), v(0.9 * s, -0.95, 10.25), v(0.0, -1.2, 10.05)], &[cfg.pick(0.27, 0.34)]), 0.05));
    }
    o.push(sub(line(&b, &[v(-0.5, -1.45, 10.6), v(0.0, -1.55, 10.52), v(0.5, -1.45, 10.6)], &[0.17]), 0.04));
    // sweat on the temple and the cheek away from the snake
    for (q, r) in [(v(-1.32, -0.95, 11.75), 0.34), (v(-1.2, -1.05, 10.85), 0.3)] {
        let r = cfg.pick(r, r + 0.06);
        o.push(add(b.cone(q, q + v(0.0, 0.05, 0.6), r, 0.18), 0.03));
    }
    // the pot, its handle behind, with a scrubbing brush for a crest
    let t = |z: f64| b.p(v(0.0, -0.05, z));
    o.push(add(disc(t(13.2), t(14.7), 1.82, 1.72, 0.2), 0.04));
    o.push(add(Ring(t(13.25), b.r * UP, 1.8, cfg.pick(0.27, 0.34)), 0.05));
    o.push(add(b.cone(v(0.0, 1.5, 13.7), v(0.0, 4.3, 14.1), 0.5, 0.42), 0.12));
    o.push(add(b.cuboid(v(0.0, 0.0, 14.95), v(0.55, 1.75, 0.35), 0.15, M3::ID), 0.05));
    let cut = cfg.pick(0.16, 0.2);
    let pitch = cfg.pick(0.62, 0.9);
    let bristles = move |p: V3| {
        let q = p - v(0.0, 0.0, 15.7);
        let row = cut * smoothstep(0.55, 0.95, (std::f64::consts::PI * q[1] / pitch).cos().abs());
        0.85 * ((q[0].abs() - 0.42 - 0.12 * q[2] - 0.2 + row).max(q[1].abs() - 1.55 - 0.15 * q[2]).max(q[2].abs() - 0.65))
    };
    o.push(add(shape(b, v(0.0, 0.0, 15.7), 2.1, bristles), 0.03));
}

/// The warrior's pose, once in stone and once in fear: feet apart, chin up, right arm raised, shield before the chest.
fn warrior(o: &mut Vec<Op>, b: Local, cook: bool, cfg: &Cfg) {
    for s in [-1.0, 1.0] {
        let leg = [v(1.0 * s, 0.0, 5.4), v(1.35 * s, -0.4, 3.1), v(1.6 * s, 0.1, 0.6)].map(|q| b.p(q));
        o.push(add(Tube::new(&leg, &[1.2, 0.98, 0.78].map(|r| r * b.s), true), 0.15));
        o.push(add(b.ball(v(1.75 * s, -0.7, 0.45), v(0.85, 1.55, 0.65)), 0.15));
        o.push(add(Ring(b.p(v(1.52 * s, 0.0, 1.5)), b.r * v(0.06 * s, 0.1, 1.0).unit(), 0.78 * b.s, 0.24 * b.s), 0.06)); // cuff of the boot
    }
    // tunic with folds
    let skirt = disc(v(0.0, 0.0, 3.5), v(0.0, 0.0, 6.6), 2.45, 1.8, 0.3);
    let folds = move |p: V3| 0.8 * (skirt.at(p) + 0.2 * ((6.6 - p[2]) / 3.0).clamp(0.0, 1.0) * (11.0 * p[0].atan2(p[1])).sin());
    o.push(add(shape(b, v(0.0, 0.0, 5.0), 3.2, folds), 0.1));
    o.push(add(b.ball(v(0.0, 0.0, 7.6), v(2.05, 1.5, 2.2)), 0.25));
    o.push(add(b.ball(v(0.0, -0.1, 8.7), v(2.35, 1.55, 1.45)), 0.25));
    let belt = if cook { 2.05 } else { 1.95 };
    o.push(add(Ring(b.p(v(0.0, if cook { -0.15 } else { 0.0 }, 6.4)), b.r * UP, belt * b.s, 0.3 * b.s), 0.08));

    // the raised arm and what it holds
    let hand = v(-3.9, -1.0, 12.6);
    let up = [v(-2.0, 0.0, 9.3), v(-3.9, -0.5, 10.0), hand].map(|q| b.p(q));
    o.push(add(Tube::new(&up, &[1.1, 0.95, 0.75].map(|r| r * b.s), true), 0.2));
    o.push(add(b.ball(hand, v(0.95, 0.95, 0.85)), 0.12));
    for z in [-0.4, 0.0, 0.4] {
        o.push(sub(Ring(b.p(hand + v(0.0, 0.0, z)), b.r * UP, 0.96 * b.s, 0.15), 0.04)); // fingers
    }
    let at = |z: f64| b.p(v(hand[0], hand[1], z));
    // the shield arm
    let front = v(1.3, -1.9, 8.1);
    let arm = [v(2.0, 0.0, 9.3), v(3.35, -0.7, 7.5), front].map(|q| b.p(q));
    o.push(add(Tube::new(&arm, &[1.1, 0.95, 0.75].map(|r| r * b.s), true), 0.2));
    let (c, n) = (v(0.9, -2.35, 8.3), v(0.1, -1.0, 0.1).unit());
    let plate = |t: f64, r: f64| disc(b.p(c - n * 0.35), b.p(c + n * t), r * b.s, (r - 0.15) * b.s, 0.12);
    o.push(add(b.cone(front, c, 0.8, 0.8), 0.1));
    o.push(add(plate(0.3, 2.1), 0.05));
    o.push(add(Ring(b.p(c + n * 0.25), b.r * n, 1.8 * b.s, 0.24 * b.s), 0.05));

    if cook {
        o.push(add(b.ball(v(0.0, -0.5, 7.2), v(2.25, 1.95, 1.9)), 0.25));
        // apron with a pocket and a stain
        o.push(add(b.cuboid(v(0.0, -2.12, 4.6), v(1.55, 0.35, 1.75), 0.2, rot(-7.0, 0.0, 0.0)), 0.08));
        o.push(add(b.cuboid(v(0.35, -2.5, 4.4), v(0.75, 0.22, 0.6), 0.1, rot(-7.0, 0.0, 0.0)), 0.04));
        // knob of the lid
        o.push(add(b.cone(c, c + n * 0.9, 0.42, 0.42), 0.05));
        o.push(add(b.ball(c + n * 1.05, v(0.65, 0.4, 0.65)), 0.05));
        // wooden spoon
        let r = cfg.pick(0.44, 0.54);
        o.push(add(rod(at(11.1), at(16.6), r), 0.06));
        let bowl = v(hand[0], hand[1], 17.3);
        o.push(add(b.ball(bowl, v(1.05, 0.62, 1.35)), 0.15));
        o.push(sub(b.ball(bowl + v(0.0, -0.62, 0.0), v(0.7, 0.42, 0.95)), 0.06));
        bird(o, Local { c: b.p(bowl + UP * 2.05), r: rot(0.0, 0.0, 28.0), s: 1.0 }, cfg);
    } else {
        // boss, and a crack from the rim: the snake has tried hard
        o.push(add(b.ball(c + n * 0.35, v(0.75, 0.5, 0.75)), 0.05));
        let crack = [v(2.7, -2.75, 9.6), v(1.95, -2.75, 9.35), v(1.9, -2.72, 8.9), v(1.45, -2.7, 8.7)];
        o.push(sub(Tube::new(&crack.map(|q| b.p(q)), &[0.3, 0.27, 0.25, 0.18], false), 0.03));
        // strips of the cuirass over the shoulders
        for s in [-1.0, 1.0] {
            o.push(add(b.ball(v(2.15 * s, 0.0, 9.65), v(1.15, 1.3, 0.75)), 0.08));
        }
        // sword, its point broken off long ago
        o.push(add(rod(at(11.5), at(13.8), 0.42 * b.s), 0.06));
        o.push(add(Sphere(at(11.3), 0.62 * b.s), 0.06));
        o.push(add(b.cuboid(v(hand[0], hand[1], 13.75), v(1.35, 0.42, 0.32), 0.15, M3::ID), 0.05));
        o.push(add(FlatCone::new(at(13.8), at(17.2), 0.68 * b.s, 0.55 * b.s, 0.62 * b.s, b.r * v(1.0, 0.0, 0.0)).rounded(0.3), 0.06));
        o.push(sub(b.cuboid(v(hand[0] + 0.7, hand[1], 18.2), v(1.5, 1.0, 0.7), 0.05, rot(0.0, 32.0, 0.0)), 0.03));
    }
    face(o, b, cook, cfg);
}

/// The bird that has settled on the spoon, as on any statue.
fn bird(o: &mut Vec<Op>, b: Local, cfg: &Cfg) {
    o.push(add(b.ball(v(0.0, 0.1, 0.0), v(1.0, 1.45, 1.05)), 0.12));
    o.push(add(b.sphere(v(0.0, -0.95, 1.05), 0.82), 0.25));
    o.push(add(b.cone(v(0.0, -1.55, 1.0), v(0.0, -2.35, 0.85), 0.4, cfg.pick(0.24, 0.42)), 0.06));
    o.push(add(FlatCone::new(b.p(v(0.0, 1.0, 0.2)), b.p(v(0.0, 2.9, 0.75)), 0.65, 0.5, cfg.pick(0.7, 1.0), b.r * v(1.0, 0.0, 0.0)).rounded(0.2), 0.2));
    for s in [-1.0, 1.0] {
        o.push(add(b.ell(v(0.88 * s, 0.4, 0.1), v(0.35, 1.25, 0.65), rot(-10.0, 0.0, 6.0 * s)), 0.06));
        o.push(sub(b.sphere(v(0.72 * s, -1.4, 1.25), cfg.pick(0.19, 0.25)), 0.03));
    }
}

// ------------------------------------------------------------------ the ruin

/// Fluted piece of a column with its foot at c; its top is cut by the plane through c + UP * tall with the normal n.
fn column(c: V3, r: f64, tall: f64, n: V3, cfg: &Cfg) -> Op {
    let (n, deep) = (n.unit(), cfg.pick(0.32, 0.36));
    let rough = Noise2::new(1.3, SEED + 3);
    let broken = if n[2] > 0.999 { 0.0 } else { 0.55 };
    let f = move |p: V3| {
        let q = p - c;
        let flute = deep * (0.5 + 0.5 * (14.0 * q[1].atan2(q[0])).cos()).powi(2);
        let chips = broken * rough.at(p[0], p[1]);
        0.8 * (q[0].hypot(q[1]) - r + flute).max((q - UP * tall).dot(n) + chips).max(-0.5 - q[2])
    };
    add(Func(f, c - v(r, r, 0.6), c + v(r, r, tall + 2.5)), 0.05)
}

fn ruin(o: &mut Vec<Op>, cfg: &Cfg) {
    // plinth of the statue with a molding at the top
    let [x, y] = STATUE;
    let [r, tall] = PLINTH;
    o.push(add(disc(a(x, y, -0.4), a(x, y, tall), r, r, 0.2), 0.05));
    o.push(add(Ring(a(x, y, tall - 0.4), UP, r - 0.1, 0.42), 0.08));
    let [x, y, r, tall] = DRUM;
    o.push(column(a(x, y, 0.0), r, tall, UP, cfg));
    // what is left of the column behind, with ivy
    let c = a(-14.0, 9.6, 0.0);
    o.push(column(c, 3.6, 12.5, v(0.42, -0.25, 1.0), cfg));
    let turn = |t: f64| {
        let w = -2.6 + 3.9 * t;
        c + v(3.55 * w.cos(), 3.55 * w.sin(), 0.2 + 9.4 * t)
    };
    o.push(add(vine(&linspace(0.0, 1.0, 9).map(turn).collect::<Vec<_>>(), &[0.6, 0.5, cfg.pick(0.4, 0.5)]), 0.1));
    let mut g = Rng::new(SEED + 4);
    let n = cfg.choose(15, 10);
    for i in 0..n {
        let p = turn((f64::from(i) + 0.6) / f64::from(n));
        let out = (p - c).with_z(0.0).unit();
        let side = out.cross(UP) * if i % 2 == 0 { 1.0 } else { -1.0 };
        let tip = p + out * 0.45 + side * g.uniform(0.9, 1.3) + UP * g.uniform(-0.3, 0.7);
        o.push(add(FlatCone::new(p, tip, 0.45, 0.8, cfg.pick(0.7, 1.05), (tip - p).cross(out)).rounded(0.25), 0.08));
    }
    // the head of another statue, which did have some give in it
    let b = Local { c: a(4.6, -17.0, 2.3) - rot(0.0, 62.0, -18.0) * v(0.0, -0.2, 11.7) * STONE, r: rot(0.0, 62.0, -18.0), s: STONE };
    face(o, b, false, cfg);
    let mut g = Rng::new(SEED + 5);
    let blocks = [
        (-3.6, -18.8, 1.7), (10.6, -20.0, 1.2), (-1.2, -21.0, 1.1), (-19.8, 2.0, 1.8), (-17.4, 4.2, 1.2), (-6.2, 18.4, 1.9), (-9.2, 16.6, 1.3), (18.8, 12.2, 1.5),
        (21.0, 3.4, 1.0), (-7.2, 6.0, 1.2),
    ];
    for (x, y, s) in blocks {
        o.push(add(boulder(a(x, y, 0.25), v(s, 0.85 * s, 0.75 * s), &mut g, 16), 0.08));
    }
    for (x, y) in [(-19.2, -3.0), (-5.6, -15.4), (13.8, -18.0), (22.0, -1.0), (16.8, 15.0), (-2.4, 20.4), (-9.6, 12.6)] {
        for _ in 0..cfg.choose(7, 5) {
            let w = g.uniform(0.0, TAU);
            let root = a(x + 0.7 * w.cos(), y + 0.7 * w.sin(), 0.0);
            let tip = root + v(1.1 * w.cos(), 1.1 * w.sin(), g.uniform(1.6, 2.8));
            o.push(add(Cone(root, tip, cfg.pick(0.46, 0.6), cfg.pick(0.3, 0.45)), 0.1));
        }
    }
}

/// Pavement, a slab here and there sunk or cracked.
fn pavement() -> impl Fn(f64, f64) -> f64 + Send + Sync + 'static {
    let slabs = stones(5.6, SEED + 6, 0.55, 0.5);
    move |x, y| {
        let crack = 0.22 * bump(y - 0.6 * x + 15.0 + 0.8 * (0.9 * x).sin(), 0.28);
        (0.05 + slabs(x, y) - crack).max(0.02)
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, r_top) = base_dims(DIAM);
    let t = snake();
    let mut o = vec![ground(h, r_top, 1.2, pavement())];
    ruin(&mut o, cfg);
    warrior(&mut o, Local { c: a(STATUE[0], STATUE[1], PLINTH[1]), r: M3::ID, s: STONE }, false, cfg);
    let cook = Local { c: a(DRUM[0], DRUM[1], DRUM[3]), r: M3::ID, s: 1.0 };
    warrior(&mut o, cook, true, cfg);
    body(&mut o, &t, cfg);
    head(&mut o, cook.p(v(1.42, -0.75, 11.45)), cfg);
    // the highest point of the snake's back
    let top = t.line.iter().zip(&t.r).map(|(p, r)| p[2] + r[1]).fold(0.0, f64::max) - h;
    figure(finish(cfg, DIAM, 0.14, cfg.pick(0.04, 0.09), &o)?, &[("top", top)])
}

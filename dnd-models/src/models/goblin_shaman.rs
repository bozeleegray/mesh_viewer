//! Goblin Shaman (#2132), Small, 25 mm base, no SRD stat block: the last ingredient. On a flat rock beside his cauldron he
//! holds a frog by one leg over the brew; a horned skull has risen out of the steam to receive it. The rest of the frogs
//! are leaving their basket.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::flame::Flame;
use crate::kits::fungus::{rough, toadstool};
use crate::kits::goblin::{self, foot_ops, grip_hand_ops, Mood};
use crate::kits::limbs::{limb, limb_swell, FlatCone};
use crate::kits::parts::{bone_ops, small_skull};
use crate::kits::prims::Stone;
use crate::kits::sculpt::*;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Displace, Ellipsoid, Func, Op, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 25.0;
/// Middle of the cauldron and the height of its lip.
const POT: (f64, f64) = (4.3, -4.0);
const LIP: f64 = 6.7;
/// Top of the rock he stands on.
const ROCK: f64 = 2.1;

/// A point z over the base top.
fn a(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, base_dims(DIAM).1 + z)
}

/// The goblin's own frame: his feet at the origin, facing the pot.
fn body() -> Local {
    Local::new(a(-3.3, 3.3, ROCK), rot(0.0, 0.0, 36.0), 1.0)
}

/// The hand with the frog.
fn catch() -> V3 {
    a(2.5, -1.9, 13.7)
}

/// Middle of the skull in the steam.
fn ghost() -> Local {
    Local::new(a(7.3, 0.4, 16.4), rot(0.0, 0.0, -24.0) * rot(14.0, 0.0, 0.0) * rot(0.0, 8.0, 0.0), 1.0)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, r_top) = base_dims(DIAM);
    let (n1, n2) = (Noise2::new(5.0, 707), Noise2::new(1.3, 708));
    let mut o = vec![ground(h, r_top, 1.4, move |x, y| {
        let ash = step(4.6, 2.6, (x - POT.0).hypot(y - POT.1));
        (0.42 + 0.25 * n1.at(x, y) + 0.09 * n2.at(x, y) - 0.2 * bump(n1.at(x + 30.0, y), 0.09) + 0.15 * ash).clamp(0.05, 1.2)
    })];
    floor(cfg, &mut o);
    cauldron(cfg, &mut o);
    steam(cfg, &mut o);
    basket(cfg, &mut o);
    let top = shaman(cfg, &mut o);
    staff(cfg, &mut o);
    figure(finish(cfg, DIAM, 0.085, cfg.pick(0.035, 0.08), &o)?, &[("head_top", top - h)])
}

// ---------------------------------------------------------------- the floor and the fire
fn floor(cfg: &Cfg, o: &mut Vec<Op>) {
    // the rock, in two worn steps
    o.push(add(Stone::new(a(-3.0, 3.0, 0.8), v(5.7, 5.1, 2.3), rot(0.0, 0.0, 20.0), 711, 19, 0.25), 0.2));
    let worn = Noise2::new(2.0, 710);
    let c = a(-3.0, 3.0, ROCK);
    o.push(sub(Func(move |p: V3| c[2] + 0.1 * worn.at(p[0], p[1]) - p[2], c - v(6.5, 6.5, 0.6), c + v(6.5, 6.5, 2.0)), 0.1));
    o.push(add(Stone::new(a(-7.4, 5.2, 0.3), v(2.5, 2.7, 1.2), rot(0.0, 0.0, 60.0), 712, 14, 0.25), 0.15));
    for (i, (x, y, r)) in [(7.4, -8.2, 0.75), (9.6, 5.4, 0.95), (-10.2, 1.4, 0.7), (1.2, 10.0, 0.8)].into_iter().enumerate() {
        o.push(add(Stone::new(a(x, y, 0.3 * r + 0.3), v(r, 0.85 * r, 0.75 * r), rot(8.0, 0.0, 50.0 * i as f64), 713 + i as u64, 14, 0.2), 0.1));
    }
    let mut rng = Rng::new(716);
    for i in 0..26 {
        let (w, q) = (2.4 * f64::from(i), rng.uniform(6.0, 10.9));
        let r = rng.uniform(0.28, 0.5);
        o.push(add(Ellipsoid(a(q * w.cos(), q * w.sin(), 0.45), v(r * 1.2, r, r * 0.8), rot(0.0, 0.0, 70.0 * f64::from(i))), 0.08));
    }
    // leftovers
    for (p, q) in [(a(8.2, 1.2, 0.85), a(10.4, 3.0, 0.85)), (a(8.0, 3.4, 0.8), a(9.4, 1.0, 1.25))] {
        o.extend(bone_ops(cfg, p, q, 0.36, 0.62));
    }
    for (i, (x, y, r)) in [(4.8, 8.6, 1.5), (6.8, 7.6, 1.05), (3.4, 9.9, 0.9), (-9.6, -2.0, 0.85)].into_iter().enumerate() {
        toadstool(cfg, a(x, y, 0.35), v(0.12 * (2.0 * i as f64).sin(), 0.1, 1.0).unit(), r, 1.25 * r, 720 + i as i64, o);
    }
}

fn cauldron(cfg: &Cfg, o: &mut Vec<Op>) {
    let c = |x: f64, y: f64, z: f64| a(POT.0 + x, POT.1 + y, z);
    // hearth: stones, crossed logs, fire
    for i in 0..9 {
        let w = TAU * (f64::from(i) + 0.3) / 9.0;
        let r = 0.85 + 0.12 * (2.7 * f64::from(i)).sin();
        o.push(add(Stone::new(c(4.0 * w.cos(), 4.0 * w.sin(), 0.65), v(r, r * 0.9, 0.8), rot(0.0, 0.0, 40.0 * f64::from(i)), 730 + i as u64, 14, 0.2), 0.08));
    }
    for i in 0..5 {
        let w = TAU * (f64::from(i) + 0.75) / 5.0;
        let d = v(w.cos(), w.sin(), 0.0);
        let (p, q) = (c(0.0, 0.0, 1.35) + d * 0.4, c(0.0, 0.0, 0.85) + d * 3.7);
        let bark = Noise3::new(0.5, 740);
        o.push(add(Displace(Cone(p, q, 0.55, 0.62), move |p: V3| 0.1 * bark.at(p), 0.1), 0.08));
    }
    let mut rng = Rng::new(742);
    let tongues = cfg.choose(17, 9);
    for i in 0..tongues {
        let w = TAU * f64::from(i) / f64::from(tongues) + rng.uniform(-0.12, 0.12);
        let (d, side) = (v(w.cos(), w.sin(), 0.0), v(-w.sin(), w.cos(), 0.0));
        let tall = i % 2 == 0;
        let up = if tall { rng.uniform(3.6, 4.9) } else { rng.uniform(1.7, 2.6) };
        let out = if tall { 0.0 } else { 0.45 };
        let sway = rng.uniform(0.4, 0.75) * if i % 3 == 0 { -1.0 } else { 1.0 };
        let root = c(0.0, 0.0, 0.6);
        let pts = [
            root + d * (2.4 + out),
            root + d * (3.1 + out) + UP * (0.3 * up) + side * sway,
            root + d * (3.4 + out) + UP * (0.62 * up) - side * (0.7 * sway),
            root + d * (3.55 + 1.3 * out) + UP * up + side * (0.8 * sway),
        ];
        o.push(add(Flame::new(cfg, &pts, side, if tall { 0.85 } else { 0.62 }, 0.48), 0.08));
    }
    // the pot: a round belly, a waist, a flared lip, two raised bands
    let mid = c(0.0, 0.0, 0.0);
    let dents = Noise3::new(1.4, 741);
    let shell = move |p: V3| {
        let q = p - mid;
        let rho = q[0].hypot(q[1]);
        let belly = {
            let k = v(rho / 3.3, (q[2] - 4.3) / 2.75, 0.0);
            let (k0, k1) = (k.len(), v(rho / 3.3f64.powi(2), (q[2] - 4.3) / 2.75f64.powi(2), 0.0).len());
            k0 * (k0 - 1.0) / k1.max(1e-6)
        };
        belly.max(q[2] - LIP + 0.2) - 0.1 * bump(q[2] - 4.3, 0.28) - 0.03 * dents.at(p)
    };
    o.push(add(Func(shell, c(-3.6, -3.6, 1.4), c(3.6, 3.6, LIP)), 0.08));
    o.push(add(Ring(c(0.0, 0.0, LIP - 0.25), UP, 2.62, cfg.pick(0.46, 0.58)), 0.25)); // lip
    for i in 0..3 {
        let w = TAU * f64::from(i) / 3.0 - 0.55;
        let d = v(w.cos(), w.sin(), 0.0);
        o.push(add(Cone(c(0.0, 0.0, 2.6) + d * 2.0, c(0.0, 0.0, 0.3) + d * 2.8, 0.62, cfg.pick(0.42, 0.52)), 0.25));
    }
    for s in [-1.0, 1.0] {
        // ears of the pot with loose rings
        let d = v((0.35f64).cos() * s, (0.35f64).sin() * s, 0.0);
        let e = c(0.0, 0.0, 5.5) + d * 3.05;
        o.push(add(Sphere(e, 0.55), 0.15));
        o.push(add(Ring(e + d * 0.35 - UP * 0.85, (d + UP * 0.2).unit(), 0.85, cfg.pick(0.3, 0.5)), 0.05));
    }
    // brew: a hollow, a rolling surface, bubbles, froth over the lip
    o.push(sub(Ellipsoid(c(0.0, 0.0, LIP + 0.1), v(2.35, 2.35, 1.1), M3::ID), 0.1));
    o.push(add(Ellipsoid(c(0.0, 0.0, LIP - 0.9), v(2.4, 2.4, 0.55), M3::ID), 0.15));
    for i in 0..15 {
        let w = 2.4 * f64::from(i);
        let r = 2.05 * ((f64::from(i) + 0.5) / 15.0).sqrt();
        let s = 0.42 + 0.22 * (1.9 * f64::from(i)).sin().abs();
        o.push(add(Sphere(c(r * w.cos(), r * w.sin(), LIP - 0.42), s), 0.06));
    }
    for (w, len) in [(-1.9, 2.3), (-1.55, 1.3), (-2.3, 1.2), (-0.5, 1.7)] {
        let d = v(f64::cos(w), f64::sin(w), 0.0);
        let p = |r: f64, z: f64| c(0.0, 0.0, LIP + z) + d * r;
        o.push(add(vine(&[p(2.1, -0.2), p(2.75, 0.2), p(3.15, -0.5), p(3.2, -len)], &[0.5, 0.45, 0.42, 0.52]), 0.12));
    }
    // what is in it already: a bony hand feeling for the lip, a bone
    let wr = c(0.75, -1.6, LIP - 0.3);
    o.push(add(Cone(wr - UP * 0.8, wr + v(0.0, -0.1, 0.9), cfg.pick(0.38, 0.5), cfg.pick(0.36, 0.5)), 0.1));
    o.push(add(Ellipsoid(wr + v(0.0, -0.3, 1.2), v(0.72, 0.42, 0.6), M3::ID), 0.12));
    for i in 0..cfg.choose(4, 3) {
        let x = (f64::from(i) - f64::from(cfg.choose(3, 2)) / 2.0) * cfg.pick(0.42, 0.72);
        let p = wr + v(x, -0.45, 1.55);
        o.push(add(vine(&[p, p + v(0.35 * x, -0.6, 0.55), p + v(0.5 * x, -1.35, 0.1), p + v(0.5 * x, -1.5, -0.6)], &[cfg.pick(0.29, 0.5), cfg.pick(0.29, 0.5)]), 0.05));
    }
}

/// The steam: a column of twisted strands that ends in a horned skull with its jaws open, and two arms of vapor.
fn steam(cfg: &Cfg, o: &mut Vec<Op>) {
    let g = ghost();
    let neck = g.p(0.0, 1.0, -1.2);
    let path = spline(&[a(POT.0 + 1.0, POT.1 + 0.9, LIP - 1.0), a(6.6, -2.3, 8.5), a(8.6, -0.7, 10.8), a(8.4, 1.4, 13.2), neck], 9);
    let rr = ramp(&[1.45, 1.0, 0.95, 1.05, 1.2], path.len());
    o.push(add(Tube::new(&path, &rr, false), 0.5));
    let last = path.len() - 1;
    for j in 0..4 {
        let j = f64::from(j);
        let pts: Vec<V3> = (0..=last)
            .map(|k| {
                let t = k as f64 / last as f64;
                let m = basis(path[(k + 1).min(last)] - path[k.saturating_sub(1)], v(0.95, 0.31, 0.05));
                let w = TAU * (j / 4.0 + 1.1 * t);
                path[k] + (m.0[0] * w.cos() + m.0[1] * w.sin()) * (rr[k] + 0.05)
            })
            .collect();
        o.push(add(Tube::new(&pts, &ramp(&[0.7, 0.5, 0.45, 0.55], pts.len()), false), 0.12));
    }
    // curls that leave the column
    for (t, d, up) in [(0.3, v(0.75, -0.65, 0.0), 1.5), (0.5, v(0.35, 0.95, 0.0), 1.7), (0.16, v(-0.2, 0.95, 0.0), 1.3)] {
        let p = path[(t * last as f64) as usize];
        let mut pts = vec![p, p + d * 1.2 + UP * 0.2];
        let e = p + d * 2.0 + UP * up;
        for k in 0..6 {
            let w = 0.95 * f64::from(k);
            let q = 0.95 * (1.0 - 0.1 * f64::from(k));
            pts.push(e + d * (q * w.sin()) - UP * (q * w.cos()));
        }
        o.push(add(vine(&pts, &[0.75, 0.6, 0.5, 0.42, cfg.pick(0.34, 0.5)]), 0.3));
    }
    // the skull
    o.push(add(g.ell([0.0, 0.3, 0.5], [2.15, 2.4, 2.0]), 0.5));
    o.push(add(g.ell([0.0, -1.2, -0.9], [1.45, 1.35, 1.1]), 0.5)); // upper jaw
    o.push(add(g.vine(&[[-1.7, 0.2, -1.2], [-1.35, -1.0, -3.0], [0.0, -2.3, -3.7], [1.35, -1.0, -3.0], [1.7, 0.2, -1.2]], &[0.62, 0.56, 0.72, 0.56, 0.62]), 0.25)); // lower jaw
    for s in [-1.0, 1.0] {
        o.push(add(g.vine(&[[0.25 * s, -2.15, 1.0], [1.15 * s, -2.0, 1.6], [2.05 * s, -0.8, 1.75]], &[0.4, 0.46, 0.36]), 0.2)); // brow
        o.push(add(g.vine(&[[0.9 * s, -1.9, -1.0], [1.75 * s, -1.2, -0.85], [2.0 * s, 0.2, -0.4]], &[0.36, 0.42, 0.4]), 0.2)); // cheekbone
        o.push(sub(g.ell_r([1.0 * s, -2.3, 0.35], [0.76, 1.3, 0.7], rot(0.0, 22.0 * s, 0.0)), 0.08));
        o.push(sub(g.cone([0.25 * s, -2.7, -0.95], [0.12 * s, -2.5, -0.45], 0.24, 0.16), 0.05));
        // horns of vapor, streaming back
        o.push(add(g.vine(&[[1.3 * s, 0.0, 1.7], [2.7 * s, 0.3, 2.7], [3.3 * s, 0.9, 4.2], [2.7 * s, 1.5, 5.4]], &[0.85, 0.7, 0.52, cfg.pick(0.3, 0.5)]), 0.35));
        for (z, l) in [(0.9, 2.6), (-0.4, 2.0)] {
            o.push(add(g.vine(&[[1.2 * s, 1.4, z], [1.6 * s, 2.3, z + 0.2], [1.3 * s, 1.8 + 0.6 * l, z + 0.9]], &[0.8, 0.6, cfg.pick(0.32, 0.5)]), 0.35));
        }
    }
    let n = cfg.choose(6, 4);
    for x in linspace(-1.0, 1.0, n) {
        let y = -2.15 + 0.5 * x * x;
        let t = cfg.pick(0.3, 0.42);
        o.push(add(g.cone([x, y, -1.5], [x, y - 0.05, -2.2], t, 0.7 * t), 0.05));
        o.push(add(g.cone([x, y - 0.1, -3.4], [x, y - 0.1, -2.95], t, 0.7 * t), 0.05));
    }
    // an arm that reaches for the frog
    let hand = catch() + v(3.1, 0.3, -3.0);
    let sh = path[last * 3 / 4];
    o.push(add(vine(&[sh, sh.lerp(hand, 0.45) + v(0.6, -1.4, 0.7), hand + v(0.7, -0.1, 0.2), hand], &[0.95, 0.68, 0.55, 0.6]), 0.4));
    for (y, z) in [(-0.75, 0.5), (0.0, 0.85), (0.7, 0.45), (-0.2, -0.7)] {
        let k = [hand, hand + v(-0.7, y, z), hand + v(-1.5, 0.85 * y, 0.75 * z)];
        o.push(add(vine(&k, &[0.45, cfg.pick(0.32, 0.5), cfg.pick(0.29, 0.5)]), 0.1));
    }
}

// ---------------------------------------------------------------- frogs
/// The trunk and head of a frog, about 3 long: its nose toward -Y of l, its back up. `gape`: mouth open.
fn frog(cfg: &Cfg, l: &Local, gape: bool, o: &mut Vec<Op>) {
    o.push(add(l.ell_r([0.0, 0.35, 0.0], [0.95, 1.3, 0.72], rot(-8.0, 0.0, 0.0)), 0.15));
    o.push(add(l.ell([0.0, -0.95, 0.1], [0.92, 0.85, 0.55]), 0.2));
    for s in [-1.0, 1.0] {
        o.push(add(l.sphere([0.55 * s, -0.95, 0.52], cfg.pick(0.38, 0.45)), 0.06));
        o.push(sub(l.sphere([0.72 * s, -1.22, 0.68], cfg.pick(0.15, 0.18)), 0.03));
        if !cfg.fdm {
            o.push(add(l.vine(&[[0.45 * s, -0.4, 0.62], [0.55 * s, 0.4, 0.68], [0.35 * s, 1.3, 0.42]], &[0.13, 0.16, 0.12]), 0.06)); // fold
        }
    }
    let w = if gape { 0.26 } else { 0.12 };
    if gape || !cfg.fdm {
        o.push(sub(l.vine(&[[-1.0, -0.8, -0.02], [-0.6, -1.6, -0.06], [0.6, -1.6, -0.06], [1.0, -0.8, -0.02]], &[0.6 * w, w, w, 0.6 * w]), 0.03));
    }
}

/// Splayed fingers at p along d; `side` spans them.
fn webbed(cfg: &Cfg, p: V3, d: V3, side: V3, len: f64, o: &mut Vec<Op>) {
    for x in [-1.0, 0.0, 1.0] {
        let q = p + (d + side * (0.6 * x)).unit() * len;
        o.push(add(Cone(p, q, cfg.pick(0.29, 0.46), cfg.pick(0.29, 0.46)), 0.08));
    }
}

/// A frog on the ground, or about to jump.
fn sitting(cfg: &Cfg, c: V3, yaw: f64, s: f64, o: &mut Vec<Op>) {
    let l = Local::new(c + UP * (0.75 * s), rot(0.0, 0.0, yaw) * rot(-24.0, 0.0, 0.0), s);
    let m = Local::new(c, rot(0.0, 0.0, yaw), s);
    frog(cfg, &l, false, o);
    let t = |r: f64| r.max(cfg.pick(0.29, 0.46) / s);
    for x in [-1.0, 1.0] {
        o.push(add(m.vine(&[[0.7 * x, 0.9, 0.5], [1.45 * x, 0.1, 0.75], [1.25 * x, 1.1, 0.25]], &[0.5, 0.42, 0.3].map(t)), 0.1));
        o.push(add(m.vine(&[[1.25 * x, 1.1, 0.25], [1.5 * x, 0.2, 0.12]], &[0.28, 0.3].map(t)), 0.08));
        o.push(add(m.vine(&[[0.65 * x, -0.5, 0.75], [1.05 * x, -0.45, 0.45], [0.85 * x, -1.0, 0.1]], &[0.32, 0.26, 0.26].map(t)), 0.08));
        webbed(cfg, m.p(0.85 * x, -1.0, 0.12), m.dir(0.3 * x, -1.0, 0.0), m.dir(1.0, 0.0, 0.0), 0.55 * s, o);
        webbed(cfg, m.p(1.45 * x, 0.3, 0.12), m.dir(0.4 * x, -1.0, 0.0), m.dir(1.0, 0.0, 0.0), 0.7 * s, o);
    }
}

/// The one in his hand, head down, everything else spread.
fn dangling(cfg: &Cfg, o: &mut Vec<Op>) {
    let hold = catch();
    let c = hold - v(-0.1, 0.1, 4.0);
    // nose down, back to the viewer
    let l = Local::new(c, rot(0.0, 0.0, -14.0) * M3([v(-1.0, 0.0, 0.0), UP, v(0.0, -1.0, 0.0)].map(|q| v(-q[0], q[1], q[2]))), 1.05);
    frog(cfg, &l, true, o);
    let t = |r: f64| r.max(cfg.pick(0.29, 0.48));
    // the leg he holds, drawn long, and the one that kicks
    let hip = |s: f64| l.p(0.5 * s, 1.35, 0.0);
    let near = if hip(1.0)[0] < hip(-1.0)[0] { 1.0 } else { -1.0 };
    let (p, q) = (hip(near), hip(-near));
    o.push(add(limb_swell(&[p, p.lerp(hold, 0.5) + v(-0.25, -0.15, 0.0), hold + UP * 0.6], &[0.5, 0.36, 0.3].map(t), 6, &[(0.25, 0.12)]), 0.12));
    webbed(cfg, hold + UP * 0.9, UP, v(1.0, 0.0, 0.0), 1.0, o);
    let out = v(1.0, -0.25, 0.0).unit();
    let (kn, an) = (q + out * 1.35 + UP * 0.75, q + out * 1.5 + UP * 2.1);
    o.push(add(limb(&[q, kn, an], &[0.5, 0.36, 0.28].map(t), 6), 0.12));
    webbed(cfg, an, (out * 0.6 + UP).unit(), out, 0.85, o);
    for s in [-1.0, 1.0] {
        let p = l.p(0.7 * s, -0.25, -0.2);
        let d = v((l.p(1.0 * s, 0.0, 0.0) - l.c)[0].signum(), -0.3, 0.0);
        let e = p + d * 0.75 - UP * 0.1;
        let w = e + d * 0.35 - UP * 0.75;
        o.push(add(limb(&[p, e, w], &[0.32, 0.27, 0.25].map(t), 5), 0.1));
        webbed(cfg, w, (d * 0.4 - UP).unit(), d, 0.6, o);
    }
}

/// The basket they came in, on its side, its lid beside it.
fn basket(cfg: &Cfg, o: &mut Vec<Op>) {
    let r = 2.15;
    let c = a(-7.6, -4.3, 0.35 + r);
    let axis = v(0.62, -0.78, 0.0).unit(); // to its mouth
    let m = basis(axis, UP);
    let fdm = cfg.fdm;
    let weave = move |p: V3| {
        let q = m.inv(p - c);
        let (rho, w, z) = (q[0].hypot(q[1]), q[1].atan2(q[0]), q[2]);
        let wide = r + 0.18 * (1.0 - (z / 2.0).powi(2));
        let row = (z * PI / if fdm { 1.0 } else { 0.62 }).sin();
        let lay = (if fdm { 6.0 } else { 9.0 } * w).cos() * row.signum() * row.abs().sqrt();
        let hollow = (rho - 1.55).max(-1.1 - z); // negative in the hollow
        smax(smax((rho - wide - 0.1 * lay) * 0.8, z.abs() - 2.0, 0.2), -hollow, 0.1)
    };
    let e = V3::splat(3.2);
    o.push(add(Func(weave, c - e, c + e), 0.1));
    o.push(add(Ring(c + axis * 1.95, axis, 1.88, cfg.pick(0.36, 0.52)), 0.08));
    o.push(add(Ring(c - axis * 1.9, axis, 2.0, cfg.pick(0.32, 0.5)), 0.08));
    // one looks out, one is out, one is off over the rock
    let peek = c + axis * 1.5 - UP * 1.55;
    sitting(cfg, peek, 38.0, 0.8, o);
    sitting(cfg, a(-1.7, -8.4, 0.5), 14.0, 0.92, o);
    sitting(cfg, a(-0.2, 8.4, 0.55), 160.0, 0.9, o);
    // lid
    let l = a(-5.3, -8.2, 0.8);
    let n = v(-0.1, 0.12, 1.0).unit();
    o.push(add(disc(l - n * 0.35, l + n * 0.3, 1.6, 1.45, 0.15), 0.1));
    for q in [0.5, 1.0] {
        o.push(add(Ring(l + n * 0.28, n, q, cfg.pick(0.29, 0.3)), 0.05));
    }
    o.push(add(Sphere(l + n * 0.5, 0.42), 0.1));
}

// ---------------------------------------------------------------- the shaman
/// A feather from p along d, bowed, its face toward `face`: shaft, slanting barbs and a notch or two.
fn feather(cfg: &Cfg, p: V3, d: V3, face: V3, len: f64, wide: f64, seed: f64) -> Op {
    let m = basis(d, face);
    let half = cfg.pick(0.3, 0.46);
    let fdm = cfg.fdm;
    let f = move |x: V3| {
        let q = m.inv(x - p);
        let t = (q[2] / len).clamp(0.0, 1.0);
        let u = q[1] + 0.12 * len * t * t; // the bow
        let mut w = wide * (0.38 + 0.62 * step(0.0, 0.4, t)) * (1.0 - ((t - 0.55).max(0.0) / 0.45).powi(3));
        w = w.max(if fdm { 0.4 } else { 0.3 });
        let mut h = half * (1.0 - 0.25 * t);
        if !fdm {
            w -= 0.22 * bump(t - 0.62 - 0.1 * seed.sin(), 0.05) * step(0.0, 0.1, q[0] * seed.cos());
            h += 0.1 * bump(q[0], 0.17) + 0.035 * (9.0 * (q[2] - 0.9 * q[0].abs())).sin() * step(0.1, 0.25, q[0].abs());
        }
        let ends = (q[2] - len).max(-q[2] - 0.2);
        smax(smax(q[0].abs() - w, u.abs() - h, 0.12), ends, 0.12) * 0.85
    };
    let e = p + d.unit() * len;
    let r = V3::splat(wide + 0.15 * len + 0.2);
    add(Func(f, p.min(e) - r, p.max(e) + r), 0.05)
}

fn arm(sh: V3, wr: V3, pole: V3, o: &mut Vec<Op>) -> V3 {
    let (el, _) = two_bone(sh, wr, 3.35, 3.35, pole);
    o.push(add(Sphere(sh, 0.95), 0.35));
    o.push(add(limb_swell(&[sh, sh.lerp(el, 0.5), el], &[0.88, 0.78, 0.6], 6, &[(0.45, 0.14)]), 0.25));
    o.push(add(limb_swell(&[el, el.lerp(wr, 0.5), wr], &[0.62, 0.62, 0.46], 6, &[(0.05, 0.06), (0.3, 0.16)]), 0.15));
    el
}

/// Returns the height of the top of his head.
fn shaman(cfg: &Cfg, o: &mut Vec<Op>) -> f64 {
    let k = body();
    let kp = |q: [f64; 3]| k.p(q[0], q[1], q[2]);
    // trunk: crooked back, thin chest, pot belly
    o.push(add(k.ell([0.0, 0.5, 4.5], [1.7, 1.45, 1.3]), 0.2));
    o.push(add(k.ell([0.0, -0.15, 5.9], [1.75, 1.65, 1.5]), 0.5));
    o.push(add(k.ell_r([0.0, -0.2, 7.9], [2.05, 1.45, 1.7], rot(22.0, 0.0, 0.0)), 0.5));
    o.push(add(k.cone([0.0, -0.8, 9.0], [0.0, -2.0, 10.9], 0.95, 0.85), 0.35));
    // legs, wide apart, up on the toes of the left foot
    let legs = [
        (-1.0, [-0.95, 0.5, 4.3], [-2.7, -1.0, 3.1], [-2.3, 0.9, 1.1], k.dir(-0.35, -1.0, 0.0), 0.0),
        (1.0, [0.95, 0.4, 4.3], [2.3, -1.7, 3.4], [2.0, -0.5, 1.45], k.dir(0.35, -1.0, 0.0), 0.35),
    ];
    for (s, h, n, f, d, lift) in legs {
        let [h, n, f] = [h, n, f].map(kp);
        o.push(add(limb(&[h, h.lerp(n, 0.5), n], &[1.15, 0.98, 0.78], 6), 0.4));
        o.push(add(limb_swell(&[n, n.lerp(f, 0.5), f], &[0.78, 0.68, 0.46], 6, &[(0.3, 0.16)]), 0.15));
        o.push(add(Sphere(n + (n - h.lerp(f, 0.5)).unit() * 0.3, 0.55), 0.15)); // kneecap
        o.push(add(Ring(n.lerp(f, 0.72), (f - n).unit(), 0.56, cfg.pick(0.29, 0.42)), 0.05)); // anklet
        let (b, det) = foot_ops(cfg, f, d, k.c[2] - 0.12, s, lift, 0.95, n - f);
        o.extend(b);
        o.extend(det);
    }
    // ragged hide skirt in two layers, rope belt
    for (n, z, len, out, turn) in [(cfg.choose(12, 8), 5.0, 2.9, 1.0, 0.0), (cfg.choose(11, 7), 5.2, 1.9, 1.15, 0.3)] {
        for i in 0..n {
            let w = TAU * f64::from(i) / f64::from(n) + turn;
            let l = len + 0.55 * (2.7 * f64::from(i) + turn).sin();
            let p = k.p(1.55 * out * w.cos(), 0.4 + 1.35 * out * w.sin(), z);
            let q = k.p(2.3 * out * w.cos(), 0.4 + 2.05 * out * w.sin(), z - l);
            o.push(add(FlatCone::new(p, q, 0.78, cfg.pick(0.32, 0.5), cfg.pick(0.62, 0.95), k.dir(-w.sin(), w.cos(), 0.0)).rounded(0.18), 0.08));
        }
    }
    let at_belt = |w: f64, r: f64, z: f64| k.p((1.72 + r) * w.cos(), 0.3 + (1.6 + r) * w.sin(), z);
    for (j, z) in [5.25, 5.6].into_iter().enumerate() {
        let belt: Vec<V3> = linspace(0.0, TAU, 33).map(|w| at_belt(w, 0.0, z + 0.12 * (2.0 * w + j as f64).sin())).collect();
        o.push(add(Tube::new(&belt, &[cfg.pick(0.29, 0.42); 33], false), 0.03));
    }
    // on the belt: a gourd, a pouch, a bundle of roots at the back
    let g = at_belt(-0.35, 0.55, 4.0);
    o.push(add(Sphere(g - UP * 0.45, 0.78), 0.05));
    o.push(add(Sphere(g + UP * 0.45, 0.48), 0.2));
    o.push(add(Cone(g + UP * 0.8, g + UP * 1.3, cfg.pick(0.3, 0.45), cfg.pick(0.3, 0.45)), 0.05));
    let g = at_belt(-2.7, 0.45, 4.2);
    o.push(add(Ellipsoid(g, v(0.75, 0.75, 0.9), M3::ID), 0.08));
    o.push(add(Ring(g + UP * 0.75, UP, 0.42, cfg.pick(0.29, 0.38)), 0.08));
    // mantle: hide under three rows of feathers, longest down the back
    o.push(add(k.ell_r([0.0, 0.0, 8.5], [2.35, 1.5, 1.15], rot(22.0, 0.0, 0.0)), 0.3));
    let rows = [(7.9, 2.3, 1.55, 4.3, 0.95, cfg.choose(13, 9)), (8.9, 2.2, 1.6, 3.2, 0.82, cfg.choose(12, 8)), (9.8, 1.6, 1.3, 2.3, 0.7, cfg.choose(10, 7))];
    for (j, (z, rx, ry, len, wide, n)) in rows.into_iter().enumerate() {
        for i in 0..n {
            // from the left of the chest round the back to the right
            let w = lerp(-0.9, PI + 0.9, f64::from(i) / f64::from(n - 1));
            let back = w.sin().max(0.0);
            let slope = 0.42 * (z - 8.0); // the spine leans forward
            let p = k.p(rx * w.cos(), 0.15 - slope + ry * w.sin(), z - 0.25 * (1.0 - back));
            let out = k.dir(w.cos(), w.sin(), 0.0);
            let d = (out * (0.55 + 0.22 * j as f64) - UP + k.dir(0.0, 0.12, 0.0)).unit();
            let l = len * (0.72 + 0.42 * back) * (1.0 + 0.08 * (3.1 * f64::from(i) + j as f64).sin());
            o.push(feather(cfg, p, d, (out + UP * 0.5).unit(), l, f64::max(wide, cfg.pick(0.0, 0.8)), f64::from(i) * 1.7 + j as f64));
        }
    }
    // necklace of teeth, with a small skull
    let cord: Vec<V3> = [[-1.7, -1.3, 9.3], [-1.25, -2.05, 8.0], [0.0, -2.35, 7.2], [1.25, -2.05, 8.0], [1.7, -1.3, 9.3]].map(kp).to_vec();
    let line = spline(&cord, 8);
    o.push(add(Tube::new(&line, &vec![cfg.pick(0.29, 0.4); line.len()], false), 0.05));
    for i in cfg.choose(vec![6, 9, 12, 20, 23, 26], vec![8, 24]) {
        let p = line[i];
        o.push(add(Cone(p, p + k.dir(0.0, -0.3, -0.95), cfg.pick(0.29, 0.42), cfg.pick(0.17, 0.4)), 0.03));
    }
    o.extend(small_skull(cfg, k.p(0.0, -2.6, 6.8), 36.0, 10.0, 0.0, cfg.pick(0.36, 0.45), false, None));

    // head: he leers up at the skull past the frog
    let head = Local::new(k.p(0.0, -2.7, 12.3), k.r * rot(-4.0, 0.0, -10.0) * rot(0.0, 7.0, 0.0), 1.08);
    o.extend(goblin::head(cfg, &head, Mood::Grin, [5.0, 1.3, -0.35]));
    for (x, y, z) in [(1.45, -1.75, -0.75), (-0.55, -2.0, -2.15), (0.35, -3.5, 0.2)] {
        o.push(add(head.sphere([x, y, z], cfg.pick(0.29, 0.32)), 0.05)); // warts
    }
    o.push(add(Ring(head.p(3.6, 0.95, -0.75), head.dir(0.8, 0.0, 0.5), 0.52, cfg.pick(0.29, 0.4)), 0.03)); // earring
    headdress(cfg, &head, o);
    // plaits down his neck
    for (x, len) in [(-1.1, 3.2), (-0.05, 3.9), (1.05, 3.0)] {
        for i in 0..cfg.choose(6, 4) {
            let t = f64::from(i) / f64::from(cfg.choose(6, 4));
            let p = head.p(x, 2.15 + 0.5 * t, -0.1) - UP * (len * t);
            let q = head.p(x, 2.15 + 0.5 * t, -0.1) - UP * (len * (t + 0.2));
            o.push(add(Ellipsoid(p.lerp(q, 0.5), v(0.5, 0.45, 0.5) * (1.0 - 0.25 * t), M3::ID), 0.06));
        }
    }

    // left arm: the frog
    let c = catch();
    let el = arm(k.p(2.1, -0.5, 8.6), c + k.dir(0.1, 0.95, 0.1), k.dir(0.7, 0.2, -1.0), o);
    let back = (c - el).unit();
    o.extend(grip_hand_ops(cfg, c, UP, (-back + UP * 0.1).unit(), 0.32, 1.0, 235.0));
    for t in [0.66, 0.78] {
        o.push(add(Ring(el.lerp(c, t), back, 0.55, cfg.pick(0.29, 0.4)), 0.04)); // bracelets
    }
    dangling(cfg, o);
    head.p(0.0, 0.3, 2.25)[2]
}

/// The skull of a goat worn as a cap, its horns still on, feathers behind.
fn headdress(cfg: &Cfg, h: &Local, o: &mut Vec<Op>) {
    let l = Local::new(h.p(0.0, 0.15, 1.75), h.r * rot(-10.0, 0.0, 0.0), h.s);
    o.push(add(l.ell([0.0, 0.45, 0.1], [2.25, 2.25, 1.35]), 0.08));
    o.push(add(l.ell([0.0, -1.5, 0.35], [1.6, 1.2, 0.85]), 0.35));
    o.push(add(l.vine(&[[0.0, -1.8, 0.5], [0.0, -3.0, 0.3], [0.0, -4.1, -0.1]], &[0.95, 0.72, 0.55]), 0.25)); // muzzle
    for s in [-1.0, 1.0] {
        o.push(add(l.vine(&[[0.55 * s, -2.0, 1.05], [1.35 * s, -1.5, 1.1], [1.85 * s, -0.6, 0.6]], &[cfg.pick(0.3, 0.45)]), 0.12)); // rim of the orbit
        o.push(sub(l.ell([1.15 * s, -2.0, 0.5], [0.55, 0.62, 0.48]), 0.08));
        o.push(sub(l.cone([0.25 * s, -5.0, 0.0], [0.22 * s, -4.4, 0.02], 0.17, 0.13), 0.04)); // nostrils
        for i in 0..cfg.choose(4, 2) {
            let y = -2.5 - cfg.pick(0.42, 0.8) * f64::from(i);
            let x = (0.72 + 0.14 * (y + 2.5)) * s;
            o.push(add(l.cone([x, y, -0.2], [x, y, -0.62], cfg.pick(0.29, 0.42), cfg.pick(0.18, 0.4)), 0.04)); // cheek teeth
        }
        // ringed horns, up and back
        let pts = [[1.0, 0.2, 0.9], [1.9, 0.7, 2.5], [2.9, 1.7, 3.9], [3.6, 3.1, 4.4], [3.7, 4.3, 3.8]].map(|q: [f64; 3]| l.p(q[0] * s, q[1], q[2]));
        let (root, amp) = (l.p(1.0 * s, 0.2, 0.9), cfg.pick(0.07, 0.0));
        o.push(add(Displace(vine(&pts, &[0.85, 0.75, 0.62, 0.48, cfg.pick(0.29, 0.5)]), move |p: V3| amp * ((p - root).len() * 9.0).sin(), 0.08), 0.15));
    }
    if !cfg.fdm {
        // suture and a crack
        o.push(sub(l.vine(&[[0.0, -2.6, 1.05], [0.12, -1.6, 1.24], [-0.1, -0.6, 1.36], [0.08, 0.5, 1.5]], &[0.12]), 0.04));
        o.push(sub(l.vine(&[[0.05, -0.9, 1.36], [0.6, -0.4, 1.36], [0.8, 0.3, 1.4], [1.3, 0.7, 1.2]], &[0.12]), 0.04));
    }
    for (i, x) in linspace(-1.0, 1.0, cfg.choose(5, 3)).enumerate() {
        let d = l.dir(0.75 * x, 0.5, 1.0 - 0.3 * x * x);
        o.push(feather(cfg, l.p(1.2 * x, 1.3, 0.8), d, l.dir(0.0, -1.0, 0.5), 4.4 - 0.9 * x.abs(), cfg.pick(0.62, 0.8), i as f64));
    }
}

/// A crooked root with a crow's skull in its fork, charms and feathers hanging from it.
fn staff(cfg: &Cfg, o: &mut Vec<Op>) {
    let k = body();
    let hand = k.p(-5.1, -2.4, 10.0);
    let foot = a(-9.2, 0.6, 0.2);
    let ax = (hand - foot).unit();
    let top = hand + v(0.35, -0.1, 5.6);
    let r = cfg.r_haft(0.5);
    let bark = rough(760, 0.0, cfg.pick(0.1, 0.06));
    let pts = [foot, foot.lerp(hand, 0.33) + v(-0.45, 0.2, 0.0), foot.lerp(hand, 0.66) + v(0.35, -0.2, 0.0), hand, hand + v(-0.3, 0.1, 2.6), top];
    o.push(add(Displace(vine(&pts, &[0.62, 0.56, 0.6, 0.46, 0.6, 0.72].map(|q: f64| q.max(r))), bark, 0.15), 0.1));
    for t in [0.28, 0.55] {
        let p = foot.lerp(hand, t) + v(-0.3, 0.1, 0.0);
        o.push(add(Cone(p, p + v(-0.75, -0.35, 0.7), 0.5, cfg.pick(0.32, 0.5)), 0.2)); // cut-off twigs
    }
    let el = arm(k.p(-2.1, -0.4, 8.5), hand + (k.p(-3.4, -0.6, 7.4) - hand).unit() * 0.9, k.dir(-0.6, 0.5, -1.0), o);
    o.extend(grip_hand_ops(cfg, hand, ax, (el - hand).perp(ax).unit(), r, 1.0, 235.0));
    o.push(add(Ring(el.lerp(hand, 0.7), (hand - el).unit(), 0.56, cfg.pick(0.29, 0.42)), 0.04));
    // the fork
    for (s, len) in [(-1.0, 3.6), (1.0, 3.0)] {
        o.push(add(vine(&[top - UP * 0.3, top + v(1.25 * s, 0.1, 0.9), top + v(1.75 * s, 0.0, 0.6 * len), top + v(1.05 * s, -0.1, len)], &[0.66, 0.56, 0.46, cfg.pick(0.3, 0.5)]), 0.2));
    }
    // the crow's skull
    let c = Local::new(top + v(0.0, -0.25, 1.75), rot(0.0, 0.0, 12.0) * rot(12.0, 0.0, 0.0), 1.0);
    o.push(add(c.ell([0.0, 0.2, 0.0], [1.15, 1.25, 1.05]), 0.12));
    o.push(add(c.vine(&[[0.0, -0.8, 0.05], [0.0, -1.9, 0.0], [0.0, -3.0, -0.75]], &[0.68, 0.5, cfg.pick(0.29, 0.5)]), 0.2));
    for s in [-1.0, 1.0] {
        o.push(sub(c.sphere([0.88 * s, -0.75, 0.15], 0.42), 0.06));
    }
    // binding under the fork, and what hangs from it
    for i in 0..4 {
        o.push(add(Ring(top - UP * (0.5 + 0.42 * f64::from(i)), v(0.08, 0.05, 1.0).unit(), 0.66, cfg.pick(0.29, 0.36)), 0.04));
    }
    for (i, (x, y, len)) in [(-0.95, -0.35, 3.0), (-0.35, 0.95, 3.4), (0.85, 0.5, 2.6)].into_iter().enumerate() {
        let p = top - UP * 1.2 + v(0.55 * x, 0.55 * y, 0.0);
        o.push(feather(cfg, p, v(0.42 * x, 0.42 * y, -1.0).unit(), v(x, y, 0.3).unit(), len, cfg.pick(0.6, 0.8), i as f64 + 0.4));
    }
    let p = top + v(0.55, -0.55, -0.9);
    o.push(add(Cone(p, p + v(0.35, -0.35, -1.5), cfg.pick(0.29, 0.5), cfg.pick(0.29, 0.5)), 0.05));
    for i in 0..3 {
        o.push(add(Sphere(p + v(0.2, -0.2, -0.75) * (1.0 + 0.7 * f64::from(i)), 0.44 - 0.04 * f64::from(i)), 0.03)); // beads
    }
}

//! Lizard Handler (#1835), Small goblin NPC, 25 mm base: her riding lizard has broken its chain and tastes her, from the chin
//! to the hat. She shoves its chin up and away with one hand and holds the feed bucket behind her back with the other, where a
//! hatchling has long been eating out of it.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::claws::slim_hand;
use crate::kits::folk::plait;
use crate::kits::fungus::toadstool;
use crate::kits::goblin::{self, foot_ops, grip_hand_ops, Mood, Trunk};
use crate::kits::limbs::{limb, limb_swell};
use crate::kits::place::facing;
use crate::kits::sculpt::*;
use crate::kits::sweep::{scales, Sweep};
use crate::noise::Noise2;
use crate::rng::Rng;
use crate::sdf::{add, rod, smax, sub, Cone, Ellipsoid, Func, Op, Prim, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 25.0;
/// Where she stands, and the height of the floor there.
const SHE: (f64, f64) = (-3.8, -1.2);
const FLOOR: f64 = 0.45;
/// Axis of the bucket, its bottom and rim, and its radius at the rim.
const PAIL: (f64, f64) = (-7.2, 3.9);
const PAIL_Z: (f64, f64) = (1.2, 4.7);
const PAIL_R: f64 = 1.9;

/// A point z over the base top.
fn a(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, base_dims(DIAM).1 + z)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let h = base_dims(DIAM).1;
    let mut o = Vec::new();
    cave(cfg, &mut o);
    lizard(cfg, &mut o);
    broken_chain(cfg, &mut o);
    goad(cfg, &mut o);
    pail(cfg, &mut o);
    hatchling(cfg, &mut o);
    clothes(cfg, &mut o);
    head(cfg, &mut o);
    tongue(cfg, &mut o);
    arms(cfg, &mut o);
    let top = her_head().p(0.0, 0.3, 2.25)[2];
    figure(finish(cfg, DIAM, 0.085, cfg.pick(0.035, 0.08), &o)?, &[("head_top", top - h)])
}

// ---------------------------------------------------------------- the cave
/// Rock floor, the den the lizard comes out of, the ledge under the bucket, toadstools.
fn cave(cfg: &Cfg, o: &mut Vec<Op>) {
    let (_, h, r_top) = base_dims(DIAM);
    let (n1, n2, n3) = (Noise2::new(5.0, 1835), Noise2::new(1.4, 1836), Noise2::new(3.2, 1837));
    o.push(ground(h, r_top, 1.4, move |x, y| {
        let rock = 0.6 + 0.3 * n1.at(x, y) + 0.09 * n2.at(x, y) - 0.28 * bump(n3.at(x, y), 0.09);
        // trodden flat where she stands
        let d = (x - SHE.0).hypot(y - SHE.1);
        let rock = lerp(rock, FLOOR + 0.05 * n2.at(x, y), step(4.2, 3.2, d));
        // and under the chain and the lizard's foot
        let d = (x - 4.0).hypot(1.3 * (y + 7.6));
        lerp(rock, 0.5 + 0.05 * n2.at(x, y), step(5.4, 4.4, d)).clamp(0.05, 1.3)
    }));
    let mut rng = Rng::new(1838);
    o.push(add(boulder(a(7.4, 6.4, 1.6), v(2.9, 3.0, 5.6), &mut rng, 17), 0.0));
    o.push(add(boulder(a(3.6, 8.2, 0.8), v(2.2, 2.0, 2.6), &mut rng, 14), 0.1));
    o.push(add(boulder(a(9.9, 3.2, 0.6), v(1.4, 1.7, 2.3), &mut rng, 13), 0.1));
    // the hole round the lizard's body
    o.push(sub(Ellipsoid(a(7.8, 3.6, 3.9), v(2.9, 1.5, 3.0), rot(20.0, 0.0, 0.0)), 0.3));
    o.push(add(boulder(a(PAIL.0 - 0.1, PAIL.1 + 0.2, 0.3), v(2.4, 2.3, 1.25), &mut rng, 13), 0.1));
    for (i, (x, y, z, n, r)) in [
        (0.4, 9.3, 0.35, UP, 1.3),
        (-1.7, 8.7, 0.35, UP, 0.9),
        (9.2, -4.6, 0.35, UP, 1.0),
        (4.6, 6.6, 2.6, v(-0.7, -0.6, 0.4), 0.9),
    ].into_iter().enumerate() {
        toadstool(cfg, a(x, y, z), n.unit(), r, 1.25 * r, 1840 + i as i64, o);
    }
}

/// The iron ring in the floor with what is left of the chain.
fn broken_chain(cfg: &Cfg, o: &mut Vec<Op>) {
    let c = a(0.7, -8.6, 0.55);
    o.push(add(disc(c - UP * 0.4, c + UP * 0.12, 1.25, 1.1, 0.1), 0.08)); // plate
    for t in [0.8_f64, 2.4, 3.9, 5.5] {
        o.push(add(Sphere(c + v(t.cos(), t.sin(), 0.13) * 0.85, cfg.pick(0.2, 0.3)), 0.04)); // rivets
    }
    let t = cfg.pick(0.3, 0.45);
    let staple = [c - v(0.6, 0.0, 0.1), c + v(-0.5, 0.0, 0.7), c + v(0.5, 0.0, 0.7), c + v(0.6, 0.0, -0.1)];
    o.push(add(vine(&staple, &[t]), 0.05));
    o.push(add(Ring(c + v(0.0, -0.75, 0.42), v(0.0, -0.32, 1.0).unit(), 0.95, t), 0.05));
    let line = spline(&[c + v(0.9, -0.9, 0.1), a(3.2, -9.3, 0.62), a(5.2, -8.2, 0.62), a(6.0, -7.4, 0.62)], 12);
    links(cfg, &line, o);
    // the link that gave way, bent open
    let e = a(7.2, -6.9, 0.6);
    let open: Vec<V3> = linspace(0.6, 5.0, 12).map(|t| e + v(0.62 * t.cos(), 0.78 * t.sin(), 0.0)).collect();
    o.push(add(Tube::new(&open, &[cfg.pick(0.28, 0.42); 12], false), 0.05));
}

/// Chain along a line, the links by turns flat and on edge.
fn links(cfg: &Cfg, line: &[V3], o: &mut Vec<Op>) {
    let (r, half, t, pitch) = cfg.choose((0.5, 0.26, 0.27, 0.98), (0.62, 0.3, 0.42, 1.15));
    let (mut run, mut n) = (0.5 * pitch, 0);
    for w in line.windows(2) {
        run += (w[1] - w[0]).len();
        if run < pitch {
            continue;
        }
        run -= pitch;
        let d = w[1] - w[0];
        let m = basis(d, if n % 2 == 0 { UP + d * 0.01 } else { UP.cross(d) });
        n += 1;
        let c = w[1];
        let link = move |p: V3| {
            let q = m.inv(p - c);
            (q[0].hypot(q[2] - q[2].clamp(-half, half)) - r).hypot(q[1]) - t
        };
        let e = V3::splat(r + half + t);
        o.push(add(Func(link, c - e, c + e), 0.04));
    }
}

/// Her goad: it lies under the lizard's foot, its iron hook up front.
fn goad(cfg: &Cfg, o: &mut Vec<Op>) {
    let (p, q) = (a(8.9, -6.2, 0.75), a(1.2, -5.6, 0.75));
    let d = (q - p).unit();
    let r = cfg.r_haft(0.42);
    o.push(add(rod(p, q, r), 0.05));
    for i in 0..cfg.choose(5, 3) {
        o.push(add(Ring(p + d * (0.3 + cfg.pick(0.5, 0.95) * f64::from(i)), d, r, cfg.pick(0.24, 0.36)), 0.04)); // wound grip
    }
    let t = cfg.pick(0.36, 0.5);
    o.push(add(disc(q - d * 0.7, q + d * 0.2, r + 0.18, r + 0.14, 0.08), 0.03));
    o.push(add(Cone(q, q + d * 1.6, t + 0.05, cfg.pick(0.22, 0.45)), 0.05));
    let s = v(0.25, -0.95, 0.12);
    o.push(add(vine(&[q, q + s * 0.9 + d * 0.15, q + s * 1.35 - d * 0.55], &[t, t, cfg.pick(0.24, 0.45)]), 0.06));
}

// ---------------------------------------------------------------- the lizard
/// Body and neck, from the den up to the back of the head.
fn beast() -> Sweep {
    let pts = [
        (a(8.0, 4.8, 2.8), v(0.0, 0.7, 0.7)),
        (a(7.8, 2.9, 4.6), v(0.2, 0.7, 0.6)),
        (a(7.4, 1.1, 7.0), v(0.65, 0.55, 0.4)),
        (a(6.8, 0.1, 9.3), v(0.85, 0.2, 0.4)),
        (a(5.8, -0.4, 11.1), v(0.7, 0.0, 0.7)),
        (a(4.8, -0.6, 11.9), v(0.3, 0.0, 0.95)),
    ];
    Sweep::new(&pts, &[[0.0, 2.5, 2.1], [0.3, 2.5, 2.1], [0.5, 2.15, 1.9], [0.72, 1.6, 1.55], [0.88, 1.5, 1.4], [1.0, 1.6, 1.3]], [0.6, 0.8])
}

/// Its head: snout along -y, z up, x > 0 the side toward the viewer.
fn beast_head() -> Local {
    Local::new(a(4.5, -0.6, 12.1), rot(0.0, 0.0, -84.0) * rot(-2.0, 6.0, 0.0), 1.0)
}
/// Its lower jaw, open.
fn jaw() -> Local {
    let l = beast_head();
    Local::new(l.p(0.0, 0.9, -0.5), l.r * rot(15.0, 0.0, 0.0), 1.0)
}

fn lizard(cfg: &Cfg, o: &mut Vec<Op>) {
    let t = beast();
    let len = t.len();
    // rows of scales, smooth on the belly
    let (body, n, pitch, deep) = (t.clone(), cfg.pick(24.0, 13.0), cfg.pick(0.58, 1.05), cfg.pick(0.15, 0.2));
    let hide = move |p: V3| {
        let d = 0.9 * Prim::at(&body, p);
        if d.abs() > 0.6 {
            return d;
        }
        let q = body.coords(p);
        d - deep * step(-0.75, -0.2, q.2) * scales(q, n, pitch)
    };
    let (lo, hi) = t.bbox();
    o.push(add(Func(hide, lo - V3::splat(0.2), hi + V3::splat(0.2)), 0.05));
    // folds across the throat, soft spines down the back
    for u in [0.5, 0.58, 0.66, 0.8] {
        let (c, m, r) = t.at(u * len);
        let fold: Vec<V3> = linspace(-1.0, 1.0, 7).map(|w: f64| c + m.0[0] * (r[0] * w.sin()) - m.0[1] * (r[1] * w.cos())).collect();
        o.push(add(vine(&fold, &[0.12, cfg.pick(0.26, 0.36), 0.12]), 0.15));
    }
    let k = cfg.choose(11, 7);
    for (i, u) in linspace(0.22, 0.97, k).enumerate() {
        let (c, m, r) = t.at(u * len);
        let root = c + m.0[1] * (r[1] - 0.15);
        let l = 0.75 + 0.45 * (PI * i as f64 / k as f64).sin();
        o.push(add(Cone(root, root + m.0[1] * l - m.0[2] * (0.45 * l), cfg.pick(0.4, 0.52), cfg.pick(0.2, 0.45)), 0.12));
    }
    collar(cfg, &t, o);
    // forelegs: the near foot on the goad, the far one spread wide
    for (s, foot, pole, toes) in [(1.0, a(4.6, -5.2, 1.0), v(0.7, -0.6, 0.35), v(-0.75, -0.65, 0.0)), (-1.0, a(1.9, 4.2, 0.85), v(0.4, 0.8, 0.5), v(-0.95, 0.3, 0.0))] {
        let (c, m, r) = t.at(0.44 * len);
        let sh = c + m.0[0] * (s * 0.72 * r[0]) - m.0[1] * 0.5;
        let l = 0.56 * (foot - sh).len();
        let (el, wr) = two_bone(sh, foot, l, l, pole);
        o.push(add(limb_swell(&[sh, sh.lerp(el, 0.5), el], &[1.45, 1.15, 0.82], 8, &[(0.4, 0.15)]), 0.7));
        o.push(add(limb_swell(&[el, el.lerp(wr, 0.5), wr], &[0.84, 0.78, 0.6], 8, &[(0.3, 0.14)]), 0.2));
        paw(cfg, wr, toes, 1.0, a(0.0, 0.0, if s > 0.0 { 0.62 } else { 0.42 })[2], o);
    }
    muzzle(cfg, o);
}

/// Foot of a climber: five spread toes, each with a round pad and a small claw. `g`: height of the ground.
fn paw(cfg: &Cfg, w: V3, toes: V3, s: f64, g: f64, o: &mut Vec<Op>) {
    let f = v(toes[0], toes[1], 0.0).unit();
    let side = UP.cross(f);
    let c = (w + f * (0.3 * s)).with_z(g + 0.35 * s);
    o.push(add(Ellipsoid(c, v(0.95, 0.95, 0.5) * s, M3::ID), 0.25 * s));
    let r = cfg.pick(0.36 * s, (0.42 * s).max(0.5)).max(0.29);
    for (i, l) in [1.7, 2.1, 2.3, 2.1, 1.7].into_iter().enumerate() {
        let t = (52.0 * (i as f64 - 2.0)).to_radians() * 0.9;
        let d = f * t.cos() + side * t.sin();
        let tip = (c + d * (l * s)).with_z(g + 0.2 * s);
        o.push(add(limb(&[c + d * (0.4 * s), c.lerp(tip, 0.6) + UP * (0.2 * s), tip], &[1.2 * r, r, r], 5), 0.1 * s));
        o.push(add(Ellipsoid(tip, v(0.56 * s, 0.56 * s, (0.32 * s).max(r)), M3::ID), 0.08 * s));
        if s > 0.6 {
            o.push(add(Cone(tip + d * 0.35 + UP * 0.15, tip + d * 0.95 - UP * 0.05, cfg.pick(0.27, 0.45), cfg.pick(0.16, 0.42)), 0.05));
        }
    }
}

/// Collar with studs, its ring at the throat and the two links that are left on it.
fn collar(cfg: &Cfg, t: &Sweep, o: &mut Vec<Op>) {
    let (c, m, r) = t.at(0.7 * t.len());
    let on = |w: f64, out: f64| c + m.0[0] * ((r[0] + out) * w.sin()) - m.0[1] * ((r[1] + out) * w.cos());
    for z in [-0.28, 0.28] {
        let band: Vec<V3> = linspace(0.0, TAU, 33).map(|w| on(w, 0.12) + m.0[2] * z).collect();
        o.push(add(Tube::new(&band, &[cfg.pick(0.38, 0.46); 33], false), 0.15));
    }
    for i in 1..cfg.choose(12, 8) {
        let w = TAU * f64::from(i) / f64::from(cfg.choose(12, 8));
        o.push(add(Sphere(on(w, 0.5), cfg.pick(0.27, 0.42)), 0.04));
    }
    let g = on(0.0, 0.95);
    let d = (on(0.0, 1.0) - c).unit();
    let n = m.0[0];
    o.push(add(Ring(g, n, 0.62, cfg.pick(0.3, 0.44)), 0.06));
    let e = g + (d * 0.4 - UP).unit() * 0.5;
    links(cfg, &spline(&[e, e - UP * 1.2, e - UP * 2.1 + n * 0.1], 10), o);
}

/// The lizard's head: broad and blunt, its big eyes half shut with pleasure.
fn muzzle(cfg: &Cfg, o: &mut Vec<Op>) {
    let (l, j) = (beast_head(), jaw());
    o.push(add(l.ell([0.0, 0.3, 0.2], [2.15, 2.1, 1.5]), 0.5));
    o.push(add(l.ell([0.0, -1.9, 0.2], [1.75, 2.1, 1.05]), 0.6));
    o.push(add(l.ell([0.0, -3.2, 0.1], [1.2, 0.95, 0.8]), 0.4));
    o.push(add(j.ell([0.0, -2.6, -0.3], [1.55, 2.5, 0.7]), 0.3));
    o.push(add(j.ell([0.0, -4.1, -0.25], [1.05, 0.9, 0.6]), 0.3));
    o.push(add(l.ell_r([0.0, 0.7, -1.4], [1.35, 1.8, 1.0], rot(15.0, 0.0, 0.0)), 0.5)); // throat
    for s in [-1.0, 1.0] {
        o.push(add(l.ell([1.45 * s, 0.75, -0.5], [0.95, 1.35, 1.1]), 0.4)); // jaw muscle
    }
    // the open mouth, up to a corner under the eye
    let gap = Local::new(j.c, l.r * rot(7.5, 0.0, 0.0), 1.0);
    o.push(sub(gap.ell([0.0, -3.7, 0.12], [2.6, 3.1, 0.52]), 0.08));
    for s in [-1.0, 1.0] {
        // lips, and the skin in the corner of the mouth
        let lip = cfg.pick(0.26, 0.4);
        o.push(add(l.vine(&[[1.75 * s, -0.9, -0.35], [1.6 * s, -2.2, -0.3], [1.15 * s, -3.5, -0.2], [0.35 * s, -4.1, -0.12]], &[lip]), 0.1));
        o.push(add(j.vine(&[[1.6 * s, -1.6, 0.0], [1.5 * s, -2.9, 0.05], [1.1 * s, -4.1, 0.05], [0.35 * s, -4.85, 0.05]], &[lip]), 0.1));
        // eye: a big ball, the slit, the heavy upper lid
        let c = [1.5 * s, -0.5, 1.05];
        o.push(add(l.sphere(c, 0.92), 0.12));
        o.push(add(l.vine(&[[1.5 * s, -1.5, 0.8], [2.2 * s, -1.05, 1.2], [2.35 * s, -0.4, 1.3], [2.05 * s, 0.45, 1.1]], &[cfg.pick(0.28, 0.4)]), 0.08)); // edge of the lid
        o.push(add(l.ell([1.45 * s, -0.4, 1.4], [0.95, 1.0, 0.72]), 0.08)); // the lid
        o.push(add(l.vine(&[[1.5 * s, -1.45, 0.75], [2.2 * s, -1.0, 0.45], [2.3 * s, -0.3, 0.42], [2.0 * s, 0.45, 0.8]], &[cfg.pick(0.22, 0.35)]), 0.08));
        if !cfg.fdm {
            o.push(sub(l.cone([2.45 * s, -0.75, 1.1], [2.45 * s, -0.75, 0.62], 0.13, 0.13), 0.03));
        }
        o.push(sub(l.sphere([0.62 * s, -4.0, 0.55], cfg.pick(0.17, 0.25)), 0.05)); // nostril
        o.push(sub(l.ell([2.4 * s, 1.35, 0.2], [0.35, 0.42, 0.5]), 0.08)); // ear
        // frill of soft spines behind the jaw
        for (y, z, len) in [(1.6, 0.9, 1.2), (1.75, 0.0, 1.5), (1.6, -0.95, 1.2)] {
            o.push(add(l.cone([1.55 * s, y, z], [(1.75 + 0.7 * len) * s, y + 0.75 * len, 1.25 * z], cfg.pick(0.44, 0.55), cfg.pick(0.22, 0.46)), 0.12));
        }
        // beads on the snout and along the jaw
        for (x, y, z, r) in [(0.55, -1.6, 1.22, 0.3), (0.5, -2.45, 1.08, 0.28), (0.45, -3.2, 0.85, 0.25), (1.1, -2.3, 0.88, 0.27), (1.05, -3.05, 0.62, 0.24), (0.45, -0.75, 1.5, 0.3), (0.4, 0.3, 1.68, 0.32), (0.75, 1.2, 1.4, 0.32)] {
            if !cfg.fdm || r > 0.29 {
                o.push(add(l.ell([x * s, y, z], [r * cfg.pick(1.0, 1.5), r * cfg.pick(1.1, 1.6), cfg.pick(0.18, 0.3)]), 0.05));
            }
        }
    }
}

/// The tongue: out of the mouth, over her cheek and up to the brim of the hat. Drool goes with it.
fn tongue(cfg: &Cfg, o: &mut Vec<Op>) {
    let (j, k) = (jaw(), her_head());
    let (m, c) = (j.p(0.0, -4.9, 0.5), k.p(2.15, -0.7, -0.75));
    let line = [j.p(0.0, -1.8, 0.2), j.p(0.0, -3.6, 0.45), m, m.lerp(c, 0.55) - UP * 0.35, c, k.p(2.15, -1.05, 0.35), k.p(1.8, -1.2, 1.35)];
    o.push(add(vine(&line, &[0.75, 0.8, 0.78, 0.7, 0.68, 0.62, 0.45]), 0.06));
    // broader than thick where it lies on the cheek
    o.push(add(Ellipsoid(k.p(2.0, -1.05, -0.1), v(0.95, 0.45, 1.25), basis(k.dir(0.0, -0.2, 1.0), k.dir(1.0, -0.6, 0.0))), 0.15));
    let r = cfg.pick(0.3, 0.46);
    // a string of drool from the tongue, a drop at its end; another at the corner of the jaw
    let p = m.lerp(c, 0.45) - UP * 0.75;
    o.push(add(vine(&[p, p - UP * 0.8, p - UP * 1.5], &[1.2 * r, r, 1.5 * r]), 0.12));
    let p = j.p(1.35, -3.4, -0.5);
    o.push(add(vine(&[p, p - UP * 0.8, p - UP * 1.35], &[1.2 * r, r, 1.45 * r]), 0.12));
}

// ---------------------------------------------------------------- the bucket and the thief
/// Level direction from the bucket to the hatchling.
fn thief_dir() -> V3 {
    v(-0.74, -0.67, 0.0).unit()
}

/// Middle of her hand on the bail.
fn hold() -> V3 {
    a(PAIL.0 + 0.1, PAIL.1 - 0.35, 7.1)
}

/// Bucket of staves on the ledge, full of cave fish, mushrooms and beetles.
fn pail(cfg: &Cfg, o: &mut Vec<Op>) {
    let c = a(PAIL.0, PAIL.1, 0.0);
    let (z0, z1) = PAIL_Z;
    let wide = move |z: f64| PAIL_R - 0.4 * (z1 - z) / (z1 - z0);
    let (n, gap, deep, wall) = (cfg.pick(12.0, 8.0), cfg.pick(0.15, 0.24), cfg.pick(0.13, 0.18), cfg.pick(0.42, 0.55));
    let wood = move |p: V3| {
        let q = p - c;
        let (rho, w) = (q[0].hypot(q[1]), q[1].atan2(q[0]));
        let joint = (rho * (0.5 * n * w).sin()).abs() * 2.0 / n;
        let side = (rho - wide(q[2]) + deep * bump(joint, gap)) * 0.9;
        let well = (rho - wide(q[2]) + wall).max(z1 - 0.75 - q[2]);
        smax(smax(side, (q[2] - z1).max(z0 - q[2]), 0.1), -well, 0.08)
    };
    let e = v(PAIL_R + 0.2, PAIL_R + 0.2, 0.0);
    o.push(add(Func(wood, c - e + UP * z0, c + e + UP * z1), 0.04));
    for z in [z0 + 0.6, z1 - 0.7] {
        o.push(add(Ring(c + UP * z, UP, wide(z), cfg.pick(0.29, 0.4)), 0.04));
    }
    // ears and bail
    let u = thief_dir().cross(UP);
    let g = hold();
    let t = cfg.pick(0.32, 0.5);
    for s in [-1.0, 1.0] {
        o.push(add(Ellipsoid(c + u * (s * (PAIL_R - 0.1)) + UP * (z1 - 0.1), v(0.5, 0.5, 0.62), M3::ID), 0.06));
    }
    let e = |s: f64, r: f64, z: f64| c + u * (s * r) + UP * z;
    let bow = [e(-1.0, PAIL_R, z1), e(-1.0, 1.7, 6.0), g - u * 0.9, g, g + u * 0.9, e(1.0, 1.7, 6.0), e(1.0, PAIL_R, z1)];
    o.push(add(vine(&bow, &[t]), 0.05));
    // the feed: a heap, two caps, beetles, and the tail of a blind fish over the rim on the far side
    let l = Local::new(c + UP * (z1 - 0.7), M3::ID, 1.0);
    o.push(add(l.ell([0.0, 0.0, 0.0], [1.5, 1.5, 0.45]), 0.05));
    for (x, y, r) in [(0.7, 0.5, 0.62), (-0.1, 0.9, 0.5), (0.8, -0.5, 0.5)] {
        o.push(add(l.ell([x, y, 0.35], [r, r, 0.8 * r]), 0.05));
        if !cfg.fdm {
            o.push(sub(l.cone([x - 0.7 * r, y, 0.4 + 0.72 * r], [x + 0.7 * r, y, 0.4 + 0.72 * r], 0.1, 0.1), 0.04)); // wing cases
        }
    }
    let d = v(0.5, 0.85, 0.0).unit();
    let q = |r: f64, z: f64| c + d * r + UP * (z1 + z);
    o.push(add(vine(&[q(0.4, -0.7), q(1.2, 0.0), q(1.9, 0.65)], &[0.7, 0.62, 0.42]), 0.08));
    for s in [-1.0, 1.0] {
        o.push(add(Cone(q(1.85, 0.6), q(2.45, 1.1 + 0.55 * s) + UP.cross(d) * (0.15 * s), cfg.pick(0.36, 0.5), cfg.pick(0.28, 0.46)), 0.12));
    }
}

/// The hatchling: on its hind legs at the bucket, its head in the feed, its tail curled along the edge of the base.
fn hatchling(cfg: &Cfg, o: &mut Vec<Op>) {
    let (c, d) = (a(PAIL.0, PAIL.1, 0.0), thief_dir());
    let u = d.cross(UP);
    let q = |r: f64, s: f64, z: f64| c + d * r + u * s + UP * z;
    let tip = cfg.pick(0.32, 0.5);
    let line = [q(1.0, 0.0, 4.75), q(1.9, 0.0, 5.55), q(2.8, 0.0, 4.6), q(3.05, 0.0, 3.0), q(3.0, 0.05, 1.6)];
    o.push(add(vine(&line, &[0.72, 0.68, 0.9, 1.05, 0.85]), 0.08));
    o.push(add(vine(&[line[4], a(-9.7, 0.0, 0.85), a(-9.8, -2.0, 0.75), a(-8.9, -4.2, 0.72), a(-7.4, -5.6, 0.7), a(-6.6, -4.9, 0.72)], &[0.82, 0.72, 0.6, 0.5, 0.42, tip]), 0.15));
    // the head, cheeks full
    let l = Local::new(q(0.95, 0.0, 4.75), facing(-d - UP * 0.75, UP - d * 0.6), 1.0);
    o.push(add(l.ell([0.0, 0.0, 0.0], [0.95, 1.15, 0.72]), 0.15));
    for s in [-1.0, 1.0] {
        o.push(add(l.sphere([0.72 * s, 0.1, 0.42], 0.42), 0.05));
        o.push(add(l.ell([0.7 * s, -0.4, -0.15], [0.42, 0.5, 0.4]), 0.1));
        // hands on the rim, feet on the floor
        let paw_r = cfg.pick(0.36, 0.5);
        let grip = c + (d * 0.82 + u * (0.57 * s)) * PAIL_R + UP * (PAIL_Z.1 + 0.15);
        o.push(add(limb(&[q(2.75, 0.5 * s, 4.3), q(2.75, 1.35 * s, 4.1), grip], &[0.55, 0.46, paw_r], 6), 0.12));
        for t in [-0.35, 0.0, 0.35] {
            let e = (u * t - d).unit();
            o.push(add(limb(&[grip, grip + e * 0.45 + UP * 0.1, grip + e * 0.75 - UP * 0.35], &[cfg.pick(0.29, 0.42)], 4), 0.05));
        }
        let foot = q(2.6, 1.2 * s, 0.85);
        o.push(add(limb(&[q(3.0, 0.5 * s, 1.9), q(2.7, 1.45 * s, 2.3), foot], &[0.78, 0.58, 0.42], 6), 0.15));
        paw(cfg, foot, u * s - d * 0.5, 0.5, a(0.0, 0.0, FLOOR - 0.1)[2], o);
    }
    // beads down its back
    let back = spline(&line, 6);
    for (i, w) in back.windows(2).enumerate().skip(5).step_by(cfg.choose(2, 4)) {
        let n = u.cross(w[1] - w[0]).unit();
        let n = if n.dot(d + UP * 0.3) > 0.0 { n } else { -n };
        let r = 0.7 + 0.32 * step(4.0, 17.0, i as f64);
        o.push(add(Sphere(w[1] + n * r, cfg.pick(0.29, 0.42)), 0.06));
    }
}

// ---------------------------------------------------------------- the handler
/// Her own frame on the floor, turned toward the lizard.
fn stand() -> Local {
    Local::new(a(SHE.0, SHE.1, FLOOR), rot(0.0, 0.0, 28.0), 1.0)
}
/// Her trunk: it leans back and away from the lizard, turning about the hips.
fn trunk() -> Trunk {
    let k = stand();
    let r = k.r * rot(-4.0, -14.0, 0.0);
    Trunk::new(Local::new(k.p(0.0, 0.4, 4.4) - r * v(0.0, 0.4, 4.4), r, 1.0))
}
/// The head, turned away.
fn her_head() -> Local {
    Local::new(trunk().0.p(0.0, -0.9, 12.3), rot(0.0, 0.0, -22.0) * rot(4.0, -15.0, 0.0), 1.05)
}

/// Relief of quilted cloth round an axis: n seams each way round, `rise` mm of height from one to the next.
fn quilt(w: f64, z: f64, n: f64, rise: f64, gap: f64) -> f64 {
    let seam = |t: f64| (t - t.round()).abs() * rise;
    bump(seam(n * w / TAU + z / rise).min(seam(n * w / TAU - z / rise)), gap)
}

/// Trousers, bare feet, quilted jerkin with belt and pouch, whistle.
fn clothes(cfg: &Cfg, o: &mut Vec<Op>) {
    let (k, t) = (stand(), trunk());
    let b = t.0;
    // the left leg braced against the lizard, the right one bent under her weight
    for (s, foot, knee) in [(-1.0, [-1.95, 0.9, 1.1], [-2.25, -0.75, 2.8]), (1.0, [2.1, -1.5, 1.1], [1.9, -1.35, 3.2])] {
        let hip = k.p(0.95 * s, 0.4, 4.3);
        let (knee, foot) = (k.p(knee[0], knee[1], knee[2]), k.p(foot[0], foot[1], foot[2]));
        o.push(add(limb(&[hip, hip.lerp(knee, 0.5), knee], &[1.25, 1.15, 0.98], 6), 0.4));
        let hem = knee.lerp(foot, 0.55);
        o.push(add(Cone(knee, hem, 0.98, 0.9), 0.12));
        o.push(add(limb_swell(&[knee, hem, foot], &[0.7, 0.62, 0.46], 6, &[]), 0.1));
        let d = (foot - knee).unit();
        o.push(add(Ring(hem, d, 0.74, cfg.pick(0.36, 0.46)), 0.06)); // tied below the knee
        o.push(add(Ellipsoid(knee + k.dir(0.15 * s, -1.0, 0.1) * 0.55, v(0.78, 0.7, cfg.pick(0.42, 0.5)), basis(k.dir(0.15 * s, -1.0, 0.1), UP)), 0.06)); // patch
        let (f, det) = foot_ops(cfg, foot, k.dir(0.35 * s, -1.0, 0.0), k.c[2] - 0.12, s, 0.0, 0.95, knee - foot);
        o.extend(f);
        o.extend(det);
    }
    // jerkin
    let (n, rise, gap, deep) = cfg.choose((9.0, 1.3, 0.2, 0.17), (6.0, 2.0, 0.32, 0.22));
    let cloth = move |p: V3| {
        let q = b.local(p);
        let w = q[0].atan2(-q[1]);
        // the short skirt of it, wavy at the hem
        let low = (5.0 - q[2]).max(0.0);
        let skirt = q[0].hypot((q[1] - 0.3) * 1.12) - 1.95 - 0.36 * low - 0.1 * low * (6.0 * w).cos();
        let d = if q[2] > 5.0 { t.at(p) - 0.38 } else { (t.at(p) - 0.38).min(skirt * 0.9) };
        let hem = 3.35 + 0.12 * (3.0 * w).sin();
        smax(d * 0.9 + deep * quilt(w, q[2], n, rise, gap), (hem - q[2]).max(q[2] - 9.5), 0.15)
    };
    let (c, e) = (b.p(0.0, 0.0, 6.4), V3::splat(4.6));
    o.push(add(Func(cloth, c - e, c + e), 0.1));
    o.push(add(b.cone([0.0, 0.0, 8.8], [0.0, -0.7, 11.2], 0.98, 0.92), 0.35)); // neck
    o.push(add(Ring(b.p(0.0, -0.15, 9.45), b.dir(0.0, -0.3, 1.0), 1.15, cfg.pick(0.42, 0.5)), 0.1)); // collar
    // belt with its buckle, pouch at the right hip
    let belt: Vec<V3> = linspace(0.0, TAU, 41).map(|w| t.on(w, 5.0, 0.42)).collect();
    o.push(add(Tube::new(&belt, &[cfg.pick(0.38, 0.5); 41], false), 0.06));
    let buckle = t.on(0.0, 5.0, 0.72);
    o.push(add(Ring(buckle, b.dir(0.0, -1.0, 0.0), 0.52, cfg.pick(0.24, 0.38)), 0.04));
    let bag = b.p(-1.75, -1.35, 4.2);
    o.push(add(Ellipsoid(bag, v(0.8, 0.62, 0.95), b.r * rot(0.0, 0.0, -50.0)), 0.06));
    o.push(add(Ellipsoid(bag + b.dir(-0.75, -0.65, 0.0) * 0.18 + b.dir(0.0, 0.0, 1.0) * 0.42, v(0.86, 0.66, 0.5), b.r * rot(0.0, 0.0, -50.0)), 0.04));
    o.push(add(Sphere(bag + b.dir(-0.75, -0.65, 0.0) * 0.8 + b.dir(0.0, 0.0, 1.0) * 0.1, cfg.pick(0.27, 0.4)), 0.04));
    // the whistle on its cord
    let cord = cfg.pick(0.27, 0.42);
    let low = t.on(0.12, 7.3, 0.62);
    for s in [-1.0, 1.0] {
        o.push(add(vine(&[b.p(0.95 * s, -0.75, 9.55), t.on(0.5 * s, 8.6, 0.5), low], &[cord]), 0.06));
    }
    let w = Local::new(low - b.dir(0.0, 0.0, 1.0) * 0.55, b.r * rot(0.0, 14.0, 0.0), 1.0);
    o.push(add(w.disc([-0.35, 0.0, 0.0], [0.45, 0.0, 0.0], 0.62, 0.62, 0.1), 0.04)); // drum
    o.push(add(w.cuboid([-0.75, 0.0, 0.32], [0.75, 0.42, 0.28], 0.1), 0.05)); // mouthpiece
    o.push(add(w.sphere([0.0, 0.0, 0.6], cfg.pick(0.32, 0.44)), 0.04));
    if !cfg.fdm {
        o.push(sub(w.cuboid([0.05, -0.55, 0.25], [0.2, 0.3, 0.16], 0.04), 0.03));
    }
}

fn head(cfg: &Cfg, o: &mut Vec<Op>) {
    let (l, b) = (her_head(), trunk().0);
    // the left ear laid back from the tongue, the right one out
    o.extend(goblin::head_ears(cfg, &l, Mood::Wince, [[4.5, 1.7, 0.4], [2.7, 3.5, 0.9]]));
    o.push(add(Ring(l.p(-3.5, 1.2, -0.5), l.dir(-0.95, 0.3, 0.0), 0.56, cfg.pick(0.29, 0.42)), 0.03));
    // plait down her back, wisps on the forehead
    let line = [l.p(-0.2, 1.7, 0.2), l.p(-0.3, 2.7, -0.7), b.p(-0.1, 2.2, 9.6), b.p(0.2, 2.15, 7.8), b.p(0.0, 2.2, 6.2), b.p(-0.3, 2.7, 5.0)];
    o.extend(plait(cfg, &line, b.dir(0.0, 1.0, 0.0), 0.95));
    for (x, dx) in [(-0.9, -0.5), (-0.25, -0.35), (0.45, 0.4)] {
        o.push(add(l.vine(&[[x, -1.2, 1.75], [x + 0.4 * dx, -1.95, 1.4], [x + dx, -2.15, 0.95]], &[0.34, cfg.pick(0.3, 0.45), cfg.pick(0.22, 0.42)]), 0.06));
    }
    hat(cfg, &l, o);
}

/// Felt hat, pushed askew. Bites are missing from its brim on the lizard's side.
fn hat(cfg: &Cfg, l: &Local, o: &mut Vec<Op>) {
    let h = Local::new(l.p(0.0, 0.4, 1.45), l.r * rot(-12.0, -7.0, 0.0), 1.05);
    let half = cfg.pick(0.32, 0.46);
    let bites = [(3.25, -0.9, 0.85), (3.05, 0.45, 0.8), (2.6, 1.75, 0.75), (2.35, -2.2, 0.6)];
    let brim = move |p: V3| {
        let q = h.local(p);
        let (rho, w) = (q[0].hypot(q[1]), q[1].atan2(q[0]));
        let z = 0.045 * rho * rho * (2.0 * w + 0.7).cos() - 0.02 * rho * rho;
        let edge = rho - 3.2 - 0.14 * (3.0 * w).sin();
        let bite = bites.iter().map(|(x, y, r)| r - (q[0] - x).hypot(q[1] - y)).fold(f64::NEG_INFINITY, f64::max);
        smax((q[2] - z).abs() - half, edge.max(bite), 0.12) * 0.85
    };
    let e = V3::splat(3.8);
    o.push(add(Func(brim, h.c - e, h.c + e), 0.05));
    // crown: tall and limp, its top folded over to the right
    o.push(add(h.vine(&[[0.0, 0.0, 0.1], [0.0, 0.1, 1.2], [-0.25, 0.2, 2.3], [-1.1, 0.3, 3.05], [-2.0, 0.2, 2.75]], &[1.95, 1.75, 1.2, 0.75, 0.5]), 0.12));
    o.push(add(Ring(h.p(0.0, 0.05, 0.55), h.dir(0.0, 0.0, 1.0), 1.95, cfg.pick(0.34, 0.46)), 0.08)); // band
    for (x, z) in [(0.35, 1.35), (-0.45, 1.8)] {
        // creases
        o.push(sub(h.vine(&[[x - 1.2, -1.45, z - 0.15], [x, -1.75, z], [x + 1.0, -1.5, z + 0.25]], &[0.05, cfg.pick(0.14, 0.2), 0.05]), 0.12));
    }
    if !cfg.fdm {
        // stitches along the edge of the brim, where it is whole
        for w in linspace(2.1, 4.9, 12) {
            let (s, c) = f64::sin_cos(w);
            let z = 0.045 * 7.8 * (2.0 * w + 0.7).cos() - 0.02 * 7.8 + 0.3;
            let p = |r: f64| h.p(r * c, r * s, z);
            o.push(sub(rod(p(2.6), p(2.95), 0.09), 0.03));
        }
    }
}

/// Thick padded sleeve on one bone: rolls of quilting side by side.
fn padded(p: V3, q: V3, ra: f64, rb: f64, n: i32) -> Union {
    let m = basis(q - p, UP);
    let half = 0.72 * (q - p).len() / f64::from(n);
    let mut parts: Vec<Box<dyn Prim>> = vec![Box::new(Cone(p, q, 0.8 * ra, 0.8 * rb))];
    for i in 0..n {
        let t = (f64::from(i) + 0.5) / f64::from(n);
        let r = lerp(ra, rb, t);
        parts.push(Box::new(Ellipsoid(p.lerp(q, t), v(r, r, half), m)));
    }
    Union(parts, 0.1)
}

/// Left hand flat under the lizard's chin, right hand with the bucket behind her back.
fn arms(cfg: &Cfg, o: &mut Vec<Op>) {
    let b = trunk().0;
    let bone = 3.2;
    let rolls = cfg.choose(4, 3);
    let mut sleeve = |sh: V3, el: V3, wr: V3| {
        o.push(add(Sphere(sh, 1.2), 0.35));
        o.push(add(padded(sh, el, 1.22, 1.08, rolls), 0.2));
        o.push(add(padded(el, el.lerp(wr, 0.8), 1.08, 0.88, rolls), 0.12));
        o.push(add(Cone(el, wr, 0.6, 0.46), 0.1));
        let d = (wr - el).unit();
        o.push(add(Ring(el.lerp(wr, 0.8), d, 0.66, cfg.pick(0.32, 0.45)), 0.06)); // cuff
    };
    // the palm lies under the tip of the lower jaw, the fingers point back along it
    let sh = b.p(1.95, -0.1, 8.35);
    let j = jaw();
    let (fwd, palm) = (j.dir(0.12, 1.0, 0.0), j.dir(0.0, 0.0, 1.0));
    let c = j.p(0.1, -4.2, -1.12);
    let (el, wr) = two_bone(sh, c - fwd * 0.75, bone, bone, v(-0.1, -0.75, -0.65));
    sleeve(sh, el, wr);
    let sh2 = b.p(-1.95, 0.0, 8.35);
    let g = hold();
    let u = thief_dir().cross(UP);
    let out = (sh2 - g).unit().perp(u);
    let (el2, wr2) = two_bone(sh2, g + out * 0.95, bone, bone, v(-0.9, -0.1, 0.1));
    sleeve(sh2, el2, wr2);
    slim_hand(cfg, o, wr, fwd, palm, v(0.0, 1.0, 0.0), 0.3, 1.0, 1.0);
    o.extend(grip_hand_ops(cfg, g, u, out, cfg.pick(0.32, 0.5), 1.0, 235.0));
    o.push(add(Cone(wr2, g + out * 0.75, 0.46, 0.5), 0.15));
    // the left elbow is chewed too: wadding sticks out of the tear
    let d = (el - sh.lerp(wr, 0.5)).unit();
    let m = basis(d, UP);
    for (x, y, r) in [(0.0, 0.0, 0.42), (0.38, 0.2, 0.34), (-0.3, 0.3, 0.33), (0.05, -0.38, 0.33)] {
        o.push(add(Sphere(el + d * 1.0 + m.0[0] * x + m.0[1] * y, cfg.pick(r, r + 0.12)), 0.05));
    }
}

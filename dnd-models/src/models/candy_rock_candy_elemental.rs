//! Rock Candy Elemental, Large, 50 mm base: sugar crystals grown on a skeleton of swizzle sticks until they stood up and
//! walked. A dwarf prospector took it for a seam and drove a pick into it. Now it has the pick in its fist and the dwarf
//! at the end of the haft, and bends down to see what has been knocking.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::candy::{frosting, sprinkles, stout_ops};
use crate::kits::figure::grip_ops;
use crate::kits::limbs::{limb, FlatCone};
use crate::kits::person;
use crate::kits::sculpt::*;
use crate::noise::{bubbles, Noise3};
use crate::rng::Rng;
use crate::sdf::{add, rod, smax, sub, Cone, Cuboid, Displace, Ellipsoid, Func, Op, Prim, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 50.0;
const SEED: u64 = 4821;
/// Top of the base.
const H: f64 = 3.6;
/// The angle between neighbors that spreads points evenly.
const GOLD: f64 = 2.399_963;
/// Blend where crystals meet: just enough for a clean crease.
const JOIN: f64 = 0.07;

fn a(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, H + z)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, r_top) = base_dims(DIAM);
    assert_eq!(h, H);
    let mut o: Vec<Op> = Vec::new();
    let mut rng = Rng::new(SEED);
    head(cfg, &mut o);
    trunk(&mut rng, &mut o);
    limbs(cfg, &mut rng, &mut o);
    sticks(cfg, &mut o);
    dwarf(cfg, &mut o);
    o.push(frosting(H, r_top, SEED, 0.7, 1.0));
    jar(cfg, &mut o);
    litter(cfg, &mut rng, &mut o);
    let clear = [(10.0, 5.0, 7.6), (-7.5, -4.5, 5.0), (9.5, -16.0, 6.4), (-6.0, -18.5, 3.6), (-14.5, -14.0, 4.4)];
    o.extend(sprinkles(cfg, H, r_top, 60, SEED, &clear, 0.7));
    stout_ops(cfg, &mut o);
    Ok(finish(cfg, DIAM, 0.137, cfg.pick(0.02, 0.08), &o)?.into())
}

// ---------------------------------------------------------------- crystals
/// Sugar crystal from `root` along `d`: six sides of unequal width and a roof of two broad and four narrow faces, as
/// rock candy has them. A large one grows in two steps, the second narrower than the first; some of these have lost the
/// point. Fine growth lines run across the sides.
struct Crystal {
    root: V3,
    end: V3,
    r: f64,
    /// Normal and distance from the root; one set of planes for each step.
    steps: Vec<Vec<(V3, f64)>>,
    /// Depth of the growth lines.
    lines: f64,
    spin: f64,
}

fn crystal(root: V3, d: V3, r: f64, len: f64, spin: f64) -> Crystal {
    let d = d.unit();
    let m = basis(d, if d[2].abs() < 0.9 { v(0.2, 0.3, 0.9) } else { v(0.3, 1.0, 0.1) });
    let planes = |r: f64, len: f64| {
        let mut f = vec![(-d, 0.4 * r)];
        for i in 0..6 {
            let w = spin + f64::from(i) * PI / 3.0;
            let e = m.0[0] * w.cos() + m.0[1] * w.sin();
            let wide = r * [1.0, 0.86, 0.95, 1.0, 0.9, 0.84][i as usize];
            f.push((e, wide));
            let q = (e + d * if i % 3 == 0 { 0.8 } else { 0.5 }).unit();
            f.push((q, q.dot(d) * len + if i % 3 == 0 { 0.0 } else { 0.12 * r }));
        }
        f
    };
    let mut steps = vec![planes(r, len)];
    if r > 1.25 {
        steps = vec![planes(r, 0.72 * len), planes(0.74 * r, len)];
    }
    // knocked off: a slanting break near the point
    if r > 0.9 && (17.3 * spin + 0.5).rem_euclid(1.0) < 0.3 {
        let w = 5.0 * spin;
        let n = (d + (m.0[0] * w.cos() + m.0[1] * w.sin()) * 0.75).unit();
        let gone = n.dot(d) * (len - 0.5 * r);
        steps.iter_mut().for_each(|f| f.push((n, gone)));
    }
    Crystal { root, end: root + d * len, r, steps, lines: 0.05 * r.min(1.4), spin }
}

impl Prim for Crystal {
    fn bbox(&self) -> (V3, V3) {
        let e = V3::splat(self.r * 1.25);
        (self.root.min(self.end) - e, self.root.max(self.end) + e)
    }
    fn at(&self, p: V3) -> f64 {
        let q = p - self.root;
        let step = |f: &Vec<(V3, f64)>| f.iter().map(|(n, d)| q.dot(*n) - d).fold(f64::MIN, f64::max);
        let bare = self.steps.iter().map(step).fold(f64::MAX, f64::min);
        if self.lines == 0.0 || bare.abs() > 0.5 {
            return bare;
        }
        // lines at uneven distances, stronger in some bands than in others
        let s = q.dot((self.end - self.root).unit()) + 3.0 * self.spin;
        bare + self.lines * (6.9 * s).sin().max(0.0) * (0.55 + 0.45 * (1.9 * s).sin())
    }
    /// For FDM: a blunt point, and no slimmer than `r` times 1.3.
    fn thicken(&mut self, r: f64) {
        let more = (1.3 * r - self.r).max(0.0);
        let d = self.end - self.root;
        for f in &mut self.steps {
            f.iter_mut().for_each(|p| p.1 += more);
            f.push((d.unit(), d.len() - 0.35 * self.r.max(0.8)));
        }
        self.r += more;
        self.lines = 0.0;
    }
}

/// The growth on one stick: from a to b with the radii of the mass under the crystals, their radius and length at both
/// ends, their number, and how far they lean toward b (0: straight out).
struct Growth {
    a: V3,
    b: V3,
    mass: (f64, f64),
    r: (f64, f64),
    len: (f64, f64),
    n: usize,
    lean: f64,
}

/// Crystals round the growth, from small to large; none where `free` says no.
fn grow(g: &Growth, rng: &mut Rng, free: impl Fn(V3, V3) -> bool, o: &mut Vec<Op>) {
    o.push(add(Cone(g.a, g.b, g.mass.0, g.mass.1), 0.25));
    let ax = (g.b - g.a).unit();
    let m = basis(ax, UP);
    let turn = rng.uniform(0.0, TAU);
    for i in 0..g.n {
        let u = (i as f64 + 0.5) / g.n as f64;
        let w = turn + GOLD * i as f64;
        // the last fifth of them closes the end
        let cap = ((u - 0.78) / 0.22).max(0.0);
        let t = (u / 0.78).min(1.0);
        let e = m.0[0] * w.cos() + m.0[1] * w.sin();
        let lean = g.lean + (PI / 2.0 - g.lean) * cap + rng.uniform(-0.18, 0.18);
        let d = e * lean.cos() + ax * lean.sin();
        // every third one is large, the others fill the gaps
        let size = if i % 3 == 0 { rng.uniform(1.25, 1.6) } else { rng.uniform(0.55, 0.8) };
        let (r, len) = (lerp(g.r.0, g.r.1, t) * size.powf(0.7), lerp(g.len.0, g.len.1, t) * size);
        let mass = lerp(g.mass.0, g.mass.1, t);
        let foot = g.a.lerp(g.b, t) + e * (0.45 * mass * (1.0 - cap));
        if free(foot, foot + d * (len + 0.5 * mass)) {
            o.push(add(crystal(foot, d, r, len + 0.5 * mass, rng.uniform(0.0, 1.0)), JOIN));
        }
    }
}

// ---------------------------------------------------------------- the elemental
fn head_frame() -> Local {
    Local::new(a(-0.4, -5.8, 30.0), rot(0.0, 0.0, -8.0) * rot(3.0, 0.0, 0.0) * rot(0.0, 7.0, 0.0), 1.24)
}

/// A block of a skull: brows like a ledge, deep eyes, jaws full of points, a crest swept back.
fn head(cfg: &Cfg, o: &mut Vec<Op>) {
    let k = head_frame();
    let j = Local::new(k.p(0.0, 0.6, -2.3), k.r * rot(50.0, 0.0, 0.0), k.s);
    let on = |f: &Local, q: [f64; 3], d: [f64; 3], r: f64, len: f64, spin: f64| add(crystal(f.at(V3(q)), f.dir(d[0], d[1], d[2]), r * k.s, len * k.s, spin), JOIN);
    // cranium, muzzle and cheeks; the lower jaw hangs open
    o.push(on(&k, [0.0, 2.6, 0.7], [0.0, -1.0, 0.0], 3.0, 5.4, 0.52));
    for x in [-0.95, 0.95] {
        o.push(on(&k, [x, 1.0, -1.3], [-0.02 * x, -1.0, -0.05], 1.25, 5.3, 0.52));
        o.push(on(&j, [0.9 * x, 1.6, -1.0], [-0.03 * x, -1.0, 0.0], 1.2, 6.3, 0.52));
    }
    o.push(add(k.sphere([0.0, 1.3, -2.2], 2.0), 0.2));
    for s in [-1.0, 1.0] {
        o.push(on(&k, [2.5 * s, 1.4, -0.7], [0.0, -1.0, -0.12], 1.05, 3.9, 0.3));
        o.push(on(&j, [2.0 * s, 1.2, -0.6], [-0.04 * s, -1.0, 0.03], 0.85, 4.6, 0.2));
    }
    o.push(sub(k.ell_r([0.0, -2.0, -3.7], [1.65, 3.4, 1.25], rot(25.0, 0.0, 0.0)), 0.08)); // throat
    let fat = |r: f64| cfg.pick(r, 0.47);
    for s in [-1.0, 1.0] {
        for (x, y, l, r) in [(0.5, -3.5, 0.9, 0.42), (1.35, -3.0, 2.0, 0.52), (1.85, -1.7, 1.1, 0.42)] {
            o.push(on(&k, [x * s, y, -2.0], [0.0, -0.06, -1.0], fat(r), l + 0.5, x));
        }
        for (x, y, l, r) in [(0.75, -3.9, 1.5, 0.5), (1.6, -3.0, 1.0, 0.42), (1.75, -1.8, 0.8, 0.42)] {
            o.push(on(&j, [x * s, y, -0.5], [0.04 * s, -0.05, 1.0], fat(r), l + 0.6, x));
        }
    }
    // eyes, cut like stones, under the ledge of the brows
    for s in [-1.0, 1.0] {
        o.push(sub(k.ell_r([1.35 * s, -3.0, 0.85], [1.3, 1.7, 1.25], rot(0.0, -14.0 * s, 0.0)), 0.06));
        o.push(add(brilliant(k.p(1.3 * s, -2.05, 0.8), k.r * basis(v(0.12 * s, -1.0, 0.0), UP), 0.76 * k.s, 6), 0.02));
        o.push(sub(k.ell([1.3 * s - 0.12, -2.75, 0.75], [0.22, 0.6, 0.42]), 0.04)); // pupil
        o.push(on(&k, [3.4 * s, -1.5, 3.2], [-1.0 * s, -0.5, -0.36], 0.72, 3.7, 0.5)); // brow
        o.push(on(&k, [2.9 * s, 0.6, 1.6], [0.8 * s, 0.75, 0.8], 0.95, 3.6, 0.1));
        o.push(on(&k, [2.9 * s, 1.2, 0.0], [1.0 * s, 0.9, 0.1], 0.9, 3.3, 0.4));
        o.push(on(&k, [2.4 * s, 1.2, -1.6], [0.8 * s, 1.0, -0.4], 0.8, 2.9, 0.2));
        o.push(on(&k, [1.5 * s, 0.2, 2.1], [0.34 * s, 0.4, 1.0], 1.15, 4.7, 0.7));
        o.push(on(&k, [1.6 * s, 2.1, 1.8], [0.45 * s, 0.95, 0.9], 1.15, 4.8, 0.3));
        o.push(on(&k, [1.6 * s, 2.6, 0.0], [0.5 * s, 1.0, 0.2], 1.1, 3.4, 0.6));
        o.push(on(&j, [0.9 * s, -3.4, -1.5], [0.3 * s, -0.7, -0.8], 0.7, 2.5, 0.2)); // beard of the jaw
        o.push(on(&j, [1.7 * s, -1.2, -1.3], [0.6 * s, -0.4, -0.9], 0.7, 2.4, 0.5));
    }
    o.push(on(&k, [0.0, -1.2, 2.2], [0.0, 0.12, 1.0], 1.15, 3.5, 0.0));
    o.push(on(&k, [0.0, 1.0, 2.0], [0.05, 0.42, 1.0], 1.5, 6.6, 0.4));
    o.push(on(&k, [0.0, 2.6, 1.4], [-0.05, 1.0, 0.6], 1.35, 5.0, 0.2));
    o.push(on(&k, [0.0, -2.2, 0.0], [0.0, -1.0, -0.12], 0.62, 2.7, 0.0)); // nose
    o.push(on(&j, [0.0, -3.9, -1.6], [0.0, -0.8, -0.7], 0.85, 3.0, 0.5)); // chin
}

/// Small crystals all over an ellipsoid, where `free` lets them.
fn druse(c: V3, radii: V3, n: usize, size: (f64, f64), rng: &mut Rng, free: impl Fn(V3, V3) -> bool, o: &mut Vec<Op>) {
    for i in 0..n {
        let z = 1.0 - 2.0 * (i as f64 + 0.5) / n as f64;
        let w = GOLD * i as f64;
        let u = v((1.0 - z * z).sqrt() * w.cos(), (1.0 - z * z).sqrt() * w.sin(), z);
        let foot = c + u.zip(radii, |a, b| a * b) * 0.9;
        let d = (u.zip(radii, |a, b| a / b).unit() + rng.normal3(0.0, 0.16)).unit();
        let s = rng.uniform(0.8, 1.25);
        let len = size.1 * s + 0.1 * radii.len() / 1.73;
        if free(foot, foot + d * len) {
            o.push(add(crystal(foot, d, size.0 * s, len, rng.unit()), JOIN));
        }
    }
}

/// Chest with a breast of slabs; waist; shoulders with the longest crystals of all.
fn trunk(rng: &mut Rng, o: &mut Vec<Op>) {
    let (hip, chest) = (a(0.4, 3.0, 13.2), a(0.4, 2.0, 22.0));
    let k = head_frame();
    let face = k.p(0.0, -3.6, -2.6);
    let deep = v(0.0, -1.8, -1.8);
    o.push(add(Ellipsoid(chest, v(6.6, 4.7, 5.0), M3::ID), 0.3));
    o.push(add(Ellipsoid(chest + deep, v(5.0, 4.6, 4.9), M3::ID), 0.3));
    let clear = |p: V3, q: V3| (p - face).len() > 6.4 && (q - face).len() > 6.4;
    let neck = (a(0.2, 0.8, 24.5), k.p(0.0, 2.2, -1.0));
    grow(&Growth { a: neck.0, b: neck.1, mass: (3.1, 2.4), r: (0.95, 0.85), len: (2.2, 1.8), n: 34, lean: 0.3 }, rng, |p, q| clear(p, q) && k.local(q)[1] > 0.6, o);
    druse(a(0.4, 3.2, 11.2), v(3.6, 3.6, 3.6), 46, (0.9, 2.0), rng, |_, q| q[2] < H + 11.5, o);
    druse(chest + deep, v(5.0, 4.6, 4.9), 70, (0.8, 1.3), rng, clear, o);
    grow(&Growth { a: a(0.4, 3.2, 11.0), b: a(0.4, 2.4, 17.0), mass: (3.6, 3.4), r: (0.95, 1.0), len: (2.2, 2.4), n: 44, lean: -0.15 }, rng, clear, o);
    // the chest: straight out of the mass, larger toward the top
    let n = 74;
    for i in 0..n {
        let z = 1.0 - 1.8 * (f64::from(i) + 0.5) / f64::from(n);
        let w = GOLD * f64::from(i);
        let q = (1.0 - z * z).sqrt();
        let u = v(q * w.cos(), q * w.sin(), z);
        let foot = chest + u.zip(v(6.6, 4.7, 5.0), |a, b| a * b) * 0.72;
        let d = (u.zip(v(1.0, 1.3, 1.0), |a, b| a * b) + UP * 0.35 + rng.normal3(0.0, 0.12)).unit();
        let big = if i % 3 == 0 { 1.25 } else { 0.75 };
        let len = (2.0 + 2.5 * big) * (1.0 + 0.2 * z);
        if clear(foot, foot + d * len) {
            o.push(add(crystal(foot, d, 1.25 * big.powf(0.7), len, rng.uniform(0.0, 1.0)), JOIN));
        }
    }
    // breast: a few slabs that rise from the waist and stand out of the small stuff
    for (x, z, d, r, len) in [
        (-1.2, 16.4, v(-0.42, -0.72, 1.0), 1.95, 8.4),
        (2.0, 16.2, v(0.36, -0.78, 1.0), 2.1, 8.0),
        (0.5, 15.0, v(0.02, -1.0, 0.62), 1.6, 6.4),
        (-3.6, 17.6, v(-0.8, -0.72, 0.75), 1.6, 6.4),
        (4.6, 17.4, v(0.8, -0.75, 0.7), 1.6, 6.2),
        (-2.4, 14.4, v(-0.62, -1.0, 0.2), 1.25, 5.0),
        (3.2, 14.2, v(0.62, -1.0, 0.15), 1.25, 5.0),
    ] {
        o.push(add(crystal(a(x, -0.4, z), d, r, len, rng.unit()), JOIN));
    }
    // hips
    for s in [-1.0, 1.0] {
        let c = hip + v(2.6 * s, -0.2, -0.6);
        o.push(add(Sphere(c, 2.4), 0.3));
        druse(c, V3::splat(2.4), 34, (0.85, 1.7), rng, |_, _| true, o);
    }
    // shoulders
    for (c, s) in [(a(-8.6, 2.0, 24.4), -1.0), (a(9.4, 1.8, 24.0), 1.0)] {
        grow(&Growth { a: chest + v(3.4 * s, 0.0, 1.0), b: c, mass: (3.2, 2.8), r: (1.0, 0.95), len: (2.4, 2.2), n: 44, lean: 0.2 }, rng, clear, o);
        for (d, r, len) in [
            (v(0.55, 0.25, 1.0), 1.75, 8.2),
            (v(1.0, 0.0, 0.75), 1.5, 6.6),
            (v(0.7, 0.9, 0.7), 1.45, 6.8),
            (v(0.75, -0.75, 0.65), 1.3, 5.4),
            (v(0.05, 0.6, 1.0), 1.35, 6.2),
            (v(1.0, 0.7, 0.15), 1.2, 5.2),
            (v(1.0, -0.55, 0.05), 1.05, 4.6),
            (v(0.2, -0.6, 1.0), 1.0, 4.9),
            (v(0.35, 1.0, 0.1), 1.15, 5.0),
            (v(0.35, -1.0, 0.15), 0.95, 4.5),
            (v(0.7, 0.2, -0.7), 0.9, 4.2),
            (v(0.1, -0.8, -0.6), 0.85, 4.1),
        ] {
            let d = v(d[0] * s, d[1], d[2]);
            o.push(add(crystal(c, d, r, len, rng.unit()), JOIN));
        }
    }
}

const FIST: V3 = V3([-12.0, -2.0, H + 29.6]);

/// Each bone is a stick with a knob at the joint; the crystals leave the joints bare.
fn limbs(cfg: &Cfg, rng: &mut Rng, o: &mut Vec<Op>) {
    let stick = cfg.pick(1.0, 1.1);
    let bone = |p: V3, q: V3, o: &mut Vec<Op>| {
        o.push(add(rod(p, q, stick), 0.1));
        o.push(add(Sphere(q, 1.7), 0.1));
    };
    let any = |_: V3, _: V3| true;
    let (rs, re) = (a(-8.6, 2.0, 24.4), a(-17.0, 4.4, 19.6));
    let (ls, le, lh) = (a(9.4, 1.8, 24.0), a(18.0, 2.6, 19.4), a(16.0, -7.6, 15.6));
    let (rh, rk, rf) = (a(-3.4, 1.8, 12.6), a(-7.6, -3.2, 9.0), a(-7.6, -4.4, 1.4));
    let (lhip, lk, lf) = (a(4.4, 3.4, 12.6), a(9.6, 2.6, 9.2), a(10.0, 5.0, 1.6));
    for (p, q) in [(rs, re), (re, FIST), (ls, le), (le, lh), (rh, rk), (rk, rf), (lhip, lk), (lk, lf)] {
        bone(p, q, o);
    }
    // on: from and to as shares of the bone
    let on = |p: V3, q: V3, u: f64, w: f64, mass: (f64, f64), r: (f64, f64), len: (f64, f64), n: usize, lean: f64| Growth { a: p.lerp(q, u), b: p.lerp(q, w), mass, r, len, n, lean };
    grow(&on(rs, re, 0.3, 0.66, (2.3, 1.9), (1.0, 0.85), (2.4, 2.0), 30, 0.25), rng, any, o);
    grow(&on(ls, le, 0.3, 0.66, (2.3, 1.9), (1.0, 0.85), (2.4, 2.0), 30, 0.25), rng, any, o);
    grow(&on(re, FIST, 0.26, 0.72, (1.9, 2.5), (0.85, 1.05), (2.0, 2.8), 36, 0.5), rng, any, o);
    grow(&on(le, lh, 0.26, 0.76, (1.8, 2.4), (0.85, 1.05), (2.0, 2.7), 34, 0.45), rng, any, o);
    grow(&on(rh, rk, 0.1, 0.62, (2.6, 2.1), (1.0, 0.9), (2.2, 2.0), 26, 0.2), rng, any, o);
    grow(&on(lhip, lk, 0.1, 0.62, (2.6, 2.1), (1.0, 0.9), (2.2, 2.0), 26, 0.2), rng, any, o);
    // shins, spreading into feet
    let low = |_: V3, q: V3| q[2] > H + 0.2;
    grow(&on(rk, rf, 0.34, 0.95, (1.9, 2.9), (0.9, 1.3), (1.8, 3.2), 46, 0.12), rng, low, o);
    grow(&on(lk, lf, 0.34, 0.95, (1.9, 2.7), (0.9, 1.1), (1.8, 2.3), 42, 0.1), rng, low, o);
    for x in [-0.9, -0.15, 0.6] {
        let d = v(0.6 * x - 0.1, -1.0, 0.02);
        o.push(add(crystal(rf + v(1.7 * x, 0.0, 0.3), d, 1.35, 5.6, 0.5), JOIN));
    }
    // the fist, closed on the head of the pick: slabs for knuckles, nothing long toward the haft
    let haft = |p: V3, q: V3| (q - p).unit()[1] > -0.9;
    grow(&Growth { a: FIST - v(0.0, -1.6, 1.4), b: FIST + v(0.0, -0.4, 1.6), mass: (3.2, 3.1), r: (1.35, 1.45), len: (2.9, 3.2), n: 40, lean: 0.15 }, rng, haft, o);
    druse(FIST, V3::splat(3.6), 74, (0.8, 1.7), rng, |p, q| haft(p, q) && (q - p).unit()[2] < 0.95, o);
    for (x, z) in [(-2.3, 2.0), (-2.5, -0.5), (-1.9, -2.7), (2.2, 1.9), (2.4, -0.7), (1.9, -2.8)] {
        o.push(add(crystal(FIST + v(1.5 * x, -0.4, z), v(-0.62 * x, -1.6, -0.1 * z), 1.2, 4.2, 0.3), JOIN));
    }
    hand(cfg, le, lh, rng, o);
}

/// The other hand, open: a palm of blocks, fingers of two long crystals each.
fn hand(cfg: &Cfg, elbow: V3, c: V3, rng: &mut Rng, o: &mut Vec<Op>) {
    let f = ((c - elbow).unit() + v(-0.55, -0.4, 0.35)).unit();
    let palm = v(-1.0, 0.15, 0.25);
    let (side, n) = (f.cross(palm).unit(), palm);
    let n = (n - f * n.dot(f)).unit();
    let c = c + f * 0.8;
    o.push(add(crystal(c - f * 2.2, f, 2.7, 4.8, 0.2), 0.1));
    for i in 0..9 {
        // the back of the hand
        let i = f64::from(i);
        let d = -n + side * (1.3 * (i * 2.4).sin()) - f * (0.7 * (i * 1.7).cos());
        o.push(add(crystal(c + f * (0.7 * (i * 1.7).cos()), d, 0.95, 3.5, rng.unit()), JOIN));
    }
    let r = cfg.pick(0.98, 1.05);
    for (x, l) in [(-1.0, 0.88), (-0.33, 1.05), (0.36, 1.0), (1.05, 0.82)] {
        let root = c + f * 1.4 + side * (1.95 * x);
        let d = (f + side * (0.36 * x) - n * 0.12).unit();
        let mid = root + d * (4.0 * l);
        let e = (d + n * 0.95).unit();
        o.push(add(crystal(root, d, r * 1.08, 4.6 * l, 0.1), JOIN));
        o.push(add(crystal(mid - e * 0.7, e, r * 0.9, 4.9 * l, 0.6), JOIN));
    }
    let root = c - side * 1.7 + n * 0.6;
    let d = (n * 0.9 - side * 0.8 + f * 0.3).unit();
    o.push(add(crystal(root, d, 1.15, 4.0, 0.1), JOIN));
    o.push(add(crystal(root + d * 2.9, (d + f * 0.9 + side * 0.3).unit(), 0.95, 3.9, 0.4), JOIN));
}

/// The sticks it grew on stand out of its back; one still has the peg that held it across the mouth of the jar.
fn sticks(cfg: &Cfg, o: &mut Vec<Op>) {
    let r = cfg.pick(0.72, 0.8);
    for (p, d, len) in [(a(-3.6, 3.6, 21.0), v(-0.3, 0.72, 1.0), 15.0), (a(4.2, 3.6, 21.0), v(0.36, 0.95, 0.9), 14.2), (a(0.6, 4.0, 16.0), v(0.06, 1.0, 0.25), 11.0)] {
        let d = d.unit();
        let e = p + d * len;
        o.push(add(rod(p, e, r), 0.1));
        o.push(add(Sphere(e, 1.45), 0.1));
        for (u, w) in [(1.7, 0.42), (2.7, 0.36)] {
            o.push(add(Ring(e - d * u, d, r + 0.05, w), 0.06));
        }
        // sugar that has crept up the stick
        for i in 0..7 {
            let w = GOLD * f64::from(i);
            let m = basis(d, UP);
            let out = m.0[0] * w.cos() + m.0[1] * w.sin();
            o.push(add(crystal(p + d * (len * (0.42 + 0.028 * f64::from(i))), out + d * 0.5, 0.62, 1.7, w), JOIN));
        }
    }
    // clothes peg: two legs and the coil of the spring, across the second stick
    let d = v(0.36, 0.95, 0.9).unit();
    let at = a(4.2, 3.6, 21.0) + d * 10.0;
    let x = d.cross(UP).unit();
    let y = d.cross(x);
    let jaw = at - y * 1.2;
    for s in [-1.0, 1.0] {
        let m = M3([d, x, d.cross(x)]) * rot(9.0 * s, 0.0, 0.0);
        o.push(add(Cuboid(jaw + m.0[2] * -2.0 + x * (0.72 * s), v(0.78, cfg.pick(0.42, 0.5), 4.0), 0.12, m), 0.02));
    }
    o.push(add(rod(at + d.cross(x) * -1.9 - d * 1.05, at + d.cross(x) * -1.9 + d * 1.05, 0.9), 0.04));
}

// ---------------------------------------------------------------- the prospector
/// Hands on the haft, legs running in the air, beard blown aside, mouth wide open.
fn dwarf(cfg: &Cfg, o: &mut Vec<Op>) {
    let fat = |r: f64| cfg.pick(r, 0.5);
    // the pick: its head in the fist, one point out at the top
    let (top, end) = (FIST + v(0.0, 0.4, 0.0), a(-13.2, -19.0, 28.2));
    let haft = (end - top).unit();
    let up = (UP - haft * UP.dot(haft)).unit();
    o.push(add(rod(top, end, cfg.pick(0.56, 0.6)), 0.05));
    o.push(add(Sphere(end, 0.82), 0.12));
    let blade: Vec<V3> = [(-1.0, 0.0), (2.5, 0.0), (5.4, 0.45), (8.0, 1.5)].iter().map(|&(z, y)| top + up * z + haft * y).collect();
    o.push(add(vine(&blade, &[1.0, 0.95, 0.75, cfg.pick(0.32, 0.5)]), 0.05));

    // origin at the hips; it faces the elemental
    let k = Local::new(a(-13.6, -13.4, 15.6), rot(0.0, 0.0, 80.0) * rot(-8.0, 0.0, 0.0), 1.0);
    let folds = Noise3::new(1.2, SEED + 3);
    let cloth = move |p: V3| 0.17 * folds.at(p.zip(v(1.0, 1.0, 0.55), |a, b| a * b));
    o.push(add(Displace(k.ell([0.0, 0.1, 0.3], [2.35, 1.95, 1.7]), cloth.clone(), 0.2), 0.05));
    o.push(add(Displace(k.ell([0.0, -0.25, 2.3], [2.5, 2.2, 2.2]), cloth.clone(), 0.2), 0.4));
    o.push(add(Displace(k.ell([0.0, 0.1, 4.9], [2.65, 1.75, 1.9]), cloth, 0.2), 0.5));
    // coat skirt, open in front
    let skirt = move |p: V3| {
        let q = k.local(p);
        let w = q[0].atan2(-q[1]);
        let r = 2.25 + 0.42 * (0.9 - q[2]) + 0.2 * (7.0 * w).sin() * step(0.6, -1.6, q[2]);
        let shell = ((q[0] * 0.92).hypot(q[1]) - r).abs() - 0.42;
        smax(smax(shell, (q[2] - 1.1).max(-1.9 + 0.2 * (3.0 * w).sin() - q[2]), 0.15), 0.42 - w.abs(), 0.1) * 0.8
    };
    o.push(add(Func(skirt, k.c - V3::splat(4.5), k.c + V3::splat(4.5)), 0.08));
    // belt, buckle, pouch, hammer loop
    let belt: Vec<V3> = linspace(0.0, TAU, 29).map(|w| k.p(2.5 * w.sin(), 0.0 - 2.3 * w.cos(), 1.15)).collect();
    o.push(add(Tube::new(&belt, &[fat(0.42); 29], false), 0.04));
    o.push(add(k.cuboid([0.0, -2.55, 1.15], [0.75, 0.3, 0.62], 0.1), 0.03));
    o.push(sub(k.cuboid([0.0, -2.95, 1.15], [0.42, 0.25, 0.3], 0.05), 0.02));
    o.push(add(k.cuboid_r([-2.35, -1.1, 0.4], [0.5, 0.85, 0.85], 0.25, rot(0.0, 0.0, -30.0)), 0.06));
    o.push(add(k.cuboid_r([-2.6, -1.25, 0.95], [0.45, 0.92, 0.35], 0.15, rot(0.0, 0.0, -30.0)), 0.03));

    // legs: the near one kicks back, the far one is drawn up
    for (s, knee, ankle, toe) in [(-1.0, [-1.6, -1.6, -3.0], [-1.7, 1.6, -5.0], [0.0, -0.45, -1.0]), (1.0, [1.7, -3.1, -1.0], [1.8, -3.5, -4.6], [0.1, -1.0, -0.15])] {
        let (hip, knee, ankle) = (k.p(1.15 * s, 0.0, 0.0), k.at(V3(knee)), k.at(V3(ankle)));
        o.push(add(limb(&[hip, hip.lerp(knee, 0.5), knee], &[1.5, 1.4, 1.1], 6), 0.25));
        o.push(add(limb(&[knee, knee.lerp(ankle, 0.5), ankle], &[1.05, 1.05, 0.95], 6), 0.2));
        let shin = (ankle - knee).unit();
        // boot: turned-down top, foot, sole, hobnails
        o.push(add(disc(knee.lerp(ankle, 0.38), ankle, 1.32, 1.1, 0.12), 0.05));
        o.push(add(Ring(knee.lerp(ankle, 0.38), shin, 1.12, fat(0.36)), 0.08));
        let toe = k.dir(toe[0], toe[1], toe[2]);
        let toe = (toe - shin * (toe.dot(shin) - 0.1)).unit();
        let m = basis(toe, -shin);
        o.push(add(Ellipsoid(ankle + shin * 0.55 + toe * 0.9, v(1.15, 0.95, 2.1), m), 0.3));
        o.push(add(Ellipsoid(ankle + shin * 0.75 + toe * 2.2, v(1.12, 0.82, 1.05), m), 0.2));
        let sole = ankle + shin * 1.45 + toe * 1.0;
        o.push(add(Cuboid(sole, v(1.02, 0.32, 2.25), 0.2, M3([toe.cross(shin).unit(), shin, toe])), 0.06));
        o.push(add(Cuboid(sole + shin * 0.4 - toe * 1.45, v(0.95, 0.35, 0.75), 0.12, M3([toe.cross(shin).unit(), shin, toe])), 0.04));
        if !cfg.fdm {
            for i in 0..6 {
                let i = f64::from(i);
                o.push(add(Sphere(sole + shin * 0.3 + toe * (0.1 + 0.75 * (i / 2.0).floor()) + toe.cross(shin).unit() * (0.5 * (2.0 * (i % 2.0) - 1.0)), 0.2), 0.03));
            }
        }
    }

    // arms up to the haft
    for (s, u) in [(-1.0, 14.9), (1.0, 10.9)] {
        let grip = top + haft * u;
        let sh = k.p(2.3 * s, 0.1, 5.8);
        let (el, _) = two_bone(sh, grip - UP * 0.9, 3.3, 3.3, k.dir(0.9 * s, 0.5, 0.0));
        let wr = grip - (grip - el).unit() * 0.9;
        o.push(add(Sphere(sh, 1.35), 0.4));
        o.push(add(limb(&[sh, sh.lerp(el, 0.5), el], &[1.3, 1.25, 1.05], 6), 0.25));
        o.push(add(Ring(sh.lerp(el, 0.62), (el - sh).unit(), 1.08, fat(0.2)), 0.14));
        o.push(add(limb(&[el, el.lerp(wr, 0.4), wr], &[1.0, 0.98, 0.7], 6), 0.15));
        o.push(add(Ring(el.lerp(wr, 0.36), (wr - el).unit(), 0.92, fat(0.34)), 0.08));
        o.extend(grip_ops(cfg, grip, haft, -(UP + k.dir(0.0, -1.0, 0.0) * 0.5), cfg.pick(0.56, 0.6), 0.95));
    }
    dwarf_head(cfg, &k, o);

    // pack with a bedroll and the morning's yield
    let b = Local::new(k.p(0.0, 2.9, 3.4), k.r * rot(6.0, 0.0, 0.0), 1.0);
    o.push(add(b.cuboid([0.0, 0.0, 0.0], [1.9, 1.25, 2.1], 0.55), 0.1));
    o.push(add(b.cuboid([0.0, 0.35, 0.9], [2.0, 1.15, 0.7], 0.4), 0.04));
    o.push(add(b.cuboid([0.0, 1.45, 0.2], [0.35, 0.22, 0.7], 0.08), 0.03));
    o.push(add(b.disc([-2.6, 0.2, -2.7], [2.6, 0.2, -2.7], 1.0, 1.0, 0.25), 0.08));
    for x in [-1.3, 1.3] {
        o.push(add(Ring(b.p(x, 0.2, -2.7), b.dir(1.0, 0.0, 0.0), 0.98, fat(0.24)), 0.03));
    }
    for (x, y, d, l) in [(-0.9, 0.0, -0.35, 2.9), (0.2, 0.3, 0.05, 3.5), (1.1, 0.0, 0.45, 2.7)] {
        o.push(add(crystal(b.p(x, y, 1.0), b.dir(d, 0.15, 1.0), 0.72, l, x), JOIN));
    }
    for s in [-1.0, 1.0] {
        let strap = [b.p(1.3 * s, -0.8, 1.7), k.p(1.45 * s, 0.4, 6.7), k.p(1.5 * s, -1.55, 5.4), k.p(1.7 * s, -1.9, 3.4), k.p(2.4 * s, -0.4, 2.0), b.p(1.5 * s, -0.8, -1.4)];
        o.push(add(vine(&strap, &[fat(0.32); 2]), 0.06));
    }
}

/// Beard to one side, mouth open under it, helmet pushed back.
fn dwarf_head(cfg: &Cfg, body: &Local, o: &mut Vec<Op>) {
    let fat = |r: f64| cfg.pick(r, 0.48);
    let c = body.p(0.0, -1.0, 8.5);
    let m = body.r * rot(0.0, 0.0, -24.0) * rot(-24.0, 0.0, 0.0);
    let k = Local::new(c, m, 1.0);
    o.push(add(Cone(body.p(0.0, 0.0, 6.0), k.p(0.0, 0.5, -0.8), 1.35, 1.2), 0.3));
    // beard first, then the mouth is cut through it
    let mut hair: Vec<Op> = Vec::new();
    for (i, x) in linspace(-1.0, 1.0, cfg.choose(9, 6)).enumerate() {
        let w = 1.0 - x * x;
        let wave = 0.35 * (2.1 * i as f64).sin();
        let root = [1.55 * x, -0.9 - 0.75 * w, -1.9 - 0.75 * w];
        let mid = [1.75 * x + 0.3 + wave, -1.75 - 0.9 * w, -3.6 - 0.9 * w];
        let tip = [1.2 * x + 1.0 + wave, -1.9 - 0.5 * w - 0.4 * wave, -4.9 - 1.9 * w];
        hair.push(add(k.vine(&[root, mid, tip], &[0.62, 0.66, fat(0.26)]), 0.1));
    }
    hair.push(add(k.ell([0.0, -1.0, -2.7], [1.6, 1.1, 1.2]), 0.3));
    o.extend(hair);
    o.extend(person::head(cfg, c, m, 1.0, 1.1));
    for s in [-1.0, 1.0] {
        o.push(add(k.ell([1.55 * s, -0.5, -1.2], [0.5, 0.9, 1.1]), 0.2)); // whiskers
        o.push(add(k.vine(&[[0.15 * s, -2.42, -1.15], [0.95 * s, -2.35, -1.3], [1.75 * s, -1.85, -2.0], [2.3 * s, -1.6, -1.8]], &[0.36, 0.44, 0.38, fat(0.22)]), 0.06));
        o.push(add(k.vine(&[[0.3 * s, -2.15, 0.7], [0.85 * s, -2.1, 0.95], [1.5 * s, -1.5, 0.6]], &[fat(0.3), fat(0.34), fat(0.22)]), 0.06));
        // eyes wide open
        o.push(add(k.sphere([0.66 * s, -1.85, 0.05], 0.52), 0.03));
        o.push(sub(k.sphere([0.66 * s, -2.36, 0.1], cfg.pick(0.2, 0.25)), 0.03));
        o.push(add(k.ell([1.95 * s, 0.2, -0.35], [0.32, 0.55, 0.75]), 0.1));
    }
    o.push(add(k.ell([0.0, -2.6, -0.75], [0.5, 0.5, 0.42]), 0.1)); // nose
    o.push(sub(k.ell([0.0, -2.35, -2.25], [0.68, 1.15, 0.72]), 0.08));
    o.push(add(k.ell([0.0, -1.55, -2.7], [0.5, 0.75, 0.25]), 0.06)); // tongue
    // helmet pushed back, candle in front
    let h = Local::new(k.p(0.0, 0.35, 0.85), k.r * rot(-9.0, 0.0, 0.0), 1.0);
    let shell = h.ell([0.0, 0.0, 0.0], [2.35, 2.65, 2.35]);
    let (hc, hr) = (h.c, h.r);
    let dome = move |p: V3| smax(shell.at(p), -hr.inv(p - hc)[2] + 0.1, 0.1);
    o.push(add(Func(dome, h.c - V3::splat(3.4), h.c + V3::splat(3.4)), 0.03));
    let brim: Vec<V3> = linspace(0.0, TAU, 33).map(|w| h.p(2.55 * w.sin(), -2.85 * w.cos(), 0.15 + 0.12 * (2.0 * w).cos())).collect();
    o.push(add(Tube::new(&brim, &[fat(0.36); 33], false), 0.08));
    let ridge: Vec<V3> = linspace(0.12, PI - 0.12, 15).map(|w| h.p(0.0, -2.65 * w.cos(), 2.35 * w.sin())).collect();
    o.push(add(Tube::new(&ridge, &[fat(0.3); 15], false), 0.08));
    let cup = h.p(0.0, -2.35, 1.3);
    o.push(add(disc(cup, cup + UP * 0.6, 0.85, 0.95, 0.1), 0.06));
    o.push(add(rod(cup, cup + UP * 2.0, 0.56), 0.04));
    o.push(add(vine(&[cup + UP * 2.2, cup + v(-0.1, 0.1, 3.1), cup + v(-0.5, 0.35, 4.1)], &[0.5, 0.56, fat(0.2)]), 0.08));
}

// ---------------------------------------------------------------- the ground
/// The jar it grew in, broken round its foot, and the lid.
fn jar(cfg: &Cfg, o: &mut Vec<Op>) {
    let c = a(10.0, 5.0, 0.0);
    let t = cfg.pick(0.5, 0.6);
    // the broken edge: angle and height, straight from point to point; one side stands up to the screw thread
    let edge: [(f64, f64); 19] = [
        (-180.0, 5.0), (-166.0, 2.4), (-146.0, 6.4), (-139.0, 4.6), (-112.0, 1.9), (-90.0, 3.3), (-83.0, 5.4), (-60.0, 2.4), (-44.0, 6.8),
        (-36.0, 12.0), (30.0, 12.0), (37.0, 8.4), (52.0, 9.6), (74.0, 4.0), (97.0, 6.8), (110.0, 2.9), (141.0, 5.8), (161.0, 3.2), (180.0, 5.0),
    ];
    let (at, top): (Vec<f64>, Vec<f64>) = edge.into_iter().unzip();
    // bubbles in the glass, shells broken out of its edge
    let (seeds, shells, deep) = (bubbles(1.6, 0.16, (0.17, 0.32), SEED + 80), bubbles(1.4, 0.6, (0.35, 0.65), SEED + 81), cfg.pick(0.14, 0.0));
    let raise = cfg.pick(0.17, 0.0);
    let wall = move |p: V3| {
        let q = p - c;
        let w = q[1].atan2(q[0]);
        let z = q[2];
        let thread = 0.34 * bump((z - w / TAU * 1.5 - 9.9).rem_euclid(1.5) - 0.75, 0.6) * step(9.3, 9.8, z);
        // the maker's mark, molded on the side that still stands: a crystal in an oval
        let (x, y) = (6.5 * (w + 0.05) / 2.4, (z - 4.4) / 1.9);
        let oval = bump(x.hypot(y) - 1.0, 0.16).max(step(0.62, 0.5, x.abs() * 1.5 + y.abs() * 0.8));
        let thread = thread + raise * oval;
        let r = 6.5 + 0.45 * step(1.5, 0.2, z) - 1.2 * step(7.2, 9.4, z) + thread;
        let shell = (q[0].hypot(q[1]) - r + 0.5 * thread).abs() - t - 0.5 * thread;
        smax(shell, 0.4 * (z - 0.7 - crate::geom::interp(w.to_degrees(), &at, &top)) + 0.35 * shells(p), 0.08).max(-z - 0.4) * 0.8 + deep * seeds(p)
    };
    o.push(add(Func(wall, c - v(8.0, 8.0, 0.5), c + v(8.0, 8.0, 13.4)), 0.05));
    o.push(add(Ring(c + UP * 1.0, UP, 6.8, 0.6), 0.1));
    // lid upside down, leaning on its own rim
    let k = Local::new(a(9.4, -16.2, 1.5), rot(10.0, -9.0, 20.0), 1.0);
    o.push(add(k.disc([0.0, 0.0, -0.8], [0.0, 0.0, 1.2], 4.7, 4.7, 0.2), 0.05));
    o.push(sub(k.disc([0.0, 0.0, 0.0], [0.0, 0.0, 2.0], 3.85, 3.85, 0.12), 0.04));
    let n = cfg.choose(36, 24);
    for i in 0..n {
        let w = TAU * f64::from(i) / f64::from(n);
        o.push(add(k.cone([4.7 * w.cos(), 4.7 * w.sin(), -0.6], [4.7 * w.cos(), 4.7 * w.sin(), 0.8], 0.26, 0.26), 0.05));
    }
    o.push(add(k.sphere([0.4, 0.3, 0.1], 0.9), 0.1));
    for i in 0..6 {
        let w = GOLD * f64::from(i);
        o.push(add(crystal(k.p(0.4 + 0.6 * w.cos(), 0.3 + 0.6 * w.sin(), 0.0), k.dir(0.7 * w.cos(), 0.7 * w.sin(), 1.0), 0.6, 2.0 + 0.25 * f64::from(i), w), JOIN));
    }
}

/// Splinters of glass, chips knocked off by the pick, the dwarf's lantern and sack, clusters breaking through the frosting.
fn litter(cfg: &Cfg, rng: &mut Rng, o: &mut Vec<Op>) {
    for (x, y, s, w) in [(18.6, -3.6, 1.0, 20.0), (1.6, 12.4, 1.1, 100.0), (19.8, 8.2, 0.8, 200.0), (2.0, -9.6, 0.9, 310.0)] {
        let m = rot(0.0, 0.0, w) * rot(0.0, 24.0, 0.0);
        let p = a(x, y, 0.6);
        o.push(add(FlatCone::new(p, p + m * v(3.0 * s, 0.0, 0.3), 1.5 * s, 0.35, cfg.pick(0.8, 1.1), m * v(0.0, 1.0, 0.0)).rounded(0.05), 0.0));
    }
    for (x, y, k) in [(-18.0, 6.4, 1.15), (-5.4, 18.6, 0.95), (6.6, 18.4, 0.8), (-20.6, -2.6, 0.7), (-12.6, 13.6, 0.75)] {
        o.push(add(Ellipsoid(a(x, y, 0.4), v(2.7 * k, 2.7 * k, 1.4), M3::ID), 0.3));
        for i in 0..11 {
            let n = f64::from(i);
            let (w, t) = (n * GOLD, 0.12 + 0.085 * n);
            let d = v(w.cos() * t, w.sin() * t, 1.0).unit();
            let foot = a(x, y, 0.2) + v(d[0], d[1], 0.0) * (2.1 * k);
            o.push(add(crystal(foot, d, rng.uniform(0.85, 1.2) * k, (7.2 - 0.46 * n) * k, n), JOIN));
        }
    }
    // chips
    for i in 0..16 {
        let i = f64::from(i);
        let (x, y) = (-12.5 + 5.4 * (1.9 * i).cos() * (0.4 + 0.04 * i), -13.5 + 5.0 * (1.9 * i).sin() * (0.4 + 0.04 * i));
        let d = v((3.1 * i).cos(), (3.1 * i).sin(), 0.25);
        o.push(add(crystal(a(x, y, 0.85), d, rng.uniform(0.6, 0.9), rng.uniform(1.4, 2.6), i), JOIN));
    }
    // lantern on its side
    let k = Local::new(a(-4.6, -18.6, 2.3), rot(0.0, 0.0, 35.0) * rot(0.0, 84.0, 0.0), 1.0);
    o.push(add(k.disc([0.0, 0.0, -2.0], [0.0, 0.0, -1.3], 1.65, 1.5, 0.1), 0.03));
    o.push(add(k.disc([0.0, 0.0, 1.2], [0.0, 0.0, 1.7], 1.6, 1.5, 0.1), 0.03));
    o.push(add(k.disc([0.0, 0.0, -1.5], [0.0, 0.0, 1.4], 1.12, 1.12, 0.1), 0.03));
    o.push(add(k.disc([0.0, 0.0, 1.6], [0.0, 0.0, 2.6], 1.3, 0.6, 0.1), 0.03));
    for i in 0..4 {
        let w = PI / 4.0 + PI / 2.0 * f64::from(i);
        o.push(add(k.cone([1.35 * w.cos(), 1.35 * w.sin(), -1.6], [1.35 * w.cos(), 1.35 * w.sin(), 1.4], cfg.pick(0.27, 0.45), cfg.pick(0.27, 0.45)), 0.03));
    }
    o.push(add(Ring(k.p(0.0, 0.0, 3.2), k.dir(1.0, 0.0, 0.0), 0.95, cfg.pick(0.32, 0.45)), 0.05));
}

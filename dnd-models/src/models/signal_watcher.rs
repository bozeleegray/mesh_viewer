//! Signal Watcher (#1792), Medium NPC, 25 mm base: she hugs her spear, stamps one foot over the brazier and keeps her eyes on
//! the horizon. Her scarf has frozen stiff in the wind, and a snow bunting uses it as a perch.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::arctic::{boot_leg, circle, coat, fur, hem_fur, woman, Eyes};
use crate::kits::folk::*;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{add, rod, smax, sub, Cone, Cuboid, Ellipsoid, Func, Op, Prim, Sphere};
use crate::{figure, union, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const SNOW: f64 = 0.7;

// ---------------------------------------------------------------- frames

fn trunk() -> Local {
    Local(at(0.0, 1.6, 10.6), rot(2.0, 0.0, 0.0), 1.0)
}
/// Head, turned to her right over the parapet.
fn head_frame() -> Local {
    Local(trunk().p(0.0, -0.4, 11.35), rot(0.0, 0.0, -28.0) * rot(-3.0, 0.0, 0.0), 1.03)
}
/// The spear: a point at height z over the base top. It leans past her head on the left.
fn spear(z: f64) -> V3 {
    at(-3.8 + 0.335 * (z - 0.6), -2.6 + 0.065 * (z - 0.6), z)
}
/// The frozen end of the scarf: x along it, away from her neck; y across the cloth; z up.
fn flag() -> Local {
    let l = head_frame();
    let e = v(-0.96, 0.24, 0.13).unit();
    let m = basis(e, UP);
    Local(l.p(-1.5, 0.7, -2.2), M3([e, m.0[0], m.0[1]]), 1.0)
}
const FLAG: f64 = 7.4;
/// Waves of the frozen cloth.
fn wave(x: f64) -> f64 {
    0.42 * (1.15 * x).sin() * (x / 3.0).clamp(0.0, 1.0)
}

// ---------------------------------------------------------------- base

fn snow(cfg: &Cfg) -> Op {
    let (big, small) = (Noise2::new(3.0, 1792), Noise2::new(0.8, 1793));
    let fine = cfg.pick(0.07, 0.03);
    ground(base_dims(DIAM).2, 1.4, move |x, y| {
        // the snow is stamped flat where she stands, and melted under the fire
        let melt = (1.0 - ((x - FIRE.0).hypot(y - FIRE.1) - 1.6) / 1.2).clamp(0.0, 1.0);
        SNOW + 0.2 * big.at(x, y) * (1.0 - melt) + fine * small.at(x, y) - 0.4 * melt
    })
}

/// Block of ice at an angle (0 the front, 90 degrees her left) and radius: half sizes along, across and up; z its middle.
fn ice(cfg: &Cfg, deg: f64, r: f64, z: f64, e: V3, turn: f64, seed: u64) -> Op {
    let a = deg.to_radians();
    let l = Local(at(r * a.sin(), -r * a.cos(), z), rot(0.0, 0.0, deg + turn), 1.0);
    let (coarse, amp) = (Noise3::new(1.7, seed), cfg.pick(0.12, 0.08));
    let ext = l.r.extent(e) + V3::splat(0.3);
    let part = Cuboid(l.c, e, 0.22, l.r);
    add(Func(move |p: V3| (part.at(p) + amp * coarse.at(p)) * 0.9, l.c - ext, l.c + ext), 0.04)
}

/// The parapet on her right: two courses of ice blocks with an embrasure, a cap of snow, icicles under the cap.
fn parapet(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    for (i, a) in [-140.0, -112.0, -84.0, -56.0].into_iter().enumerate() {
        o.push(ice(cfg, a, 9.5, 1.7, v(2.28, 1.35, 1.75), 0.0, 20 + i as u64));
    }
    for (i, a) in [-126.0, -98.0].into_iter().enumerate() {
        o.push(ice(cfg, a, 9.55, 5.0, v(2.28, 1.25, 1.6), 0.0, 30 + i as u64));
    }
    let mut rng = Rng::new(1792);
    // snow on the top of each step, bulging over the outer edge
    for (a0, a1, z) in [(-135.0, -89.0, 6.65), (-80.0, -48.0, 3.5)] {
        let line: Vec<V3> = linspace(a0, a1, 7)
            .map(|a: f64| {
                let (s, c) = a.to_radians().sin_cos();
                at(9.5 * s, -9.5 * c, z)
            })
            .collect();
        for k in [-0.7, 0.0, 0.7] {
            let p: Vec<V3> = line.iter().map(|&q| q + v(q[0], q[1], 0.0).unit() * k + UP * (0.15 - 0.2 * k * k)).collect();
            o.push(add(curve(&p, &[0.62, 0.82, 0.7]), 0.3));
        }
        // icicles against the inner face, which she and the viewer see
        let n = if a1 - a0 > 40.0 { cfg.choose(9, 5) } else { cfg.choose(6, 4) };
        for a in linspace(a0 + 4.0, a1 - 3.0, n) {
            let (s, c) = (a + rng.uniform(-1.5, 1.5)).to_radians().sin_cos();
            let len = rng.uniform(1.0, 2.5);
            let q = at(8.2 * s, -8.2 * c, z - 0.1);
            o.push(add(Cone(q, q - UP * len, cfg.pick(0.44, 0.55), cfg.pick(0.27, 0.5)), 0.1));
        }
    }
    o
}

/// Place of the brazier.
const FIRE: (f64, f64) = (5.0, -6.3);

/// Small iron brazier on three legs, coals and flames.
fn brazier(cfg: &Cfg) -> Vec<Op> {
    let c = |x: f64, y: f64, z: f64| at(FIRE.0 + x, FIRE.1 + y, z);
    let mut o = vec![
        add(Ellipsoid(c(0.0, 0.0, 2.9), v(1.95, 1.95, 1.25), M3::ID), 0.05),
        sub(Ellipsoid(c(0.0, 0.0, 3.9), v(1.6, 1.6, 0.95), M3::ID), 0.05),
        add(hoop(c(0.0, 0.0, 3.3), UP, 1.85, cfg.pick(0.34, 0.48)), 0.06),
        // the stand
        add(Cone(c(0.0, 0.0, 0.2), c(0.0, 0.0, 2.2), 0.75, 0.6), 0.2),
    ];
    for a in round(3, 0.5) {
        let (s, k) = a.sin_cos();
        let r = cfg.pick(0.42, 0.52);
        o.push(add(curve(&[c(1.5 * s, -1.5 * k, 2.6), c(1.45 * s, -1.45 * k, 1.5), c(2.0 * s, -2.0 * k, 0.4)], &[r]), 0.08));
    }
    for (i, a) in round(5, 0.0).enumerate() {
        o.push(add(Cuboid(c(0.95 * a.sin(), -0.95 * a.cos(), 3.15), v(0.55, 0.48, 0.42), 0.14, rot(18.0, 14.0 * i as f64, 55.0 * i as f64)), 0.05));
    }
    for (x, y, h, lx) in [(0.0, 0.1, 2.3, -0.4), (-0.75, -0.35, 1.5, -0.4), (0.75, -0.3, 1.6, 0.35)] {
        o.push(tongue(cfg, c(x, y, 3.0), v(lx, 0.1, 0.0), h, 0.55));
    }
    o
}

// ---------------------------------------------------------------- clothes

fn body(cfg: &Cfg) -> Vec<Op> {
    let t = trunk();
    let l = head_frame();
    let mut o = Vec::new();
    // she stands on the right foot; the left one is up for the next stamp
    let f = rot(0.0, 0.0, -14.0) * v(0.0, -1.0, 0.0);
    o.extend(boot_leg(cfg, at(-1.2, 1.7, 10.2), at(-1.2, 2.0, SNOW + 1.05), f, f + v(-0.2, 0.0, 0.0), 71));
    let f = rot(0.0, 0.0, 14.0) * v(0.0, -1.0, 0.0);
    o.extend(boot_leg(cfg, at(1.4, 1.4, 10.2), at(2.5, -0.9, 5.7), f + UP * 0.2, v(0.3, -1.0, 0.25), 72));
    // three layers: parka, short coat, mantle
    let inner = coat(t, -3.5, 1.05, 0.0);
    let outer = coat(t, -1.0, 0.45, 0.62);
    let mantle: Gown<fn(f64, f64) -> f64> = Gown {
        rows: vec![[4.7, 5.0, 3.35, 0.0, 0.1], [6.5, 4.9, 3.05, 0.0, 0.1], [8.0, 3.6, 2.45, 0.0, 0.15], [9.1, 1.9, 1.7, 0.0, 0.1]],
        folds: |a, z| 0.16 * (9.0 * a).cos() * ((7.6 - z) / 2.5).clamp(0.0, 1.0),
        frame: t,
    };
    let mut trim = hem_fur(cfg, &inner, 73);
    trim.extend(hem_fur(cfg, &outer, 74));
    let top = hem_fur(cfg, &mantle, 75);
    if !cfg.fdm {
        // stitched band above the hem of the parka
        let z: Vec<(f64, f64)> = (0..=48).map(|i| (7.5 * i as f64, if i % 2 == 0 { -2.35 } else { -1.75 })).collect();
        trim.push(sub(curve(&inner.line(&z, 0.0), &[0.12]), 0.04));
    }
    // belt, the spyglass pushed through it on her left, the signal horn hanging on her right
    trim.push(add(outer.band(0.0, 360.0, 1.2, 0.12, cfg.pick(0.44, 0.54)), 0.12));
    trim.push(add(Sphere(outer.on(8.0, 1.2, 0.4).0, 0.68), 0.08));
    let (a, b) = (outer.on(50.0, 3.0, 0.75).0, outer.on(74.0, -2.5, 0.95).0);
    let d = (b - a).unit();
    for (t0, t1, r) in [(0.0, 0.4, 0.62), (0.36, 0.72, 0.76), (0.68, 1.0, 0.92)] {
        trim.push(add(Disc(mix(a, b, t0), mix(a, b, t1), r, 0.1), 0.03));
        trim.push(add(hoop(mix(a, b, t1) - d * 0.2, d, r, cfg.pick(0.2, 0.3)), 0.03));
    }
    trim.push(sub(Sphere(b + d * 0.35, 0.72), 0.04));
    let q = |deg: f64, z: f64, out: f64| outer.on(deg, z, out).0;
    let horn = [q(-84.0, 0.4, 0.75), q(-74.0, -1.2, 1.0), q(-54.0, -2.2, 1.2), q(-34.0, -1.7, 1.25)];
    trim.push(add(curve(&horn, &[cfg.pick(0.36, 0.5), 0.6, 0.85, 1.1]), 0.08));
    trim.push(sub(Sphere(horn[3] + (horn[3] - horn[2]).unit() * 1.0, 0.85), 0.05));
    let cord = cfg.pick(0.28, 0.42);
    trim.push(add(curve(&[horn[0], q(-78.0, 1.2, 0.4)], &[cord]), 0.05));
    trim.push(add(curve(&[horn[2], q(-56.0, -0.4, 0.75), q(-60.0, 1.2, 0.4)], &[cord]), 0.05));
    // neck and shoulders
    o.push(add(Cone(t.p(0.0, 0.3, 8.0), l.p(0.0, 0.4, -1.3), 1.55, 1.6), 0.4));
    o.push(add(t.cone([-2.5, 0.1, 7.0], [2.5, 0.1, 7.0], 1.45, 1.45), 0.5));
    o.push(add(inner, 0.2));
    o.push(add(outer, 0.05));
    o.extend(trim);
    o.extend(arms(cfg));
    o.push(add(mantle, 0.1));
    o.extend(top);
    o
}

/// Both arms wrapped round the spear, each mitten on the other sleeve.
fn arms(cfg: &Cfg) -> Vec<Op> {
    let t = trunk();
    let mut o = Vec::new();
    for (s, elbow, hand, seed) in [(-1.0, [-3.9, -2.1, 2.7], [1.9, -4.15, 3.3], 76), (1.0, [3.9, -2.1, 3.7], [-1.9, -4.05, 6.3], 77)] {
        let (sh, e, h) = (t.p(3.0 * s, 0.1, 6.9), t.p(elbow[0], elbow[1], elbow[2]), t.p(hand[0], hand[1], hand[2]));
        let d = (h - e).unit();
        let cuff = h - d * 1.5;
        o.push(add(union![0.4; Sphere(sh, 1.7), Cone(sh, e, 1.6, 1.42), Cone(e, cuff, 1.4, 1.12)], 0.12));
        for k in [0.2, 0.42] {
            o.push(sub(hoop(mix(e, cuff, k) + UP * 0.15, d, 1.5 - 0.2 * k, 0.18), 0.25));
        }
        let (p, x) = circle(cuff, basis(d, UP), 1.14, 1.14);
        o.extend(fur(cfg, &p, &x, 0.48, 0.7, d * -0.35, seed));
        // mitten: the fingers bend back over the arm it holds
        let (m, back) = (basis(d, UP), t.dir(-0.25 * s, 1.0, 0.0));
        o.push(add(union![0.5; Cone(cuff, h, 0.92, 0.95), Ellipsoid(h, v(1.15, 0.85, 1.25), m), Cone(h, h + d * 1.1 + back * 0.9, 0.95, 0.72)], 0.1));
        o.push(add(curve(&[h - d * 0.5 + UP * 0.6, h + d * 0.2 + UP * 1.35, h + d * 0.9 + UP * 1.5 + back * 0.4], &[0.6, 0.55, 0.52]), 0.1));
    }
    o
}

// ---------------------------------------------------------------- head, scarf and spear

fn head(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    let mut o = woman(cfg, &l, Eyes::Open(-0.05, 0.1), [(0.46, 0.08), (0.56, 0.16)], &[[-0.4, -2.1, -1.33], [0.4, -2.1, -1.33]]);
    // fringe with frost in it
    for (i, x) in linspace(-1.2, 1.2, cfg.choose(8, 5)).enumerate() {
        let r = cfg.pick(0.32, 0.5);
        let y = -(1.0 - (x / 2.0f64).powi(2)).sqrt();
        o.push(add(l.tube(&[[x * 0.9, 1.0 * y, 2.15], [x, 1.75 * y, 1.7], [x * 1.05, 2.12 * y, 0.98 + 0.16 * (i % 2) as f64]], &[r, r, r * 0.85]), 0.06));
    }
    // hood
    let bag = union![0.8; l.ell([0.0, 0.55, 0.35], [2.55, 2.45, 2.6]), l.sphere([0.0, 1.5, 2.0], 1.1), l.ell([0.0, 0.9, -1.8], [2.2, 1.9, 1.5])];
    let (lo, hi) = bag.bbox();
    o.push(add(Func(move |p: V3| smax(bag.at(p), (l.c + l.r * v(0.0, -0.95 * l.s, 0.0) - p).dot(l.r.0[1]), 0.3), lo, hi), 0.12));
    let m = l.r * M3([v(1.0, 0.0, 0.0), UP, v(0.0, -1.0, 0.0)]);
    let (p, x) = circle(l.p(0.0, -0.95, 0.05), m, 2.35 * l.s, 2.58 * l.s);
    o.extend(fur(cfg, &p, &x, 0.52, 0.9, l.dir(0.0, -1.0, 0.0) * 0.4, 78));
    // scarf: over the mouth, round the neck, and round again
    for (z, rx, ry, r, tilt) in [(-1.55, 1.75, 2.05, 0.68, 0.1), (-2.45, 2.0, 2.2, 0.8, -0.1), (-3.35, 2.25, 2.35, 0.82, 0.08)] {
        let line: Vec<V3> = circle(V3::splat(0.0), M3::ID, rx, ry).0.iter().map(|q| l.p(q[0], q[1] - 0.05, z + tilt * q[0])).collect();
        o.push(add(curve(&line, &[r]), 0.08));
    }
    o.extend(scarf_end(cfg));
    o
}

/// The end of the scarf, stiff as a board: frozen waves, fringe, icicles along the lower edge.
fn scarf_end(cfg: &Cfg) -> Vec<Op> {
    let f = flag();
    let th = cfg.pick(0.4, 0.55);
    let knit = cfg.pick(0.05, 0.0);
    let cloth = move |p: V3| {
        let q = f.r.inv(p - f.c);
        let wide = 0.95 + 0.06 * q[0];
        let d = v((q[0] - 0.5 * FLAG).abs() - 0.5 * FLAG, (q[1] - wave(q[0])).abs() - th, (q[2] - 0.1 * wave(q[0] + 1.0)).abs() - wide);
        let rib = knit * (q[2] * 9.0).cos();
        (smax(smax(d[0], d[1] + rib, 0.2), d[2], 0.25)) * 0.85
    };
    let c = f.p(0.5 * FLAG, 0.0, 0.0);
    let e = f.r.extent(v(0.5 * FLAG + 0.3, 1.1, 1.8));
    let mut o = vec![add(Func(cloth, c - e, c + e), 0.12)];
    for z in cfg.choose(vec![-1.05, -0.35, 0.35, 1.05], vec![-0.85, 0.85]) {
        let r = cfg.pick(0.32, 0.5);
        o.push(add(f.tube(&[[FLAG - 0.4, wave(FLAG), z], [FLAG + 0.5, wave(FLAG) + 0.15, z * 1.08], [FLAG + 1.15, wave(FLAG) + 0.05, z * 1.15]], &[r, r, r * 0.9]), 0.06));
    }
    for (x, len) in cfg.choose(vec![(2.2, 1.0), (3.2, 1.9), (4.1, 1.2), (5.1, 2.4), (6.0, 1.4), (6.9, 1.8)], vec![(2.6, 1.3), (4.3, 1.9), (6.2, 1.6)]) {
        let q = f.p(x, wave(x), -0.85);
        o.push(add(Cone(q, q - UP * (len + 0.2), cfg.pick(0.42, 0.55), cfg.pick(0.27, 0.5)), 0.12));
    }
    o.extend(bunting(cfg, &Local(f.p(4.9, wave(4.9), 1.25), rot(0.0, 0.0, 24.0), 1.0)));
    o
}

/// Snow bunting puffed up against the cold, its head drawn in. Origin at its feet, it faces -y.
fn bunting(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let mut o = vec![
        add(l.ell_r([0.0, 0.1, 0.8], [1.05, 1.2, 1.0], rot(-14.0, 0.0, 0.0)), 0.1),
        add(l.sphere([0.0, -0.55, 1.75], 0.75), 0.15),
        add(l.cone([0.0, -1.15, 1.75], [0.0, -1.65, 1.65], cfg.pick(0.3, 0.42), cfg.pick(0.2, 0.4)), 0.05),
        add(l.cone([0.0, 1.0, 0.75], [0.0, 2.1, 0.8], 0.5, cfg.pick(0.32, 0.5)), 0.12),
        add(l.cone([0.0, 0.0, 0.3], [0.0, 0.0, -0.3], 0.55, 0.45), 0.1),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.ell_r([s * 0.88, 0.35, 0.85], [0.34, 0.95, 0.55], rot(-10.0, 0.0, s * 10.0)), 0.05));
        if !cfg.fdm {
            o.push(add(l.sphere([s * 0.4, -1.1, 1.95], 0.17), 0.02));
        }
    }
    o
}

fn weapon(cfg: &Cfg) -> Vec<Op> {
    let d = (spear(1.0) - spear(0.0)).unit();
    let up = move |s: f64| spear(28.2) + d * s;
    let r = cfg.r_haft(0.48);
    let m = basis(d, v(0.0, -1.0, 0.0));
    let th = cfg.pick(0.4, 0.52);
    // leaf blade with a ridge
    let blade = Func(move |p: V3| {
        let q = m.inv(p - up(0.0));
        let t = (q[2] / 4.4).clamp(0.0, 1.0);
        let wide = 1.25 * (1.0 - t).powf(0.8) * (0.55 + 1.6 * t).min(1.0) + 0.1;
        smax((q[0].abs() + q[1].abs() * wide / th - wide) * 0.5, (q[2] - 4.4).max(-q[2]), 0.1)
    }, up(2.2) - V3::splat(3.0), up(2.2) + V3::splat(3.0));
    let mut o = vec![add(rod(spear(0.2), up(0.3), r), 0.05), add(blade, 0.08), add(Cone(up(-1.6), up(0.6), 0.66, 0.6), 0.05)];
    for s in cfg.choose(vec![-1.9, -1.4], vec![-1.7]) {
        o.push(add(hoop(up(s), d, 0.6, cfg.pick(0.24, 0.36)), 0.04));
    }
    // cord wound round the shaft for a second grip
    let line: Vec<V3> = linspace(0.0, 3.0, 28).map(|k: f64| {
        let (s, c) = (k * std::f64::consts::TAU).sin_cos();
        up(-5.2 + 1.05 * k) + (m.0[0] * s + m.0[1] * c) * 0.5
    }).collect();
    o.push(add(curve(&line, &[cfg.pick(0.32, 0.42)]), 0.06));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = vec![snow(cfg)];
    ops.extend(parapet(cfg));
    ops.extend(brazier(cfg));
    ops.extend(weapon(cfg));
    ops.extend(body(cfg));
    ops.extend(head(cfg));
    let crown = head_frame().p(0.0, 1.0, 3.1)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.115), DIAM)?, &[("crown", crown)])
}

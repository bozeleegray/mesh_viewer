//! Demilich, Tiny, on a 25 mm base: a halfling has prised one of the gem teeth out of the skull. It has risen howling
//! from its burst reliquary on a ragged whirl of grave dust and draws the soul out of the kneeling thief.
use crate::bases::{base_dims, heightfield, Style};
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::limbs::FlatCone;
use crate::kits::sculpt::{bump, disc, finish, ground, lerp, on, step, vine, Facets, Local};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Displace, Ellipsoid, Field, Op, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::{PI, TAU};
use std::sync::Arc;

const DIAM: f64 = 25.0;
const SEED: u64 = 1120;
/// How far the jaw is dropped (degrees).
const GAPE: f64 = 27.0;

/// Long crystal with six sides from its root to a blunt point, r wide.
fn crystal(root: V3, tip: V3, r: f64) -> Facets {
    let (l, m) = ((tip - root).len(), basis(tip - root, v(0.3, 1.0, 0.2)));
    let mut f = vec![(-m.0[2], 0.5 * l), (m.0[2], 0.47 * l)];
    for i in 0..6 {
        let (s, c) = (TAU * i as f64 / 6.0).sin_cos();
        let side = m.0[0] * c + m.0[1] * s;
        f.push((side, 0.88 * r));
        f.push(((side * 0.8 + m.0[2] * 0.6).unit(), 0.8 * r + 0.13 * l));
    }
    Facets((root + tip) / 2.0, f, 0.5 * l + r)
}

/// Cut stone for an eye: a small table and two rows of steep facets, so that it catches light from every side.
fn stone(c: V3, m: M3, r: f64, sides: usize) -> Facets {
    let mut f = vec![(m.0[2], 0.66 * r), (-m.0[2], 0.6 * r)];
    for i in 0..sides {
        for (turn, tilt, off) in [(0.0, 0.42f64, 0.86), (0.5, 0.95, 0.76), (0.0, 0.0, 0.95)] {
            let (s, c) = (TAU * (i as f64 + turn) / sides as f64).sin_cos();
            f.push(((m.0[0] * c + m.0[1] * s) * tilt.cos() + m.0[2] * tilt.sin(), off * r));
        }
    }
    Facets(c, f, 1.3 * r)
}

/// Place of a tooth on its arch: a is the angle from the middle (radians); returns the point and the way out.
fn arch(a: f64, wide: f64, deep: f64, y0: f64, z: f64) -> (V3, V3) {
    (v(wide * a.sin(), y0 - deep * a.cos(), z), v(a.sin() / wide, -a.cos() / deep, 0.0).unit())
}

/// The skull, facing -Y in its own frame; 1 unit = 1 mm, the cranium 9.6 wide. The missing tooth is its right canine.
fn skull(l: &Local, cfg: &Cfg) -> Vec<Op> {
    let fdm = cfg.fdm;
    let mut o = vec![
        add(l.ell([0.0, 1.1, 1.7], [4.55, 5.6, 4.35]), 0.0),
        add(l.ell([0.0, -2.1, 1.75], [3.75, 3.1, 3.2]), 1.4), // forehead
        add(l.ell([0.0, 4.9, 0.3], [3.0, 2.3, 2.6]), 1.4),    // back of the head
        add(l.ell([0.0, 1.6, -1.9], [3.0, 3.6, 1.5]), 1.0),   // skull base
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.ell([1.95 * s, 2.7, 2.5], [2.9, 3.2, 3.0]), 1.2)); // parietal boss
        o.push(add(l.ell([1.5 * s, -3.6, 2.5], [1.5, 1.2, 1.3]), 1.0)); // frontal boss
        o.push(sub(l.ell([5.5 * s, -1.7, 0.1], [1.7, 2.3, 2.1]), 0.9)); // temple
    }
    // face: upper jaw, cheekbones and the arches that stand off the temples
    o.push(add(l.ell([0.0, -3.5, -2.3], [2.2, 2.0, 2.3]), 0.7));
    o.push(add(l.ell([0.0, -3.7, -3.6], [2.25, 1.85, 0.85]), 0.5));
    for s in [-1.0, 1.0] {
        o.push(add(l.vine(&[[0.35 * s, -5.05, 0.25], [1.5 * s, -5.3, 0.95], [2.9 * s, -4.75, 1.4], [3.75 * s, -3.6, 0.75], [3.7 * s, -3.3, -0.6]], &[0.62, 0.8, 0.8, 0.66, 0.6]), 0.4));
        o.push(add(l.ell_r([2.75 * s, -4.05, -1.75], [1.25, 0.85, 0.72], rot(0.0, 0.0, 28.0 * s)), 0.5));
        o.push(add(l.vine(&[[3.1 * s, -3.9, -1.7], [4.0 * s, -2.7, -1.6], [4.4 * s, -1.0, -1.3], [3.7 * s, 0.9, -0.75], [2.9 * s, 2.2, -0.4]], &[0.66, 0.56, 0.54, 0.72, 0.8]), 0.35));
        o.push(sub(l.ell([2.75 * s, -3.4, -3.15], [1.0, 1.5, 0.75]), 0.45)); // hollow under the cheekbone
    }
    // orbits, slanting down to the nose
    for s in [-1.0, 1.0] {
        o.push(sub(l.ell_r([1.95 * s, -5.0, -0.25], [1.42, 1.9, 1.12], rot(0.0, -16.0 * s, 0.0)), 0.22));
    }
    // nose: the bone, then a pear-shaped opening with its septum
    o.push(add(l.cone([0.0, -4.9, 0.25], [0.0, -5.65, -0.95], 0.55, 0.42), 0.35));
    for s in [-1.0, 1.0] {
        o.push(sub(l.ell_r([0.5 * s, -5.6, -1.75], [0.46, 1.5, 0.85], rot(0.0, 22.0 * s, 0.0)), 0.12));
    }
    o.push(add(l.cone([0.0, -5.2, -2.55], [0.0, -5.5, -2.7], 0.24, 0.16), 0.2)); // spine under the nose
    // hollow mouth, then the roots and the upper teeth
    o.push(sub(l.ell([0.0, -2.9, -4.6], [1.45, 2.0, 1.0]), 0.3));
    let n = cfg.choose(8, 6);
    for i in 0..n {
        let k = i as f64 - (n as f64 - 1.0) / 2.0;
        let a = k * cfg.pick(0.36, 0.5);
        let (p, out) = arch(a, 2.05, 2.15, -3.25, -4.15);
        let w = cfg.pick(0.37, 0.5) * (1.0 - 0.03 * k.abs());
        let eye_tooth = k.abs() == cfg.pick(2.5, 1.5);
        let root = p + v(0.0, 0.15, 1.0) - out * 0.1;
        if eye_tooth && k < 0.0 {
            // the socket of the stolen tooth
            o.push(sub(Cone(l.at(p + UP * -0.2), l.at(p + UP * 0.75), 0.44 * l.s, 0.3 * l.s), 0.08));
        } else if eye_tooth {
            o.push(add(Cone(l.at(root), l.at(p + UP * 0.25), 0.4 * l.s, 0.5 * l.s), 0.2));
            o.push(add(crystal(l.at(p + UP * 0.5 + out * 0.08), l.at(p - UP * 1.5 + out * 0.2), cfg.pick(0.5, 0.58) * l.s), 0.0));
        } else {
            o.push(add(Cone(l.at(root), l.at(p + UP * 0.2), 0.26 * l.s, 0.34 * l.s), 0.16));
            let long = 0.72 - 0.05 * k.abs() + 0.08 * (3.7 * k).sin();
            let m = l.r * basis(UP, out);
            o.push(add(Cuboid(l.at(p - UP * (0.5 * long)), v(w, 0.36, long) * l.s, 0.2 * l.s, m), 0.05));
        }
    }
    // the lower jaw, hinged before the ears
    let hinge = v(0.0, 0.2, -1.8);
    let j = Local::new(l.at(hinge), l.r * rot(GAPE, 0.0, 0.0), 1.08 * l.s);
    for s in [-1.0, 1.0] {
        o.push(add(j.sphere([3.75 * s, 0.05, 0.0], 0.68), 0.2)); // condyle, seated under the root of the arch
        let plate = |a: [f64; 3], b: [f64; 3], ra: f64, rb: f64, side: V3| {
            FlatCone::new(j.at(V3(a)), j.at(V3(b)), ra * j.s, rb * j.s, 1.12 * j.s, side).rounded(0.4)
        };
        let (back, up) = (j.r.0[1], j.r.0[2]);
        o.push(add(plate([3.8 * s, -0.1, -0.1], [3.75 * s, -0.75, -2.9], 0.62, 1.05, back), 0.3)); // ramus
        o.push(add(plate([3.75 * s, -1.2, -2.0], [3.6 * s, -1.6, -1.2], 0.7, 0.5, back), 0.35)); // the hook before it
        let row = [[3.72 * s, -0.9, -2.95], [3.1 * s, -2.5, -3.1], [2.1 * s, -4.1, -3.12], [0.9 * s, -5.05, -3.1], [0.0, -5.3, -3.1]];
        for w in row.windows(2) {
            o.push(add(plate(w[0], w[1], 0.92, 0.92, up), 0.2));
        }
        o.push(add(j.ell([0.55 * s, -5.6, -3.75], [0.6, 0.45, 0.5]), 0.35)); // chin
    }
    for i in 0..n {
        let k = i as f64 - (n as f64 - 1.0) / 2.0;
        let (p, out) = arch(k * cfg.pick(0.35, 0.49), 1.85, 2.0, -3.1, -2.2);
        if k.abs() == cfg.pick(2.5, 1.5) {
            o.push(add(crystal(j.at(p - UP * 0.45), j.at(p + UP * 1.2 + out * 0.12), cfg.pick(0.45, 0.56) * l.s), 0.0));
        } else {
            let m = j.r * basis(UP, out);
            let long = 0.78 + 0.07 * (5.1 * k).sin();
            o.push(add(Cuboid(j.at(p + UP * (0.5 * long - 0.2)), v(cfg.pick(0.34, 0.48), 0.34, long) * l.s, 0.18 * l.s, m), 0.05));
        }
    }
    // gems for eyes, and the great one on the forehead in its beaded bezel
    for s in [-1.0, 1.0] {
        o.push(add(l.sphere([1.9 * s, -3.5, -0.25], 1.0), 0.0)); // what holds the gem
        let look = basis(l.dir(0.1 * s, -1.0, -0.05), l.r.0[2]);
        o.push(add(stone(l.p(1.92 * s, -4.6, -0.28), look, 1.08 * l.s, cfg.choose(7, 6)), 0.0));
    }
    let look = l.dir(0.0, -0.86, 0.5);
    let c = l.p(0.0, -4.75, 3.0);
    o.push(add(disc(c - look * 0.6, c + look * 0.42, 1.25, 1.12, 0.12), 0.1));
    let m = basis(look, UP);
    if !fdm {
        for i in 0..14 {
            let (s, co) = (TAU * i as f64 / 14.0).sin_cos();
            o.push(add(Sphere(c + look * 0.36 + (m.0[0] * co + m.0[1] * s) * 1.12, 0.24), 0.03));
        }
    }
    o.push(add(stone(c + look * 0.42, m, 0.95, 7), 0.0));
    o
}

/// Cracks, sutures, the broken-out shard and the sigils, cut where the bone is met from inside.
fn wear(l: &Local, bone: &Field, cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    let mid = l.p(0.0, 0.8, 1.2);
    // a point of the surface from turn (0 the front, 90 its left) and lift (90 the crown), in degrees
    let at = |turn: f64, lift: f64| {
        let (a, b) = (turn.to_radians(), lift.to_radians());
        on(bone, mid, l.dir(a.sin() * b.cos(), -a.cos() * b.cos(), b.sin()), 9.0 * l.s)
    };
    let groove = |o: &mut Vec<Op>, line: &[(f64, f64)], ra: f64, rb: f64| {
        let q: Vec<V3> = line.iter().filter_map(|&(a, b)| at(a, b)).map(|(p, n)| p + n * 0.03).collect();
        let last = (q.len() - 1) as f64;
        for (i, w) in q.windows(2).enumerate() {
            o.push(sub(Cone(w[0], w[1], lerp(ra, rb, i as f64 / last), lerp(ra, rb, (i + 1) as f64 / last)), 0.03));
        }
    };
    let deep = cfg.pick(0.24, 0.34);
    // sutures: over the crown from ear to ear, and back along the middle
    let zig = |i: usize| if i % 2 == 0 { 3.2 } else { -3.2 };
    if !cfg.fdm {
        let coronal: Vec<(f64, f64)> = (0..29).map(|i| {
            let t = PI * i as f64 / 28.0;
            let d = v(t.cos(), -0.12 + 0.055 * zig(i) / 3.2, 0.12 + t.sin()).unit();
            (d[0].atan2(-d[1]).to_degrees(), d[2].asin().to_degrees())
        }).collect();
        groove(&mut o, &coronal, 0.13, 0.13);
        let sagittal: Vec<(f64, f64)> = (0..19).map(|i| {
            let t = 0.12 + 1.0 * i as f64 / 18.0;
            let d = v(0.05 * zig(i) / 3.2, t.sin(), t.cos());
            (d[0].atan2(-d[1]).to_degrees(), d[2].asin().to_degrees())
        }).collect();
        groove(&mut o, &sagittal, 0.13, 0.13);
        for s in [-1.0, 1.0] {
            let lambdoid: Vec<(f64, f64)> = (0..14).map(|i| {
                let u = i as f64 / 13.0;
                let d = v(s * 0.95 * u, 0.9 - 0.4 * u, 0.44 - 0.62 * u + 0.05 * zig(i) / 3.2).unit();
                (d[0].atan2(-d[1]).to_degrees(), d[2].asin().to_degrees())
            }).collect();
            groove(&mut o, &lambdoid, 0.13, 0.13);
        }
    }
    // cracks that run out from the broken place on its left temple
    groove(&mut o, &[(98.0, 34.0), (80.0, 41.0), (69.0, 36.0), (52.0, 47.0), (42.0, 43.0), (30.0, 52.0)], deep, 0.12);
    groove(&mut o, &[(69.0, 36.0), (60.0, 28.0), (57.0, 18.0)], 0.2, 0.12);
    groove(&mut o, &[(125.0, 45.0), (140.0, 58.0), (160.0, 54.0), (185.0, 64.0), (215.0, 52.0)], deep, 0.12);
    groove(&mut o, &[(128.0, 22.0), (141.0, 14.0), (150.0, 18.0), (166.0, 5.0), (178.0, 9.0)], deep, 0.12);
    groove(&mut o, &[(-28.0, 62.0), (-52.0, 50.0), (-60.0, 38.0), (-85.0, 34.0), (-98.0, 20.0)], 0.12, deep);
    groove(&mut o, &[(-60.0, 38.0), (-66.0, 24.0), (-60.0, 14.0)], 0.2, 0.12);
    // the hole: an angular shard is gone, the brain pan dark behind it
    if let Some((p, n)) = at(113.0, 34.0) {
        let m = basis(n, l.r.0[2]);
        let mut f = vec![(m.0[2], 3.0), (-m.0[2], 1.9)];
        for (a, d) in [(10.0, 1.35), (78.0, 0.95), (140.0, 1.5), (205.0, 1.0), (262.0, 1.3), (320.0, 1.1)] {
            let (s, c) = f64::to_radians(a).sin_cos();
            f.push(((m.0[0] * c + m.0[1] * s - n * 0.12).unit(), d));
        }
        o.push(sub(Facets(p, f, 3.0), 0.04));
        o.push(sub(Ellipsoid(p - n * 2.3, v(2.1, 1.9, 1.3), m), 0.1));
    }
    // sigils round the brow gem
    for (i, &(a, b)) in [(-31.0, 22.0), (-27.0, 39.0), (-13.0, 57.0), (13.0, 57.0), (27.0, 39.0), (31.0, 22.0)].iter().enumerate() {
        if cfg.fdm && i % 5 != 0 {
            continue;
        }
        let Some((p, n)) = at(a, b) else { continue };
        let m = basis(n, l.r.0[2]);
        let q = |x: f64, y: f64| p + (m.0[0] * x + m.0[1] * y) * 0.62 + n * 0.02;
        let strokes: &[[f64; 4]] = [
            &[[0.0, -1.0, 0.0, 1.0], [0.0, 0.9, 0.7, 0.2], [0.0, 0.0, 0.7, -0.6]],
            &[[-0.6, -0.8, 0.0, 0.9], [0.0, 0.9, 0.6, -0.8], [-0.3, -0.1, 0.3, -0.1]] as &[[f64; 4]],
            &[[-0.5, 0.9, 0.5, 0.2], [0.5, 0.2, -0.5, -0.3], [-0.5, -0.3, 0.5, -0.9]],
        ][i % 3];
        for s in strokes {
            let r = cfg.pick(0.14, 0.26);
            o.push(sub(Cone(q(s[0], s[1]), q(s[2], s[3]), r, r), 0.02));
        }
    }
    o
}

/// The whirl of grave dust: billows that climb round a leaning axis from a to b, larger toward the top.
fn whirl(foot: V3, top: V3, cfg: &Cfg) -> Vec<Op> {
    let mut rng = Rng::new(SEED + 3);
    let nz = Arc::new(Noise3::new(0.9, SEED + 4));
    let rise = top - foot;
    let axis = |t: f64| foot + rise * t + v((5.0 * t).sin(), (5.0 * t).cos() - 1.0, 0.0) * 0.5;
    let core: Vec<V3> = linspace(0.0, 1.0, 9).map(axis).collect();
    let mut o = vec![add(Tube::new(&core, &[2.0, 1.6, 1.4, 1.35, 1.5, 1.8, 2.1, 2.4, 2.6], false), 0.0)];
    let n = cfg.choose(74, 44);
    for i in 0..n {
        let t = (i as f64 + 0.5) / n as f64;
        let a = 2.4 * i as f64 + rng.uniform(-0.4, 0.4); // golden angle: no two rows alike
        let wide = 1.35 + 0.95 * (1.0 - t).powi(3) + 1.75 * step(0.3, 1.0, t);
        let r = (0.62 + 0.5 * t) * rng.uniform(0.7, 1.45) * cfg.pick(1.0, 1.2);
        let c = axis(t) + v(a.cos(), a.sin(), 0.0) * wide * rng.uniform(0.85, 1.08);
        // each billow leans into the turn and is drawn upward behind
        let m = basis(v(-a.sin(), a.cos(), 0.55), v(a.cos(), a.sin(), 0.0));
        let nz = Arc::clone(&nz);
        o.push(add(Displace(Ellipsoid(c, v(0.9, 0.85, 1.25) * r, m), move |p: V3| 0.1 * nz.at(p), 0.1), 0.1));
    }
    o
}

/// A streamer that leaves the whirl: billows that shrink along it to a curled tip.
fn band(pts: &[V3], wide: f64, cfg: &Cfg) -> Vec<Op> {
    let q = crate::kits::sculpt::spline(pts, 8);
    let n = q.len() - 1;
    let r = |i: usize| cfg.r_haft(wide * (1.0 - i as f64 / n as f64).powf(1.1));
    let core: Vec<f64> = (0..=n).map(|i| cfg.r_haft(0.7 * r(i))).collect();
    let mut o = vec![add(Tube::new(&q, &core, true), 0.3)];
    let (mut i, mut k) = (0, 0.0f64);
    while i + 3 < n {
        let d = (q[i + 1] - q[i]).unit();
        let side = UP.perp(d) * (0.35 * (2.1 * k).cos() + 0.25) + d.cross(UP) * (0.4 * (2.1 * k).sin());
        o.push(add(Ellipsoid(q[i] + side * r(i), v(0.95, 0.9, 1.3) * r(i), basis(d + UP * 0.35, UP)), 0.08));
        i += ((1.25 * r(i) / (q[i + 1] - q[i]).len()) as usize).max(1);
        k += 1.0;
    }
    o
}

/// The reliquary: a stone chest with a moulded foot and rim, its front corner burst, heaped with dust.
fn reliquary(l: &Local, cfg: &Cfg) -> Vec<Op> {
    let (hx, hy, top) = (3.7, 2.75, 3.3);
    let wall = cfg.pick(1.0, 1.35);
    let mut o = vec![
        add(l.cuboid([0.0, 0.0, 0.2], [hx + 0.55, hy + 0.55, 0.5], 0.12), 0.0),
        add(l.cuboid([0.0, 0.0, 0.8], [hx + 0.25, hy + 0.25, 0.35], 0.15), 0.05),
        add(l.cuboid([0.0, 0.0, 1.7], [hx, hy, 1.6], 0.08), 0.0),
        add(l.cuboid([0.0, 0.0, top - 0.25], [hx + 0.35, hy + 0.35, 0.36], 0.12), 0.05),
    ];
    // arched niches with a bone in each, on the two long sides and the ends
    for (turn, half, reach) in [(0.0, hy, [-2.3, 0.0, 2.3].as_slice()), (180.0, hy, &[-2.3, 0.0, 2.3]), (90.0, hx, &[-1.25, 1.25]), (-90.0, hx, &[-1.25, 1.25])] {
        let s = Local::new(l.c, l.r * rot(0.0, 0.0, turn), l.s);
        for &x in reach {
            o.push(sub(s.cuboid([x, -half, 1.75], [0.78, 0.3, 0.6], 0.1), 0.03));
            o.push(sub(s.ell([x, -half, 2.3], [0.78, 0.3, 0.42]), 0.03));
            if !cfg.fdm {
                o.push(add(s.sphere([x, -half + 0.12, 2.12], 0.4), 0.03)); // a small skull over crossed bones
                o.push(add(s.sphere([x, -half + 0.05, 1.84], 0.26), 0.05));
                for e in [-1.0, 1.0] {
                    o.push(sub(s.sphere([x + 0.16 * e, -half - 0.26, 2.12], 0.12), 0.02));
                    o.push(add(s.cone([x - 0.5 * e, -half + 0.16, 1.3], [x + 0.5 * e, -half + 0.16, 1.66], 0.2, 0.2), 0.03));
                }
            }
        }
    }
    o.push(sub(l.cuboid([0.0, 0.0, 3.2], [hx - wall, hy - wall, 1.3], 0.2), 0.05));
    // the burst corner: broken along flat, tilted planes
    let c = l.p(hx, -hy, top);
    let f = [(v(-0.62, 0.62, -0.48), 1.45), (v(-0.9, 0.1, -0.42), 1.75), (v(-0.1, 0.85, -0.5), 1.6), (v(-0.4, 0.3, -0.87), 1.75)];
    o.push(sub(Facets(c, f.iter().map(|&(n, d)| ((l.r * n).unit(), d)).collect(), 4.0), 0.03));
    // dust, heaped and pouring out through the gap
    let nz = Arc::new(Noise3::new(1.3, SEED + 5));
    let dust = move |p: V3| 0.32 * nz.at(p);
    let d2 = dust.clone();
    o.push(add(Displace(l.ell([-0.2, 0.2, 2.2], [3.1, 2.2, 1.5]), dust, 0.32), 0.15));
    o.push(add(Displace(l.ell_r([3.5, -2.9, 0.4], [2.9, 1.7, 1.25], rot(0.0, 18.0, -40.0)), d2, 0.32), 0.25));
    o
}

/// Fingers from the palm c along f, bent toward the palm side n; `spread` apart, `curl` at the joints.
fn hand(o: &mut Vec<Op>, c: V3, f: V3, n: V3, s: f64, curl: f64, spread: f64, cfg: &Cfg) {
    let (f, n) = (f.unit(), n.perp(f.unit()));
    let side = f.cross(n);
    let r = cfg.pick(0.31, 0.5);
    o.push(add(Ellipsoid(c, v(0.6, 0.36, 0.62) * s, M3([side, n, f])), 0.15));
    for i in 0..cfg.choose(4, 3) {
        let x = i as f64 / cfg.pick(3.0, 2.0) * 2.0 - 1.0;
        let d = (f + side * (x * spread)).unit();
        let a = c + side * (x * 0.42 * s) + f * (0.4 * s);
        let b = a + (d + n * (0.4 * curl)).unit() * (0.55 * s);
        let e = b + (d + n * (1.6 * curl)).unit() * (0.5 * s);
        o.push(add(Tube::new(&[a, b, e], &[r, r, r], true), 0.06));
    }
    let a = c - side * (0.45 * s);
    o.push(add(Tube::new(&[a, a - side * (0.35 * s) + f * (0.3 * s) + n * (0.15 * s), a - side * (0.4 * s) + f * (0.75 * s) + n * (0.4 * s)], &[1.05 * r, r, r], true), 0.08));
}

/// The halfling: on their knees, thrown back, the tooth still in the raised right hand. Returns the open mouth.
fn robber(o: &mut Vec<Op>, l: &Local, cfg: &Cfg) -> V3 {
    let rf = |r: f64| cfg.r_feature(r);
    for s in [-1.0, 1.0] {
        // bare feet behind, shins on the floor, thighs apart
        o.push(add(l.vine(&[[1.0 * s, -1.75, 0.62], [1.1 * s, 0.0, 0.62], [1.05 * s, 1.5, 0.6]], &[0.66, 0.68, 0.46]), 0.15));
        o.push(add(l.ell_r([1.1 * s, 2.35, 0.75], [0.58, 0.95, 0.48], rot(-22.0, 0.0, 0.0)), 0.25));
        for i in 0..cfg.choose(4, 0) {
            let x = i as f64 / 3.0 - 0.5;
            o.push(add(l.sphere([1.1 * s + 0.85 * x, 3.05 - 0.4 * x * x, 0.42], 0.24 + 0.05 * s * x), 0.05));
        }
        o.push(add(l.vine(&[[0.6 * s, 0.5, 2.0], [0.95 * s, -0.7, 1.65], [1.05 * s, -1.75, 0.95]], &[0.95, 0.9, 0.72]), 0.2));
        o.push(add(l.ell([1.05 * s, -2.05, 0.95], [0.6, 0.35, 0.55]), 0.12)); // patched knee
    }
    // breeches, shirt and waistcoat
    o.push(add(l.ell([0.0, 0.55, 2.2], [1.45, 1.15, 1.0]), 0.3));
    o.push(add(l.ell([0.0, 0.3, 3.4], [1.35, 1.12, 1.3]), 0.3));
    o.push(add(l.ell([0.0, 0.75, 4.75], [1.5, 1.05, 1.15]), 0.4));
    for s in [-1.0, 1.0] {
        o.push(add(l.vine(&[[0.95 * s, 0.15, 5.4], [0.75 * s, -0.32, 4.6], [0.72 * s, -0.75, 3.5], [0.98 * s, -0.55, 2.5]], &[rf(0.3), rf(0.3), rf(0.32), rf(0.3)]), 0.12)); // edges of the waistcoat
        o.push(sub(l.vine(&[[0.3 * s, -0.42, 4.5], [0.22 * s, -0.85, 3.6], [0.42 * s, -0.8, 2.9]], &[0.09, 0.12, 0.1]), 0.05)); // folds of the shirt
    }
    let b = l.r * rot(8.0, 0.0, 0.0);
    let belt = |a: f64| l.p(1.5 * a.sin(), 0.42 - 1.24 * a.cos(), 2.55 + 0.12 * a.cos());
    let ring: Vec<V3> = linspace(0.0, TAU, 25).map(belt).collect();
    o.push(add(Tube::new(&ring, &[rf(0.3); 25], false), 0.06));
    o.push(add(Cuboid(l.p(0.0, -0.98, 2.67), v(0.42, 0.2, 0.36), 0.08, b), 0.03));
    // pack with a rolled blanket, and the empty sack at the hip
    o.push(add(l.cuboid_r([0.0, 2.15, 4.3], [1.15, 0.75, 1.25], 0.35, rot(-10.0, 0.0, 0.0)), 0.08));
    o.push(add(l.cuboid_r([0.0, 2.55, 4.75], [1.2, 0.55, 0.7], 0.25, rot(-10.0, 0.0, 0.0)), 0.03)); // flap
    o.push(add(l.cuboid_r([0.0, 3.05, 4.15], [0.26, 0.22, 0.4], 0.08, rot(-10.0, 0.0, 0.0)), 0.03));
    let roll = l.disc([-1.6, 2.2, 5.85], [1.6, 2.2, 5.85], 0.58, 0.58, 0.15);
    o.push(add(roll, 0.05));
    for x in [-0.8, 0.8] {
        o.push(add(Ring(l.p(x, 2.2, 5.85), l.r.0[0], 0.55, rf(0.18)), 0.03));
    }
    // arms: sleeves rolled up at the elbow
    let mut arm = |s: f64, el: [f64; 3], wr: [f64; 3]| {
        o.push(add(l.vine(&[[1.15 * s, 0.75, 5.2], [1.6 * s, 0.75, 5.0], el], &[0.72, 0.76, 0.66]), 0.25));
        let (e, w) = (l.at(V3(el)), l.at(V3(wr)));
        let d = (w - e).unit();
        o.push(add(Cone(e, w, 0.5, cfg.r_haft(0.4)), 0.12));
        o.push(add(Ring(e + d * 0.55, d, 0.42, rf(0.24)), 0.06));
        (w, d)
    };
    let (w, d) = arm(-1.0, [-2.75, 0.35, 4.3], [-3.0, -1.0, 5.75]);
    let (w2, d2) = arm(1.0, [2.8, 1.3, 4.9], [3.6, 0.2, 6.2]);
    // the stolen tooth stands up out of the closed fist
    let c = w + d * 0.45;
    let up = (UP * 1.0 + l.dir(-0.35, -0.2, 0.0) * 0.4).unit();
    o.push(add(crystal(c - up * 0.9, c + up * 2.5, cfg.pick(0.62, 0.7)), 0.0));
    let m = basis(up, d);
    o.push(add(Ellipsoid(c + d * 0.05 - m.0[0] * 0.1, v(0.72, 0.68, 0.7), m), 0.05));
    for i in 0..cfg.choose(4, 3) {
        let z = (i as f64 / cfg.pick(3.0, 2.0) - 0.5) * 1.05;
        let q = |a: f64| c + up * z + (m.0[0] * a.cos() + m.0[1] * a.sin()) * 0.72;
        o.push(add(Tube::new(&[q(-0.4), q(0.5), q(1.4), q(2.3), q(3.1)], &[cfg.pick(0.27, 0.42); 5], false), 0.03));
    }
    hand(o, w2 + d2 * 0.4, d2, l.dir(0.2, -1.0, 0.1), 1.0, 0.35, 0.55, cfg);

    // head flung back: wide eyes, brows up, the mouth torn open
    o.push(add(l.vine(&[[0.0, 0.85, 5.5], [0.0, 1.05, 6.5]], &[0.68, 0.62]), 0.25));
    let k = Local::new(l.p(0.0, 1.0, 7.35), l.r * rot(-34.0, 0.0, -8.0), 0.92);
    o.push(add(k.ell([0.0, 0.15, 0.25], [1.4, 1.5, 1.4]), 0.15));
    o.push(add(k.ell([0.0, -0.45, -0.75], [1.05, 1.0, 1.15]), 0.35));
    for s in [-1.0, 1.0] {
        o.push(add(k.ell([0.72 * s, -0.95, -0.35], [0.5, 0.4, 0.4]), 0.2)); // cheek
        o.push(add(k.sphere([0.52 * s, -1.08, 0.28], 0.34), 0.04));
        if !cfg.fdm {
            o.push(sub(k.sphere([0.5 * s, -1.53, 0.3], 0.13), 0.02));
        }
        o.push(add(k.vine(&[[0.22 * s, -1.12, 0.66], [0.55 * s, -1.05, 0.84], [0.95 * s, -0.8, 0.66]], &[rf(0.2), rf(0.2), rf(0.18)]), 0.14));
        o.push(add(FlatCone::new(k.p(1.2 * s, 0.05, -0.05), k.p(1.85 * s, 0.4, 0.5), 0.5 * k.s, rf(0.2), cfg.pick(0.5, 0.75), k.r.0[2]), 0.12));
    }
    o.push(add(k.ell([0.0, -1.45, -0.1], [0.27, 0.4, 0.3]), 0.12)); // nose
    o.push(sub(k.ell([0.0, -1.35, -1.05], [0.5, 0.75, 0.62]), 0.08));
    // a mop of curls
    let mut rng = Rng::new(SEED + 8);
    for i in 0..46 {
        let z = 1.0 - 1.55 * (i as f64 + 0.5) / 46.0;
        let a = 2.4 * i as f64;
        let d = v((1.0 - z * z).sqrt() * a.cos(), (1.0 - z * z).sqrt() * a.sin(), z);
        if d[1] < -0.35 && d[2] < 0.72 || d[0].abs() > 0.75 && d[1] < 0.35 && d[2] < 0.45 {
            continue;
        }
        let q = v(0.0, 0.2, 0.3) + d * 1.42;
        let r = rng.uniform(0.36, 0.5);
        o.push(add(k.sphere([q[0], q[1], q[2]], r), 0.05));
    }
    k.p(0.0, -1.0, -1.05)
}

/// The soul: drawn out of the thief's mouth, it looks and reaches back while the jaws take in the back of its head.
fn soul(o: &mut Vec<Op>, from: V3, to: V3, cfg: &Cfg) {
    let d = to - from;
    let (ax, sag) = (d.unit(), UP * 0.9 + v(-0.2, -0.5, 0.0));
    let at = |t: f64| from + d * t + sag * (4.0 * t * (1.0 - t));
    let line: Vec<V3> = linspace(-0.02, 1.0, 15).map(at).collect();
    let r: Vec<f64> = linspace(0.0, 1.0, 15).map(|t| cfg.r_haft(0.4 + 0.62 * bump(t - 0.42, 0.42) + 0.5 * step(0.6, 1.0, t))).collect();
    o.push(add(Tube::new(&line, &r, true), 0.12));
    // streaks that wind along it
    let m = basis(ax, UP);
    for (i, a0) in [0.3, 1.8, 3.4, 5.0].into_iter().enumerate() {
        let t0 = [0.02, 0.1, 0.05, 0.12][i];
        let q: Vec<V3> = linspace(t0, 1.02, 13).map(|t| {
            let a = a0 + 3.6 * t;
            at(t) + (m.0[0] * a.cos() + m.0[1] * a.sin()) * (0.3 + 0.55 * bump(t - 0.42, 0.42) + 0.75 * step(0.55, 0.95, t))
        }).collect();
        o.push(add(Tube::new(&q, &[cfg.pick(0.34, 0.5); 13], true), 0.12));
    }
    // head: turned to the viewer and down toward the body it leaves
    let look = v(-0.3, -1.0, -0.3);
    let b = basis(UP, -look); // y: backward, z: up
    let k = Local::new(at(0.66) + UP * 0.45 + v(-0.1, -0.75, 0.0), M3([b.0[0], b.0[1], b.0[2]]), 1.0);
    o.push(add(k.ell([0.0, 0.1, 0.2], [1.02, 1.1, 1.05]), 0.3));
    o.push(add(k.ell([0.0, -0.3, -0.75], [0.72, 0.72, 0.85]), 0.3));
    for s in [-1.0, 1.0] {
        o.push(sub(k.ell_r([0.42 * s, -1.0, 0.18], [0.27, 0.45, 0.36], rot(0.0, 18.0 * s, 0.0)), 0.06));
    }
    o.push(sub(k.ell([0.0, -1.0, -0.8], [0.32, 0.55, 0.52]), 0.06));
    // hair streams ahead of it into the jaws
    for (x, z) in [(-0.6, 0.7), (0.0, 1.05), (0.6, 0.75)] {
        let q = k.p(x, 0.1, z);
        o.push(add(vine(&[q, lerp3(q, to, 0.4) + UP * 0.55, lerp3(q, to, 0.75) + UP * 0.35, to + UP * 0.2], &[0.42, 0.4, 0.36, 0.4]), 0.1));
    }
    // arms stretched back toward the body
    for s in [-1.0, 1.0] {
        let root = at(0.5) + k.r.0[0] * (0.55 * s) - UP * 0.1;
        let hand_at = from + v(2.5, -1.5, 0.3) * (0.5 - 0.5 * s) + v(-1.0, 0.8, 2.6) * (0.5 + 0.5 * s);
        let el = lerp3(root, hand_at, 0.5) + k.r.0[0] * (0.8 * s) + v(0.0, -0.4, -0.2);
        let w = lerp3(root, hand_at, 0.92);
        o.push(add(vine(&[root, el, w], &[0.5, 0.42, cfg.r_haft(0.36)]), 0.15));
        hand(o, w, w - el, v(0.0, 0.3, -1.0), 0.8, 0.3, 0.6, cfg);
    }
}

fn lerp3(a: V3, b: V3, t: f64) -> V3 {
    a.lerp(b, t)
}

/// What the thief brought and what they were after: crowbar, coins, the broken lid, candles, a bowl.
fn props(o: &mut Vec<Op>, h: f64, chest: &Local, cfg: &Cfg) {
    // the lid: half of it leans on the end of the chest, half lies in two pieces in front
    let mut slab = |c: V3, m: M3, half: V3, broken: V3| {
        o.push(add(Cuboid(c, half, 0.12, m), 0.03));
        o.push(add(Cuboid(c + m.0[2] * 0.3, v(half[0] - 0.5, half[1] - 0.5, half[2]), 0.1, m), 0.03));
        let q = c + m.0[0] * (half[0] * broken[2]);
        o.push(sub(Facets(q, vec![((m.0[0] * -broken[2] + m.0[1] * 0.45).unit(), 0.3), ((m.0[0] * -broken[2] - m.0[1] * 0.75).unit(), 0.55)], 0.1 + half[1] * 1.25), 0.02));
    };
    slab(chest.p(-5.0, -0.1, 1.75), chest.r * rot(0.0, -62.0, 0.0), v(2.3, 2.6, 0.42), v(0.0, 0.0, 1.0));
    slab(v(4.9, -6.3, h + 0.75), rot(4.0, -5.0, 28.0), v(1.9, 1.5, 0.42), v(0.0, 0.0, -1.0));
    // crowbar
    let q = |x: f64, y: f64, z: f64| v(-0.4, -9.0, h + 0.55) + rot(0.0, 0.0, 12.0) * v(x, y, z);
    let r = cfg.r_haft(0.42);
    o.push(add(vine(&[q(-2.4, 0.0, 0.1), q(0.0, 0.0, 0.0), q(2.2, 0.0, 0.0), q(3.0, 0.25, 0.1), q(3.2, 0.95, 0.15), q(2.7, 1.45, 0.2)], &[r, r, r, r, r, 0.9 * r]), 0.06));
    o.push(add(Cuboid(q(-2.7, 0.0, 0.2), v(0.75, 0.55, cfg.pick(0.38, 0.52)), 0.1, rot(0.0, 14.0, 12.0)), 0.1));
    // coins
    for (i, &(x, y)) in [(7.6, -3.2), (8.5, -2.5), (8.3, -3.7), (2.1, -6.3), (2.8, -7.0), (-9.6, -1.2), (-8.9, -0.3), (1.2, -5.6)].iter().enumerate() {
        let n = v(0.16 * (3.0 * i as f64).sin(), 0.16 * (5.0 * i as f64).cos(), 1.0).unit();
        let c = v(x, y, h + 0.35);
        o.push(add(disc(c, c + n * 0.48, 0.72, 0.72, 0.08), 0.02));
        if !cfg.fdm {
            o.push(sub(Ring(c + n * 0.5, n, 0.48, 0.07), 0.02));
        }
    }
    // candles, burnt down unevenly, wax round the foot
    for (x, y, z, r) in [(8.6, 3.6, 3.6, 0.78), (9.5, 1.9, 2.2, 0.72), (7.9, 5.6, 1.7, 0.8), (-7.6, 5.6, 2.9, 0.8), (-8.7, 4.0, 1.6, 0.75)] {
        let c = v(x, y, h);
        o.push(add(disc(c, c + UP * z, 1.05 * r, r, 0.15), 0.2));
        o.push(add(Ellipsoid(c + UP * 0.2, v(1.7 * r, 1.5 * r, 0.45), M3::ID), 0.25));
        if !cfg.fdm {
            o.push(sub(Sphere(c + UP * (z + 0.3), 0.45), 0.05));
        }
        o.push(add(Cone(c + UP * (z - 0.4), c + UP * (z + 0.75) + v(0.12, 0.0, 0.0), cfg.pick(0.36, 0.55), cfg.pick(0.32, 0.52)), 0.05));
        for a in [0.4, 2.3, 4.2] {
            let d = v(f64::cos(a + x), f64::sin(a + x), 0.0) * r;
            let low = z * (0.3 + 0.13 * a);
            o.push(add(Cone(c + d + UP * (z - 0.25), c + d * 1.05 + UP * (z - low), cfg.pick(0.24, 0.45), cfg.pick(0.32, 0.5)), 0.1));
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, r_top) = base_dims(DIAM);
    let chest = Local::new(v(2.3, 3.6, h + 0.2), rot(0.0, 0.0, -14.0), 1.0);
    let head = Local::new(v(2.0, 0.6, h + 17.6), rot(3.0, 6.0, -24.0), 1.0);

    let mut o = skull(&head, cfg);
    let rough = Field::from_ops(&o, 0.2, 0.8);
    o.extend(wear(&head, &rough, cfg));
    // before the whirl and the thief: the cuts that break the corner and the lid reach up into the air
    o.extend(reliquary(&chest, cfg));
    props(&mut o, h, &chest, cfg);

    // the whirl comes up out of the chest and spreads under the back of the skull
    let (foot, top) = (chest.p(-0.2, 0.3, 1.8), head.p(0.0, 2.3, -2.4));
    o.extend(whirl(foot, top, cfg));
    let axis = |t: f64| foot + (top - foot) * t;
    for (t0, a0, turn, out, rise, wide) in [(0.16, 330.0, 95.0, 3.8, 3.0, 1.15), (0.34, 60.0, 60.0, 2.9, 5.0, 1.25)] {
        let pts: Vec<V3> = linspace(0.0, 1.0, 7).map(|u| {
            let a = f64::to_radians(a0 + turn * u);
            axis(t0) + v(a.cos(), a.sin(), 0.0) * (1.0 + out * u) + UP * (rise * u * u)
        }).collect();
        o.extend(band(&pts, wide, cfg));
    }
    // bones of the body it once had, carried round in the dust
    for (t, a, tilt) in [(0.3, 150.0, 0.5), (0.52, 300.0, -0.7), (0.62, 60.0, 0.6)] {
        let (s, c) = f64::to_radians(a).sin_cos();
        let q = axis(t) + v(c, s, 0.0) * 2.0;
        let d = v(-s + 0.7 * c, c + 0.7 * s, tilt).unit();
        crate::kits::figure::bone(cfg, &mut o, q - d * 1.0, q + d * 1.9, cfg.r_haft(0.36));
    }
    let mouth = robber(&mut o, &Local::new(v(-5.5, -5.3, h + 0.3), rot(0.0, 0.0, 58.0), 1.0), cfg);
    soul(&mut o, mouth, head.p(0.0, -3.4, -5.0), cfg);

    let hf = heightfield(Style::Flagstone, SEED);
    o.push(ground(h, r_top, 1.0, move |x, y| hf(x, y)));
    let solid = finish(cfg, DIAM, 0.098, cfg.pick(0.015, 0.06), &o)?;
    let crown = on(&rough, head.c, UP, 9.0).map_or(0.0, |(p, _)| p[2] - h);
    figure(solid, &[("height", crown)])
}

//! Mimi (#174), Medium, 25 mm base: one of the fairy-like beings of Arnhem Land in northern Australia, so thin and long that a strong wind
//! could break it, which is why it lives in the crevices of the rocks. The Mimi made the first rock paintings and taught people to paint, to hunt and
//! to cook kangaroo. This one holds on to the rock with one hand and paints a kangaroo with the other.
use crate::geom::{linspace, rot, v, M3, V3};
use crate::kits::folk::{at, boulder, curve, Local};
use crate::kits::legends::{blades, floor, soil};
use crate::kits::sculpt;
use crate::noise::Noise3;
use crate::sdf::{add, smax, sub, Cone, Ellipsoid, Func, Op, Prim, Sphere};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
/// The painted face of the rock.
const FACE: f64 = 4.0;

/// Point on the painted face, `out` mm in front of it.
fn wall(x: f64, z: f64, out: f64) -> V3 {
    at(x, FACE - out, z)
}

fn rock(cfg: &Cfg) -> Vec<Op> {
    let (big, fine) = (Noise3::new(3.4, 1801), Noise3::new(0.7, 1802));
    let f = cfg.pick(0.06, 0.03);
    let core = Ellipsoid(at(0.0, 7.6, 11.0), v(11.0, 5.6, 23.0), M3::ID);
    let stone = move |p: V3| {
        let z = p[2] - 3.2;
        // smooth where it is painted, layered at the sides
        let rough = ((p[0].abs() - 7.0) / 2.0).clamp(0.0, 1.0).max((z - 27.0) / 3.0).clamp(0.0, 1.0);
        let layer = 0.35 * (1.9 * z + 1.2 * big.at(v(p[0], p[1], 0.0))).sin() * rough;
        let a = core.at(p) + 0.6 * big.at(p) + layer;
        let front = FACE - p[1] - 0.25 * rough * big.at(p) - 0.9 * ((z - 27.0) / 4.0).clamp(0.0, 1.0);
        0.8 * smax(a, front, 0.5) + f * fine.at(p)
    };
    let mut o = vec![floor(DIAM, soil(cfg, 1803)), add(Func(stone, at(-12.0, 1.6, -0.8), at(12.0, 13.0, 35.0)), 0.3)];
    // the crevice it lives in
    o.push(sub(curve(&[at(-8.4, 3.6, 33.0), at(-7.6, 4.6, 24.0), at(-8.4, 4.4, 14.0), at(-7.4, 3.8, 3.0)], &[0.5, 1.2, 1.4, 0.5]), 0.4));
    for (x, y, r, s) in [(9.0, -1.4, 1.7, 3), (-9.6, -2.4, 1.3, 4), (7.4, -6.8, 1.0, 5)] {
        o.push(add(boulder(at(x, y, 0.5), v(1.15 * r, r, 0.8 * r), rot(0.0, 0.0, 40.0 * s as f64), 1800 + s), 0.15));
    }
    o.extend(blades(cfg, at(10.0, 2.0, 0.3), 4.0, cfg.choose(8, 5), 1806));
    o.extend(blades(cfg, at(-6.0, -8.6, 0.3), 3.4, cfg.choose(8, 5), 1807));
    o
}

/// The kangaroo, leaping to the right, with its bones showing as in the old paintings; two hands beside it.
fn painting(cfg: &Cfg) -> Vec<Op> {
    let t = 0.42; // how far the paint stands out
    let mut o = Vec::new();
    let mut spot = |x: f64, z: f64, rx: f64, rz: f64, turn: f64| o.push(add(Ellipsoid(wall(x, z, 0.0), v(rx, t, rz), rot(0.0, turn, 0.0)), 0.1));
    spot(3.0, 14.6, 1.5, 2.9, 24.0); // body
    spot(1.9, 12.6, 1.7, 1.8, 0.0); // haunch
    spot(5.3, 19.0, 0.7, 1.4, 62.0); // head
    spot(4.2, 20.5, 0.34, 1.1, -16.0); // ears
    spot(4.9, 20.6, 0.34, 1.0, 10.0);
    let r = cfg.pick(0.42, 0.5);
    let mut line = |p: &[(f64, f64)], r: &[f64]| o.push(add(curve(&p.iter().map(|q| wall(q.0, q.1, 0.0)).collect::<Vec<_>>(), r), 0.1));
    line(&[(4.0, 16.6), (4.5, 18.0), (4.9, 18.9)], &[0.75, 0.6]);
    line(&[(1.2, 12.0), (-1.6, 9.8), (-3.0, 7.4), (-2.6, 5.4)], &[0.85, 0.6, r, r]); // tail
    line(&[(1.9, 12.4), (4.0, 10.6), (2.4, 8.2), (4.6, 7.4)], &[0.9, 0.7, r, r]); // hind leg
    line(&[(4.0, 15.8), (5.6, 14.8), (6.6, 15.4)], &[0.5, r, r]);
    // spine and ribs
    let g = cfg.pick(0.17, 0.24);
    let cut = |a: (f64, f64), b: (f64, f64)| sub(Cone(wall(a.0, a.1, t), wall(b.0, b.1, t), g, g), 0.04);
    o.push(cut((1.7, 12.0), (4.1, 17.2)));
    for (x, z) in [(2.5, 13.5), (2.95, 14.5), (3.4, 15.5)] {
        o.push(cut((x, z), (x + 1.1, z - 0.7)));
        o.push(cut((x, z), (x - 0.75, z + 0.5)));
    }
    o.push(sub(Sphere(wall(5.3, 19.3, t), g * 1.1), 0.04));
    for (x, z, turn) in [(7.2, 23.4, 12.0), (4.0, 24.4, -14.0)] {
        o.push(add(Ellipsoid(wall(x, z, 0.0), v(0.75, 0.36, 0.8), M3::ID), 0.05));
        for a in linspace(-44.0, 44.0, 4).chain([96.0]) {
            let (s, c) = ((a + turn) as f64).to_radians().sin_cos();
            let e = if a > 90.0 { 1.4 } else { 2.0 };
            o.push(add(Cone(wall(x + 0.4 * s, z + 0.4 * c, 0.0), wall(x + e * s, z + e * c, 0.0), 0.36, 0.34), 0.03));
        }
    }
    o
}

/// The painter: limbs as thin as can be printed, a long body, hair on end.
fn mimi(cfg: &Cfg) -> Vec<Op> {
    let r = |x: f64| cfg.r_haft(x);
    let mut o = Vec::new();
    let (pelvis, waist, chest, neck) = (at(-3.8, -1.0, 15.4), at(-4.2, -1.3, 18.4), at(-3.6, -1.0, 21.8), at(-2.8, -1.0, 24.6));
    o.push(add(curve(&[pelvis, waist, chest, neck], &[1.05, 0.78, 1.15, 0.6]), 0.2));
    o.push(add(Ellipsoid(at(-3.6, -1.0, 22.4), v(1.75, 0.85, 0.75), rot(0.0, 14.0, 0.0)), 0.4));
    let foot = |o: &mut Vec<Op>, a: V3, d: V3| {
        o.push(add(curve(&[a - d * 0.5, a + d * 0.9 - v(0.0, 0.0, 0.3), a + d * 2.3 - v(0.0, 0.0, 0.35)], &[0.6, 0.55, 0.5]), 0.2));
        for s in [-0.45, 0.0, 0.45] {
            let e = d + v(-d[1], d[0], 0.0) * s;
            o.push(add(Cone(a + d * 1.8 - v(0.0, 0.0, 0.35), a + d * 1.6 + e.unit() * 1.5 - v(0.0, 0.0, 0.45), 0.4, r(0.34)), 0.1));
        }
    };
    // standing leg, and one crossed behind it on tiptoe
    let a = at(-4.4, -3.0, 1.0);
    o.push(add(curve(&[pelvis + v(-0.7, 0.0, -0.4), at(-5.4, -3.2, 8.4), a], &[0.85, 0.66, 0.58]), 0.3));
    foot(&mut o, a, v(0.1, -1.0, 0.0).unit());
    let b = at(-1.0, -2.6, 1.0);
    o.push(add(curve(&[pelvis + v(0.7, 0.0, -0.4), at(-1.2, -3.6, 8.8), b], &[0.85, 0.66, 0.58]), 0.3));
    foot(&mut o, b, v(0.75, -0.65, 0.0).unit());
    for k in [v(-5.4, -3.2, 8.4), v(-1.2, -3.6, 8.8)] {
        o.push(add(Sphere(at(k[0], k[1], k[2]), 0.85), 0.25));
    }
    // right hand in the crevice, left hand with the brush
    let (s, e, h) = (at(-5.2, -0.9, 22.8), at(-9.0, -0.9, 21.4), at(-8.2, 3.4, 25.0));
    o.push(add(curve(&[s, e, h], &[0.72, 0.6, 0.55]), 0.25));
    for z in [-0.7, 0.0, 0.7] {
        o.push(add(Cone(h, h + v(0.9, 1.0, z + 0.2), r(0.42), r(0.36)), 0.12));
    }
    let (s, e, h) = (at(-2.0, -1.1, 22.1), at(0.8, -3.4, 19.6), at(3.0, -0.6, 17.4));
    o.push(add(curve(&[s, e, h], &[0.72, 0.6, 0.55]), 0.25));
    o.push(add(Ellipsoid(h, v(0.7, 0.75, 0.6), M3::ID), 0.15));
    let tip = wall(3.6, 15.4, 0.3);
    let d = (tip - h).unit();
    o.push(add(Cone(h - d * 2.0, tip - d * 1.0, r(0.38), r(0.38)), 0.08));
    o.push(add(Cone(tip - d * 1.6, tip, 0.55, 0.45), 0.08));
    for s in [-0.4, 0.4] {
        o.push(add(curve(&[h + v(s, 0.0, 0.4), h + v(1.3 * s, -0.7, -0.1) + d * 0.6, h + d * 1.0 + v(0.0, -0.3, 0.0)], &[r(0.34)]), 0.08));
    }
    // long narrow head, turned to its work
    let l = Local(at(-2.4, -0.9, 27.4), rot(8.0, 0.0, 48.0), 1.0);
    o.push(add(l.ell([0.0, 0.0, 0.2], [1.1, 1.3, 2.3]), 0.2));
    o.push(add(Cone(neck, l.c, 0.6, 0.62), 0.25));
    o.push(add(l.cone([0.0, -1.15, 0.3], [0.0, -1.5, -0.5], 0.26, 0.36), 0.15));
    for s in [-1.0, 1.0] {
        o.push(sub(l.ell([s * 0.46, -1.22, 0.45], [0.34, 0.3, 0.42]), 0.08));
        o.push(add(l.sphere([s * 0.46, -1.02, 0.45], 0.28), 0.03));
    }
    o.push(sub(l.tube(&[[-0.5, -1.02, -1.05], [0.0, -1.28, -1.2], [0.5, -1.02, -0.95]], &[cfg.pick(0.12, 0.2)]), 0.04));
    for a in linspace(-75.0, 75.0, cfg.choose(9, 6)) {
        let (s, c) = (a as f64).to_radians().sin_cos();
        o.push(add(l.tube(&[[0.7 * s, 0.35, 1.0 + 0.9 * c], [1.4 * s, 0.6, 1.4 + 1.9 * c], [1.9 * s, 0.9, 1.3 + 2.9 * c]], &[0.42, 0.36, cfg.pick(0.24, 0.42)]), 0.1));
    }
    // bag on its back, belt
    o.push(add(curve(&[at(-5.4, -0.4, 23.0), at(-3.6, -1.9, 19.6), at(-2.6, -1.0, 16.6)], &[r(0.3)]), 0.12));
    o.push(add(Ellipsoid(at(-2.4, 0.0, 16.0), v(0.85, 0.7, 1.35), M3::ID), 0.2));
    o
}

/// Ocher on flat stones, a bark dish with water.
fn paints(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    for (x, y, s) in [(2.6, -7.4, 1.0), (5.2, -4.6, 0.85)] {
        let l = Local(at(x, y, 0.8), rot(0.0, 0.0, 30.0 * x), s);
        o.push(add(l.ell([0.0, 0.0, 0.0], [1.7, 1.25, 0.6]), 0.1));
        o.push(add(l.ell([-0.3, 0.1, 0.5], [0.75, 0.65, 0.6]), 0.08));
    }
    let l = Local(at(-0.6, -9.2, 0.9), rot(0.0, 0.0, 12.0), 1.0);
    o.push(add(l.ell([0.0, 0.0, 0.0], [2.3, 1.2, 1.0]), 0.1));
    o.push(sub(l.ell([0.0, 0.0, 0.95], [1.9, 0.85, 0.75]), 0.08));
    o.push(add(l.cone([0.9, 0.2, 0.3], [2.8, 0.9, 1.4], cfg.r_haft(0.34), cfg.r_haft(0.34)), 0.06));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = rock(cfg);
    ops.extend(painting(cfg));
    ops.extend(paints(cfg));
    ops.extend(mimi(cfg));
    figure(sculpt::finish(cfg, DIAM, 0.1, 0.0, &ops)?, &[("top", 31.4)])
}

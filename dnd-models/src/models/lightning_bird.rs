//! Lightning bird (#174), Medium, 25 mm base: the impundulu of the Zulu, a black and white bird of prey the size of a person that calls
//! thunder and lightning with its wings and claws. It is the familiar of a witch and drinks blood. Neither spears nor bullets harm it, only fire does;
//! hence the bent spears under the tree that it has just struck.
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::avian::feather;
use crate::kits::folk::{at, boulder, curve, Local};
use crate::kits::legends::{blades, eye, floor, shingles, soil, trunk};
use crate::kits::sculpt;
use crate::kits::true_dragon::claw;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Op, Ring, Sphere};
use crate::{figure, union, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const PERCH: f64 = 8.6;

/// Zigzag of lightning through these points, thinner toward its end.
fn bolt(cfg: &Cfg, o: &mut Vec<Op>, p: &[V3], r: f64) {
    let n = p.len() as f64 - 1.0;
    for (i, q) in p.windows(2).enumerate() {
        let w = |k: f64| cfg.r_haft(r * (1.0 - 0.4 * k / n));
        o.push(add(Cone(q[0], q[1], w(i as f64), w(i as f64 + 1.0)), 0.04));
    }
}

/// The struck tree: split and charred, with lightning still running down it; the weapons that did not help.
fn tree(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![floor(DIAM, soil(cfg, 1871)), trunk(cfg, at(0.0, 1.0, -0.2), at(0.0, 0.6, PERCH), [4.4, 3.7], 1872)];
    o.push(sub(curve(&[at(0.6, -3.6, 9.6), at(-0.4, -3.8, 6.4), at(0.5, -4.6, 3.6), at(0.1, -5.6, 1.4)], &[0.8, 0.6, 0.45, 0.2]), 0.15));
    for (x, y, z, r) in [(3.2, 2.6, 13.4, 1.0), (-3.0, 3.2, 11.6, 1.0), (0.2, 4.0, 12.4, 1.1)] {
        o.push(add(Cone(at(x, y, 6.6), at(1.15 * x, 1.1 * y, z), r, cfg.pick(0.3, 0.45)), 0.4)); // splinters
    }
    let mut line = |p: &[(f64, f64, f64)], r: f64| bolt(cfg, &mut o, &p.iter().map(|q| at(q.0, q.1, q.2)).collect::<Vec<_>>(), r);
    line(&[(-1.8, -3.4, 9.0), (-3.4, -4.0, 6.4), (-2.0, -4.3, 5.4), (-4.4, -5.4, 2.4), (-3.4, -5.8, 1.7), (-5.6, -7.6, 0.4)], 0.62);
    line(&[(-3.2, -4.5, 4.2), (-6.0, -3.4, 2.8), (-5.4, -3.0, 1.9), (-8.4, -3.2, 0.4)], 0.46);
    line(&[(1.8, -3.3, 9.0), (3.8, -3.2, 6.2), (2.8, -3.9, 5.2), (5.0, -5.0, 2.6), (4.2, -5.6, 1.8), (6.4, -7.0, 0.4)], 0.62);
    // two spears, bent on it
    for (a, b, c) in [(at(-1.6, -11.0, 0.9), at(-6.0, -9.4, 1.0), at(-9.4, -5.4, 1.4)), (at(2.4, -11.2, 0.9), at(7.6, -8.6, 1.1), at(10.6, -2.6, 0.9))] {
        let r = cfg.r_haft(0.4);
        o.push(add(curve(&[b, b.lerp(c, 0.5) + UP * 0.2, c], &[r]), 0.15));
        // the blade turned up at a right angle
        let d = (a - b).unit();
        let k = b + d * 1.6;
        o.push(add(Cone(b, k, r, r * 1.2), 0.1));
        o.push(add(union![0.3; Cone(k, k + UP * 1.6 + d * 0.8, 0.7, 0.8), Cone(k + UP * 1.6 + d * 0.8, k + UP * 3.4 + d * 0.6, 0.8, cfg.pick(0.24, 0.42))], 0.1));
        o.push(add(Ring(b + d * 1.0, d, r, 0.3), 0.06));
    }
    o.push(add(boulder(at(8.8, 5.0, 0.5), v(1.9, 1.6, 1.3), M3::ID, 1873), 0.15));
    for (i, (x, y)) in [(-8.4, 5.4), (0.0, -8.6), (4.6, 9.4)].into_iter().enumerate() {
        o.extend(blades(cfg, at(x, y, 0.3), 3.6, cfg.choose(8, 5), 1874 + i as u64));
    }
    o
}

fn bird(cfg: &Cfg) -> Vec<Op> {
    let t = cfg.pick(0.32, 0.5);
    let m = rot(16.0, 0.0, 0.0);
    let body = (at(0.0, 0.0, 17.0), v(3.7, 3.5, 5.6), m);
    let mut o = vec![add(Ellipsoid(body.0, body.1, body.2), 0.2)];
    let (neck, head) = (at(0.0, -1.2, 22.0), at(0.0, -2.6, 25.8));
    o.push(add(Cone(neck, head, 2.3, 1.8), 1.4));
    o.extend(shingles(cfg, body, (0.72, 1.15), 1875, |p| p[1] < 2.6));
    o.extend(shingles(cfg, ((neck + head) * 0.5, v(2.25, 2.25, 3.0), rot(20.0, 0.0, 0.0)), (0.56, 0.95), 1876, |p| p[2] < head[2] - 0.6));
    // tail, behind the stump
    for a in linspace(-24.0, 24.0, cfg.choose(7, 5)) {
        let (s, c) = (a as f64).to_radians().sin_cos();
        let d = v(s, 0.42 * c, -0.9 * c);
        feather(cfg, &mut o, at(0.55 * s, 2.9, 13.4), d, 9.6 - 0.03 * a * a * 0.4, 1.05, v(0.0, 1.0, 0.45), t, 0.1);
    }
    for s in [-1.0, 1.0] {
        // thigh in its trousers of feathers, shank, talons round the rim of the stump
        let (hip, knee, foot) = (at(1.7 * s, -0.4, 13.6), at(2.1 * s, -2.0, 11.4), at(1.9 * s, -2.2, PERCH + 0.7));
        o.push(add(Cone(hip, knee, 1.75, 0.95), 0.5));
        o.extend(shingles(cfg, (hip.lerp(knee, 0.4), v(1.7, 1.6, 2.2), rot(28.0, 0.0, 0.0)), (0.5, 0.85), 1877, |_| true));
        o.push(add(Cone(knee, foot, 0.75, 0.62), 0.15));
        for a in [-34.0, 0.0, 34.0, 180.0] {
            let d = rot(0.0, 0.0, a) * v(0.12 * s, -1.0, 0.0);
            let e = foot + d.unit() * 1.7 - UP * 0.35;
            o.push(add(curve(&[foot, foot.lerp(e, 0.55) + UP * 0.3, e], &[0.62, 0.55, 0.5]), 0.15));
            o.extend(claw(cfg, e, d.unit(), -UP, 1.5, 0.46));
        }
        // wing: arm, then primaries fanned from straight up to straight back, secondaries, two rows of coverts
        let (sh, el, wr) = (at(3.0 * s, 0.4, 20.4), at(6.9 * s, 2.0, 22.4), at(8.3 * s, 0.4, 28.4));
        o.push(add(curve(&[sh, el, wr], &[1.7, 1.25, 0.95]), 0.5));
        let n = v(s, 0.15, 0.0).unit();
        let count = cfg.choose(7, 5);
        for i in 0..count {
            let k = i as f64 / (count - 1) as f64;
            let a = (4.0 + 92.0 * k).to_radians();
            let d = v((0.3 - 0.12 * k) * s, a.sin(), a.cos());
            feather(cfg, &mut o, wr - d.unit() * 0.4 + n * (0.1 * (i % 2) as f64), d, 9.4 - 2.4 * k, 1.1, n, t, 0.12);
        }
        let count = cfg.choose(6, 4);
        for i in 0..count {
            let k = (i as f64 + 0.4) / count as f64;
            let q = if k < 0.6 { wr.lerp(el, k / 0.6) } else { el.lerp(sh, (k - 0.6) / 0.4) };
            let d = v(0.1 * s, 0.95, -0.12 - 0.75 * k);
            feather(cfg, &mut o, q + n * (0.1 * (i % 2) as f64), d, 7.4 - 0.8 * k, 1.1, n, t, 0.12);
        }
        for (row, l) in [(0.4, 3.6), (0.85, 2.3)] {
            for i in 0..cfg.choose(9, 6) {
                let k = (i as f64 + 0.5) / cfg.choose(9.0, 6.0);
                let q = if k < 0.6 { wr.lerp(el, k / 0.6) } else { el.lerp(sh, (k - 0.6) / 0.4) };
                let d = v(0.1 * s, 0.8, 0.45 - 1.1 * k).unit();
                o.push(add(Ellipsoid(q + n * row + d * (0.4 * l), v(cfg.pick(0.3, 0.4), 0.8, 0.5 * l), M3([n, d.cross(n), d])), 0.06));
            }
        }
        // sparks leave the tip of the wing
        let p = wr + v(2.1 * s, 0.45, 8.6);
        bolt(cfg, &mut o, &[p - UP * 1.6, p + v(-1.7 * s, -0.4, 0.6), p + v(-0.9 * s, -0.5, 1.4), p + v(-3.0 * s, -0.7, 3.2)], 0.44);
    }
    // head of a bird of prey with a swept crest and a collar of beads from its mistress
    let l = Local(head, rot(10.0, 0.0, -18.0), 1.0);
    o.push(add(l.ell([0.0, -0.2, 0.3], [1.75, 2.1, 1.7]), 0.4));
    o.push(add(l.cone([0.0, -1.7, 0.25], [0.0, -3.0, 0.1], 0.85, 0.62), 0.2));
    o.push(add(l.tube(&[[0.0, -2.8, 0.2], [0.0, -3.7, -0.1], [0.0, -4.0, -1.0], [0.0, -3.8, -1.6]], &[0.62, 0.5, 0.34, cfg.pick(0.18, 0.4)]), 0.08));
    o.push(add(l.cone([0.0, -1.6, -0.6], [0.0, -3.1, -0.75], 0.6, 0.34), 0.1));
    o.push(sub(l.cone([-1.0, -3.0, -0.3], [1.0, -3.0, -0.3], 0.13, 0.13), 0.04));
    for s in [-1.0, 1.0] {
        o.push(sub(l.sphere([s * 1.4, -1.5, 0.5], 0.5), 0.12));
        o.extend(eye(cfg, &l, [s * 1.1, -1.35, 0.5], 0.55, [0.8 * s, -0.7, 0.0], [0.4, 0.4]));
        o.push(add(l.tube(&[[s * 0.5, -2.2, 0.75], [s * 1.35, -1.8, 1.0], [s * 1.75, -0.6, 1.25]], &[0.36]), 0.12));
        for (i, z) in [1.2, 0.4].into_iter().enumerate() {
            let k = i as f64;
            o.push(add(l.tube(&[[s * (0.5 + 0.6 * k), 0.8, z + 0.4], [s * (0.8 + 0.8 * k), 2.6, z + 1.3], [s * (0.9 + 0.9 * k), 4.6, z + 2.8 - 0.9 * k]], &[0.6, 0.5, cfg.pick(0.26, 0.42)]), 0.15));
        }
    }
    o.push(add(l.tube(&[[0.0, 0.8, 1.7], [0.0, 2.7, 2.8], [0.0, 4.4, 4.9]], &[0.6, 0.5, cfg.pick(0.26, 0.42)]), 0.15));
    let ring = neck.lerp(head, 0.35);
    let axis = (head - neck).unit();
    let (a, b) = (v(1.0, 0.0, 0.0), axis.cross(v(1.0, 0.0, 0.0)).unit());
    let n = cfg.choose(16, 11);
    for i in 0..n {
        let (s, c) = (6.283 * i as f64 / n as f64).sin_cos();
        o.push(add(Sphere(ring + a * (2.4 * c) + b * (2.4 * s), cfg.pick(0.44, 0.6)), 0.05));
    }
    o.push(add(Cuboid(ring - b * 2.7 - axis * 0.9, v(0.6, cfg.fdm_min(0.36, 0.5), 0.8), 0.15, M3([a, b, axis])), 0.08));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = tree(cfg);
    ops.extend(bird(cfg));
    figure(sculpt::finish(cfg, DIAM, 0.1, 0.0, &ops)?, &[("top", 28.0)])
}

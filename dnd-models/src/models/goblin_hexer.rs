//! Goblin Hexer (#1059), Small, 25 mm base: the archmage, as played by a goblin. The robe was cut for someone twice the size, the hat was
//! too, the beard hangs from the ears on a string and has slipped, and it takes two books to be this tall. The star on the hex stick is
//! nailed on. The adventurer who laughed is the frog; the boots are empty and the helmet fits badly.
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::claws::slim_hand;
use crate::kits::folk::{at, book, curve, lock, wide_sleeve_on, Gown, Local, H};
use crate::kits::forest_folk::frog;
use crate::kits::goblin::{grip_hand_ops, head_ears, Mood};
use crate::kits::legends::{blades, floor, soil, toes};
use crate::kits::place::two_bone;
use crate::kits::prims::Plate;
use crate::kits::sculpt;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
/// Top of the two books.
const STAGE: f64 = 4.0;
/// Upper arm and forearm.
const ARM: f64 = 3.4;

/// The goblin's own frame, its soles at the origin.
fn body() -> Local {
    Local(at(-0.8, 1.2, STAGE - 0.05), rot(0.0, 0.0, 6.0), 1.05)
}

fn skull(b: &Local) -> Local {
    Local(b.p(0.0, -0.7, 11.7), b.r * rot(-5.0, 4.0, 8.0), 1.05)
}

/// Shoulder, elbow and hand of either arm, and where the hands ought to be.
fn arms(b: &Local) -> [([V3; 3], V3); 2] {
    let arm = |s: f64, hand: [f64; 3], pole: V3| {
        let (sh, to) = (b.p(1.75 * s, 0.0, 8.5), b.at(V3(hand)));
        let (e, h) = two_bone(sh, to, ARM * b.s, ARM * b.s, pole);
        ([sh, e, h], to)
    };
    [arm(-1.0, [-4.9, -2.7, 12.3], v(-0.7, 0.1, -1.0)), arm(1.0, [4.9, -3.4, 10.6], v(0.7, 0.2, -1.0))]
}

fn stage(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![floor(DIAM, soil(cfg, 2901))];
    // the spine of the lower book faces the viewer
    let front = rot(0.0, 0.0, 90.0);
    o.extend(book(cfg, &Local(at(-0.8, 1.3, 1.2), rot(0.0, 0.0, -7.0) * front, 1.0), [4.3, 5.3, 1.1]));
    o.extend(book(cfg, &Local(at(-0.8, 1.2, 3.1), rot(0.0, 0.0, 9.0) * front, 1.0), [3.8, 4.5, 0.92]));
    // a bookmark; a candle stuck to the corner in its own wax
    o.push(add(curve(&[at(-2.6, -1.0, 2.25), at(-2.6, -3.2, 2.2), at(-2.8, -3.9, 1.2), at(-2.6, -4.8, 0.5)], &[cfg.pick(0.42, 0.52)]), 0.06));
    let c = at(-4.5, -1.6, 3.9);
    o.push(add(Ellipsoid(c + UP * 0.1, v(0.95, 0.85, 0.4), M3::ID), 0.12));
    o.push(add(Cone(c, c + UP * 1.6, 0.58, 0.52), 0.1));
    o.push(add(curve(&[c + v(0.45, -0.3, 1.5), c + v(0.6, -0.45, 0.8), c + v(0.65, -0.5, 0.1)], &[0.27, 0.32, 0.4]), 0.08));
    o.push(add(curve(&[c + UP * 1.5, c + v(0.05, 0.0, 2.3), c + v(-0.12, 0.0, 3.2)], &[cfg.pick(0.3, 0.48), cfg.pick(0.44, 0.52), cfg.pick(0.24, 0.45)]), 0.05));
    for (i, (x, y)) in [(-8.6, 4.6), (7.6, 5.4), (-7.4, -6.4), (2.0, 9.4)].into_iter().enumerate() {
        o.extend(blades(cfg, at(x, y, 0.3), 3.2, cfg.choose(8, 5), 2902 + i as u64));
    }
    o
}

/// The robe: it lies in folds round the feet, and the belt has to go round twice.
fn robe(cfg: &Cfg, b: &Local) -> Vec<Op> {
    let g = |b: &Local| Gown {
        rows: vec![
            [-0.1, 3.95, 3.6, 0.0, 0.2],
            [0.7, 3.5, 3.1, 0.0, 0.2],
            [2.2, 2.75, 2.45, 0.0, 0.2],
            [4.6, 2.3, 2.1, 0.0, 0.15],
            [6.2, 2.2, 1.95, 0.0, 0.0],
            [8.0, 2.35, 1.75, 0.0, 0.0],
            [9.2, 1.7, 1.35, 0.0, -0.1],
            [10.2, 0.95, 0.95, 0.0, -0.3],
        ],
        folds: |a: f64, z: f64| {
            let t = ((6.0 - z) / 6.0).clamp(0.0, 1.0);
            t * (0.24 * (7.0 * a + 0.5 * z).cos() + 0.14 * (11.0 * a - 1.3).cos())
        },
        frame: *b,
    };
    let cloth = g(b);
    let mut o = vec![add(Cone(b.p(0.0, 0.1, 3.0), b.p(0.0, 0.0, 8.0), 1.6, 1.5), 0.1)];
    o.push(add(cloth.band(-180.0, 180.0, 0.25, 0.05, cfg.pick(0.42, 0.55)), 0.12)); // hem
    for (z, tilt) in [(5.3, 0.3), (5.9, -0.3)] {
        let line: Vec<(f64, f64)> = linspace(-180.0, 180.0, 33).map(|a| (a, z + tilt * a.to_radians().sin())).collect();
        o.push(add(curve(&cloth.line(&line, 0.1), &[cfg.pick(0.32, 0.46)]), 0.06));
    }
    let knot = cloth.on(24.0, 5.6, 0.35).0;
    o.push(add(Sphere(knot, 0.62), 0.08));
    for (x, z) in [(-0.35, -2.6), (0.5, -3.3)] {
        let e = knot + b.r * v(x, -0.75, z);
        o.push(add(curve(&[knot, knot.lerp(e, 0.5) + b.r * v(0.0, -0.4, 0.0), e], &[cfg.pick(0.3, 0.46)]), 0.06));
        o.push(add(Ellipsoid(e, v(0.42, 0.42, 0.7), M3::ID), 0.08));
    }
    // crescents and stars that it has sewn on itself
    for (a, z, n) in [(-34.0, 3.2, 5), (58.0, 2.6, 4), (-78.0, 4.2, 4), (102.0, 4.4, 5), (150.0, 3.4, 5), (-140.0, 3.0, 4), (180.0, 6.8, 5)] {
        let (p, n_out) = cloth.on(a, z, 0.05);
        o.push(add(star(p, n_out, UP + b.r * v(0.15, 0.0, 0.0), 0.95, 0.42, n, cfg.pick(0.5, 0.75)), 0.04));
    }
    for (s, h) in [(-1.0, 0.0), (1.0, 0.35)] {
        // the toes look out; a patch on the knee
        toes(cfg, &mut o, b.p(1.35 * s, -3.0 - h, 0.42), b.r * v(0.15 * s, -1.0, 0.0), &[-20.0, 0.0, 20.0], 1.5, 0.42, 0.7);
        o.push(add(b.ell([1.35 * s, -2.7 - h, 0.55], [0.85, 0.95, 0.55]), 0.1));
    }
    let (p, n) = cloth.on(20.0, 2.3, 0.0);
    o.push(add(Cuboid(p, v(0.85, 0.3, 0.8), 0.12, M3([(-n).cross(UP), -n, UP]) * rot(0.0, 12.0, 0.0)), 0.05));
    o.push(add(g(b), 0.12));
    o
}

/// Star with n points, facing `out`. r: radius of the points, q: of the notches; t: its thickness.
fn star(c: V3, out: V3, up: V3, r: f64, q: f64, n: usize, t: f64) -> Plate {
    let w = up.perp(out.unit());
    let u = w.cross(out.unit());
    let pts: Vec<(f64, f64)> = (0..2 * n)
        .map(|i| {
            let (s, c) = (std::f64::consts::PI * i as f64 / n as f64).sin_cos();
            let k = if i % 2 == 0 { r } else { q };
            (k * s, k * c)
        })
        .collect();
    Plate::new(c, u, w, &pts, t).rounded(0.12)
}

fn face(cfg: &Cfg, k: &Local) -> Vec<Op> {
    let mut o = head_ears(cfg, k, Mood::Grin, [[4.7, 0.9, 0.0], [4.6, 0.7, 0.5]]);
    // it grows out of the collar
    o[0].k = 0.3;
    // the beard: a board of wool that no longer covers the chin
    let b = Local(k.p(0.55, -2.15, -2.75), k.r * rot(-8.0, 9.0, 0.0), k.s);
    o.push(add(b.ell([0.0, 0.0, -1.2], [1.65, 0.62, 1.7]), 0.05));
    o.push(add(Cone(k.p(0.2, -1.4, -1.8), b.p(0.0, 0.1, -0.9), 0.6, 0.5), 0.1));
    o.push(add(b.ell([0.1, 0.0, -3.2], [1.15, 0.55, 1.7]), 0.3));
    for (i, x) in linspace(-1.4, 1.4, 6).enumerate() {
        let len = 5.4 - 0.9 * x * x + 0.5 * (2.1 * i as f64).sin();
        let line = [[x, -0.35, 0.1], [1.15 * x, -0.75, -1.4], [0.8 * x, -0.65, -0.55 * len], [0.35 * x + 0.3, -0.45, -len]];
        o.extend(lock(cfg, &b, &line, [1.0, 0.0, 0.0], 0.34, 3, (0.32, 0.27), 0.07));
    }
    for s in [-1.0, 1.0] {
        o.push(add(b.tube(&[[0.1 * s, -0.55, 0.15], [0.9 * s, -0.75, 0.2], [1.9 * s, -0.5, -0.35], [2.4 * s, -0.4, 0.1]], &[0.42, 0.46, 0.38, cfg.pick(0.27, 0.48)]), 0.1)); // moustache
        // the string
        let (p, q) = (b.p(1.45 * s, -0.1, 0.0), k.p(2.75 * s, 0.2, 0.75));
        o.push(add(curve(&[p, p.lerp(q, 0.5) + k.r * v(0.35 * s, -0.25, -0.1), q], &[cfg.pick(0.24, 0.42)]), 0.05));
        let along = k.r * v(s, 0.2, 0.05);
        o.push(add(Ring(q, along.unit(), cfg.pick(0.86, 0.9), cfg.pick(0.24, 0.4)), 0.05));
    }
    o
}

/// A hat for a head twice this size, held up by the ears.
fn hat(cfg: &Cfg, k: &Local) -> Vec<Op> {
    let l = Local(k.p(0.0, 0.25, 1.75), k.r * rot(-7.0, 7.0, 0.0), k.s);
    let t = cfg.pick(0.36, 0.55);
    let mut o = vec![add(l.ell([0.0, 0.0, 0.0], [3.7, 3.6, t]), 0.08)];
    let brim: Vec<[f64; 3]> = linspace(0.0, 360.0, 37).map(|a| { let (s, c) = a.to_radians().sin_cos(); [3.55 * s, -3.45 * c, 0.22 * (3.0 * a.to_radians()).sin()] }).collect();
    o.push(add(l.tube(&brim, &[cfg.pick(0.36, 0.5)]), 0.12));
    // it folds over halfway up and hangs to its left
    o.push(add(l.cone([0.0, 0.0, 0.1], [0.1, 0.2, 2.6], 2.45, 1.9), 0.25));
    o.push(add(l.tube(&[[0.1, 0.2, 2.4], [-0.1, 0.4, 4.4], [0.7, 0.5, 6.3], [2.3, 0.4, 6.9], [3.6, 0.1, 5.9]], &[1.9, 1.5, 1.05, 0.72, 0.5]), 0.3));
    o.push(add(l.sphere([3.8, 0.05, 5.5], 0.72), 0.06)); // a bell
    if !cfg.fdm {
        o.push(sub(l.cone([3.8, -0.8, 5.3], [3.8, 0.8, 5.3], 0.14, 0.14), 0.02));
        for (z, a) in [(3.1, 0.2), (4.3, -0.3), (5.3, 0.25)] {
            let r = 1.95 - 0.24 * (z - 2.4);
            o.push(sub(l.tube(&[[-r, 0.0, z + a], [-0.5 * r, -0.95 * r, z], [0.6 * r, -0.85 * r, z - a], [r + 0.1, 0.1, z]], &[0.12, 0.2, 0.2, 0.12]), 0.12));
        }
    }
    let band: Vec<[f64; 3]> = linspace(0.0, 360.0, 33).map(|a| { let (s, c) = a.to_radians().sin_cos(); [2.4 * s, -2.4 * c, 0.75] }).collect();
    o.push(add(l.tube(&band, &[cfg.pick(0.38, 0.5)]), 0.08));
    let p = l.p(0.45, -2.35, 1.6);
    o.push(add(star(p, l.dir(0.15, -1.0, 0.2), l.dir(0.2, 0.0, 1.0), 1.15, 0.5, 5, cfg.pick(0.62, 0.85)), 0.05));
    o
}

/// Right: the hex stick with its star. Left: fingers spread, as archmages do it.
fn gestures(cfg: &Cfg, b: &Local) -> Vec<Op> {
    let [(r_arm, _), (l_arm, _)] = arms(b);
    let mut o = Vec::new();
    for arm in [r_arm, l_arm] {
        o.extend(wide_sleeve_on(cfg, [arm[0], arm[1], arm[1].lerp(arm[2], 0.92)], 0.72, arm[2], 1.65, cfg.pick(0.5, 0.7)));
    }
    let h = r_arm[2];
    let d = v(-0.06, -0.1, 1.0).unit();
    let r = cfg.r_haft(0.46);
    let line = [h - d * 7.4 + v(0.5, 0.0, 0.0), h - d * 4.0 + v(-0.35, 0.2, 0.0), h - d * 0.9, h + d * 0.9, h + d * 3.6 + v(0.5, 0.0, 0.0), h + d * 6.2];
    o.push(add(curve(&line, &[cfg.pick(0.36, 0.55), r, r, r, 1.05 * r, 1.15 * r]), 0.05));
    o.push(add(curve(&[h + d * 3.4 + v(0.4, 0.0, 0.0), h + d * 4.4 + v(1.3, -0.1, 0.0), h + d * 5.2 + v(1.5, -0.2, 0.0)], &[cfg.tip(0.4), cfg.tip(0.36), cfg.pick(0.28, 0.5)]), 0.1)); // twig
    o.extend(grip_hand_ops(cfg, h, d, v(-1.0, 0.5, 0.0), r, 1.0, 245.0));
    let s = h + d * 6.9;
    let out = v(0.12, -1.0, 0.05).unit();
    o.push(add(star(s - out * 0.1, out, v(0.22, 0.0, 1.0), 2.35, 1.0, 5, cfg.pick(1.0, 1.25)), 0.06));
    o.push(add(Cone(s, s + out * 0.95, cfg.tip(0.26), cfg.tip(0.26)), 0.03)); // the nail, driven in crooked
    o.push(add(Ellipsoid(s + out * 1.0, v(0.46, 0.2, 0.46), M3::ID), 0.03));
    for k in [5.0, 5.5] {
        o.push(add(Ring(h + d * k + v(0.25, 0.0, 0.0) * (6.2 - k), d, 1.1 * r, cfg.pick(0.24, 0.36)), 0.05));
    }
    let (e, w) = (l_arm[1], l_arm[2]);
    let fwd = (w - e).unit() + v(0.1, -0.2, 0.75);
    slim_hand(cfg, &mut o, w - fwd.unit() * 0.4, fwd, v(-0.2, -1.0, 0.2), v(-1.0, 0.0, 0.3), 0.35, 1.3, 0.92);
    o
}

/// What is left of the audience.
fn heckler(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(6.6, -5.8, 0.25), rot(0.0, 0.0, -34.0), 1.15);
    let mut o = frog(cfg, &l);
    // its helmet: it covers one eye
    let k = Local(l.p(0.1, -0.35, 2.2), l.r * rot(-6.0, -13.0, 0.0), 1.15);
    o.push(add(k.ell([0.0, 0.0, 0.05], [1.3, 1.35, 1.25]), 0.03));
    let rim: Vec<[f64; 3]> = linspace(0.0, 360.0, 31).map(|a| { let (s, c) = a.to_radians().sin_cos(); [1.4 * s, -1.45 * c, 0.0] }).collect();
    o.push(add(k.tube(&rim, &[cfg.pick(0.32, 0.45)]), 0.05));
    o.push(add(k.tube(&[[0.0, -1.4, 0.2], [0.0, -0.9, 1.1], [0.0, 0.1, 1.45], [0.0, 1.0, 1.05]], &[cfg.pick(0.27, 0.4)]), 0.06));
    o.push(add(k.cone([0.0, 0.2, 1.2], [0.0, 0.3, 2.2], cfg.tip(0.36), cfg.tip(0.3)), 0.06));
    o.push(add(k.tube(&[[0.0, 0.3, 2.0], [0.0, 1.1, 2.7], [0.0, 2.1, 2.3], [0.0, 2.5, 1.4]], &[cfg.tip(0.4), 0.55, 0.5, cfg.pick(0.3, 0.5)]), 0.1)); // plume
    // boots where it stood, one fallen over
    for (c, turn, tip) in [(at(3.0, -7.6, 1.25), -20.0, 0.0), (at(0.2, -8.4, 1.0), 160.0, 78.0)] {
        let b = Local(c, rot(0.0, 0.0, turn) * rot(0.0, tip, 0.0), 0.9);
        o.push(add(b.cone([0.0, 0.0, -0.2], [0.0, 0.1, 2.3], 0.82, 0.95), 0.1));
        o.push(add(b.ell([0.0, -0.8, -0.45], [0.82, 1.75, 0.7]), 0.25));
        o.push(add(b.cuboid([0.0, -0.8, -1.05], [0.88, 1.85, 0.22], 0.18), 0.05));
        o.push(add(Ring(b.p(0.0, 0.1, 2.15), b.dir(0.0, 0.0, 1.0), 0.85, cfg.pick(0.3, 0.42)), 0.06));
        o.push(sub(b.cone([0.0, 0.1, 1.2], [0.0, 0.1, 3.0], 0.45, 0.62), 0.05));
    }
    // and its sword
    let (p, d) = (at(8.8, -1.0, 0.5), v(-0.3, 1.0, 0.0).unit());
    let m = basis(d, UP);
    o.push(add(Ellipsoid(p + d * 2.6, v(0.7, cfg.tip(0.32), 3.4), m), 0.05));
    o.push(add(Cone(p - m.0[0] * 1.2, p + m.0[0] * 1.2, cfg.tip(0.36), cfg.tip(0.36)), 0.06));
    o.push(add(Cone(p, p - d * 1.7, cfg.tip(0.36), cfg.tip(0.36)), 0.06));
    o.push(add(Sphere(p - d * 1.9, 0.55), 0.06));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let b = body();
    let k = skull(&b);
    let mut ops = stage(cfg);
    ops.extend(robe(cfg, &b));
    ops.extend(gestures(cfg, &b));
    ops.extend(face(cfg, &k));
    ops.extend(hat(cfg, &k));
    ops.extend(heckler(cfg));
    figure(sculpt::finish(cfg, DIAM, 0.09, 0.0, &ops)?, &[("top", k.p(0.0, 0.25, 2.25)[2] - H)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limbs_reach() {
        for (arm, to) in arms(&body()) {
            assert!((arm[2] - to).len() < 0.05, "{arm:?} {to:?}");
        }
    }
}

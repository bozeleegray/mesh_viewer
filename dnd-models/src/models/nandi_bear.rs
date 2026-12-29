//! Nandi bear (#174), Large, 50 mm base: the kerit of western Kenya, feared by the Nandi: a fierce animal with a sloping back, more than 1.2 m
//! high at the shoulder, with reddish hair and long feet, which can stand on its hind legs and is said to tear the scalps from people. This one has
//! collected headgear for years and has come upon a wig.
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::folk::{boulder, curve, hoop, Local};
use crate::kits::legends::{blades, eye, floor, fur, hat, on, soil, toes, TOP, WIDE};
use crate::kits::sculpt;
use crate::kits::true_dragon::claw;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op};
use crate::{figure, union, Built, Cfg, Result};

const HEAD: V3 = on(-1.0, -11.6, 23.6);
/// The raised right paw.
const PAW: V3 = on(-9.4, -13.6, 16.6);

/// Joints of a leg: shoulder or hip, elbow or knee, wrist or hock, ball of the foot.
const LEGS: [[V3; 4]; 4] = [
    [on(-4.6, -4.4, 17.0), on(-8.0, -4.6, 10.4), on(-9.4, -10.6, 12.6), PAW],
    [on(4.6, -4.4, 17.0), on(6.6, -1.6, 10.0), on(6.6, -5.0, 3.4), on(6.8, -7.4, 1.3)],
    [on(-4.0, 12.0, 11.0), on(-6.6, 7.6, 7.4), on(-6.4, 13.4, 3.2), on(-6.8, 10.0, 1.2)],
    [on(4.0, 12.0, 11.0), on(6.8, 9.6, 7.0), on(6.4, 15.2, 3.4), on(6.8, 11.8, 1.2)],
];

/// Body high in front and low behind, without the head's details: what the fur grows on.
fn body() -> Vec<Op> {
    let mut o = vec![
        add(union![3.0; Ellipsoid(on(0.0, -3.0, 18.4), v(6.8, 6.6, 7.6), rot(-14.0, 0.0, 0.0)), Ellipsoid(on(0.0, 4.4, 14.4), v(5.8, 7.6, 5.8), rot(-24.0, 0.0, 0.0)), Ellipsoid(on(0.0, 11.4, 11.0), v(5.4, 5.0, 5.0), M3::ID)], 0.4),
        add(Ellipsoid(on(0.0, -1.6, 24.0), v(3.6, 4.4, 3.0), rot(-24.0, 0.0, 0.0)), 2.0), // hump of the shoulders
        add(Cone(on(0.0, -5.0, 21.4), HEAD + v(0.2, 1.4, 0.0), 5.4, 4.0), 1.6),
        add(Cone(on(0.0, 15.4, 11.0), on(0.6, 18.2, 8.8), 1.3, 0.8), 0.6), // stump of a tail
    ];
    for (i, [a, b, c, d]) in LEGS.into_iter().enumerate() {
        let r = if i < 2 { [3.6, 2.7, 1.9, 1.7] } else { [3.8, 2.3, 1.5, 1.5] };
        o.push(add(union![1.0; Cone(a, b, r[0], r[1]), Cone(b, c, r[1], r[2])], 1.0));
        o.push(add(Cone(c, d, r[2], r[3]), 0.6));
        o.push(add(Ellipsoid(b.lerp(c, 0.3), v(1.1, 1.1, 1.1) * r[1], M3::ID), 0.6));
        // long feet
        if i > 0 {
            o.push(add(Ellipsoid(d + v(0.0, -0.6, 0.0), v(1.9, 3.0, 1.15), M3::ID), 0.6));
        }
    }
    o.push(add(head_frame().ell([0.0, 0.0, 0.0], [4.0, 4.2, 3.7]), 1.0));
    o
}

fn head_frame() -> Local {
    Local(HEAD, rot(10.0, -8.0, -26.0), 1.0)
}

fn feet(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    for [.., d] in &LEGS[1..] {
        toes(cfg, &mut o, *d + v(0.0, -2.2, -0.2), v(0.08 * d[0].signum(), -1.0, 0.0), &[-36.0, -18.0, 0.0, 18.0, 36.0], 1.9, 0.72, 2.6);
    }
    // the raised paw, claws spread with great care: the wig hangs from two of them
    o.push(add(Ellipsoid(PAW, v(1.9, 1.3, 2.0), rot(-16.0, 0.0, 0.0)), 0.6));
    for (i, x) in linspace(-1.5, 1.5, 5).enumerate() {
        let a = PAW + v(x, -0.5, 1.2 - 0.2 * x * x);
        let e = a + v(0.55 * x, -1.1, 1.0);
        o.push(add(Cone(a, e, 0.8, 0.7), 0.3));
        let up = if i == 2 || i == 3 { v(0.2 * x, -0.5, 0.8) } else { v(0.3 * x, -0.9, 0.3) };
        o.extend(claw(cfg, e, up.unit(), v(0.0, -0.7, -0.7), 2.6, 0.5));
    }
    o
}

/// Between a bear and a hyena: short broad muzzle, round ears, small eyes on the wig, the tongue in the corner of the mouth.
fn head(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    let mut o = vec![
        add(union![0.8; l.cone([0.0, -2.6, -0.5], [0.0, -6.0, -1.1], 2.3, 1.55), l.ell([0.0, -5.6, -0.7], [1.7, 1.5, 1.35])], 0.8),
        add(l.cone([0.0, -2.0, -2.4], [0.0, -5.4, -2.7], 1.5, 0.95), 0.4),
        add(l.ell([0.0, -6.9, -0.2], [1.05, 0.7, 0.75]), 0.15),
        sub(l.tube(&[[-2.0, -3.2, -1.9], [-1.45, -5.6, -2.0], [-0.6, -6.9, -1.85], [0.6, -6.9, -1.85], [1.45, -5.6, -2.0], [2.0, -3.2, -1.7]], &[0.24]), 0.1),
        add(l.tube(&[[0.7, -5.6, -2.0], [1.5, -6.6, -2.1], [1.9, -7.0, -3.0]], &[0.6, 0.62, 0.55]), 0.1), // tongue
    ];
    for s in [-1.0, 1.0] {
        o.push(sub(l.sphere([s * 0.45, -7.5, -0.15], 0.27), 0.08));
        o.push(sub(l.sphere([s * 1.75, -3.6, 1.0], 0.72), 0.2));
        o.extend(eye(cfg, &l, [s * 1.65, -3.2, 1.0], 0.72, [-0.45, -1.0, -0.35], [0.45, 0.45]));
        o.push(add(l.tube(&[[s * 0.7, -4.3, 1.5], [s * 1.8, -4.0, 1.9 - 0.15 * s], [s * 2.8, -2.9, 1.5]], &[0.52]), 0.2));
        o.push(add(l.cone([s * 1.0, -6.3, -1.7], [s * 1.0, -6.4, -2.9], 0.4, cfg.pick(0.18, 0.36)), 0.08)); // fangs
        let c = [s * 3.3, 0.6, 2.7];
        o.push(add(l.ell_r(c, [1.7, 0.75, 1.75], rot(0.0, 0.0, 14.0 * s)), 0.4));
        o.push(sub(l.ell_r([c[0] + 0.1 * s, c[1] - 0.75, c[2] + 0.1], [1.05, 0.5, 1.1], rot(0.0, 0.0, 14.0 * s)), 0.2));
    }
    // sun helmet on top, a size too small, its strap under the chin
    let h = Local(l.p(0.3, -0.4, 3.5), l.r * rot(-6.0, 12.0, 0.0), 1.0);
    o.push(add(h.ell([0.0, 0.0, 0.3], [2.8, 3.3, 2.4]), 0.1));
    o.push(add(h.ell_r([0.0, -0.1, 0.0], [3.9, 4.7, 0.55], rot(3.0, 0.0, 0.0)), 0.15));
    o.push(add(h.disc([0.0, 0.0, 0.3], [0.0, 0.0, 0.95], 2.95, 2.9, 0.1), 0.08));
    o.push(add(h.sphere([0.0, 0.0, 2.7], 0.6), 0.12));
    o.push(add(l.tube(&[[-3.4, -0.9, 3.4], [-4.1, -1.2, 0.4], [-3.0, -1.8, -2.8], [0.0, -2.4, -4.0], [3.0, -1.8, -2.8], [4.1, -1.2, 0.4], [3.6, -0.9, 3.4]], &[cfg.pick(0.42, 0.5)]), 0.15));
    o
}

/// The wig of a judge, with rows of curls and two queues, hanging from the claws.
fn wig(cfg: &Cfg) -> Vec<Op> {
    let l = Local(PAW + v(0.7, -3.9, 1.4), rot(0.0, 6.0, -10.0), 1.0);
    let mut o = vec![add(l.ell([0.0, 0.0, 0.0], [2.5, 1.3, 1.7]), 0.15), add(l.cone([0.0, 0.4, 0.6], [0.0, 1.6, 0.6], 0.8, 0.8), 0.2)];
    for row in 0..4 {
        let z = 1.0 - 1.15 * row as f64;
        let w = [1.7, 2.4, 2.7, 2.7][row];
        let n = cfg.choose(5, 4);
        for x in linspace(-w, w, n) {
            // the lower rows only at the sides
            if row == 3 && x.abs() < 1.0 {
                continue;
            }
            let y = -1.2 + 0.12 * x * x;
            o.push(add(l.cone([x - 0.4, y, z], [x + 0.4, y, z], 0.6, 0.6), 0.06));
            o.push(sub(l.cone([x - 0.95, y - 0.1, z], [x + 0.95, y - 0.1, z], 0.18, 0.18), 0.04));
        }
        for s in [-1.0, 1.0] {
            o.push(add(l.ell([s * 2.3, 0.0, z - 0.3], [0.7, 1.0, 0.8]), 0.15));
        }
    }
    for s in [-1.0, 1.0] {
        o.push(add(l.tube(&[[s * 0.8, 0.7, -0.6], [s * 1.0, 0.9, -3.0], [s * 1.2, 0.6, -5.4]], &[0.75, 0.6, 0.5]), 0.2));
        o.push(add(l.sphere([s * 1.2, 0.6, -5.6], 0.75), 0.1));
        o.push(add(hoop(l.p(s * 1.1, 0.75, -4.2), UP, 0.6, 0.28), 0.05));
    }
    o
}

/// The collection: hats in a stack, a bowler, a crested helmet, a braided cap; grass and stones of the highlands.
fn collection(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![floor(WIDE, soil(cfg, 1941))];
    let c = on(2.4, -18.4, 0.6);
    o.push(add(Cone(c - UP * 0.6, c + UP * 0.6, 2.2, 2.2), 0.1));
    for (i, (dx, a, r)) in [(0.0, 3.0, 3.7), (0.35, -7.0, 3.4), (-0.15, 6.0, 3.2)].into_iter().enumerate() {
        o.extend(hat(cfg, &Local(c + v(dx, 0.1, 1.55 * i as f64 + 0.3), rot(a, -a, 40.0 * i as f64), 1.0), r));
    }
    // bowler
    let l = Local(on(11.6, -13.4, 1.2), rot(18.0, 10.0, 30.0), 1.0);
    o.push(add(l.ell([0.0, 0.0, 0.4], [2.1, 2.3, 2.3]), 0.1));
    o.push(add(l.disc([0.0, 0.0, -0.4], [0.0, 0.0, 0.3], 3.1, 3.1, 0.2), 0.1));
    o.push(add(hoop(l.p(0.0, 0.0, 0.7), l.dir(0.0, 0.0, 1.0), 2.15, 0.34), 0.06));
    o.push(add(Ellipsoid(l.c - UP * 0.9, v(2.2, 2.2, 1.0), M3::ID), 0.1));
    // helmet with a comb of horsehair
    let l = Local(on(16.8, -5.6, 1.4), rot(-10.0, -8.0, -40.0), 1.0);
    o.push(add(l.ell([0.0, 0.0, 0.6], [2.3, 2.6, 2.6]), 0.1));
    o.push(add(l.disc([0.0, 0.0, -1.3], [0.0, 0.0, 0.0], 2.6, 2.4, 0.15), 0.1));
    let comb: Vec<[f64; 3]> = linspace(-60.0, 100.0, 9).map(|a| { let (s, k) = (a as f64).to_radians().sin_cos(); [0.0, 3.0 * s, 0.6 + 3.2 * k] }).collect();
    o.push(add(l.tube(&comb, &[0.75]), 0.15));
    for q in &comb[1..8] {
        o.push(add(l.cone([0.0, 0.95 * q[1], 0.6 + 0.95 * (q[2] - 0.6)], [0.0, 1.42 * q[1], 0.6 + 1.42 * (q[2] - 0.6)], 0.55, 0.42), 0.08));
    }
    // knitted cap with a bobble
    let l = Local(on(-15.6, -12.4, 0.9), rot(0.0, -14.0, 0.0), 1.0);
    o.push(add(l.ell([0.0, 0.0, 0.2], [2.3, 2.3, 2.2]), 0.1));
    o.push(add(hoop(l.p(0.0, 0.0, 0.1), l.dir(0.0, 0.0, 1.0), 2.2, 0.6), 0.1));
    o.push(add(l.sphere([0.0, 0.0, 2.7], 0.95), 0.1));
    for i in 0..cfg.choose(14, 9) {
        let (s, k) = (6.283 * i as f64 / cfg.choose(14.0, 9.0)).sin_cos();
        o.push(sub(l.tube(&[[2.35 * s, 2.35 * k, 0.8], [1.6 * s, 1.6 * k, 1.9], [0.8 * s, 0.8 * k, 2.35]], &[0.15]), 0.05));
    }
    for (i, (x, y, r)) in [(-16.8, 6.6, 2.4), (-13.6, 11.0, 1.6), (15.0, 12.4, 2.6), (-3.6, 20.6, 1.6)].into_iter().enumerate() {
        o.push(add(boulder(on(x, y, 0.7), v(1.15 * r, r, 0.85 * r), rot(0.0, 8.0, 71.0 * i as f64), 1942 + i as u64), 0.2));
    }
    for (i, (x, y)) in [(-19.4, -3.0), (-11.6, 17.0), (12.0, 18.0), (19.8, 4.0), (-6.6, -20.0), (8.8, -20.2)].into_iter().enumerate() {
        o.extend(blades(cfg, on(x, y, 0.3), 5.4, cfg.choose(10, 6), 1950 + i as u64));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut animal = body();
    let l = head_frame();
    let mut limbs = vec![(HEAD + v(0.0, 0.6, 0.0), on(0.0, -1.0, 20.0)), (on(0.0, -4.0, 19.4), on(0.0, 14.6, 11.0))];
    for [a, b, c, d] in LEGS {
        limbs.extend([(a, b), (b, c), (c, d)]);
    }
    let coat = fur(cfg, &animal, &limbs, 1.5, (0.52, 2.5), 1960, |p| {
        let q = l.local(p);
        let face = q[1] < -1.0 && q[2] < 3.0 && q[0].abs() < 3.4;
        !face && p[2] > TOP + 2.4 && (p - PAW).len() > 2.4
    });
    animal.extend(coat);
    let mut ops = collection(cfg);
    ops.extend(animal);
    ops.extend(feet(cfg));
    ops.extend(head(cfg));
    ops.extend(wig(cfg));
    // bristles along the hump
    for (i, y) in linspace(-6.0, 6.0, cfg.choose(9, 6)).enumerate() {
        let z = 26.6 - 0.05 * (y + 2.0).powi(2) - 0.32 * (y + 2.0).max(0.0);
        let x = if i % 2 == 0 { 0.5 } else { -0.5 };
        ops.push(add(curve(&[on(0.4 * x, y, z - 1.6), on(x, y + 0.9, z + 0.6), on(1.4 * x, y + 2.6, z + 1.3)], &[0.8, 0.7, cfg.pick(0.3, 0.45)]), 0.25));
    }
    figure(sculpt::finish(cfg, WIDE, 0.14, 0.0, &ops)?, &[("top", 30.0)])
}

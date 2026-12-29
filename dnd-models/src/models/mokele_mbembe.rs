//! Mokele-mbembe (#174), Gargantuan, 50 mm base: the animal of the Congo Basin that is said to be as large as an elephant, with a smooth
//! brownish-gray skin, a long bendy neck, a long tail, short legs with three claws, a single horn, and a frill like a cock's comb. It eats plants and
//! lives in caves in the river bank; canoes that come near it are doomed. Expeditions have looked for it since the 1980s. This one is looking very hard.
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::common::leaf;
use crate::kits::folk::{curve, spline, Local, Mouth};
use crate::kits::legends::{blades, eye, floor, hat, on, person, toes, trunk, water, TOP, WIDE};
use crate::kits::pose::{Pose, Sides};
use crate::kits::sculpt;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Displace, Ellipsoid, Func, Op, Sphere};
use crate::{figure, union, Built, Cfg, Result};

const HEAD: V3 = on(1.6, -9.0, 27.0);

/// The canoe in front, its bow at +x.
fn canoe_frame() -> Local {
    Local(on(-0.6, -16.4, 1.6), rot(2.0, -3.0, 4.0), 1.0)
}

fn animal(cfg: &Cfg) -> Vec<Op> {
    let line = [HEAD + v(-0.4, 2.2, 0.4), on(0.4, -3.4, 28.4), on(-1.6, 0.6, 25.4), on(-2.4, 2.2, 20.0), on(-1.8, 2.4, 14.4), on(0.0, 5.0, 10.0), on(1.4, 10.0, 9.0), on(4.6, 15.0, 6.4), on(11.0, 16.4, 4.0), on(17.0, 11.6, 2.8), on(19.6, 4.0, 2.2), on(19.4, -4.0, 2.4), on(17.2, -9.6, 4.2), on(15.8, -11.4, 7.4)];
    let r = [1.7, 1.8, 2.0, 2.4, 3.6, 6.6, 7.2, 5.0, 3.3, 2.3, 1.7, 1.2, 0.9, 0.55];
    let (fold, pore) = (Noise3::new(2.2, 1971), Noise3::new(0.7, 1972));
    let fine = cfg.pick(0.07, 0.03);
    // smooth, with folds across the neck
    let skin = move |p: V3| 0.2 * fold.at(v(p[0], p[1], 2.2 * p[2])) + fine * pore.at(p);
    let mut o = vec![add(Displace(union![2.0; curve(&line, &r), Ellipsoid(on(0.6, 7.6, 8.4), v(8.4, 8.8, 7.6), M3::ID)], skin, 0.3), 0.5)];
    for (y, x0) in [(1.4, -0.4), (13.0, 1.8)] {
        for s in [-1.0, 1.0] {
            // short legs like columns
            let step = if y < 5.0 { 1.4 * s } else { -1.0 * s };
            let (hip, knee, foot) = (on(x0 + 5.2 * s, y, 8.4), on(x0 + 8.2 * s, y - 0.8 + 0.5 * step, 5.6), on(x0 + 8.6 * s, y - 1.0 + step, 1.4));
            let (a, b) = (Noise3::new(1.6, 1973), cfg.pick(0.16, 0.1));
            o.push(add(Displace(union![1.0; Cone(hip, knee, 3.9, 2.8), Cone(knee, foot, 2.8, 2.5)], move |p: V3| b * a.at(v(p[0], p[1], 2.0 * p[2])), 0.2), 1.2));
            toes(cfg, &mut o, foot - UP * 0.4, v(0.25 * s, -1.0, 0.0), &[-32.0, 0.0, 32.0], 2.6, 1.0, 1.6);
        }
    }
    // head of modest size: horn on the nose, comb on the crown, water plants in the mouth
    let l = Local(HEAD, rot(34.0, 0.0, -18.0), 1.0);
    o.push(add(union![0.8; l.ell([0.0, 0.2, 0.2], [2.5, 2.9, 2.3]), l.cone([0.0, -1.6, -0.2], [0.0, -4.8, -0.7], 1.95, 1.5)], 0.7));
    o.push(add(l.cone([0.0, -1.4, -1.7], [0.0, -4.6, -2.1], 1.2, 1.0), 0.3));
    o.push(sub(l.tube(&[[-2.2, -1.4, -1.0], [-1.65, -4.2, -1.45], [-0.7, -6.0, -1.45], [0.7, -6.0, -1.45], [1.65, -4.2, -1.45], [2.2, -1.4, -0.8]], &[0.2]), 0.08));
    o.push(add(l.tube(&[[0.0, -4.0, 0.6], [0.0, -4.7, 2.2], [0.0, -4.3, 4.2]], &[0.85, 0.62, cfg.pick(0.24, 0.42)]), 0.2));
    for s in [-1.0, 1.0] {
        o.push(sub(l.sphere([s * 0.7, -6.05, -0.3], 0.26), 0.1));
        o.push(add(l.ell([s * 1.75, -1.4, 0.9], [0.95, 1.1, 1.0]), 0.3));
        o.extend(eye(cfg, &l, [s * 1.85, -1.75, 0.9], 0.85, [0.35 * s, -1.0, -0.35], [0.45, 0.45]));
        o.push(add(l.tube(&[[s * 1.2, -2.7, 1.45], [s * 2.1, -2.3, 1.9], [s * 2.7, -1.0, 1.5]], &[0.42]), 0.2));
    }
    // comb: from the crown down the back of the neck
    let dense = spline(&line, 8);
    for i in 0..cfg.choose(9, 7) {
        let k = 1 + i * cfg.choose(3, 4);
        let t = (dense[k + 1] - dense[k - 1]).unit();
        let out = (UP + v(0.0, 0.9, 0.0)).perp(t).unit();
        let h = 2.7 - 0.2 * i as f64;
        let c = dense[k] + out * (1.7 + 0.35 * h);
        let m = M3([t.cross(out), t, out]);
        o.push(add(Ellipsoid(c, v(cfg.pick(0.38, 0.5), 1.05, 0.85 * h), m), 0.25));
        o.push(add(Sphere(c + out * (0.7 * h), 0.6), 0.2));
    }
    // malombo, its favorite creeper
    for (x, long) in [(-1.2, 5.0), (0.2, 6.4), (1.2, 4.4)] {
        let a = l.p(x, -5.3, -1.5);
        let p = [l.p(0.7 * x, -3.8, -1.4), a + v(0.0, -0.6, 0.0), a + v(0.3 * x, -0.9, -0.5 * long), a + v(0.2 * x, -0.4, -long)];
        o.push(add(curve(&p, &[0.5, 0.48, 0.45]), 0.1));
        for (t, s) in [(0.4, 1.0), (0.65, -1.0), (1.0, 0.3)] {
            let q = p[1].lerp(p[3], t);
            let d = v(s, -0.35, -0.5).unit();
            o.extend(leaf(cfg, q + d * 1.0, v(0.0, -1.0, 0.3).perp(d).unit(), d, 1.5));
        }
    }
    o
}

/// Dugout with two explorers. The one in the bow has binoculars, the one in the stern a map. Both look the wrong way.
fn expedition(cfg: &Cfg) -> Vec<Op> {
    let l = canoe_frame();
    let half = 13.4;
    let hull = move |p: V3| {
        let q = l.local(p);
        let t = (q[0].abs() / half).min(1.0);
        let w = 2.75 * (1.0 - t.powf(2.6)).max(0.0) + 0.25;
        let sheer = 1.9 + 1.5 * t.powi(4);
        let round = 0.35 * (q[2] + 1.6).clamp(-1.0, 1.6);
        let outside = (0.75 * (q[1].abs() - w * (0.72 + round))).max(0.9 * (q[2] - sheer)).max(-2.4 - q[2]).max(q[0].abs() - half);
        let inside = (0.75 * (q[1].abs() - w * (0.72 + round) + 0.75)).max(q[0].abs() - half + 2.6).max(0.1 - q[2]);
        outside.max(-inside)
    };
    let mut o = vec![add(Func(hull, l.c - V3::splat(14.2), l.c + V3::splat(14.2)), 0.1)];
    for x in [-8.0, -1.0, 6.4] {
        o.push(add(l.cuboid([x, 0.0, 1.35], [0.8, 2.3, 0.35], 0.1), 0.08)); // thwarts
        o.push(add(l.cuboid([x, 0.0, 0.4], [0.7, 1.4, 1.0], 0.1), 0.08));
    }
    let s = 0.5;
    let seat = |x: f64| l.p(x, 0.0, 2.5);
    // bow: binoculars toward the bank on the right
    let base = |x: f64, turn: f64| Pose { scale: s, pelvis: seat(x), pelvis_rot: v(6.0, 0.0, turn), ..Pose::default() };
    let eyes = seat(6.0) + v(3.0, -0.2, 6.1);
    let bow = Pose { chest_rot: v(6.0, 0.0, 0.0), hand: Sides(eyes + v(0.3, -0.7, -0.3), eyes + v(0.3, 0.7, -0.3)), elbow_pole: Sides(v(0.2, -1.0, -0.6), v(0.2, 1.0, -0.6)), ..base(6.0, 90.0) };
    let (j, ops) = person(cfg, &bow, Mouth::Purse, (0.0, 0.0), false);
    o.extend(ops);
    o.push(add(union![0.3; Ellipsoid(seat(6.4) - UP * 0.6, v(1.8, 1.5, 1.2), M3::ID)], 0.3)); // knees under a blanket
    let g = Local(j.head, j.rh, j.hs);
    for x in [-0.7, 0.7] {
        o.push(add(g.cone([x, -1.9, 0.1], [0.95 * x, -4.2, 0.1], 0.6, 0.85), 0.08));
    }
    o.push(add(g.cone([-0.7, -3.0, 0.1], [0.7, -3.0, 0.1], 0.5, 0.5), 0.08));
    o.extend(hat(cfg, &Local(j.on_head(v(0.0, 0.2, 1.4)), j.rh, 1.0), 1.75));
    // stern: a map held in both hands
    let m = seat(-6.6) + v(2.9, -1.0, 3.2);
    let stern = Pose { chest_rot: v(8.0, 0.0, 0.0), head_rot: v(20.0, 0.0, 0.0), hand: Sides(m + v(0.0, -1.3, 0.0), m + v(-0.6, 1.5, 0.0)), elbow_pole: Sides(v(-0.2, -1.0, -0.8), v(-0.2, 1.0, -0.8)), ..base(-6.6, 72.0) };
    let (j, ops) = person(cfg, &stern, Mouth::Shut, (0.0, -0.15), false);
    o.extend(ops);
    o.push(add(union![0.3; Ellipsoid(seat(-6.0) - UP * 0.6, v(1.9, 1.5, 1.2), M3::ID)], 0.3));
    o.extend(hat(cfg, &Local(j.on_head(v(0.0, 0.2, 1.4)), j.rh, 1.0), 1.85));
    let t = cfg.pick(0.3, 0.45);
    let q = Local(m + v(0.4, 0.0, 0.3), rot(0.0, -38.0, -16.0), 1.0);
    o.push(add(q.cuboid([0.0, 0.0, 0.0], [1.4, 2.4, t], 0.06), 0.06));
    for y in [-0.8, 0.8] {
        o.push(sub(q.cone([-1.4, y, t], [1.4, y, t], 0.13, 0.13), 0.03));
    }
    // baggage: a crate, a drum of rope, a net on a pole
    o.push(add(l.cuboid_r([0.6, 0.1, 1.9], [1.5, 1.5, 1.2], 0.12, rot(0.0, 0.0, 12.0)), 0.06));
    for x in [-0.5, 0.5] {
        o.push(sub(l.cone([0.6 + x, -1.9, 3.12], [0.6 + x, 1.9, 3.12], 0.13, 0.13), 0.04));
    }
    o.push(add(sculpt::disc(l.p(-2.6, 0.0, 0.4), l.p(-2.6, 0.0, 2.6), 1.15, 1.15, 0.15), 0.06));
    for z in [1.3, 1.9, 2.5] {
        o.push(add(crate::sdf::Ring(l.p(-2.6, 0.0, z), l.dir(0.0, 0.0, 1.0), 1.15, 0.3), 0.05));
    }
    // the paddle has been left in the water
    let r = cfg.r_haft(0.42);
    o.push(add(Cone(l.p(-9.4, -1.0, 3.0), l.p(-7.2, -4.4, -0.2), r, r), 0.1));
    o.push(add(Ellipsoid(l.p(-6.8, -5.0, -0.8), v(1.5, 1.0, 0.8), rot(0.0, 0.0, -56.0)), 0.2));
    // wake
    o.push(add(l.ell([0.0, 0.0, -1.5], [12.0, 3.0, 1.0]), 0.5));
    o
}

/// The river between its banks: ripples, lilies, a dead tree, the bank behind with its reeds.
fn river(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![floor(WIDE, water(1974, vec![[1.0, 8.0, 17.0], [19.4, 0.0, 6.0], [-7.4, -21.0, 4.0]]))];
    o.push(trunk(cfg, on(-17.0, 8.6, -0.2), on(-17.8, 9.4, 17.0), [2.3, 1.3], 1975));
    for (z, d, n) in [(9.0, v(-0.3, -1.0, 0.7), 4.6), (12.4, v(0.8, 0.5, 0.8), 4.8), (15.4, v(-0.2, 0.9, 1.0), 3.6)] {
        let a = on(-17.4, 9.0, z);
        let e = a + d.unit() * n;
        o.push(add(curve(&[a, a.lerp(e, 0.5) + UP * 0.5, e], &[0.8, 0.6, cfg.r_haft(0.4)]), 0.3));
    }
    let mut rng = Rng::new(1976);
    for (x, y, r) in [(-14.4, -6.6, 2.1), (-18.6, -3.4, 1.7), (-11.0, -9.4, 1.5), (11.4, -21.0, 1.6), (-20.4, 1.4, 1.5)] {
        // lily pad with a notch
        let a = rng.uniform(0.0, 6.28);
        o.push(add(sculpt::disc(on(x, y, 0.2), on(x, y, 1.15), r, r, 0.15), 0.05));
        o.push(sub(Cone(on(x, y, 1.4), on(x + 1.4 * r * a.cos(), y + 1.4 * r * a.sin(), 1.3), 0.1, 0.6), 0.05));
    }
    let c = on(-14.4, -6.6, 1.4);
    for i in 0..7 {
        let (s, k) = (6.283 * i as f64 / 7.0).sin_cos();
        o.push(add(Cone(c, c + v(0.9 * k, 0.9 * s, 1.3), 0.45, cfg.pick(0.26, 0.42)), 0.08));
    }
    for (i, (x, y)) in [(-13.6, 14.4), (-9.0, 19.4), (-3.4, 20.8), (13.6, 19.0), (-20.4, 5.4)].into_iter().enumerate() {
        o.extend(blades(cfg, on(x, y, 0.4), 7.4, cfg.choose(10, 6), 1980 + i as u64));
    }
    for x in linspace(-16.0, -10.0, 3) {
        o.push(add(Ellipsoid(on(x, 16.0 - 0.25 * (x + 13.0).powi(2), 0.5), v(3.0, 2.6, 1.1), M3::ID), 0.5));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = river(cfg);
    ops.extend(animal(cfg));
    ops.extend(expedition(cfg));
    figure(sculpt::finish(cfg, WIDE, 0.14, 0.0, &ops)?, &[("top", HEAD[2] - TOP + 4.0)])
}

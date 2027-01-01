//! Kuo-toa Archpriest (#1062), Medium, 25 mm base: the miter is alive. An octopus sits on the head of the archpriest, interprets the
//! omens and shows the way with one arm; the archpriest follows with a raised hand. Scallop cape, a scepter with an eye of pearl.
use crate::geom::{basis, rot, v, M3, UP, V3};
use crate::kits::cult::{candle, cape};
use crate::kits::folk::{at, boulder, curve, Local, H};
use crate::kits::folklore::fish;
use crate::kits::kuo_toa::{self as kit, scallop, Stance};
use crate::kits::legends::floor;
use crate::kits::sculpt;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const O: V3 = at(-0.1, 1.5, 0.5);
const SCEPTER: (V3, V3) = (at(-8.1, -3.4, -0.3), at(-7.5, -2.6, 21.6));
/// The raised hand.
const HAND: V3 = at(6.1, -2.7, 15.2);

fn stance() -> Stance {
    let grip = SCEPTER.0 + (SCEPTER.1 - SCEPTER.0) * 0.52;
    Stance {
        o: O,
        lean: v(0.0, 0.3, 0.0),
        feet: [(v(-2.9, 0.1, 1.3), -18.0), (v(2.7, 0.3, 1.3), 18.0)],
        arms: [
            [v(-2.6, 0.2, 13.2), v(-5.0, 0.4, 10.4), grip + v(0.72, 0.96, -0.15) - O],
            [v(2.6, 0.2, 13.2), v(5.4, -0.8, 11.0), HAND + v(0.0, 0.25, -1.0) - O],
        ],
        head: (v(0.0, -1.6, 17.7), rot(-2.0, 0.0, 6.0)),
    }
}

/// The octopus on the head at l.
fn miter(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let mut o = vec![
        add(l.ell([0.0, 0.5, 3.0], [1.75, 1.7, 1.1]), 0.2),
        add(l.ell_r([0.0, 1.5, 4.9], [1.85, 2.0, 2.5], rot(-24.0, 0.0, 0.0)), 0.5),
    ];
    for s in [-1.0, 1.0] {
        // heavy lids over sideways pupils
        o.push(add(l.sphere([s * 1.2, -0.45, 3.75], 0.72), 0.15));
        o.push(sub(l.cone([s * 1.35, -1.25, 3.72], [s * 1.85, -0.95, 3.72], 0.15, 0.15), 0.03));
        o.push(add(l.ell([s * 1.2, -0.35, 4.2], [0.75, 0.7, 0.3]), 0.1));
    }
    let tip = cfg.pick(0.34, 0.5);
    for (i, deg) in [98.0f64, 130.0, 165.0, 205.0, 235.0, 264.0].into_iter().enumerate() {
        // down over the skull, the end rolled up
        let (s, c) = deg.to_radians().sin_cos();
        let on = |up: f64, k: f64| {
            let (e, f) = up.to_radians().sin_cos();
            [2.6 * k * f * s, 0.7 - 2.9 * k * f * c, 0.2 + 2.5 * k * e]
        };
        let low = if i % 2 == 0 { -8.0 } else { 10.0 };
        o.push(add(l.tube(&[on(80.0, 1.05), on(48.0, 1.1), on(low + 10.0, 1.13), on(low - 14.0, 1.25), on(low - 6.0, 1.5), on(low + 8.0, 1.42)], &[0.85, 0.75, 0.62, 0.5, cfg.tip(0.42), tip]), 0.12));
        for (a, k) in [(60.0, 1.32), (38.0, 1.32)] {
            o.push(add(l.sphere(on(a, k), cfg.pick(0.2, 0.3)), 0.06)); // warts
        }
    }
    // one arm between the eyes of its host, holding on to the snout
    o.push(add(l.tube(&[[0.2, -0.6, 2.9], [0.15, -2.0, 2.2], [0.0, -3.3, 1.75], [0.45, -3.95, 1.25], [0.85, -3.6, 0.95]], &[0.8, 0.62, 0.52, 0.46, tip]), 0.12));
    // the other one points
    let arm = [[0.5, -0.5, 3.0], [1.3, -2.4, 4.1], [1.7, -4.2, 4.0], [2.1, -5.6, 4.4], [2.4, -6.7, 4.4]];
    o.push(add(l.tube(&arm, &[0.85, 0.68, 0.56, 0.48, tip]), 0.12));
    if !cfg.fdm {
        for (i, q) in arm[1..4].iter().enumerate() {
            o.push(sub(l.sphere([q[0], q[1], q[2] - 0.68 + 0.08 * i as f64], 0.2), 0.03)); // suckers
        }
    }
    o
}

/// Scepter: crab claws hold a scallop with a pearl in it, which has a pupil; it spits lightning.
fn scepter(cfg: &Cfg) -> Vec<Op> {
    let (a, c) = SCEPTER;
    let mut o = kit::shaft(cfg, a, c, 0.55, 4);
    let e = c + UP * 2.1;
    o.push(scallop(cfg, e + v(0.0, 0.35, 0.0), basis(v(0.12, -1.0, 0.0), UP), 1.75));
    let p = e + v(0.1, -0.85, -0.1);
    o.push(add(Sphere(p, 1.0), 0.04));
    o.push(sub(Ellipsoid(p + v(0.1, -1.05, 0.0), v(0.2, 0.3, 0.6), M3::ID), 0.03));
    let r = cfg.r_feature(0.34);
    for s in [-1.0, 1.0] {
        let q = |x: f64, y: f64, z: f64| c + v(s * x, y, z);
        o.push(add(curve(&[q(0.0, 0.0, -0.3), q(1.3, -0.1, 0.1), q(1.9, -0.4, 1.3), q(1.45, -0.8, 2.2)], &[0.7, 0.68, 0.6, cfg.pick(0.38, 0.5)]), 0.1));
        // bolts from behind the shell
        for (x, z, l) in [(0.9, 2.7, 1.0), (0.45, 3.4, 1.15)] {
            let d = v(s * x, 0.0, z - 1.6).unit();
            let w = v(-d[2], 0.0, d[0]) * s;
            let b = c + v(s * x, 0.3, z);
            o.push(add(Tube::new(&[b - d * 0.6, b + d * (1.2 * l) + w * 0.4, b + d * (1.1 * l) - w * 0.45, b + d * (2.7 * l)], &[1.3 * r, 1.2 * r, 1.1 * r, 0.85 * r], true), 0.04));
        }
    }
    o
}

/// The cape of fish skin with three rows of shells, and a collar of claws.
fn regalia(cfg: &Cfg, breast: V3) -> Vec<Op> {
    let axis = O + v(0.0, 0.2, 0.0);
    let rows = [[3.0, 14.7], [3.8, 12.6], [4.4, 9.0], [5.3, 4.6], [6.5, 1.1], [8.2, 0.3]];
    let world = rows.map(|[r, z]| [r, z + O[2]]);
    let mut o = vec![cape(cfg, axis, &world, [84.0, 68.0], 8.0)];
    for (row, (z, r, n)) in [(12.0, 3.95, 3), (9.2, 4.35, 4), (6.2, 4.95, 5)].into_iter().enumerate() {
        for i in 0..n {
            let deg = 180.0 + 27.0 * (f64::from(i) - 0.5 * f64::from(n - 1)) * (1.0 - 0.08 * row as f64);
            let (s, c) = deg.to_radians().sin_cos();
            let d = v(s, -c, 0.0);
            o.push(scallop(cfg, axis + d * (r + 0.55) + UP * z, basis(d + UP * 0.12, -UP), 0.85));
        }
    }
    // the great shell on the breast
    o.push(scallop(cfg, breast + v(0.0, -0.3, 0.0), basis(v(0.0, -1.0, 0.1), -UP), 1.2));
    o.push(add(Sphere(breast + v(0.0, -1.0, 0.2), 0.5), 0.04));
    o
}

fn ground(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![floor(DIAM, kit::rock(cfg, 1091))];
    // the omen: three fish on a stone, head to head
    let c = at(2.4, -7.2, 0.0);
    o.push(add(boulder(c + UP * 0.45, v(3.3, 3.0, 0.7), rot(0.0, 0.0, 10.0), 1092), 0.08));
    for i in 0..3 {
        let m = rot(0.0, 0.0, 120.0 * f64::from(i) + 20.0);
        o.extend(fish(cfg, &Local(c + UP * 1.35 + m * v(0.0, 1.55, 0.0), m * rot(0.0, 90.0, 0.0), 0.55), 0.35));
    }
    for (x, y, h, r) in [(-3.4, -8.6, 2.6, 0.75), (-5.0, -7.6, 1.6, 0.7), (8.6, -3.8, 2.2, 0.75)] {
        o.extend(candle(cfg, at(x, y, 0.5), h, r, x));
    }
    for (x, y, r, i) in [(9.2, 2.6, 1.0, 0), (-9.6, 1.6, 0.9, 1)] {
        o.push(add(boulder(at(x, y, 0.5), v(r, 0.85 * r, 0.8 * r), rot(0.0, 0.0, 30.0), 1093 + i), 0.1));
    }
    o
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let st = stance();
    let mut o = ground(cfg);
    let (body, marks) = kit::body(cfg, &st);
    o.extend(body);
    o.extend(scepter(cfg));
    let (a, b) = SCEPTER;
    o.extend(kit::grip(cfg, a + (b - a) * 0.52, (b - a).unit(), v(0.6, 0.8, 0.0), 1.0));
    // open hand, the palm to the front, fingers up
    o.extend(kit::splayed(cfg, HAND, basis(v(0.0, 1.0, 0.0), UP) * rot(0.0, 0.0, 129.0)));
    o.push(add(Cone(HAND + v(0.0, 0.25, -1.0), HAND, 0.62, 0.7), 0.2));
    o.extend(kit::dress(cfg, &st, &marks));
    o.extend(regalia(cfg, marks.breast));
    o.extend(kit::head_and_crest(cfg, &st, &marks, 0..0));
    o.extend(miter(cfg, &Local(O + st.head.0, st.head.1, 1.0)));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let top = O[2] + stance().head.0[2] + 2.6 - H;
    figure(sculpt::finish(cfg, DIAM, 0.1, 0.0, &parts(cfg))?, &[("top", top)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_piece() {
        crate::kits::gith::assert_whole(DIAM, parts);
    }
}

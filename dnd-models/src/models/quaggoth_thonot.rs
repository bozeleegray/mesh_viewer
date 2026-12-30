//! Quaggoth Thonot (#1073), Medium, 25 mm base: the quiet one of the pack. It sits with crossed legs on a slab that its mind has lifted onto
//! two boulders, and pebbles climb round the seat on a thread of thought to the raised hand. The skull on its knee is there to listen.
use crate::geom::{rot, v, M3, UP, V3};
use crate::kits::elemental::crystal;
use crate::kits::folk::{at, boulder, curve, Local, H};
use crate::kits::kuo_toa::rock;
use crate::kits::legends::{floor, fur};
use crate::kits::person::skull;
use crate::kits::quaggoth::{foot, hand, head};
use crate::kits::sculpt;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Sphere};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
/// Top of the seat.
const SEAT: f64 = 7.2;
/// Shoulder, elbow and wrist, right and left.
const ARMS: [[V3; 3]; 2] = [[at(-4.6, 0.6, 17.8), at(-8.0, -0.6, 14.0), at(-6.5, -4.6, 16.6)], [at(4.6, 0.6, 17.8), at(7.6, -0.8, 13.4), at(6.4, -4.6, 11.4)]];
/// Hip, knee and ankle.
const LEGS: [[V3; 3]; 2] = [[at(-2.4, 0.4, 9.4), at(-7.0, -2.8, 8.8), at(-1.4, -5.6, 8.5)], [at(2.4, 0.4, 9.4), at(7.0, -2.8, 8.8), at(1.4, -4.4, 8.6)]];

fn face() -> Local {
    Local(at(0.0, -2.0, 21.4), rot(6.0, 0.0, -8.0), 0.92)
}

/// Boulders, the slab on them, cave floor with crystals.
fn seat(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![
        floor(DIAM, rock(cfg, 10731)),
        add(boulder(at(0.4, 0.6, 1.3), v(5.4, 5.0, 1.7), rot(0.0, 0.0, 20.0), 10732), 0.1),
        add(boulder(at(-0.3, 0.2, 3.9), v(3.9, 3.7, 1.6), rot(4.0, 0.0, 70.0), 10733), 0.06),
        add(boulder(at(0.0, -1.4, 6.0), v(9.0, 7.6, SEAT - 6.0), rot(0.0, 0.0, 8.0), 10734), 0.06),
    ];
    for (x, y, l, r, dx) in [(8.0, -5.6, 4.4, 0.85, 0.2), (9.3, -4.0, 3.0, 0.7, 0.45), (6.9, -7.4, 2.6, 0.65, -0.1), (-8.6, -5.0, 3.0, 0.7, -0.3)] {
        o.push(add(crystal(at(x, y, -0.2), v(dx, -0.12, 1.0), l, r, 0.3, 17.0 * x), 0.1));
    }
    o
}

/// The bare body.
fn body() -> Vec<Op> {
    let e = |c: V3, r: V3| Ellipsoid(c, r, M3::ID);
    let mut o = vec![
        add(e(at(0.0, 1.0, 9.4), v(3.5, 2.9, 2.5)), 0.0),
        add(e(at(0.0, 0.5, 12.4), v(3.4, 2.8, 2.9)), 1.0),
        add(e(at(0.0, 0.7, 16.2), v(4.6, 3.1, 3.4)), 1.0),
        add(Cone(at(0.0, 0.9, 18.4), face().p(0.0, 1.0, 0.0), 2.7, 2.2), 1.0),
    ];
    for (i, x) in [-1.0, 1.0].into_iter().enumerate() {
        let [sh, el, wr] = ARMS[i];
        let [hp, kn, an] = LEGS[i];
        o.push(add(Sphere(sh, 2.3), 0.9));
        o.push(add(Cone(sh, el, 1.9, 1.45), 0.6));
        o.push(add(Cone(el, wr, 1.65, 1.05), 0.4));
        o.push(add(Cone(hp, kn, 2.4, 1.75), 0.7));
        o.push(add(Cone(kn, an, 1.75, 1.15), 0.4));
        o.push(add(e(at(1.7 * x, -1.8, 16.4), v(1.8, 0.9, 1.5)), 0.6)); // breast
    }
    o
}

/// The thread of thought from the ground to the raised palm, and the pebbles on it.
fn thought(cfg: &Cfg, palm: V3) -> Vec<Op> {
    let p = [at(9.4, 3.0, 0.3), at(6.6, 8.2, 3.2), at(0.0, 10.4, 6.8), at(-6.8, 7.8, 10.6), at(-10.2, 1.4, 14.4), at(-9.8, -4.6, 18.4), palm + UP * 0.4];
    let mut o = vec![add(curve(&p, &[cfg.r_haft(0.55)]), 0.08)];
    for (i, (q, r)) in p[1..6].iter().zip([1.55, 1.7, 1.5, 1.25, 1.0]).enumerate() {
        let turn = rot(20.0 * i as f64, 30.0, 50.0 * i as f64);
        o.push(add(boulder(*q, v(r, 0.85 * r, 0.8 * r), turn, 10740 + i as u64), 0.06));
    }
    // a stalagmite under the thread, where it is farthest from the seat
    o.push(add(Cone(at(-6.4, 7.6, 0.0), at(-6.8, 7.8, 10.0), 2.0, 0.6), 0.2));
    o.push(add(Cone(at(-4.4, 8.9, 0.0), at(-4.2, 8.8, 4.0), 1.3, 0.5), 0.2));
    o
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let mut o = seat(cfg);
    let b = body();
    // coat: long on trunk and limbs, none on the breast and the belly
    let mut limbs = vec![(at(0.0, 0.8, 18.8), at(0.0, 1.0, 9.0))];
    for i in 0..2 {
        limbs.extend([(ARMS[i][0], ARMS[i][1]), (ARMS[i][1], ARMS[i][2].lerp(ARMS[i][1], 0.25)), (LEGS[i][0], LEGS[i][1]), (LEGS[i][1], LEGS[i][2].lerp(LEGS[i][1], 0.3))]);
    }
    let bare = |p: V3| p[2] > H + SEAT + 0.6 && !(p[0].abs() < 2.7 && p[1] < -1.2 && p[2] > H + 10.6);
    let coat = fur(cfg, &b, &limbs, 1.35, (0.42, 2.3), 10750, bare);
    o.extend(b);
    o.extend(coat);
    let l = face();
    head(cfg, &mut o, &l);
    // ruff round the face, and the third eye cut into the brow
    for i in 0..cfg.choose(17, 11) {
        let a = (-140.0 + 280.0 * f64::from(i) / f64::from(cfg.choose(17, 11) - 1)).to_radians();
        let (s, c) = a.sin_cos();
        let q = [l.p(2.2 * s, 0.9, 0.2 + 2.1 * c), l.p(3.4 * s, 1.5, 0.1 + 2.9 * c - 0.3), l.p(4.0 * s, 2.5, 3.0 * c - 1.3)];
        o.push(add(curve(&q, &[0.6, 0.55, cfg.pick(0.26, 0.48)]), 0.12));
    }
    let r = cfg.pick(0.15, 0.24);
    o.push(sub(l.tube(&[[0.0, -2.35, 1.95], [0.36, -2.1, 2.3], [0.0, -1.8, 2.6], [-0.36, -2.1, 2.3], [0.0, -2.35, 1.95]], &[r]), 0.03));
    // feet, crossed under it
    foot(cfg, &mut o, LEGS[0][2], at(1.6, -6.2, SEAT), 78.0, 0.72);
    foot(cfg, &mut o, LEGS[1][2], at(-1.6, -4.6, SEAT + 0.2), -78.0, 0.72);
    // right hand raised, the palm up; the left one lies on the knee and carries the skull
    let wr = ARMS[0][2];
    let palm = wr + v(0.1, -1.6, 1.0);
    hand(cfg, &mut o, wr, palm, v(0.0, -1.0, 0.55), v(0.0, 0.5, 1.0), 0.8, &[14.0, 24.0], 0.3, 1.0, 1.7);
    let wl = ARMS[1][2];
    let c = wl + v(-0.2, -1.7, -0.3);
    hand(cfg, &mut o, wl, c, v(-0.1, -1.0, 0.1), UP, 0.8, &[24.0, 34.0], 0.26, -1.0, 1.6);
    o.extend(skull(cfg, c + v(0.0, -0.2, 2.0), rot(0.0, 0.0, -50.0), 0.78, false));
    o.extend(thought(cfg, palm));
    // cord of pebbles with a crystal round the neck
    let bead = |a: f64| at(3.0 * a.sin(), 0.2 - 3.5 * a.cos(), 17.6 - 2.6 * a.cos().max(0.0));
    let n = 9;
    let line: Vec<V3> = (0..n).map(|i| bead(-1.4 + 2.8 * i as f64 / (n - 1) as f64)).collect();
    o.push(add(curve(&line, &[cfg.pick(0.4, 0.52)]), 0.1));
    for q in &line {
        o.push(add(Sphere(*q, cfg.pick(0.58, 0.66)), 0.05));
    }
    o.push(add(crystal(line[n / 2] + UP * 0.2, v(0.0, -0.12, -1.0), 2.2, 0.6, 0.4, 10.0), 0.08));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let top = face().p(0.0, 0.5, 3.1)[2] - H;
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

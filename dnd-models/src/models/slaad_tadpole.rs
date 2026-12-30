//! Slaad Tadpole (#1078), Tiny, 25 mm base: ravenous and an hour old. It has eaten its way through a knight's rations and has gone on to the
//! helmet; two bites are gone from the brim, and it is not going to share.
use crate::geom::{linspace, rot, v, M3, UP};
use crate::kits::folk::{at, boulder, curve, Local, H};
use crate::kits::legends::toes;
use crate::kits::sculpt;
use crate::kits::slaad::{head, limbo, warts, Look};
use crate::kits::true_dragon::claw;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Sphere};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
/// Middle of the skull; the head bends down over the rim of the helmet.
fn skull() -> Local {
    Local(at(0.0, 0.2, 9.6), rot(8.0, 6.0, 0.0), 1.45)
}

/// Kettle helmet that lies on its crown, tilted to the front, its brim under the jaws.
fn helmet(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(0.2, -5.4, 3.2), rot(-14.0, 0.0, 0.0), 1.0);
    let w = cfg.pick(0.4, 0.6);
    let mut o = vec![
        add(l.ell([0.0, 0.0, 0.2], [3.9, 3.9, 3.2]), 0.1),
        add(l.disc([0.0, 0.0, 0.5], [0.0, 0.0, 0.5 + 2.0 * w], 4.0, 5.1, 0.25), 0.2),
        sub(l.ell([0.0, 0.0, 1.6], [3.9 - 2.0 * w, 3.9 - 2.0 * w, 3.7]), 0.1),
        sub(l.cuboid([0.0, 0.0, 4.6], [6.0, 6.0, 3.0 + 0.3 - 2.0 * w], 0.0), 0.05),
    ];
    // ridge over the crown and rivets on the brim
    o.push(add(l.tube(&[[0.0, -3.9, 0.4], [0.0, -2.9, -2.0], [0.0, 0.0, -3.1]], &[0.42]), 0.12));
    for a in linspace(30.0, 330.0, 9) {
        let (s, c) = f64::to_radians(a).sin_cos();
        o.push(add(l.sphere([4.4 * s, 4.4 * c, 0.6], cfg.pick(0.36, 0.48)), 0.05));
    }
    // what has been eaten: scallops with the marks of teeth
    for (a, r) in [(-62.0, 1.5), (-30.0, 1.3)] {
        let (s, c) = f64::to_radians(a).sin_cos();
        let q = [5.4 * s, -5.4 * c, 1.0];
        o.push(sub(l.sphere(q, r), 0.05));
        for t in [-0.9, -0.3, 0.3, 0.9] {
            let u = [q[0] - r * (s * f64::cos(t) + c * f64::sin(t)), q[1] + r * (c * f64::cos(t) - s * f64::sin(t)), 1.0];
            o.push(sub(l.cone([u[0], u[1], 0.0], [u[0], u[1], 2.0], 0.32, 0.32), 0.04));
        }
    }
    o
}

/// Fat body behind the head, four short legs, a tail with a fin that stands up in an S.
fn body(cfg: &Cfg) -> Vec<Op> {
    let l = skull();
    let mut o = vec![
        add(Ellipsoid(at(0.0, 3.0, 6.4), v(4.0, 4.4, 4.0), rot(24.0, 0.0, 0.0)), 1.0),
        add(Cone(at(0.0, 2.4, 7.4), l.p(0.0, 0.3, -0.2), 3.4, 3.0), 1.0),
    ];
    let tail = [at(0.0, 6.0, 4.6), at(1.6, 8.2, 4.2), at(4.4, 8.4, 6.0), at(5.0, 7.4, 9.6), at(3.4, 6.8, 12.6), at(4.2, 6.4, 15.4)];
    let radii = [2.5, 1.7, 1.25, 0.95, 0.75, cfg.pick(0.42, 0.5)];
    let line = crate::kits::folk::spline(&tail, 6);
    o.push(add(curve(&tail, &radii), 0.8));
    // the fin: a row of flat ovals on both edges of the tail
    let n = line.len();
    for i in (4..n - 1).step_by(2) {
        let t = (line[i + 1] - line[i - 1]).unit();
        let u = i as f64 / (n - 1) as f64;
        let out = v(0.75, 0.65, 0.0).perp(t).unit();
        let flat = t.cross(out);
        for s in [-1.0, 1.0] {
            let h = 1.5 + 1.1 * (3.14 * u).sin();
            o.push(add(Ellipsoid(line[i] + out * (s * 0.55 * h), v(cfg.pick(0.36, 0.52), h, 1.1), M3([flat, out * s, t * s])), 0.3));
        }
    }
    for s in [-1.0, 1.0] {
        // hind legs, folded; forelegs on the brim
        o.push(add(Ellipsoid(at(s * 3.7, 3.6, 3.6), v(1.5, 2.4, 2.0), rot(18.0, 0.0, s * 14.0)), 0.5));
        let f = at(s * 5.0, 1.2, 1.35);
        o.push(add(curve(&[at(s * 3.9, 4.6, 3.0), at(s * 5.2, 3.4, 1.7), f], &[1.1, 0.8, 0.8]), 0.3));
        toes(cfg, &mut o, f - UP * 0.25, v(0.35 * s, -1.0, 0.0), &[-34.0, 0.0, 34.0], 2.0, 0.48, 0.9);
        let hand = at(s * 4.3, -3.4, 5.6);
        o.push(add(curve(&[at(s * 3.0, 0.8, 6.8), at(s * 4.8, -1.0, 6.6), hand], &[1.15, 0.8, 0.72]), 0.4));
        for a in [-30.0, 0.0, 30.0] {
            let d = rot(0.0, 0.0, a) * v(0.1 * s, -1.0, -0.45).unit();
            let e = hand + d * 1.4;
            o.push(add(Cone(hand, e, cfg.r_haft(0.48), cfg.r_haft(0.45)), 0.15));
            o.extend(claw(cfg, e, d, -UP, 0.9, 0.36));
        }
    }
    o.extend(warts(cfg, (at(0.0, 3.0, 6.4), v(4.0, 4.4, 4.0), rot(24.0, 0.0, 0.0)), 46, [0.3, 0.6], 10831, |p| p[1] > 2.4 && p[2] > H + 5.0));
    o
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![limbo(cfg, DIAM, 0.95, 10830)];
    o.extend(helmet(cfg));
    o.extend(body(cfg));
    let l = skull();
    o.extend(head(cfg, &l, &Look { open: 34.0, look: [0.0, -1.0, 0.1], teeth: 1.2 }));
    // a splinter of the brim between the teeth
    let m = crate::kits::slaad::jaw(&l, 17.0);
    o.push(add(m.cuboid_r([0.7, -3.3, -0.25], [0.55, 0.7, 0.42], 0.08, rot(10.0, 18.0, 30.0)), 0.05));
    o.push(add(m.cone([0.7, -3.2, 0.5], [0.7, -3.1, -1.1], 0.3, 0.3), 0.05));
    // bones and an apple core
    let r = cfg.r_haft(0.45);
    for (a, b) in [(at(-9.4, -4.4, 1.2), at(-6.6, -8.0, 1.2)), (at(7.4, -6.6, 1.2), at(9.2, -2.6, 1.2))] {
        o.push(add(Cone(a, b, r, r), 0.1));
        o.push(add(Cone(a.with_z(H + 0.2), a, 0.8, 0.6), 0.1));
        let side = (b - a).cross(UP).unit();
        for e in [a, b] {
            for s in [-0.5, 0.5] {
                o.push(add(Sphere(e + side * s, 0.68), 0.15));
            }
        }
    }
    o.push(add(boulder(at(-8.2, 4.6, 0.8), v(1.7, 1.4, 1.2), rot(0.0, 0.0, 30.0), 10832), 0.1));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    figure(sculpt::finish(cfg, DIAM, 0.1, 0.0, &parts(cfg))?, &[("top", skull().p(0.0, 0.0, 2.0)[2] - H)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_piece() {
        crate::kits::gith::assert_whole(DIAM, parts);
    }

    #[test]
    fn stands_no_higher_than_a_small_figure() {
        assert!(skull().p(0.0, 0.0, 2.0)[2] - H < 14.0);
    }
}

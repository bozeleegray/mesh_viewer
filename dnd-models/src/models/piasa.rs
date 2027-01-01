//! Piasa (#2583), Large, 50 mm base: the creature of the paintings on a bluff above the Mississippi near Alton, Illinois, which
//! Marquette recorded in 1673: horned and covered with scales. Sketches of 1678 show four legs, a body half that of a cat and an
//! antlered head; the wings came later and are left out. It sits on its bluff above the river, the long tail wound about it. An
//! original design, not a copy of a mural.
use crate::geom::{basis, rot, v, V3, UP};
use crate::kits::folk::{boulder, curve, spline, Local};
use crate::kits::legends::{beads, eye, floor, on, shingles, water, WIDE};
use crate::kits::lumberwoods::{cat_head, paw};
use crate::kits::sculpt;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op};
use crate::{figure, union, Built, Cfg, Result};

/// Top of its antlers over the base top.
const HEIGHT: f64 = 43.5;
/// Level of the top of the bluff.
const LEDGE: f64 = 6.0;

fn skull() -> Local {
    Local(on(0.8, -6.0, 30.6), rot(12.0, 0.0, 14.0), 1.7)
}

/// Chest and haunches: center, radii, frame.
fn masses() -> [(V3, V3, crate::geom::M3); 4] {
    [
        (on(0.0, -1.6, LEDGE + 14.0), v(5.0, 5.4, 7.2), rot(-16.0, 0.0, 0.0)),
        (on(0.0, 4.6, LEDGE + 6.6), v(5.8, 6.2, 6.6), rot(-10.0, 0.0, 0.0)),
        (on(-5.2, 2.6, LEDGE + 4.6), v(2.9, 5.2, 4.4), rot(0.0, 0.0, -10.0)),
        (on(5.2, 2.6, LEDGE + 4.6), v(2.9, 5.2, 4.4), rot(0.0, 0.0, 10.0)),
    ]
}

/// The tail: from the rump round its right side over the bluff, up behind it and over its back.
fn tail() -> Vec<V3> {
    let p = [
        on(0.0, 9.6, LEDGE + 3.4), on(5.4, 13.4, LEDGE + 2.0), on(12.4, 9.4, LEDGE + 1.6), on(14.6, 0.6, LEDGE + 1.4), on(11.2, -7.6, LEDGE + 1.2),
        on(3.6, -11.8, LEDGE + 1.1), on(-4.6, -11.4, LEDGE + 1.1), on(-11.8, -6.6, LEDGE + 1.4), on(-14.0, 1.6, LEDGE + 4.4), on(-11.2, 7.0, LEDGE + 10.4),
        on(-9.4, 6.0, LEDGE + 16.8),
    ];
    spline(&p, 8)
}

fn body(o: &mut Vec<Op>, cfg: &Cfg) {
    let m = masses();
    for (i, (c, r, t)) in m.into_iter().enumerate() {
        o.push(add(Ellipsoid(c, r, t), if i == 0 { 0.0 } else { 1.6 }));
    }
    let l = skull();
    o.push(add(curve(&[m[0].0 + UP * 3.0, on(0.3, -3.2, 25.6), l.p(0.0, 0.9, 0.0)], &[4.3, 3.3, 2.9]), 1.5));
    // scales: on the back and the flanks small ones, on the chest broad plates
    for (i, (c, r, t)) in m.into_iter().enumerate() {
        let others = m;
        o.extend(shingles(cfg, (c, r, t), (1.0, 1.25), 2670 + i as u64, move |p| {
            let inside = others.iter().enumerate().any(|(k, (c, r, t))| k != i && t.inv(p - *c).zip(*r, |a, b| a / b).len() < 1.04);
            !inside && p[2] > on(0.0, 0.0, LEDGE + 0.8)[2] && !(i < 2 && p[1] < -3.0 && p[0].abs() < 2.9)
        }));
    }
    for k in 0..6 {
        let z = LEDGE + 8.6 + 2.5 * k as f64;
        let y = -6.35 - 1.3 * ((z - LEDGE - 11.0) / 8.0) + 0.06 * (z - LEDGE - 15.0).powi(2);
        o.push(add(Ellipsoid(on(0.0, y.max(-7.9), z), v(2.7, 1.1, 1.45), rot(-14.0, 0.0, 0.0)), 0.15));
    }
    for s in [-1.0, 1.0] {
        // fore legs straight, side by side; the hind paws beside them
        let (sh, e, w) = (on(3.7 * s, -2.6, LEDGE + 15.0), on(3.9 * s, -4.4, LEDGE + 7.6), on(3.0 * s, -6.2, LEDGE + 1.5));
        o.push(add(beads(cfg, 2675, union![1.0; Cone(sh, e, 2.9, 1.9), Cone(e, w, 1.85, 1.35)]), 0.9));
        paw(cfg, o, w - UP * 0.5, v(0.1 * s, -1.0, 0.0), 1.9, 1.5);
        let h = on(7.4 * s, -2.6, LEDGE + 1.1);
        o.push(add(Cone(on(6.6 * s, 2.0, LEDGE + 1.8), h, 1.8, 1.4), 0.7));
        paw(cfg, o, h, v(0.3 * s, -1.0, 0.0), 1.9, 1.5);
    }
    let t = tail();
    let r = sculpt::ramp(&[2.4, 2.0, 1.75, 1.6, 1.5, 1.4, 1.3, 1.2, 1.1, 1.0, 0.8], t.len());
    o.push(add(beads(cfg, 2676, crate::sdf::Tube::new(&t, &r, true)), 0.5));
    // it ends like the tail of a fish
    let (e, d) = (t[t.len() - 1], (t[t.len() - 1] - t[t.len() - 4]).unit());
    for s in [-1.0, 0.0, 1.0] {
        let g = (d + v(0.75 * s, 0.0, 0.0)).unit();
        o.push(add(Ellipsoid(e + g * 1.8, v(0.95, cfg.pick(0.36, 0.52), 2.6), basis(g, v(0.0, 1.0, 0.0))), 0.25));
    }
}

fn head(o: &mut Vec<Op>, cfg: &Cfg) {
    let l = skull();
    o.extend(cat_head(cfg, &l, 0.9));
    o.push(sub(l.tube(&[[-1.25, -1.75, -1.05], [-0.6, -2.5, -1.1], [0.6, -2.5, -1.1], [1.25, -1.75, -1.05]], &[cfg.pick(0.16, 0.22)]), 0.05));
    for s in [-1.0, 1.0] {
        o.push(sub(l.ell([s * 0.92, -1.9, 0.4], [0.62, 0.3, 0.48]), 0.15));
        o.extend(eye(cfg, &l, [s * 0.9, -1.5, 0.38], 0.5, [0.0, -1.0, -0.15], [0.2, 0.7]));
        o.push(add(l.tube(&[[s * 0.2, -2.05, 0.55], [s * 0.9, -2.0, 1.0], [s * 1.7, -1.3, 1.1]], &[0.55]), 0.2));
        o.push(add(l.cone([s * 0.5, -2.35, -1.0], [s * 0.52, -2.5, -1.85], cfg.pick(0.24, 0.34), cfg.pick(0.12, 0.3)), 0.04)); // fangs
        // beard of the jaw
        o.push(add(l.cone([s * 0.45, -1.4, -1.5], [s * 0.35, -1.7, -3.1], 0.5, cfg.pick(0.22, 0.32)), 0.2));
        // antlers
        let beam = [[s * 0.75, 0.1, 1.5], [s * 1.7, 0.7, 3.4], [s * 2.9, 0.6, 5.4], [s * 2.6, -0.4, 7.6]];
        o.push(add(l.tube(&beam, &[1.0, 0.85, 0.75, cfg.pick(0.4, 0.55)]), 0.3));
        for (a, b) in [([1.1, 0.4, 2.3], [1.0, -1.4, 3.6]), ([2.1, 0.75, 4.1], [3.7, 0.0, 4.9]), ([2.85, 0.6, 5.5], [4.0, 0.7, 7.0])] {
            o.push(add(l.cone([s * a[0], a[1], a[2]], [s * b[0], b[1], b[2]], 0.4, cfg.pick(0.22, 0.32)), 0.2));
        }
    }
}

/// The bluff: layers of limestone above the water.
fn bluff(o: &mut Vec<Op>) {
    for (i, (x, y, z, r, yaw)) in [
        (0.0, 1.6, 1.5, v(19.0, 15.4, 2.2), 6.0), (0.6, 1.0, 3.2, v(17.4, 14.4, 1.8), -14.0), (0.0, 0.4, 4.3, v(17.6, 14.0, 1.9), 22.0),
    ].into_iter().enumerate() {
        o.push(add(boulder(on(x, y, z), r, rot(0.0, 0.0, yaw), 2680 + i as u64), 0.15));
    }
    for (i, (x, y)) in [(-14.6, -14.0), (15.6, -12.6), (-3.0, -19.4)].into_iter().enumerate() {
        o.push(add(boulder(on(x, y, 0.4), v(2.6, 2.1, 1.7), rot(0.0, 0.0, 40.0 * i as f64), 2690 + i as u64), 0.2));
    }
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![floor(WIDE, water(2671, vec![[-14.6, -14.0, 4.6], [15.6, -12.6, 4.6], [-3.0, -19.4, 4.0]]))];
    bluff(&mut o);
    body(&mut o, cfg);
    head(&mut o, cfg);
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    figure(sculpt::finish(cfg, WIDE, 0.14, 0.0, &parts(cfg))?, &[("top", HEIGHT)])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::gith::{assert_seen, assert_top, assert_whole};

    #[test]
    fn parts_hang_together() {
        assert_whole(WIDE, parts);
        assert_top(parts, crate::kits::legends::TOP, HEIGHT);
    }

    #[test]
    fn face_is_in_view() {
        let l = skull();
        assert_seen(parts, v(0.0, -0.94, 0.34), &[("right eye", l.p(-0.9, -2.4, 0.3)), ("left eye", l.p(0.9, -2.4, 0.3)), ("nose", l.p(0.0, -3.1, -0.25))]);
    }
}

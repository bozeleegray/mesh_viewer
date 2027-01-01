//! Flying Head (#2583), Large, 50 mm base: the cannibal spirit of Haudenosaunee and Wyandot stories, a head larger than the tallest man
//! with long dark hair, terrible eyes and a mouth full of fangs; some tell of wings and talons. It was put to flight by a woman who
//! roasted acorns: it took them for live coals. Here it has landed beside her fire and stares at the acorns.
use crate::geom::{basis, linspace, rot, v, V3, UP};
use crate::kits::folk::{curve, lock, round, tongue, Local};
use crate::kits::legends::{eye, floor, on, soil, toes, WIDE};
use crate::kits::sculpt;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Sphere};
use crate::{figure, union, Built, Cfg, Result};

/// Top of its hair over the base top.
const HEIGHT: f64 = 39.9;
/// Middle of the fire.
const FIRE: V3 = on(9.6, -16.6, 0.0);

/// The head: 1 unit is 4.6 mm; it looks down at the fire.
fn skull() -> Local {
    Local(on(-1.5, 1.5, 25.0), rot(12.0, 0.0, 16.0), 4.6)
}

fn face(o: &mut Vec<Op>, cfg: &Cfg) {
    let l = skull();
    o.extend([
        add(l.ell([0.0, 0.1, 0.5], [2.0, 2.1, 2.1]), 0.0),
        add(l.ell([0.0, -0.6, -1.0], [1.75, 1.6, 1.6]), 2.5),
        add(l.ell([0.0, -1.55, -2.05], [1.0, 0.6, 0.5]), 1.5),
        // the mouth runs from ear to ear
        sub(l.ell([0.0, -2.0, -1.2], [1.35, 1.0, 0.62]), 0.5),
        add(l.ell([0.0, -1.35, -1.5], [0.7, 0.7, 0.22]), 0.3), // tongue
        // nose
        add(l.cone([0.0, -1.95, 0.55], [0.0, -2.5, -0.3], 0.27, 0.36), 0.6),
        add(l.ell([0.0, -2.25, -0.32], [0.55, 0.36, 0.28]), 0.5),
    ]);
    for s in [-1.0, 1.0] {
        o.push(sub(l.sphere([s * 0.27, -2.55, -0.5], 0.13), 0.15));
        o.push(add(l.ell([s * 1.3, -1.35, -0.35], [0.5, 0.55, 0.4]), 1.2)); // cheekbone
        o.push(sub(l.ell([s * 0.8, -1.95, 0.4], [0.58, 0.45, 0.5]), 0.6));
        o.extend(eye(cfg, &l, [s * 0.8, -1.55, 0.38], 0.47, [0.32, -1.0, -0.42], [0.28, 0.28]));
        o.push(add(l.tube(&[[s * 0.25, -2.1, 0.62], [s * 0.85, -2.05, 1.02], [s * 1.55, -1.45, 0.98]], &[1.3, 1.5, 0.9]), 0.9)); // brow
        o.push(add(l.tube(&[[s * 0.4, -1.95, 0.02], [s * 0.85, -1.98, -0.08], [s * 1.3, -1.6, 0.1]], &[0.6]), 0.4)); // lid
        o.push(add(l.ell_r([s * 2.0, 0.1, 0.0], [0.24, 0.5, 0.7], rot(0.0, 0.0, s * 20.0)), 0.5));
        o.push(sub(l.ell([s * 2.2, -0.1, 0.0], [0.14, 0.25, 0.42]), 0.3));
        // folds beside the mouth
        o.push(sub(l.tube(&[[s * 0.62, -2.15, -0.35], [s * 1.35, -1.85, -0.9], [s * 1.5, -1.4, -1.9]], &[0.35, 0.3, 0.2]), 0.4));
    }
    // fangs: the upper row, then the lower one between them
    for (n, z, len, w) in [(cfg.choose(8, 6), -0.78, -0.55, 1.1), (cfg.choose(7, 5), -1.68, 0.48, 0.95)] {
        for u in linspace(-1.0, 1.0, n) {
            let long = if u.abs() > 0.45 && u.abs() < 0.8 { 1.5 } else { 1.0 };
            let (x, y) = (w * u, -1.98 + 0.5 * u * u);
            let r = cfg.pick(0.13, 0.16);
            o.push(add(l.cone([x, y + 0.08, z - 0.25 * len], [x * 0.97, y - 0.02, z + len * long], r, cfg.tip(0.12) / l.s), 0.1));
        }
    }
}

/// Long hair, blown back.
fn hair(o: &mut Vec<Op>, cfg: &Cfg) {
    let l = skull();
    o.push(add(l.ell([0.0, 0.45, 0.85], [2.08, 2.05, 1.95]), 0.6));
    for s in [-1.0, 1.0] {
        let locks: [&[[f64; 3]]; 5] = [
            &[[s * 0.2, -1.2, 2.45], [s * 0.8, 0.4, 2.85], [s * 1.0, 2.0, 2.3], [s * 1.2, 3.3, 1.4]],
            &[[s * 0.9, -1.15, 2.1], [s * 1.75, 0.3, 1.9], [s * 1.9, 1.8, 1.1], [s * 1.5, 3.2, 0.2]],
            &[[s * 1.5, -0.9, 1.5], [s * 2.05, 0.5, 0.9], [s * 1.8, 1.9, -0.4], [s * 1.9, 2.9, -2.0]],
            &[[s * 1.7, -0.7, 1.1], [s * 2.15, 0.75, -0.2], [s * 1.7, 1.5, -1.9], [s * 1.5, 2.0, -3.9]],
            &[[s * 0.5, 1.7, 1.6], [s * 0.6, 2.3, 0.0], [s * 0.7, 2.1, -2.0], [s * 0.5, 2.6, -4.2]],
        ];
        for p in locks {
            o.extend(lock(cfg, &l, p, [0.0, 0.55, 0.85], 0.42, 5, (0.85, 0.36), 0.25));
        }
    }
}

/// Short wings behind the ears, half open.
fn wings(o: &mut Vec<Op>, cfg: &Cfg) {
    let l = skull();
    for s in [-1.0, 1.0] {
        let arm = [l.p(s * 1.5, 0.9, 0.2), l.p(s * 2.7, 1.2, 1.3), l.p(s * 3.6, 0.9, 1.5)];
        o.push(add(curve(&arm, &[2.0, 1.6, 1.0]), 0.8));
        let (n, t) = (cfg.choose(8, 6), cfg.pick(0.42, 0.55));
        // primaries from the wrist inward, and a row of coverts over them
        for (row, long, wide) in [(0.0, 9.6, 1.5), (1.0, 5.0, 1.35)] {
            for u in linspace(0.0, 1.0, n) {
                let root = arm[2].lerp(arm[1], (u * 1.6).min(1.0)).lerp(arm[0], ((u - 0.62) / 0.38).clamp(0.0, 0.75));
                let d = l.dir(s * (1.0 - 0.9 * u), 0.55, 0.45 - 1.45 * u);
                let len = long * (1.0 - 0.35 * u);
                let up = l.dir(0.0, -1.0, 0.15).perp(d).unit();
                let c = root + d * (0.45 * len) + up * (0.5 * row + 0.12 * (n as f64) * (0.5 - u) * 0.3);
                o.push(add(Ellipsoid(c, v(wide * cfg.pick(1.0, 1.25), 0.56 * len, t), basis(up, d)), 0.12));
            }
        }
    }
}

/// Two talons on a rock carry it.
fn feet(o: &mut Vec<Op>, cfg: &Cfg) {
    let l = skull();
    o.push(add(crate::kits::folk::boulder(on(-3.0, 2.0, 1.6), v(11.0, 8.4, 3.4), rot(0.0, 0.0, 14.0), 2583), 0.3));
    for s in [-1.0, 1.0] {
        let (hip, heel) = (l.p(s * 0.95, -0.1, -2.2), on(-3.0 + 4.8 * s, 1.0 - 1.4 * s, 5.9));
        o.push(add(union![0.8; Cone(hip, hip.lerp(heel, 0.45), 2.5, 1.5), Cone(hip.lerp(heel, 0.45), heel, 1.4, 1.1)], 0.9));
        let f = v(0.25 * s + 0.1, -1.0, 0.0);
        toes(cfg, o, heel - UP * 0.1, f, &[-38.0, 0.0, 38.0, 180.0], 3.6, 0.95, 2.2);
    }
}

/// The fire of the woman: stones, burning sticks, acorns on a flat stone.
fn fire(o: &mut Vec<Op>, cfg: &Cfg) {
    for (i, a) in round(7, 0.3).enumerate() {
        let c = FIRE + v(a.cos(), a.sin(), 0.0) * 4.0 + UP * 0.5;
        o.push(add(crate::kits::folk::boulder(c, v(1.35, 1.1, 1.1), rot(0.0, 0.0, a.to_degrees()), 2590 + i as u64), 0.15));
    }
    for (i, a) in round(3, 0.9).enumerate() {
        let d = v(a.cos(), a.sin(), 0.0);
        o.push(add(Cone(FIRE + d * 2.9 + UP * 0.6, FIRE - d * 0.5 + UP * 2.0, 0.65, 0.55), 0.1));
        o.push(add(tongue_at(cfg, FIRE + d * 0.9 + UP * 0.6, v(0.4, 0.3, 0.0) * (i as f64 - 1.0), 5.2 - 0.9 * i as f64), 0.2));
    }
    // acorns: a cup with a stalk, and the nut; the flat stone lies before the fire
    let slab = FIRE + v(-7.4, 0.4, 0.5);
    o.push(add(Ellipsoid(slab, v(3.1, 2.4, 0.8), rot(0.0, 0.0, 20.0)), 0.1));
    for (i, (x, y)) in [(-1.5, 0.5), (0.3, -0.9), (1.3, 0.8), (-0.2, 1.1)].into_iter().enumerate() {
        let c = slab + v(x, y, 1.2);
        let d = rot(0.0, 0.0, 80.0 * i as f64) * v(1.0, 0.0, 0.25).unit();
        o.push(add(Ellipsoid(c, v(0.62, 0.62, 0.95), basis(d, UP)), 0.03));
        o.push(add(Ellipsoid(c - d * 0.5, v(0.76, 0.76, 0.5), basis(d, UP)), 0.03));
        o.push(add(Cone(c - d * 0.8, c - d * 1.35, cfg.pick(0.3, 0.5), cfg.pick(0.3, 0.5)), 0.05));
    }
}

fn tongue_at(cfg: &Cfg, a: V3, lean: V3, h: f64) -> crate::sdf::Tube {
    curve(&[a, a + UP * (h * 0.4) - lean * 0.3, a + UP * (h * 0.75) + lean * 0.35, a + UP * h + lean], &[1.1, 1.15, 0.7, cfg.pick(0.28, 0.5)])
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![floor(WIDE, soil(cfg, 2583))];
    for f in [face, hair, wings, feet, fire] {
        f(&mut o, cfg);
    }
    // the smoke that frightened it
    o.push(tongue(cfg, FIRE + UP * 2.0, v(0.8, 0.5, 0.0), 7.0, 0.7));
    o.push(add(Sphere(FIRE + UP * 0.6, 1.6), 0.5));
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
    fn face_and_acorns_are_in_view() {
        let l = skull();
        let points = [
            ("right eye", l.p(-0.68, -2.2, 0.28)),
            ("left eye", l.p(0.92, -2.2, 0.28)),
            ("mouth", l.p(0.0, -2.2, -1.25)),
            ("acorns", FIRE + v(-7.4, -0.6, 3.0)),
            ("fire", FIRE + v(0.0, -2.0, 4.0)),
        ];
        assert_seen(parts, v(0.0, -0.94, 0.34), &points);
    }
}

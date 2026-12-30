//! Hodag (#2582), Large, 50 mm base: the beast of Rhinelander, Wisconsin, in the newspapers of 1893: the head of a frog, the grinning face
//! of a giant elephant, thick short legs with huge claws, the back of a dinosaur and a long tail with spears at the end. It was a hoax,
//! and it lives on its photograph: it holds still before a plate camera. Of the photographer a hat and a boot are left.
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::folk::{curve, shoe, spline, Local};
use crate::kits::legends::{blades, eye, floor, hat, hide, on, soil, toes, TOP, WIDE};
use crate::kits::lumberwoods::stump;
use crate::kits::sculpt;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op};
use crate::{figure, union, Built, Cfg, Result};

const HEAD: V3 = on(-0.6, -11.6, 11.4);
const CAMERA: V3 = on(-13.4, -16.4, 9.4);

fn body(cfg: &Cfg) -> Vec<Op> {
    let back = [on(0.0, -7.6, 10.0), on(0.4, -2.0, 10.6), on(0.6, 4.4, 9.8), on(1.4, 10.2, 7.6), on(5.6, 15.4, 4.4), on(12.2, 16.4, 2.6), on(17.6, 11.6, 2.0)];
    let r = [4.4, 5.4, 5.1, 3.7, 2.2, 1.5, 1.0];
    let mut o = vec![add(hide(curve(&back, &r), 1.1, cfg.pick(0.16, 0.08), 2600), 0.3)];
    // spines of the dinosaur
    let line = spline(&back, 6);
    let n = line.len();
    for i in (1..n - 3).step_by(cfg.choose(3, 4)) {
        let u = i as f64 / (n - 1) as f64 * 6.0;
        let k = (u as usize).min(5);
        let rr = r[k] + (r[k + 1] - r[k]) * (u - k as f64);
        let t = (line[i + 1] - line[i - 1]).unit();
        let up = UP.perp(t).unit();
        let h = 1.2 + 0.55 * rr;
        o.push(add(Cone(line[i] + up * (rr - 0.6), line[i] + up * (rr + h) + t * (0.35 * h), 0.28 * rr + 0.35, cfg.pick(0.24, 0.45)), 0.25));
    }
    // three spears at the end of the tail
    let (end, d) = (back[6], v(0.45, -0.9, 0.0).unit());
    for a in [-38.0, 0.0, 38.0] {
        let e = rot(0.0, 0.0, a) * d + UP * 0.1;
        o.push(add(Cone(end, end + e * 2.6, 0.75, 0.55), 0.2));
        o.push(add(Cone(end + e * 2.3, end + e * 5.2, 0.95, cfg.pick(0.24, 0.45)), 0.1));
    }
    for (y, hz, back_leg) in [(-4.6, 9.0, 0.0), (6.0, 8.6, 1.0)] {
        for s in [-1.0, 1.0] {
            let (hip, knee, foot) = (on(3.4 * s, y, hz), on(7.6 * s, y - 1.2, 6.8), on(8.0 * s, y - 0.4 + 0.8 * s * (1.0 - 2.0 * back_leg), 1.7));
            o.push(add(hide(union![0.8; Cone(hip, knee, 3.1, 2.3), Cone(knee, foot, 2.3, 1.75)], 1.1, cfg.pick(0.14, 0.07), 2601), 0.9));
            toes(cfg, &mut o, foot - UP * 0.7, v(0.35 * s, -1.0, 0.0), &[-42.0, -14.0, 14.0, 42.0], 2.7, 0.75, 2.0);
        }
    }
    o
}

/// Broad head of a frog with a grin from ear to ear, tusks and a bull's horns.
fn head(cfg: &Cfg) -> Vec<Op> {
    let l = Local(HEAD, rot(-4.0, 0.0, -32.0), 1.0);
    let mut o = vec![
        add(l.ell([0.0, 0.2, 0.2], [4.8, 4.2, 3.4]), 1.2),
        add(l.ell([0.0, -2.4, 0.5], [4.1, 3.0, 2.0]), 0.6),
        add(l.ell([0.0, -1.8, -2.0], [4.0, 3.2, 1.5]), 0.5),
        sub(l.ell([0.0, -4.6, -0.95], [3.7, 1.9, 0.95]), 0.15),
        add(l.ell([0.0, -2.9, -0.95], [3.1, 1.3, 1.1]), 0.05), // closes the mouth behind the teeth
    ];
    for x in linspace(-2.6, 2.6, cfg.choose(8, 6)) {
        let y = -4.55 + 0.17 * x * x;
        o.push(add(l.cone([x, y, 0.1], [x, y - 0.1, -0.85], 0.4, cfg.pick(0.22, 0.45)), 0.06));
        o.push(add(l.cone([x + 0.32, y + 0.05, -1.9], [x + 0.32, y - 0.05, -1.05], 0.4, cfg.pick(0.22, 0.45)), 0.06));
    }
    for s in [-1.0, 1.0] {
        o.push(add(l.tube(&[[s * 3.2, -3.6, -1.9], [s * 4.0, -4.6, -1.0], [s * 4.1, -4.7, 1.2]], &[0.75, 0.62, cfg.pick(0.3, 0.45)]), 0.15));
        o.push(add(l.tube(&[[s * 2.8, 0.8, 2.4], [s * 5.4, 0.6, 3.6], [s * 6.6, -0.4, 5.8], [s * 5.8, -1.6, 8.4]], &[1.35, 1.15, 0.85, cfg.pick(0.32, 0.48)]), 0.3));
        o.push(add(l.sphere([s * 2.2, -1.9, 2.4], 1.45), 0.4));
        o.extend(eye(cfg, &l, [s * 2.25, -2.6, 2.7], 1.05, [0.0, -1.0, 0.0], [0.35, 0.35]));
        o.push(add(l.tube(&[[s * 1.0, -3.4, 3.7], [s * 2.3, -3.5, 4.1], [s * 3.6, -2.7, 3.6]], &[0.42]), 0.15)); // lifted brow: it poses
        o.push(sub(l.sphere([s * 0.8, -5.35, 1.0], 0.36), 0.1));
    }
    o
}

/// Plate camera on its tripod, the cloth still over it.
fn camera(cfg: &Cfg) -> Vec<Op> {
    let l = Local(CAMERA, rot(0.0, 0.0, 122.0), 1.0);
    let r = cfg.r_haft(0.5);
    let mut o = vec![
        add(l.cuboid([0.0, 0.6, 0.0], [1.9, 1.0, 2.0], 0.15), 0.05),
        add(l.cuboid([0.0, -0.8, 0.0], [1.5, 1.0, 1.6], 0.15), 0.05), // bellows
        add(l.cuboid([0.0, -1.9, 0.0], [1.7, 0.4, 1.8], 0.1), 0.05),
        add(l.disc([0.0, -2.0, 0.0], [0.0, -3.2, 0.0], 0.95, 0.9, 0.08), 0.05),
        sub(l.ell([0.0, -3.3, 0.0], [0.6, 0.35, 0.6]), 0.05),
        // cloth over the back, down to where nobody stands any more
        add(union![0.4; l.ell([0.0, 1.8, 0.9], [2.3, 1.7, 1.6]), l.ell([0.1, 2.5, -1.4], [2.0, 1.2, 2.6])], 0.15),
        add(l.disc([0.0, 0.0, -2.7], [0.0, 0.0, -1.8], 1.1, 1.3, 0.1), 0.1),
    ];
    if !cfg.fdm {
        for y in [-1.35, -0.8, -0.25] {
            o.push(sub(l.cuboid([0.0, y, 0.0], [3.0, 0.12, 3.0], 0.02), 0.02));
        }
        o.push(add(l.cuboid([0.0, -0.8, 0.0], [1.3, 1.1, 1.4], 0.05), 0.02));
    }
    for a in [20.0_f64, 140.0, 260.0] {
        let (s, c) = a.to_radians().sin_cos();
        let foot = v(CAMERA[0] + 3.0 * c, CAMERA[1] + 3.0 * s, TOP + 0.2);
        o.push(add(Cone(l.p(0.0, 0.0, -2.3), foot, r, r), 0.1));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = vec![floor(WIDE, soil(cfg, 2602))];
    ops.extend(body(cfg));
    ops.extend(head(cfg));
    ops.extend(camera(cfg));
    // what is left of the photographer
    ops.extend(hat(cfg, &Local(on(-17.4, -5.2, 0.8), rot(8.0, 0.0, 30.0), 1.0), 3.1));
    let a = on(-14.6, 1.6, 1.3);
    ops.extend(shoe(a, v(-0.6, -0.8, 0.0), 1.0));
    ops.push(add(sculpt::disc(a - UP * 0.2, a + UP * 2.6, 1.05, 1.15, 0.1), 0.1));
    ops.push(sub(Ellipsoid(a + UP * 2.7, v(0.7, 0.7, 0.8), M3::ID), 0.05));
    ops.push(stump(cfg, on(-13.0, 13.4, 0.2), 3.2, 4.2, 2603));
    for (i, (x, y)) in [(17.4, -10.0), (-20.0, 6.4), (2.0, 21.4), (9.6, -19.6)].into_iter().enumerate() {
        ops.extend(blades(cfg, on(x, y, 0.3), 4.2, cfg.choose(9, 6), 2604 + i as u64));
    }
    figure(sculpt::finish(cfg, WIDE, 0.14, 0.0, &ops)?, &[("top", 18.2)])
}

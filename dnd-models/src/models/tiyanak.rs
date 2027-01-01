//! Tiyanak (#173), Small, 25 mm base: the vampire of Philippine folklore that lies in the jungle in the shape of a baby and cries
//! until a traveler picks it up. This one has just dropped the act: fangs and claws are out, but it has kept the bonnet,
//! the diaper and the rattle, which is made of the last traveler. His slippers stand side by side next to the leaf.
use crate::bases::base_dims;
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::claws;
use crate::kits::folk::*;
use crate::kits::folklore::{bare_foot, earth};
use crate::kits::person::skull;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Sphere, Tube};
use crate::{figure, union, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;

fn head_frame() -> Local {
    Local(at(0.0, -0.3, 10.2), rot(-6.0, 7.0, 6.0), 1.42)
}

/// Leaf of a banana plant for a bed, its rim turned up, on earth with ferns.
fn jungle(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![ground(base_dims(DIAM).2, 1.2, earth(cfg, 1732))];
    let l = Local(at(0.0, 0.2, 0.55), rot(0.0, 0.0, 12.0), 1.0);
    o.push(add(l.ell([0.0, -0.6, 0.0], [5.4, 9.2, 0.75]), 0.1));
    let w = cfg.pick(0.3, 0.5);
    o.push(add(l.tube(&[[0.0, 8.6, 0.3], [0.0, 3.0, 0.65], [0.0, -4.0, 0.7], [0.0, -9.4, 0.3]], &[w + 0.15, w]), 0.1));
    for s in [-1.0, 1.0] {
        for y in cfg.choose(vec![-7.0, -5.6, -4.2, -2.8, -1.4, 0.0, 1.4, 2.8, 4.2, 5.6], vec![-6.0, -3.6, -1.2, 1.2, 3.6]) {
            let x = 5.0 * (1.0 - ((y - 1.0_f64) / 9.2).powi(2)).max(0.05).sqrt();
            o.push(sub(l.tube(&[[s * 0.4, y, 0.85], [s * 0.55 * x, y - 0.7, 0.72], [s * x, y - 1.3, 0.35]], &[cfg.pick(0.13, 0.2)]), 0.06));
        }
    }
    // curling ferns behind it
    for (x, y, lean, h) in [(-5.6, 7.6, v(-0.8, 0.3, 0.0), 6.0), (-7.6, 5.4, v(-1.2, -0.4, 0.0), 4.4), (5.9, 7.4, v(0.9, 0.3, 0.0), 5.4), (8.4, 4.4, v(0.9, -0.5, 0.0), 3.8)] {
        o.push(tongue(cfg, at(x, y, 0.1), lean, h, 0.62));
        let top = at(x, y, 0.1 + h * 0.93) + lean * 0.85;
        o.push(add(hoop(top - lean.unit() * 0.55, lean.cross(UP), 0.62, cfg.pick(0.3, 0.45)), 0.08));
    }
    o
}

/// The traveler's slippers, neatly side by side, and his bundle.
fn luggage(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    for (i, x) in [6.6, 8.6].into_iter().enumerate() {
        let l = Local(at(x, -4.6 + 0.6 * i as f64, 0.75), rot(0.0, 0.0, 18.0), 1.0);
        o.push(add(union![0.4; l.ell([0.0, -1.0, 0.0], [0.92, 1.25, 0.42]), l.ell([0.0, 1.0, 0.0], [0.75, 1.1, 0.42])], 0.04));
        o.push(add(Cone(l.c, l.c - UP * 0.6, 0.7, 0.7), 0.05));
        for s in [-1.0, 1.0] {
            o.push(add(l.tube(&[[0.0, -1.55, 0.35], [s * 0.45, -0.7, 0.85], [s * 0.72, 0.2, 0.25]], &[cfg.pick(0.27, 0.42)]), 0.05));
        }
    }
    let b = at(-7.2, -3.8, 1.5);
    o.push(add(Ellipsoid(b, v(1.9, 1.75, 1.55), M3::ID), 0.15));
    o.push(add(Cone(b + UP * 1.2, b + UP * 1.9, 0.75, 0.5), 0.3));
    o.push(add(hoop(b + UP * 1.62, UP, 0.52, cfg.pick(0.28, 0.4)), 0.05));
    for (dx, dy) in [(1.2, -0.5), (-1.1, -0.7), (0.2, 1.1)] {
        o.push(add(Cone(b + UP * 1.7, b + v(dx, dy, 2.5), 0.42, cfg.pick(0.32, 0.5)), 0.12));
    }
    o
}

fn body(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![
        add(Ellipsoid(at(0.0, 1.0, 2.5), v(2.9, 2.5, 1.95), M3::ID), 0.15), // diaper
        add(Ellipsoid(at(0.0, 0.5, 4.5), v(2.35, 2.15, 2.3), M3::ID), 0.25),
        add(Ellipsoid(at(0.0, 0.6, 6.5), v(1.95, 1.6, 1.5), M3::ID), 0.6),
        add(Cone(at(0.0, 0.5, 6.9), at(0.0, 0.1, 8.6), 1.1, 1.1), 0.4),
        sub(Sphere(at(0.0, -1.75, 4.5), 0.3), 0.15), // navel
    ];
    // the diaper: a rolled edge and the pin
    let edge: Vec<V3> = linspace(0.0, TAU, 25).map(|a| at(2.72 * a.sin(), 0.85 - 2.38 * a.cos(), 3.25 + 0.25 * (2.0 * a).cos())).collect();
    o.push(add(Tube::new(&edge, &[cfg.pick(0.34, 0.45); 25], true), 0.08));
    o.push(add(Cone(at(-0.75, -1.65, 3.05), at(0.75, -1.65, 2.95), cfg.pick(0.27, 0.42), cfg.pick(0.27, 0.42)), 0.04));
    o.push(add(Sphere(at(0.85, -1.65, 2.95), cfg.pick(0.42, 0.5)), 0.04));
    // one leg is shorter than the other
    for (s, k, a, r) in [(-1.0, at(-3.3, -1.9, 2.6), at(-3.1, -3.7, 1.75), 0.92), (1.0, at(3.7, -2.7, 2.8), at(3.3, -6.2, 1.8), 1.0)] {
        o.push(add(union![0.5; Cone(at(1.5 * s, 0.4, 2.3), k, 1.35, 1.05), Cone(k, a, 1.05, 0.72)], 0.2));
        bare_foot(cfg, &mut o, a, v(0.25 * s, -0.25, 1.0), v(0.0, 1.0, 0.3), s, r, 0.4);
    }
    // left arm: claws, spread
    let (sh, e, w) = (at(1.7, 0.6, 7.0), at(4.4, 0.1, 6.7), at(5.6, -1.2, 9.2));
    o.push(add(union![0.4; Cone(sh, e, 0.95, 0.85), Cone(e, w, 0.85, 0.55)], 0.2));
    claws::hand(cfg, &mut o, w - (w - e).unit() * 0.2, v(0.15, -0.35, 1.0), v(-0.2, -1.0, -0.3), 1.2, 17.0, 22.0, 1.1, 24.0);
    // right arm: the rattle, still going
    let (sh, e, h) = (at(-1.7, 0.6, 7.0), at(-4.3, -0.7, 5.9), at(-4.9, -3.6, 7.2));
    let ax = v(-0.25, -0.25, 1.0).unit();
    let out = (e - h).perp(ax);
    let r = cfg.r_haft(0.45);
    o.push(add(union![0.4; Cone(sh, e, 0.95, 0.82), Cone(e, h + out * 0.7, 0.82, 0.55)], 0.2));
    o.extend(grip(cfg, h, ax * -1.0, out, r, 0.85, -1.0));
    // a thigh bone for the handle
    o.push(add(Cone(h - ax * 1.9, h + ax * 2.2, r, r), 0.03));
    for x in [-0.4, 0.4] {
        o.push(add(Sphere(h - ax * 2.1 + v(x, 0.0, 0.0), cfg.pick(0.5, 0.58)), 0.08));
    }
    let c = h + ax * 3.2;
    o.extend(skull(cfg, c, rot(0.0, -12.0, 22.0), 0.72, true));
    o.push(add(Cone(h + ax * 1.6, c, r + 0.1, 0.6), 0.1));
    // bow on the rattle
    for s in [-1.0, 1.0] {
        o.push(add(Ellipsoid(h + ax * 1.55 + v(0.62 * s, -0.45, 0.1), v(0.62, cfg.fdm_min(0.36, 0.5), cfg.fdm_min(0.42, 0.5)), rot(0.0, -22.0 * s, 0.0)), 0.05));
    }
    o
}

fn head(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    let mut o = vec![
        add(l.ell([0.0, 0.25, 0.45], [2.05, 2.1, 1.95]), 0.2),
        add(l.ell([0.0, -0.75, -1.0], [1.6, 1.35, 1.2]), 0.5),
        // the bonnet behind the face
        add(l.ell([0.0, 0.75, 0.5], [2.35, 2.0, 2.3]), 0.08),
    ];
    // its frill
    let n = 49;
    let frill: Vec<[f64; 3]> = linspace(-140.0, 140.0, n)
        .map(|a: f64| {
            let (s, c) = a.to_radians().sin_cos();
            let wave = 0.14 * (a / 280.0 * TAU * 11.0).cos();
            [(2.35 + wave) * s, -0.45 - wave, 0.35 + (2.35 + wave) * c]
        })
        .collect();
    o.push(add(l.tube(&frill, &[cfg.pick(0.36, 0.52)]), 0.06));
    // the ribbon under the chin
    for s in [-1.0, 1.0] {
        o.push(add(l.tube(&[[s * 1.5, -0.45, -1.5], [s * 0.9, -1.1, -2.1], [0.0, -1.45, -2.25]], &[cfg.pick(0.32, 0.46)]), 0.08));
        o.push(add(l.ell_r([s * 0.6, -1.7, -2.25], [0.62, 0.34, 0.4], rot(0.0, s * 18.0, 0.0)), 0.05));
        // cheeks, wide eyes under drawn brows
        o.push(add(l.sphere([s * 1.12, -1.15, -0.55], 0.72), 0.3));
        o.push(sub(l.sphere([s * 0.78, -2.0, 0.42], 0.58), 0.15));
        o.push(add(l.sphere([s * 0.78, -1.55, 0.4], 0.56), 0.03));
        if !cfg.fdm {
            o.push(sub(l.sphere([s * 0.72, -2.1, 0.36], 0.16), 0.02));
        }
        o.push(add(l.tube(&[[s * 0.2, -1.95, 0.72], [s * 0.75, -1.95, 1.05], [s * 1.35, -1.5, 1.2]], &[cfg.pick(0.22, 0.34)]), 0.12));
        o.push(add(l.sphere([s * 0.22, -1.98, -0.2], 0.2), 0.1));
    }
    o.push(add(l.sphere([0.0, -2.02, -0.12], 0.27), 0.12));
    // the howl
    o.push(add(l.ell([0.0, -1.45, -1.12], [1.15, 0.6, 0.95]), 0.2));
    o.push(sub(l.ell([0.0, -2.0, -1.12], [0.88, 0.95, 0.7]), 0.08));
    o.push(add(l.ell([0.0, -1.35, -1.55], [0.5, 0.6, 0.22]), 0.05)); // tongue
    for (x, z, dz, r) in [(-0.5, -0.5, -0.62, 0.21), (0.5, -0.5, -0.62, 0.21), (-0.36, -1.76, 0.5, 0.2), (0.36, -1.76, 0.5, 0.2)] {
        o.push(add(l.cone([x, -1.82, z], [x * 0.95, -1.95, z + dz], cfg.pick(r, 0.34), cfg.tip(0.08) / l.s), 0.04));
    }
    // one curl on the forehead
    o.push(add(l.tube(&[[0.1, -0.9, 1.95], [0.0, -1.6, 1.75], [0.25, -1.85, 1.45], [0.4, -1.8, 1.7]], &[cfg.pick(0.24, 0.36)]), 0.08));
    // a tear, for the look of it
    o.push(add(l.ell([1.15, -1.82, -0.35], [0.2, 0.16, 0.3]), 0.05));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = jungle(cfg);
    ops.extend(luggage(cfg));
    ops.extend(body(cfg));
    ops.extend(head(cfg));
    let top = head_frame().p(0.0, 0.25, 2.4)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.1), DIAM)?, &[("top", top)])
}

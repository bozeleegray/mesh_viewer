//! Hedge Wall Segment (1x1). Pieces: segment.
//!
//! A fox cub has dived into the hedge after a rabbit: on the front only its rump, its hind legs and its brush show. The
//! rabbit looks out of the back, well pleased, with a small one below, and a wren on the crest scolds the fox.
use crate::geom::{M3, v};
use crate::kits::forest::{PH, gate_plate, hedge, small_toadstool};
use crate::kits::sculpt::vine;
use crate::kits::village::{bx, diff, solid, sphere, union};
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Op, Ring, Sphere, add, sub};
use crate::{Built, Cfg, Manifold, Result};

/// Where the fox went in, where the rabbit came out, and where the small one looks out: middle and radii of each hollow.
const HOLLOWS: [([f64; 3], [f64; 3]); 3] = [
    ([-1.5, -7.4, PH + 5.4], [4.3, 2.6, 4.6]),
    ([3.5, 7.4, PH + 5.6], [3.4, 2.4, 4.0]),
    ([-3.5, 7.0, PH + 1.8], [2.3, 1.8, 2.6]),
];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(3301);
    let hedge_ = hedge(cfg, -12.7, 12.7, &mut rng, [true, true]);
    let hollows: Vec<Manifold> = HOLLOWS
        .iter()
        .map(|&([x, y, z], [a, b, c])| sphere(1.0, cfg.seg(40)).scale(a, b, c).translate(x, y, z))
        .collect();
    let shroom = small_toadstool(cfg, 7.0, -9.5, PH - 0.2, 2.4, 1.5);
    let keep_out = [[0.0, 0.0, 8.0], [7.0, -9.5, 2.5], [-1.8, -9.8, 4.0], [3.5, 9.6, 2.5], [-3.5, 8.6, 2.0]];
    let plate = gate_plate(cfg, 12.65, 12.5, &mut rng, &keep_out, 6.0, 0.0);
    let mut parts = vec![plate, diff(&hedge_, &hollows), shroom];
    for ops in [fox(cfg), rabbit(cfg), kit(cfg), wren(cfg)] {
        let part = solid(Field::from_ops(&ops, cfg.vox(0.1), 0.6));
        parts.push(&part ^ &bx(-12.0, 12.0, -12.0, 12.0, PH - 0.4, 40.0));
    }
    let f = 12.65 - 0.05;
    let all = &union(&parts) ^ &bx(-f, f, -f, f, -1.0, 300.0);
    // a hollow can cut a leaf off its stalk: drop such crumbs, but nothing as large as a part of an animal
    let kept: Vec<Manifold> = all.decompose().into_iter().filter(|q| q.volume() > 3.0).collect();
    Ok(Built { pieces: vec![("segment", union(&kept))], info: Vec::new() })
}

/// The hind half of the fox cub, on the front: one hind foot braced on the ground, the other kicking off a clod.
fn fox(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![
        add(Ellipsoid(v(-1.5, -7.3, PH + 5.3), v(2.8, 2.9, 2.7), M3::ID), 0.0),
        // the rest of the fox, deep in the hedge
        add(Cone(v(-1.5, -6.5, PH + 5.3), v(-1.5, -2.5, PH + 6.0), 2.5, 2.2), 0.3),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(Ellipsoid(v(-1.5 + 2.2 * s, -8.2, PH + 4.0), v(1.25, 1.8, 2.1), M3::ID), 0.25));
    }
    let r = cfg.r_haft(0.65);
    // braced
    let paw = v(-4.2, -9.9, PH + 0.45);
    o.push(add(vine(&[v(-3.8, -8.4, PH + 3.0), v(-4.2, -10.4, PH + 2.0), paw], &[1.0, r + 0.1, r]), 0.15));
    o.push(add(Ellipsoid(paw, v(0.9, 1.15, 0.65), M3::ID), 0.1));
    // kicking: the paw has just left a clod of earth
    let paw = v(1.6, -11.0, PH + 2.3);
    o.push(add(vine(&[v(0.8, -8.6, PH + 3.4), v(1.2, -10.3, PH + 3.8), paw], &[1.0, r + 0.1, r]), 0.15));
    o.push(add(Ellipsoid(paw, v(0.9, 0.8, 1.05), M3::ID), 0.1));
    for (p, radius) in [(v(1.6, -10.8, PH + 0.5), 1.4), (v(2.9, -10.1, PH + 0.2), 0.75), (v(-1.0, -11.0, PH + 0.1), 0.65)] {
        o.push(add(Sphere(p, radius), 0.1));
    }
    if !cfg.fdm {
        // toes
        for x in [-4.55, -3.85] {
            o.push(sub(Cone(v(x, -10.6, PH + 0.9), v(x, -11.3, PH + 0.3), 0.14, 0.14), 0.03));
        }
    }
    // the brush, thick and waving, its tip resting in the leaves
    let brush = [
        v(-1.5, -9.4, PH + 6.4),
        v(-3.6, -10.1, PH + 7.6),
        v(-6.2, -9.9, PH + 9.6),
        v(-7.6, -9.0, PH + 12.4),
        v(-7.2, -5.6, PH + 14.8),
    ];
    o.push(add(vine(&brush, &[1.1, 1.65, 1.9, 1.45, 0.7]), 0.2));
    // the edge of its white tip
    let along = v(-0.6, 2.6, 3.7).unit();
    o.push(sub(Ring(v(-7.6, -8.8, PH + 12.7), along, 1.5, cfg.pick(0.22, 0.32)), 0.03));
    o
}

/// The rabbit, looking out of the back with its forepaws over the edge of the hole.
fn rabbit(cfg: &Cfg) -> Vec<Op> {
    let at = |x: f64, y: f64, z: f64| v(3.5 + x, y, PH + z);
    let mut o = vec![
        add(Cone(at(0.0, 2.8, 5.0), at(0.0, 7.4, 5.4), 2.0, 1.6), 0.0),
        add(Ellipsoid(at(0.0, 8.3, 6.6), v(1.75, 1.85, 1.65), M3::ID), 0.3),
        add(Ellipsoid(at(0.0, 9.8, 6.0), v(1.1, 0.95, 0.85), M3::ID), 0.25),
        add(Sphere(at(0.0, 10.7, 6.35), cfg.pick(0.32, 0.45)), 0.04),
    ];
    let r = cfg.r_haft(0.55);
    for s in [-1.0, 1.0] {
        o.push(add(Sphere(at(1.3 * s, 9.1, 7.2), cfg.pick(0.45, 0.55)), 0.02));
        // ears up, one a little further out
        let tip = at((1.7 + 0.3 * s) * s, 7.1, 12.0 - 0.6 * s);
        o.push(add(vine(&[at(0.75 * s, 8.0, 7.7), at(1.25 * s, 7.6, 9.8), tip], &[r + 0.1, r + 0.35, r]), 0.12));
        if !cfg.fdm {
            o.push(sub(Cone(at(1.05 * s, 8.65, 9.0), at(1.4 * s, 8.2, 10.9), 0.28, 0.2), 0.04));
        }
        o.push(add(Cone(at(1.1 * s, 7.0, 4.2), at(1.25 * s, 8.9, 3.7), 0.85, 0.75), 0.12));
        o.push(add(Ellipsoid(at(1.25 * s, 9.2, 3.55), v(0.8, 1.15, 0.7), M3::ID), 0.1));
    }
    // the smile
    o.push(sub(
        vine(&[at(-0.6, 10.45, 5.75), at(0.0, 10.7, 5.45), at(0.6, 10.45, 5.75)], &[cfg.pick(0.16, 0.25); 3]),
        0.02,
    ));
    o
}

/// A small rabbit, low down beside it.
fn kit(cfg: &Cfg) -> Vec<Op> {
    let at = |x: f64, y: f64, z: f64| v(-3.5 + x, y, PH + z);
    let mut o = vec![
        add(Cone(at(0.0, 4.0, 1.4), at(0.0, 7.3, 1.2), 1.5, 1.3), 0.0),
        add(Sphere(at(0.0, 7.8, 2.3), 1.4), 0.25),
        add(Sphere(at(0.0, 8.95, 1.95), 0.72), 0.2),
    ];
    let r = cfg.r_haft(0.5);
    for s in [-1.0, 1.0] {
        o.push(add(Sphere(at(0.85 * s, 8.65, 2.75), cfg.pick(0.34, 0.45)), 0.02));
        o.push(add(Cone(at(0.55 * s, 7.6, 3.2), at(1.15 * s, 7.1, 5.4), r + 0.15, r), 0.1));
        o.push(add(Ellipsoid(at(0.65 * s, 8.6, 0.35), v(0.55, 0.8, 0.5), M3::ID), 0.12));
    }
    o
}

/// The wren on the crest: tail cocked, beak wide open, shouting down at the fox.
fn wren(cfg: &Cfg) -> Vec<Op> {
    let at = |x: f64, y: f64, z: f64| v(1.5 + x, y, PH + z);
    let thin = cfg.r_feature(0.35);
    let mut o = vec![
        add(Cone(at(0.0, 0.0, 22.4), at(0.0, -0.2, 24.4), 1.0, 0.9), 0.0),
        add(Ellipsoid(at(0.0, -0.2, 25.0), v(1.5, 1.9, 1.45), M3::ID), 0.2),
        add(Sphere(at(0.0, -1.8, 26.1), 1.15), 0.3),
        add(Cone(at(0.0, 1.0, 25.3), at(0.0, 2.3, 27.8), 0.75, cfg.r_feature(0.45)), 0.2),
    ];
    for (y, z) in [(-4.0, 26.6), (-3.8, 25.3)] {
        o.push(add(Cone(at(0.0, -2.7, 26.0), at(0.0, y, z), thin + 0.15, thin), 0.04));
    }
    for s in [-1.0, 1.0] {
        o.push(add(Sphere(at(0.85 * s, -2.4, 26.55), cfg.pick(0.3, 0.4)), 0.02));
        o.push(add(Ellipsoid(at(1.35 * s, 0.1, 25.1), v(0.5, 1.5, 0.9), M3::ID), 0.1));
    }
    o
}

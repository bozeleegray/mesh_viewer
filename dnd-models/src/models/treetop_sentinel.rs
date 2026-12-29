//! Treetop Sentinel (#1769), wood elf, Medium NPC, 25 mm base: he hangs out from the trunk on one arm, a hand cupped at his
//! mouth, and sounds the bird call that means "strangers". Behind his back the wren on the nest answers: what he has just
//! said means something else to a wren.
use crate::geom::{rot, v, UP, V3};
use crate::kits::bow::bow_ops;
use crate::kits::city::brows;
use crate::kits::deer::wren;
use crate::kits::faces::pointed_ears;
use crate::kits::folk::*;
use crate::kits::forest_folk::*;
use crate::kits::fungus::bracket;
use crate::kits::steppe_folk::{sleeve_on, turf};
use crate::sdf::{add, rod, sub, Cone, Ellipsoid, Op, Sphere};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
/// The trunk: its axis at height z, and its radius from there up.
const TRUNK: (f64, f64, f64) = (-5.7, 1.6, 2.45);
/// Top of the trunk, where the nest is.
const TOP: f64 = 20.2;

/// Standing on the bough, he leans to his left, away from the trunk.
fn body() -> Body {
    Body::new(at(0.6, 0.3, 3.75), rot(6.0, 9.0, 14.0), rot(3.0, 2.0, 6.0), rot(-6.0, -4.0, 22.0), 0.95)
}

fn tree(cfg: &Cfg) -> Vec<Op> {
    let (x, y, r) = TRUNK;
    let mut o = turf(cfg, DIAM, 1769, &[(8.6, 3.9), (-1.8, -8.2), (3.2, 7.4)]);
    o.push(root(cfg, &[at(x - 0.2, y + 0.3, -0.6), at(x - 0.1, y + 0.1, 5.0), at(x, y, 12.0), at(x, y, TOP)], &[r + 1.0, r + 0.2, r, r - 0.05], 1769));
    // the bough he stands on, and two roots
    o.push(root(cfg, &[at(-4.6, 1.0, 1.9), at(0.0, -0.1, 1.75), at(5.0, -1.9, 1.5), at(9.6, -3.5, 1.7)], &[2.4, 2.05, 1.8, 1.45], 1770));
    o.push(root(cfg, &[at(-7.0, 0.0, 1.3), at(-8.4, -3.0, 0.5), at(-7.6, -6.4, -0.2)], &[1.3, 0.9, 0.55], 1771));
    o.push(root(cfg, &[at(-5.6, 3.4, 1.3), at(-3.6, 6.2, 0.5), at(-0.4, 8.2, -0.2)], &[1.4, 0.9, 0.55], 1772));
    // a twig with leaves at the end of the bough
    let (a, b) = (at(8.2, -3.0, 2.8), at(9.5, -1.0, 6.2));
    o.push(add(curve(&[a, at(8.9, -2.6, 4.4), b], &[0.55, 0.42, cfg.pick(0.32, 0.46)]), 0.15));
    for (t, d) in [(0.35, v(-1.0, 0.1, 0.5)), (0.6, v(0.6, 0.7, 0.4)), (0.8, v(-0.6, 0.8, 0.6)), (1.0, v(0.1, 0.5, 1.0))] {
        o.extend(crate::kits::common::leaf(cfg, mix(a, b, t) + v(0.0, -0.1, 0.0), v(0.1, -1.0, 0.35), d, 0.85));
    }
    // ivy that climbs round the trunk
    let line: Vec<V3> = crate::geom::linspace(-28.0, 128.0, 9)
        .enumerate()
        .map(|(i, a)| {
            let (s, c) = a.to_radians().sin_cos();
            let q = r + 0.12 + 0.5 * (1.0 - i as f64 / 3.0).max(0.0);
            at(x - q * s, y - q * c, 1.6 + 1.9 * i as f64)
        })
        .collect();
    o.extend(ivy(cfg, &line, move |p| v(p[0] - x, p[1] - y, 0.0), 0.85));
    for (deg, z, k) in [(-62.0, 8.4, 1.15), (-48.0, 10.1, 0.95), (-70.0, 11.6, 0.8)] {
        let (s, c) = f64::to_radians(deg).sin_cos();
        let n = v(-s, -c, 0.0);
        bracket(cfg, at(x, y, z) + n * (r + 0.05), n, k, &mut o);
    }
    o.extend(litter(cfg, &[(2.4, -7.2, 30.0), (5.2, -7.0, 160.0), (-3.6, -5.0, 250.0), (6.4, 2.2, 70.0), (3.6, 4.4, 200.0)], 0.9));
    o
}

/// The nest on the broken top, three eggs in it, and the wren on its rim.
fn nest(cfg: &Cfg) -> Vec<Op> {
    let c = at(TRUNK.0, TRUNK.1, TOP + 0.9);
    let t = cfg.pick(0.29, 0.42);
    let mut o = vec![
        add(Disc(c - UP * 1.2, c - UP * 0.2, 2.1, 0.3), 0.3),
        add(hoop(c, UP, 1.95, 0.62), 0.12),
        add(hoop(c - UP * 0.6, UP, 2.15, 0.55), 0.12),
    ];
    let n = cfg.choose(16, 9);
    for (i, a) in round(n, 0.2).enumerate() {
        // straws laid across one another
        let q = |a: f64, r: f64, z: f64| c + v(r * a.cos(), r * a.sin(), z);
        let up = if i % 2 == 0 { 1.0 } else { -1.0 };
        o.push(add(rod(q(a, 2.4, 0.35 * up - 0.2), q(a + 0.75, 2.5, -0.35 * up), t), 0.05));
    }
    for (dx, dy, turn) in [(-0.75, -0.3, 20.0), (0.1, 0.65, 80.0), (0.35, -0.6, 140.0)] {
        o.push(add(Ellipsoid(c + v(dx, dy, 0.2), v(0.62, 0.8, 0.6), rot(12.0, 0.0, turn)), 0.04));
    }
    o.extend(wren(cfg, c + v(1.65, -0.6, 0.35), v(1.0, -0.4, 0.0)));
    o
}

fn mantle() -> Cloth {
    fn folds(a: f64, z: f64) -> f64 {
        0.15 * ((15.0 - z) / 5.0).clamp(0.0, 1.0) * (8.0 * a).cos()
    }
    let rows = vec![
        [8.6, 3.2, 2.95, 0.0, 0.7],
        [12.0, 3.05, 2.5, 0.0, 0.45],
        [15.2, 2.9, 1.9, 0.0, 0.3],
        [16.4, 2.0, 1.6, 0.0, 0.3],
        [17.2, 1.4, 1.35, 0.0, 0.2],
    ];
    Gown { rows, folds, frame: body().trunk }
}

fn clothes(cfg: &Cfg) -> Vec<Op> {
    fn folds(a: f64, z: f64) -> f64 {
        0.1 * ((9.0 - z) / 2.5).clamp(0.0, 1.0) * (6.0 * a + 0.5).cos()
    }
    let b = body();
    let mut o = b.boot(cfg, -1.0, (-1.6, 0.5), 0.35);
    o.extend(b.boot(cfg, 1.0, (1.7, -0.7), 0.3));
    let skirt = Gown { rows: vec![[6.3, 2.85, 2.55, 0.0, 0.0], [8.3, 2.6, 2.25, 0.0, 0.05], [10.2, 2.3, 1.85, 0.0, 0.05]], folds: folds as fn(f64, f64) -> f64, frame: b.stand };
    let hem = leaves(cfg, &skirt, 6.9, (-180.0, 150.0), cfg.choose(12, 8), cfg.pick(0.8, 1.0));
    o.push(add(skirt, 0.12));
    o.extend(hem);
    let j = b.jerkin(0.97, 0.0);
    let mut late = vec![add(j.band(-180.0, 180.0, 9.2, 0.1, cfg.pick(0.42, 0.52)), 0.06)];
    let (p, n) = j.on(0.0, 9.2, 0.45);
    late.push(add(hoop(p, n, 0.55, cfg.pick(0.27, 0.42)), 0.05));
    // lacing down the front
    for z in cfg.choose(vec![10.4, 11.4, 12.4, 13.4], vec![10.8, 12.8]) {
        late.push(add(curve(&j.line(&[(-9.0, z), (0.0, z + 0.25), (9.0, z)], 0.05), &[cfg.pick(0.25, 0.42)]), 0.05));
    }
    // coil of rope at his left hip
    let (p, n) = j.on(62.0, 8.2, 0.55);
    let r = cfg.pick(0.33, 0.46);
    for i in 0..3 {
        let k = i as f64;
        late.push(add(hoop(p - UP * (0.9 + 0.12 * k) + n * (0.42 * k - 0.1), n + UP * (0.12 * k), 1.35 - 0.1 * k, r), 0.05));
    }
    late.push(add(hoop(p + UP * 0.4 + n * 0.3, n.cross(UP), 0.62, r), 0.06));
    // whistle on a cord round his neck
    let end = j.on(-8.0, 12.2, 0.4).0;
    late.push(add(curve(&[j.on(-55.0, 16.1, 0.1).0, j.on(-22.0, 14.2, 0.2).0, end, j.on(14.0, 14.3, 0.2).0, j.on(50.0, 16.1, 0.1).0], &[cfg.pick(0.25, 0.42)]), 0.06));
    late.push(add(Cone(end + UP * 0.2, end - UP * 1.2, 0.4, cfg.pick(0.34, 0.45)), 0.06));
    late.push(sub(Sphere(end - UP * 0.35 + b.trunk.dir(0.0, -0.42, 0.0), 0.17), 0.03));
    o.push(add(j, 0.12));
    o.push(b.neck(0.95));
    o.extend(cloak(cfg, mantle, &[(8.6, 84.0), (13.0, 70.0), (15.4, 52.0), (17.2, 28.0)]));
    let m = mantle();
    o.extend(leaves(cfg, &m, 9.3, (94.0, 266.0), cfg.choose(9, 6), cfg.pick(1.0, 1.2)));
    if !cfg.fdm {
        o.extend(leaves(cfg, &m, 11.2, (100.0, 260.0), 8, 0.9));
    }
    o.extend(late);
    // the bow across his back
    let t = b.trunk;
    o.extend(bow_ops(cfg, t.p(0.4, 3.35, 12.3), t.dir(0.42, 0.0, 1.0), t.dir(0.0, -1.0, 0.0), 14.5, 0.85, t.p(0.4, 2.5, 12.3)));
    o
}

fn head(cfg: &Cfg) -> Vec<Op> {
    let l = body().head;
    let mut o = face(cfg, &l, Mouth::Purse, (0.1, 0.05), (0.35, 0.3), 0.3);
    o.extend(brows(cfg, &l, [(0.5, 0.85), (0.5, 0.95)], 0.17));
    for s in [-1.0, 1.0] {
        // hair at the temples
        o.extend(lock(cfg, &l, &[[s * 0.5, -1.75, 1.7], [s * 1.45, -1.55, 0.9], [s * 1.7, -1.2, -0.5], [s * 1.6, -1.25, -1.7]], [0.0, 1.0, 0.0], 0.28, 2, (0.34, 0.28), 0.1));
    }
    o.extend(hood(cfg, &l, body().trunk.p(0.0, 0.5, 16.0)));
    o.extend(pointed_ears(cfg, &l, [1.75, 0.7, 1.15])); // through slits in the hood
    o
}

/// Right arm round the trunk, left hand beside his mouth.
fn arms(cfg: &Cfg) -> Vec<Op> {
    let b = body();
    let (x, y, r) = TRUNK;
    let c = at(x + 0.5, y - r - 0.22, 17.2);
    let bend = [(12.0, 1.0), (12.0, 1.05), (12.0, 1.0), (13.0, 0.95)];
    let (mut o, ..) = open_arm(cfg, -1.0, b.shoulder(-1.0), c, v(-1.0, 0.12, 0.12), v(0.05, 1.0, 0.0), v(0.1, -1.0, -0.7), bend, 0.0, sleeve_on);
    let l = b.head;
    let (p, ..) = open_arm(cfg, 1.0, b.shoulder(1.0), l.p(1.35, -2.55, -1.75), l.dir(-0.2, -0.45, 1.0), l.dir(-1.0, 0.35, 0.0), b.trunk.dir(0.8, -0.5, -1.0), [(16.0, 1.0), (15.0, 1.05), (15.0, 1.0), (15.0, 0.95)], 0.35, sleeve_on);
    o.extend(p);
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = tree(cfg);
    ops.extend(nest(cfg));
    ops.extend(clothes(cfg));
    ops.extend(head(cfg));
    ops.extend(arms(cfg));
    let crown = body().head.p(0.0, 0.3, 2.8)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.115), DIAM)?, &[("crown", crown)])
}

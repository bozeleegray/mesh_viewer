//! Grove Keeper (#1758), firbolg, Medium NPC, 25 mm base: on his knees, both palms over the ring of old stone, he talks an oak
//! sapling out of the ground. A rabbit waits beside him, very patient, for the salad to be ready.
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::city::brows;
use crate::kits::common::{leaf, mushroom};
use crate::kits::faces::pointed_ears;
use crate::kits::folk::*;
use crate::kits::forest_folk::*;
use crate::kits::kimono::seiza;
use crate::kits::steppe_folk::{turf, TURF};
use crate::sdf::{add, rod, sub, Cone, Ellipsoid, Op, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
/// Middle of the ring stone, where the sapling comes up.
const RING: (f64, f64) = (0.0, -5.8);
/// His seat, on his heels.
const KNEEL: V3 = v(0.0, 3.9, H + TURF - 0.1);

fn body() -> Body {
    Body::sitting(KNEEL + v(0.0, 0.5, 3.2), M3::ID, rot(19.0, 0.0, 0.0), rot(27.0, 0.0, 0.0), 1.02)
}

fn grove(cfg: &Cfg) -> Vec<Op> {
    let mut o = turf(cfg, DIAM, 1758, &[(-8.4, -6.0), (9.4, 1.4), (-9.6, 0.6), (6.6, 7.8), (4.6, -10.0)]);
    let (x, y) = RING;
    let c = at(x, y, 0.0);
    // the ring: a flat torus of stone, cracked once
    o.push(add(Disc(c - UP * 0.2, c + UP * 1.25, 3.75, 0.35), 0.1));
    o.push(sub(Disc(c + UP * 0.55, c + UP * 2.0, 1.95, 0.2), 0.12));
    let w = cfg.pick(0.13, 0.2);
    let n = cfg.choose(9, 7);
    for a in round(n, 0.35) {
        // a spiral in every field, the line of one running into the next
        let (r, m) = (2.86, a.sin_cos());
        let q = c + v(r * m.1, r * m.0, 1.27);
        let line: Vec<V3> = linspace(0.0, 1.75 * TAU, 22).map(|t| { let k = 0.12 + 0.56 * t / (1.75 * TAU); q + v(k * (t + a).cos(), k * (t + a).sin(), 0.0) }).collect();
        o.push(sub(curve(&line, &[w]), 0.03));
    }
    let k = f64::to_radians(-62.0).sin_cos();
    o.push(sub(curve(&[c + v(1.7 * k.1, 1.7 * k.0, 1.3), c + v(2.6 * k.1 + 0.25, 2.6 * k.0, 1.3), c + v(4.0 * k.1, 4.0 * k.0, 1.1)], &[cfg.pick(0.14, 0.22)]), 0.03));
    // loose earth inside, heaved up
    o.push(add(Ellipsoid(c + UP * 0.35, v(1.75, 1.7, 0.85), M3::ID), 0.15));
    for (dx, dy, r) in [(-0.95, 0.35, 0.42), (0.8, 0.75, 0.38), (0.35, -1.05, 0.42), (-0.65, -0.85, 0.36), (1.15, -0.25, 0.36)] {
        o.push(add(Sphere(c + v(dx, dy, 0.8), cfg.pick(r, r + 0.12)), 0.08));
    }
    for (x, y, s) in [(-7.2, 5.2, 1.3), (-6.2, 6.3, 0.95), (-8.1, 4.2, 0.85), (6.9, -7.6, 1.0), (7.7, -6.7, 0.8)] {
        o.extend(mushroom(cfg, at(x, y, TURF - 0.2), v(0.1, -0.1, 1.0), s * cfg.pick(1.0, 1.2)));
    }
    o.extend(litter(cfg, &[(-6.2, -7.8, 20.0), (-3.2, -10.2, 190.0), (8.6, -3.6, 100.0), (-5.8, -2.6, 300.0), (7.6, 4.0, 45.0)], 0.9));
    o
}

/// The sapling: still bent from the acorn it lifts, six leaves already lobed like an oak's.
fn sapling(cfg: &Cfg) -> Vec<Op> {
    let c = at(RING.0, RING.1, 0.9);
    let p = [c - UP * 0.4, c + v(0.25, 0.0, 1.2), c + v(-0.2, 0.05, 2.7), c + v(0.1, 0.0, 4.3), c + v(0.05, 0.0, 5.3)];
    let mut o = vec![add(curve(&p, &[cfg.pick(0.5, 0.6), 0.45, 0.4, cfg.pick(0.32, 0.44)]), 0.12)];
    // the split acorn at its foot, its cup beside it
    o.push(add(Ellipsoid(c + v(0.75, -0.55, 0.3), v(0.55, 0.55, 0.75), rot(35.0, 25.0, 0.0)), 0.06));
    let q = c + v(-0.85, -0.75, 0.15);
    o.push(add(Ellipsoid(q, v(0.6, 0.6, 0.42), rot(-20.0, 0.0, 0.0)), 0.06));
    o.push(sub(Sphere(q + UP * 0.45, 0.42), 0.04));
    let list = [(1, 200.0, 1.5), (2, 20.0, 1.75), (2, 250.0, 1.6), (3, 130.0, 1.6), (3, -40.0, 1.55), (4, 80.0, 1.35)];
    for (i, deg, len) in list {
        let (s, k) = f64::to_radians(deg).sin_cos();
        let d = v(k, s, 0.42).unit();
        let up = UP.perp(d).unit();
        let side = d.cross(up);
        let a = p[i];
        let t = cfg.pick(0.31, 0.46);
        o.push(add(rod(a, a + d * len, t), 0.1));
        for (u, w) in [(0.45, 0.42), (0.72, 0.52), (0.98, 0.42)] {
            // lobes in pairs
            for e in [-1.0, 1.0] {
                o.push(add(Ellipsoid(a + d * (len * u) + side * (0.62 * w * e), v(w, w * 0.8, t), M3([side, d, side.cross(d)])), 0.1));
            }
        }
    }
    o
}

/// The staff he has put into the ground behind him: a root that has never been cut straight, moss and a bird's feather on it.
fn staff(cfg: &Cfg) -> Vec<Op> {
    let p = [at(-6.9, 0.9, -0.3), at(-6.5, 1.2, 4.0), at(-7.1, 1.6, 8.5), at(-6.4, 1.7, 13.0), at(-6.7, 1.5, 16.2)];
    let r = cfg.r_haft(0.55);
    let mut o = vec![root(cfg, &p, &[r + 0.3, r + 0.1, r, r, r + 0.15], 1759)];
    // crook, and a side branch with leaves
    let e = p[4];
    o.push(add(curve(&[e - UP * 0.4, e + v(-0.4, 0.0, 1.6), e + v(0.5, -0.1, 3.0), e + v(2.0, -0.2, 2.9), e + v(2.5, -0.2, 1.6), e + v(1.6, -0.2, 0.9)], &[r + 0.1, r + 0.1, 0.55, 0.5, 0.42, cfg.pick(0.3, 0.45)]), 0.12));
    o.push(add(curve(&[p[3], p[3] + v(-0.9, -0.2, 1.1), p[3] + v(-1.7, -0.3, 1.4)], &[0.45, 0.38, cfg.pick(0.3, 0.45)]), 0.12));
    for (q, d) in [(p[3] + v(-1.6, -0.3, 1.4), v(-1.0, 0.0, 0.5)), (p[3] + v(-1.1, -0.3, 1.1), v(-0.5, 0.0, -1.0)), (e + v(0.2, -0.1, 2.7), v(-0.4, 0.0, 1.0)), (e + v(2.0, -0.2, 2.8), v(0.9, 0.0, 0.8))] {
        o.extend(leaf(cfg, q, v(0.0, -1.0, 0.25), d, 0.8));
    }
    for z in [6.2, 10.6] {
        let q = mix(p[(z / 4.4) as usize], p[(z / 4.4) as usize + 1], 0.45);
        o.push(add(Ellipsoid(q, v(r + 0.35, r + 0.3, 0.9), M3::ID), 0.2)); // moss
    }
    o
}

fn mantle() -> Cloth {
    fn folds(a: f64, z: f64) -> f64 {
        0.2 * ((14.0 - z) / 7.0).clamp(0.0, 1.0) * (7.0 * a).cos()
    }
    // at 6.1 it reaches the ground
    let rows = vec![
        [5.7, 4.5, 3.7, 0.0, 0.75],
        [9.5, 3.8, 3.0, 0.0, 0.75],
        [13.0, 3.55, 2.55, 0.0, 0.45],
        [15.3, 3.35, 2.1, 0.0, 0.35],
        [16.4, 2.2, 1.75, 0.0, 0.35],
        [17.4, 1.6, 1.55, 0.0, 0.3],
    ];
    Gown { rows, folds, frame: body().trunk }
}

fn clothes(cfg: &Cfg) -> Vec<Op> {
    let b = body();
    let mut o = seiza(cfg, &Local(KNEEL, M3::ID, 1.0));
    let j = b.jerkin(1.14, 0.2);
    let mut late = vec![add(j.band(-180.0, 180.0, 9.9, 0.1, cfg.pick(0.5, 0.58)), 0.06)];
    for a in cfg.choose(vec![-60.0, -30.0, 0.0, 30.0, 60.0], vec![-40.0, 0.0, 40.0]) {
        late.push(add(Sphere(j.on(a, 9.9, 0.5).0, cfg.pick(0.3, 0.42)), 0.04)); // acorns on the belt
    }
    // seed pouch, open, seeds running out of a corner
    let (p, n) = j.on(74.0, 9.0, 0.9);
    late.push(add(Ellipsoid(p - UP * 0.5, v(1.2, 1.0, 1.35), basis(UP, n)), 0.1));
    late.push(add(hoop(p + UP * 0.75, UP + n * 0.3, 0.72, cfg.pick(0.32, 0.44)), 0.08));
    late.push(sub(Sphere(p + UP * 1.15 + n * 0.15, 0.55), 0.05));
    for (u, w) in [(0.2, 0.7), (-0.25, 0.75)] {
        late.push(add(Sphere(p + UP * w + n * u, cfg.pick(0.32, 0.44)), 0.03));
    }
    // open collar, laced
    for z in cfg.choose(vec![13.2, 14.2, 15.2], vec![13.6, 15.0]) {
        late.push(add(curve(&j.line(&[(-9.0, z), (0.0, z - 0.3), (9.0, z)], 0.05), &[cfg.pick(0.27, 0.42)]), 0.05));
    }
    o.push(add(j, 0.2));
    o.push(b.neck(1.12));
    o.extend(cloak(cfg, mantle, &[(5.7, 102.0), (10.0, 92.0), (14.0, 66.0), (16.2, 46.0), (17.4, 32.0)]));
    let m = mantle();
    for (i, z) in cfg.choose(vec![6.9, 8.5, 10.1, 11.7, 13.3, 14.9], vec![7.2, 9.6, 12.0, 14.4]).into_iter().enumerate() {
        let k = if i % 2 == 0 { 0.0 } else { 9.0 };
        let a = 110.0 - 4.0 * (z - 6.9);
        o.extend(leaves(cfg, &m, z, (a + k, 351.0 - a + k), cfg.choose(9, 6), cfg.pick(1.15, 1.5)));
    }
    // moss and a toadstool have settled on his left shoulder
    let (p, n) = m.on(98.0, 15.6, 0.0);
    o.push(add(Ellipsoid(p, v(1.2, 1.0, 0.5), basis(n + UP, v(0.0, 1.0, 0.0))), 0.2));
    o.extend(mushroom(cfg, p + n * 0.15, n * 0.5 + UP, cfg.pick(1.0, 1.2)));
    o.extend(mushroom(cfg, p + v(-0.1, 0.85, -0.05), n * 0.7 + UP, cfg.pick(0.75, 1.0)));
    o.extend(late);
    o
}

fn head(cfg: &Cfg) -> Vec<Op> {
    let l = body().head;
    let mut o = face(cfg, &l, Mouth::Purse, (0.0, -0.17), (0.75, 0.48), 0.0);
    // broad, flat nose of a firbolg and heavy brows
    o.push(add(l.ell([0.0, -2.35, -0.35], [0.62, 0.55, 0.75]), 0.2));
    o.extend(brows(cfg, &l, [(0.72, 0.98), (0.72, 0.98)], 0.3));
    o.extend(wrinkles(cfg, &l));
    o.extend(pointed_ears(cfg, &l, [2.6, 0.7, -0.35]));
    // hair: thick, shaggy, a crown of ivy pressed into it
    o.push(add(l.ell([0.0, 0.4, 0.6], [2.05, 2.05, 2.05]), 0.1));
    o.extend(fall(cfg, &l, [0.0, 2.5, -1.6], [0.0, 2.9, -3.6], 1.35));
    for s in [-1.0, 1.0] {
        for (x, y) in [(0.45, -1.45), (1.15, -1.05)] {
            o.extend(lock(cfg, &l, &[[s * 0.7 * x, y + 0.9, 2.45], [s * x, y - 0.25, 2.1], [s * (x + 0.75), y - 0.05, 1.0]], [0.3 * s, 1.0, 0.0], 0.3, 2, (0.42, 0.29), 0.1));
        }
    }
    let ring: Vec<V3> = linspace(0.0, 360.0, 13).map(|a| { let (s, c) = a.to_radians().sin_cos(); l.p(2.2 * s, 0.4 - 2.25 * c, 1.35 + 0.25 * c) }).collect();
    let mid = l.p(0.0, 0.4, 0.9);
    o.extend(ivy(cfg, &ring, move |p| p - mid, 0.62));
    // beard of moss: tufts over a full bib, a small fern leaf in it
    o.push(add(l.ell([0.0, -1.45, -2.45], [1.65, 1.0, 1.5]), 0.25));
    for (row, (z, k)) in [(-1.75, 1.0), (-2.6, 1.0), (-3.4, 0.85)].into_iter().enumerate() {
        for x in linspace(-1.35 * k, 1.35 * k, cfg.choose(5, 3)) {
            let x = x + if row % 2 == 0 { 0.0 } else { 0.18 };
            let y = -2.25 + 0.38 * x * x;
            o.extend(lock(cfg, &l, &[[x, y + 0.3, z + 0.3], [1.08 * x, y - 0.22, z - 0.45], [x, y + 0.05, z - 1.35]], [1.0, 0.0, 0.0], 0.33, 3, (0.4, 0.29), 0.14));
        }
    }
    for s in [-1.0, 1.0] {
        o.extend(lock(cfg, &l, &[[s * 0.2, -2.55, -1.0], [s * 1.0, -2.35, -1.3], [s * 1.7, -1.9, -2.2]], [0.0, 0.0, 1.0], 0.28, 2, (0.4, 0.3), 0.08));
    }
    o.extend(leaf(cfg, l.p(0.55, -2.55, -2.7), l.dir(0.2, -1.0, 0.2), l.dir(0.7, 0.0, -1.0), 0.65));
    o
}

/// Bare forearms, palms down over the leaves, the fingers spread and a little raised.
fn arms(cfg: &Cfg) -> Vec<Op> {
    let b = body();
    let rolled: Sleeve = |c, [sh, e, w]| sleeved(c, sh, e, w, 1.05);
    let mut o = Vec::new();
    for s in [-1.0, 1.0] {
        let c = at(2.15 * s, RING.1 + 0.9, 7.9);
        let (p, e, w) = open_arm(cfg, s, b.shoulder(s), c, v(-0.42 * s, -1.0, 0.12), v(-0.35 * s, 0.05, -1.0), v(0.9 * s, 0.1, -0.7), [(-5.0, 1.1), (3.0, 1.15), (4.0, 1.1), (8.0, 1.05)], 0.0, rolled);
        o.extend(p);
        // a tendril wound round the wrist
        let d = (w - e).unit();
        let m = basis(d, UP);
        let line: Vec<V3> = linspace(0.0, 2.0 * TAU, 20).map(|t| mix(e, w, 0.42 + 0.045 * t) + (m.0[0] * t.cos() + m.0[1] * t.sin()) * (0.98 - 0.02 * t)).collect();
        o.push(add(curve(&line, &[cfg.pick(0.27, 0.4)]), 0.05));
        o.push(add(Cone(w, c, 0.66, 0.62), 0.15));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = grove(cfg);
    ops.extend(sapling(cfg));
    ops.extend(staff(cfg));
    ops.extend(rabbit(cfg, &Local(at(6.5, -4.4, TURF - 0.05), rot(0.0, 0.0, -72.0), 1.0)));
    ops.extend(clothes(cfg));
    ops.extend(head(cfg));
    ops.extend(arms(cfg));
    let crown = body().head.p(0.0, 0.05, 2.6)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.115), DIAM)?, &[("crown", crown)])
}

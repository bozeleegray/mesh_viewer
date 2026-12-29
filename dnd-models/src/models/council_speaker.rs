//! Council Speaker (#1765), half-elf, Medium NPC, 25 mm base: she has struck the speaking staff down on the root and raised her
//! hand: silence, all of you. All are silent but one, and that one sits in the speaker's own chair: a frog.
use crate::geom::{basis, linspace, rot, v, UP, V3};
use crate::kits::city::{sole, talking};
use crate::kits::common::{leaf, mushroom};
use crate::kits::faces::{pointed_ears, woman, Woman};
use crate::kits::folk::*;
use crate::kits::forest_folk::*;
use crate::kits::fungus::bracket;
use crate::kits::rustic::Hold;
use crate::kits::steppe_folk::{turf, TURF};
use crate::sdf::{add, rod, sub, Cone, Ellipsoid, Op, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
/// Top of the root she stands on.
const STEP: f64 = 1.9;
/// The chair: middle of the stump, its radius and height.
const SEAT: (f64, f64, f64, f64) = (6.5, -3.4, 2.8, 4.3);

fn body() -> Body {
    Body::new(at(-0.9, 1.4, STEP), rot(0.0, 0.0, 10.0), rot(1.0, 0.0, 6.0), rot(5.0, 0.0, 26.0), 0.93)
}
/// The staff: a point at height z over the ground.
fn staff(z: f64) -> V3 {
    let b = body();
    let g = b.trunk.p(-4.7, -3.0, 13.2);
    mix(at(-5.5, -2.5, 0.0), g, z / (g[2] - H))
}

fn hall(cfg: &Cfg) -> Vec<Op> {
    let mut o = turf(cfg, DIAM, 1765, &[(-8.8, 5.2), (1.6, -9.6), (9.4, 3.4)]);
    // the great root, worn flat where speakers have stood, and its side roots
    o.push(root(cfg, &[at(-9.6, 4.0, -0.6), at(-4.0, 2.6, -0.4), at(1.0, 1.2, -0.45), at(5.6, 2.6, -0.5), at(8.0, 6.0, -0.9)], &[2.0, 2.5, 2.55, 2.2, 1.5], 1765));
    o.push(add(Disc(at(-0.9, 1.2, 0.0), at(-0.9, 1.2, STEP + 0.05), 3.3, 0.3), 0.3));
    o.push(root(cfg, &[at(-4.6, 1.2, 0.7), at(-7.6, -0.8, 0.7), at(-9.6, -4.0, -0.2)], &[1.1, 0.95, 0.6], 1766));
    o.push(root(cfg, &[at(-1.6, -0.6, 0.9), at(-1.8, -4.6, 0.7), at(-3.8, -8.8, -0.2)], &[1.1, 0.85, 0.5], 1767));
    // the place where the staff strikes is worn hollow
    o.push(sub(Sphere(staff(0.9) + UP * 0.6, 0.8), 0.15));
    for (x, y, s) in [(3.0, -6.8, 1.3), (1.7, -7.6, 0.95), (3.3, -8.4, 0.85), (-6.8, 6.6, 1.1), (-5.6, 7.4, 0.85)] {
        o.extend(mushroom(cfg, at(x, y, TURF - 0.2), v(0.12, -0.1, 1.0), s * cfg.pick(1.0, 1.2)));
    }
    o.extend(litter(cfg, &[(-6.4, -6.4, 210.0), (0.6, -5.0, 60.0), (3.8, 6.6, 140.0), (-0.6, 7.4, 20.0)], 0.9));
    o
}

/// Carved stump with a back, and the frog on it.
fn chair(cfg: &Cfg) -> Vec<Op> {
    let (x, y, r, h) = SEAT;
    let c = at(x, y, 0.0);
    let turn = rot(0.0, 0.0, -14.0);
    let l = Local(c, turn, 1.0);
    let mut o = vec![root(cfg, &[at(x, y, -0.4), at(x, y, 0.5 * h), at(x, y, h - 1.2)], &[r + 0.35, r - 0.1, r - 0.1], 1768)];
    o.push(add(Disc(l.p(0.0, 0.0, h - 1.4), l.p(0.0, 0.0, h), r + 0.1, 0.2), 0.08));
    // year rings on the seat
    for q in cfg.choose(vec![1.9, 2.4], vec![2.2]) {
        o.push(sub(hoop(l.p(0.0, 0.0, h + 0.02), UP, q, cfg.pick(0.1, 0.17)), 0.03));
    }
    // the back: what was left standing of the trunk, with a carved leaf
    for a in linspace(-52.0, 52.0, 7) {
        let (s, k) = f64::to_radians(a).sin_cos();
        let q = |z: f64| l.p((r - 0.45) * s, (r - 0.45) * k, z);
        let top = h + 4.6 - 1.7 * (a / 52.0).powi(2) + if (a / 17.3).round() as i64 % 2 == 0 { 0.35 } else { -0.2 };
        o.push(add(Cone(q(h - 0.6), q(top), 0.72, 0.52), 0.15));
    }
    let f = l.p(0.0, r - 1.15, h + 2.6);
    let front = l.dir(0.0, -1.0, 0.0);
    o.push(add(Ellipsoid(f, v(1.0, 0.42, 1.35), turn), 0.08));
    if !cfg.fdm {
        o.push(sub(rod(f + front * 0.45 - UP * 1.1, f + front * 0.45 + UP * 1.0, 0.1), 0.03));
        for s in [-1.0, 1.0] {
            for z in [-0.6, 0.0, 0.5] {
                o.push(sub(rod(f + front * 0.44 + UP * z, f + front * 0.34 + l.dir(s * 0.65, 0.0, 0.0) + UP * (z + 0.4), 0.08), 0.03));
            }
        }
    }
    // stubs of roots, a bracket fungus on the side
    for (a, k) in [(-150.0, 1.0), (-70.0, 0.9), (20.0, 0.9)] {
        let (s, q) = f64::to_radians(a).sin_cos();
        let d = v(q, s, 0.0);
        o.push(root(cfg, &[c + d * (r - 0.4) + UP * 0.9, c + d * (r + 0.7) + UP * 0.4, c + d * (r + 1.7) - UP * 0.3], &[0.85 * k, 0.65 * k, 0.45], 1770 + k as u64));
    }
    let n = l.dir(-0.55, -0.8, 0.0);
    bracket(cfg, c + n * (r - 0.05) + UP * 2.3, n, 1.0, &mut o);
    o.extend(frog(cfg, &Local(l.p(0.0, -0.75, h - 0.05), turn * rot(0.0, 0.0, -20.0), 1.05)));
    o
}

fn dress() -> Cloth {
    fn folds(a: f64, z: f64) -> f64 {
        0.16 * ((9.5 - z) / 7.0).clamp(0.0, 1.0) * (7.0 * a + 0.4 * (3.0 * a).sin()).cos()
    }
    let rows = vec![[0.35, 3.05, 2.85, 0.0, 0.0], [4.0, 2.75, 2.5, 0.0, 0.1], [8.0, 2.45, 2.1, 0.0, 0.1], [10.2, 1.95, 1.65, 0.0, 0.05]];
    Gown { rows, folds, frame: body().stand }
}

fn mantle() -> Cloth {
    fn folds(a: f64, z: f64) -> f64 {
        0.22 * ((14.0 - z) / 11.0).clamp(0.0, 1.0) * (7.0 * a).cos()
    }
    let rows = vec![
        [0.5, 3.9, 3.7, 0.0, 0.95],
        [7.0, 3.35, 2.95, 0.0, 0.75],
        [12.6, 2.95, 2.3, 0.0, 0.45],
        [15.3, 2.75, 1.8, 0.0, 0.3],
        [16.4, 1.85, 1.45, 0.0, 0.3],
        [17.3, 1.4, 1.35, 0.0, 0.25],
    ];
    Gown { rows, folds, frame: body().trunk }
}

fn clothes(cfg: &Cfg) -> Vec<Op> {
    let b = body();
    let (k, g) = (dress(), b.jerkin(0.86, 0.0));
    let mut o = Vec::new();
    for s in [-1.0, 1.0] {
        o.extend(shoe(b.stand.p(1.15 * s, -1.3, sole(0.9)), b.stand.dir(0.2 * s, -1.0, 0.0), 0.9));
    }
    let mut late = vec![add(k.band(-180.0, 180.0, 0.75, 0.0, cfg.pick(0.32, 0.45)), 0.05)];
    // girdle with long ends, a clasp shaped as a leaf
    for z in [9.3, 9.95] {
        late.push(add(g.band(-180.0, 180.0, z, 0.1, cfg.pick(0.34, 0.45)), 0.06));
    }
    let q = |a: f64, z: f64| k.on(a, z, 0.2).0;
    for (a, z) in [(-5.0, 3.6), (7.0, 4.6)] {
        late.push(add(curve(&[g.on(0.0, 9.6, 0.2).0, q(0.4 * a, 8.0), q(a, 6.2), q(a, z)], &[0.36, 0.38, 0.4, cfg.pick(0.42, 0.5)]), 0.08));
        late.push(add(Sphere(q(a, z - 0.3), 0.52), 0.06));
    }
    late.extend(leaf(cfg, g.on(0.0, 10.4, 0.3).0, g.on(0.0, 9.6, 0.0).1, UP * -1.0, 0.95));
    // scroll tube on a strap over her right shoulder
    let (a, e) = (g.on(-62.0, 9.2, 1.1).0, g.on(-34.0, 5.4, 1.9).0);
    let d = (e - a).unit();
    late.push(add(Disc(a - d * 0.8, e, 0.78, 0.15), 0.06));
    for p in [a - d * 0.5, e - d * 0.4] {
        late.push(add(hoop(p, d, 0.78, cfg.pick(0.27, 0.4)), 0.05));
    }
    late.push(add(curve(&[a, g.on(-40.0, 11.5, 0.35).0, g.on(0.0, 13.6, 0.3).0, g.on(38.0, 15.4, 0.3).0], &[cfg.pick(0.3, 0.44)]), 0.08));
    o.push(add(k, 0.1));
    o.push(add(g, 0.12));
    o.push(b.neck(0.88));
    o.extend(cloak(cfg, mantle, &[(0.5, 62.0), (9.0, 66.0), (14.0, 58.0), (16.0, 44.0), (17.3, 30.0)]));
    let m = mantle();
    o.extend(leaves(cfg, &m, 1.55, (68.0, 292.0), cfg.choose(15, 10), cfg.pick(1.0, 1.25)));
    if !cfg.fdm {
        o.extend(leaves(cfg, &m, 3.0, (75.0, 285.0), 13, 0.85));
    }
    // leaves down both edges, a vine up the back
    for s in [-1.0, 1.0] {
        for z in cfg.choose(vec![4.8, 6.4, 8.0, 9.6, 11.2], vec![5.6, 8.0, 10.4]) {
            let a = s * 72.0;
            let (p, n) = m.on(a, z, 0.05);
            o.extend(leaf(cfg, p, n, UP * -0.8 + UP.cross(n) * (0.8 * s), 0.75));
        }
        late.push(add(Ellipsoid(m.on(s * 47.0, 15.6, 0.2).0, v(0.62, 0.62, 0.5), basis(m.on(s * 47.0, 15.6, 0.0).1, UP)), 0.06));
    }
    late.push(add(curve(&[m.on(-47.0, 15.6, 0.25).0, b.trunk.p(-0.7, -2.2, 14.9), b.trunk.p(0.7, -2.2, 14.9), m.on(47.0, 15.6, 0.25).0], &[cfg.pick(0.27, 0.42)]), 0.08));
    let vine = m.line(&[(180.0, 3.4), (172.0, 5.6), (187.0, 8.0), (174.0, 10.4), (184.0, 12.6)], 0.05);
    let axis = b.trunk;
    o.extend(ivy(cfg, &vine, move |p| { let q = axis.local(p); axis.dir(q[0], q[1], 0.0) }, 0.7));
    o.extend(late);
    o
}

fn head(cfg: &Cfg) -> Vec<Op> {
    let l = body().head;
    let who = Woman { look: (0.12, -0.05), brows: [0.0, 0.18], nose: (0.5, 0.25), broad: 0.98, mouth: [[-0.4, -2.0, -1.32], [-0.2, -2.05, -1.32], [0.2, -2.05, -1.32], [0.4, -2.0, -1.32]] };
    let mut o = woman(cfg, &l, &who);
    o.extend(talking(cfg, &l, 0.42, 0.33));
    o.extend(pointed_ears(cfg, &l, [0.95, 0.4, 0.75]));
    o.extend(fall(cfg, &l, [0.0, 2.55, -2.2], [0.0, 3.05, -6.8], 1.35));
    // circlet: two twigs wound round each other, buds and leaves standing up
    let ring = |a: f64, up: f64, out: f64| [(1.98 + out) * a.sin(), 0.35 - (2.22 + out) * a.cos(), 1.05 + 0.2 * a.cos() + up];
    for k in [0.0, 0.5] {
        let p: Vec<[f64; 3]> = linspace(0.0, TAU, 41).map(|a| { let (s, c) = (7.0 * a + TAU * k).sin_cos(); ring(a, 0.2 * s, 0.13 * c) }).collect();
        o.push(add(l.tube(&p, &[cfg.pick(0.27, 0.4)]), 0.05));
    }
    for a in cfg.choose(vec![-70.0, -35.0, 0.0, 35.0, 70.0, 125.0, 180.0, 235.0], vec![-50.0, 0.0, 50.0, 180.0]) {
        let p = ring(f64::to_radians(a), 0.1, 0.05);
        let (s, c) = f64::to_radians(a).sin_cos();
        let big = if a == 0.0 { 0.9 } else { 0.68 };
        o.extend(leaf(cfg, l.p(p[0], p[1], p[2]), l.dir(s, -c, 0.0), l.dir(0.35 * s, -0.3 * c, 1.0), cfg.pick(big, big + 0.15)));
    }
    o
}

/// The staff with its hand, and the hand that asks for silence.
fn arms(cfg: &Cfg) -> Vec<Op> {
    let b = body();
    let robe: Sleeve = |c, j| wide_sleeve_on(c, j, 0.6, j[2] + (j[2] - j[1]).unit() * 0.4, 1.7, c.pick(0.55, 0.75));
    let r = cfg.r_haft(0.5);
    let top = 23.5;
    let d = (staff(20.0) - staff(0.0)).unit();
    let mut o = vec![add(curve(&[staff(0.3), staff(6.0) + v(0.15, 0.1, 0.0), staff(13.5), staff(19.0) + v(-0.15, 0.0, 0.0), staff(top)], &[r + 0.12, r, r, r, r + 0.1]), 0.05)];
    o.push(add(Sphere(staff(0.5), r + 0.28), 0.1));
    for z in cfg.choose(vec![4.5, 9.0, 17.5, 20.5], vec![5.0, 18.5]) {
        o.push(add(Sphere(staff(z), r + 0.17), 0.15)); // knots
    }
    // the head grows into a ring round a bell
    let c = staff(top + 2.1);
    let side = v(1.0, 0.0, 0.0).perp(d).unit();
    let ring: Vec<V3> = linspace(-0.92, 0.75, 12).map(|t| { let (s, k) = (t * TAU / 2.0).sin_cos(); c + (side * s - d * k) * (1.75 + 0.12 * t) }).collect();
    o.push(add(curve(&ring, &[cfg.pick(0.32, 0.45), 0.48, 0.42, cfg.pick(0.3, 0.45)]), 0.1));
    o.push(add(curve(&[ring[0], mix(ring[0], ring[11], 0.5) + d * 0.3, ring[11]], &[cfg.pick(0.3, 0.44)]), 0.08));
    o.push(add(rod(c + d * 1.8, c + d * 0.4, cfg.pick(0.27, 0.42)), 0.05));
    o.push(add(Cone(c + d * 0.45, c - d * 0.55, 0.42, 0.78), 0.08));
    o.push(add(Sphere(c - d * 0.85, cfg.pick(0.34, 0.42)), 0.08));
    for (i, s) in [(2, 1.0), (5, 1.0), (8, 1.0), (11, 1.0)] {
        let q = (ring[i] - c).unit();
        o.extend(leaf(cfg, ring[i], v(0.0, -1.0, 0.0), q + d * 0.5 * s, 0.8));
    }
    let hold = Hold { c: b.trunk.p(-4.7, -3.0, 13.2), axis: d, rh: r, out: b.shoulder(-1.0) - b.trunk.p(-4.7, -3.0, 13.2), thumb: 1.0 };
    o.extend(holding(cfg, b.shoulder(-1.0), hold, b.trunk.dir(-0.8, 0.5, -1.0), robe).0);
    let up = [(4.0, 1.05), (3.0, 1.1), (3.0, 1.05), (4.0, 1.0)];
    o.extend(open_arm(cfg, 1.0, b.shoulder(1.0), b.trunk.p(4.5, -3.1, 18.6), b.trunk.dir(0.12, -0.05, 1.0), b.trunk.dir(0.1, -1.0, 0.05), b.trunk.dir(0.7, 0.2, -1.0), up, 0.0, robe).0);
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = hall(cfg);
    ops.extend(chair(cfg));
    ops.extend(clothes(cfg));
    ops.extend(head(cfg));
    ops.extend(arms(cfg));
    let crown = body().head.p(0.0, 0.05, 2.3)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.115), DIAM)?, &[("crown", crown)])
}

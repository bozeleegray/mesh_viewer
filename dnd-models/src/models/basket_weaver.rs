//! Basket Weaver (#1770), satyr, Medium NPC, 25 mm base: the best way to see whether a basket sits right is to sit in it. She has
//! woven the wall up all round herself and bends the next withy over her head; how she gets out is a question for later. A
//! dormouse sleeps on her material.
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::common::leaf;
use crate::kits::faces::{woman, Woman};
use crate::kits::folk::*;
use crate::kits::forest_folk::*;
use crate::kits::rustic::{basket, basket_in, Hold};
use crate::kits::satyr::hoof_ops;
use crate::kits::steppe_folk::{turf, TURF};
use crate::sdf::{add, rod, sub, Cone, Ellipsoid, Op, Sphere};
use crate::{figure, union, Built, Cfg, Result};

const DIAM: f64 = 25.0;
/// The basket: middle of its foot, radius there, height, growth of the radius with the height.
const FOOT: V3 = v(0.3, 1.9, H + TURF - 0.1);
const R: f64 = 4.1;
const TALL: f64 = 5.9;
const FLARE: f64 = 0.14;

fn body() -> Body {
    Body::sitting(FOOT + v(0.0, -0.6, 4.5), rot(0.0, 0.0, -6.0), rot(-3.0, 0.0, 0.0), rot(-17.0, 5.0, 10.0), 0.93)
}
/// The withy over her head: from the wall behind her left shoulder through both hands to its free end.
fn withy() -> [V3; 7] {
    let z = FOOT[2] - H;
    [at(5.0, 3.0, z + TALL - 1.2), at(6.6, 2.3, z + 9.4), at(5.9, 0.2, z + 15.4), at(3.2, -1.3, z + 18.6), at(-0.4, -1.7, z + 19.9), at(-3.9, -1.6, z + 18.0), at(-6.6, -1.2, z + 13.6)]
}

fn woven(cfg: &Cfg) -> Vec<Op> {
    let l = Local(FOOT, M3::ID, 1.0);
    let mut o = basket_in(cfg, &l, R, TALL, FLARE);
    // room inside for her
    o.push(sub(Disc(l.p(0.0, 0.0, 2.6), l.p(0.0, 0.0, TALL + 1.5), R - 0.55, 0.4), 0.1));
    // stakes that wait for the next rows
    let rim = R + FLARE * TALL;
    for (i, deg) in linspace(-38.0, 218.0, cfg.choose(15, 10)).enumerate() {
        let (s, c) = deg.to_radians().sin_cos();
        let q = |k: f64, z: f64| l.p(k * c, k * s, z);
        let h = 3.4 + 1.3 * (i as f64 * 2.3).sin().abs() + if (30.0..150.0).contains(&deg) { 1.2 } else { 0.0 };
        let r = cfg.pick(0.32, 0.48);
        o.push(add(curve(&[q(rim - 0.35, TALL - 1.0), q(rim + 0.1, TALL + 0.5 * h), q(rim + 0.75, TALL + h)], &[r + 0.05, r, r]), 0.06));
    }
    // two rows of the new round, not yet beaten down
    for (z, a0, a1) in [(TALL + 0.75, -30.0, 212.0), (TALL + 1.45, 10.0, 150.0)] {
        let line: Vec<V3> = linspace(a0, a1, 40).map(|a| { let (s, c) = a.to_radians().sin_cos(); let k = rim + 0.1 + 0.33 * (a.to_radians() * 9.8).cos(); l.p(k * c, k * s, z + 0.1 * (0.1 * a).sin()) }).collect();
        o.push(add(curve(&line, &[cfg.pick(0.32, 0.46)]), 0.06));
    }
    o
}

/// The bundle of withies with the knife in it, the dormouse, and two finished baskets one in the other.
fn material(cfg: &Cfg) -> Vec<Op> {
    let mut o = turf(cfg, DIAM, 1770, &[(9.6, 0.8), (-9.0, 4.2), (1.6, -9.8), (-4.6, 8.6)]);
    let (a, b) = (at(-10.0, -2.2, TURF + 1.0), at(-3.7, -9.2, TURF + 1.0));
    let d = (b - a).unit();
    let m = basis(d, UP);
    o.push(add(rod(a + d * 1.0, b - d * 1.0, 0.95), 0.1));
    let r = cfg.pick(0.38, 0.5);
    let n = cfg.choose(11, 7);
    for (i, t) in round(n, 0.2).enumerate() {
        let e = (m.0[0] * t.cos() + m.0[1] * t.sin()) * 0.98;
        let k = 0.45 * ((i * 5) % 7) as f64 / 7.0;
        o.push(add(curve(&[a + e * 1.15 - d * (0.1 - k), mix(a, b, 0.5) + e, b + e * 1.2 + d * (0.3 - k)], &[r, r, 0.9 * r]), 0.06));
    }
    for t in [0.22, 0.8] {
        o.push(add(hoop(mix(a, b, t), d, 1.36, cfg.pick(0.32, 0.45)), 0.06));
    }
    o.extend(dormouse(cfg, &Local(mix(a, b, 0.52) + UP * 1.15, rot(0.0, 0.0, 28.0), 1.1)));
    // knife, stuck into the bundle
    let k = mix(a, b, 0.12) + UP * 0.9;
    let u = v(-0.12, 0.1, 1.0).unit();
    o.push(add(Ellipsoid(k + u * 0.75, v(cfg.pick(0.3, 0.46), 0.55, 1.4), basis(u, d)), 0.05));
    o.push(add(rod(k + u * 1.8, k + u * 3.7, cfg.r_haft(0.47)), 0.06));
    o.push(add(hoop(k + u * 1.8, u, 0.42, cfg.pick(0.27, 0.36)), 0.04));
    // small baskets, hazelnuts in the upper one: half of them are shells
    let c = at(7.2, -5.6, TURF - 0.1);
    o.extend(basket(cfg, c, 1.95, 2.5));
    o.extend(basket_in(cfg, &Local(c + v(0.1, 0.0, 1.45), rot(5.0, -7.0, 40.0), 1.0), 1.65, 2.5, 0.12));
    for (x, y, z) in [(-0.6, -0.5, 3.35), (0.6, -0.3, 3.4), (0.0, 0.65, 3.35), (0.1, -0.1, 3.85)] {
        o.push(add(Sphere(c + v(x, y, z), 0.62), 0.05));
        o.push(add(Cone(c + v(x, y, z), c + v(x + 0.1, y - 0.1, z + 0.78), 0.4, cfg.pick(0.24, 0.4)), 0.05));
    }
    for (x, y) in [(-1.4, -9.7), (3.6, -8.6), (4.4, -7.6)] {
        // empty halves
        o.push(add(Sphere(at(x, y, TURF + 0.2), 0.6), 0.06));
        o.push(sub(Sphere(at(x, y, TURF + 0.65), 0.45), 0.03));
    }
    o.extend(litter(cfg, &[(-7.8, 1.8, 30.0), (8.6, 4.4, 200.0), (6.4, 7.6, 100.0), (-7.2, 6.4, 330.0)], 0.9));
    o
}

/// Goat's legs over the rim, the hooves dangling before the wall.
fn legs(cfg: &Cfg) -> Vec<Op> {
    let b = body();
    let mut o = Vec::new();
    let front = FOOT[1] - (R + FLARE * TALL);
    let z = FOOT[2] - H;
    let mut cuts = Vec::new();
    for s in [-1.0, 1.0] {
        let knee = at(0.3 + 1.75 * s, front - 0.7, z + TALL + 1.5);
        let hock = at(0.3 + 1.9 * s + 0.2, front - 1.45 - 0.2 * s, z + 3.9 + 0.5 * s);
        let fet = at(0.3 + 1.75 * s + 0.2, front - 2.1 - 0.3 * s, z + 2.35 + 0.6 * s);
        o.push(add(union![0.5; Cone(b.hip(s), knee, 1.75, 1.3), Cone(knee, hock, 1.25, 0.72), Cone(hock, fet, 0.68, 0.6)], 0.25));
        let end = fet + v(0.0, -0.5, -1.5);
        let (hoof, cleft) = hoof_ops(cfg, fet, end, v(0.0, -1.0, 0.0));
        o.extend(hoof);
        cuts.push(cleft);
        // wool in tufts that hang from thigh and shin
        let n = cfg.choose(9, 5);
        for (row, (p, r)) in [(mix(b.hip(s), knee, 0.72), 1.42), (knee, 1.28), (mix(knee, hock, 0.45), 1.0), (mix(knee, hock, 0.9), 0.75)].into_iter().enumerate() {
            for i in 0..n {
                let a = std::f64::consts::TAU * (i as f64 + 0.5 * (row % 2) as f64) / n as f64;
                let e = if row < 2 { v(a.cos(), 0.35 * a.sin(), 0.8 * a.sin()) } else { v(a.cos(), a.sin(), 0.1) };
                let q = p + e * (r - 0.15);
                let down = v(0.0, if row < 1 { -0.6 } else { -0.1 }, -1.0);
                o.push(add(curve(&[q, q + down * 0.6 + e * 0.25, q + down * 1.3 + e * 0.12], &[cfg.pick(0.42, 0.52), 0.4, cfg.pick(0.26, 0.45)]), 0.12));
            }
        }
    }
    o.extend(cuts);
    o
}

fn shawl() -> Cloth {
    fn folds(a: f64, z: f64) -> f64 {
        0.13 * ((15.5 - z) / 3.0).clamp(0.0, 1.0) * (9.0 * a).cos()
    }
    let rows = vec![[11.6, 2.9, 2.45, 0.0, 0.35], [13.8, 2.85, 2.2, 0.0, 0.3], [15.4, 2.75, 1.8, 0.0, 0.3], [16.4, 1.85, 1.45, 0.0, 0.3], [17.1, 1.4, 1.3, 0.0, 0.2]];
    Gown { rows, folds, frame: body().trunk }
}

fn clothes(cfg: &Cfg) -> Vec<Op> {
    let b = body();
    let j = b.jerkin(0.86, 0.0);
    let mut late = Vec::new();
    // laced bodice
    for z in cfg.choose(vec![9.9, 10.8, 11.7, 12.6], vec![10.0, 11.6]) {
        for s in [-1.0, 1.0] {
            late.push(add(curve(&j.line(&[(-11.0 * s, z), (0.0, z + 0.4), (11.0 * s, z + 0.8)], 0.06), &[cfg.pick(0.25, 0.42)]), 0.05));
        }
    }
    late.push(add(j.band(-180.0, 180.0, 9.2, 0.1, cfg.pick(0.36, 0.48)), 0.06));
    // apron over the lap
    let (p, n) = j.on(0.0, 8.8, 0.1);
    let z = b.stand;
    o_apron(cfg, &mut late, p, n, z);
    let mut o = vec![add(Ellipsoid(b.stand.p(0.0, 0.1, 9.2), v(2.4, 2.1, 1.7), b.stand.r), 0.3), add(j, 0.15), b.neck(0.85)];
    o.extend(cloak(cfg, shawl, &[(11.6, 46.0), (14.0, 34.0), (15.8, 26.0), (17.1, 20.0)]));
    let g = shawl();
    // stripes of thick wool and a fringe
    for z in cfg.choose(vec![12.3, 13.1, 14.6], vec![12.6, 14.4]) {
        late.push(add(g.band(48.0 - 5.0 * (z - 12.0), 312.0 + 5.0 * (z - 12.0), z, 0.02, cfg.pick(0.3, 0.44)), 0.06));
    }
    for a in linspace(50.0, 310.0, cfg.choose(21, 12)) {
        let (q, n) = g.on(a, 11.8, 0.0);
        late.push(add(curve(&[q, q - UP * 0.8 + n * 0.12, q - UP * 1.5 + n * 0.05], &[cfg.pick(0.32, 0.46), 0.34, cfg.pick(0.28, 0.44)]), 0.06));
    }
    // knot on the breast
    let k = b.trunk.p(0.1, -2.05, 14.2);
    late.push(add(Ellipsoid(k, v(0.75, 0.6, 0.62), b.trunk.r), 0.1));
    for s in [-1.0, 1.0] {
        late.push(add(curve(&[g.on(s * 38.0, 14.6, 0.0).0, k], &[0.5]), 0.12));
        late.push(add(curve(&[k, k + b.trunk.dir(0.35 * s, -0.25, -0.9), k + b.trunk.dir(0.6 * s, -0.05, -1.9)], &[0.42, 0.5, cfg.pick(0.42, 0.5)]), 0.08));
    }
    o.extend(late);
    o
}

fn o_apron(cfg: &Cfg, o: &mut Vec<Op>, p: V3, n: V3, l: Local) {
    let q = [p, p + n * 1.3 - UP * 0.35, p + n * 3.0 + UP * 0.35];
    o.extend(crate::kits::temple_folk::strip(&q, l.dir(1.0, 0.0, 0.0), 1.35, cfg.pick(0.36, 0.48)));
}

fn head(cfg: &Cfg) -> Vec<Op> {
    let l = body().head;
    let who = Woman { look: (0.05, 0.17), brows: [0.1, 0.18], nose: (0.5, 0.29), broad: 1.03, mouth: [[-0.55, -1.96, -1.15], [-0.2, -2.12, -1.36], [0.2, -2.12, -1.36], [0.55, -1.96, -1.15]] };
    let mut o = woman(cfg, &l, &who);
    // the tip of her tongue, for the difficult part
    o.push(add(l.ell([0.28, -2.02, -1.46], [0.24, 0.3, 0.17]), 0.04));
    for s in [-1.0, 1.0] {
        // horns, one full turn
        let p: Vec<[f64; 3]> = linspace(0.0, 1.0, 14)
            .map(|t| {
                let a = (105.0 - 385.0 * t).to_radians();
                let r = 1.62 - 0.72 * t;
                [s * (1.2 + 1.55 * t), 0.75 - r * a.cos(), 1.15 + r * a.sin()]
            })
            .collect();
        o.push(add(l.tube(&p, &[0.78, 0.74, 0.62, 0.48, cfg.pick(0.29, 0.46)]), 0.1));
        for i in cfg.choose(vec![1, 2, 3, 4, 5, 6, 7, 8, 9], vec![2, 5]) {
            let (a, b) = (l.p(p[i][0], p[i][1], p[i][2]), l.p(p[i + 1][0], p[i + 1][1], p[i + 1][2]));
            let r = interp(i as f64 / 13.0, &[(0.0, 0.78), (0.25, 0.74), (0.5, 0.62), (0.75, 0.48), (1.0, 0.3)]) * l.s;
            o.push(add(hoop(a, b - a, r - 0.02, cfg.pick(0.15, 0.24)), 0.05));
        }
        // goat's ears below them
        let (a, b) = (l.p(s * 1.7, 0.1, -0.5), l.p(s * 3.3, 0.35, -1.35));
        let m = basis(b - a, l.dir(0.0, -1.0, 0.4));
        o.push(add(Ellipsoid(mix(a, b, 0.55), v(0.55, cfg.pick(0.34, 0.45), 1.05), m), 0.12));
        o.push(sub(Ellipsoid(mix(a, b, 0.58) + m.0[1] * 0.36, v(0.28, 0.2, 0.65), m), 0.06));
    }
    // hair in a loose knot, the bodkin through it
    o.extend(fall(cfg, &l, [0.0, 2.45, -1.3], [0.0, 2.55, -2.8], 1.1));
    let k = l.p(0.0, 2.35, 1.0);
    o.push(add(Ellipsoid(k, v(1.0, 0.9, 1.0), l.r), 0.12));
    o.push(add(hoop(k + l.dir(0.0, 0.2, 0.0), l.dir(0.2, 1.0, 0.4), 0.62, cfg.pick(0.36, 0.46)), 0.08));
    let d = l.dir(1.0, 0.15, 0.5).unit();
    o.push(add(Cone(k - d * 2.0, k + d * 1.6, cfg.pick(0.27, 0.42), cfg.pick(0.32, 0.45)), 0.05));
    o.push(add(Sphere(k + d * 1.75, 0.56), 0.06));
    o.extend(leaf(cfg, l.p(-0.9, 1.0, 2.0), l.dir(-0.4, 0.2, 1.0), l.dir(-1.0, -0.3, 0.0), 0.7));
    o
}

fn arms(cfg: &Cfg) -> Vec<Op> {
    let b = body();
    let p = withy();
    let r = cfg.r_haft(0.45);
    let mut o = vec![add(curve(&p, &[r + 0.05, r, r, r, r, r, cfg.pick(0.38, 0.48)]), 0.05)];
    let rolled: Sleeve = |c, [sh, e, w]| sleeved(c, sh, e, w, 0.88);
    for (s, i) in [(1.0, 3), (-1.0, 5)] {
        let d = (p[i + 1] - p[i - 1]).unit();
        let sh = b.shoulder(s);
        let hold = Hold { c: p[i], axis: d, rh: r, out: sh - p[i] + v(0.6 * s, 0.4, 0.0), thumb: s };
        o.extend(holding(cfg, sh, hold, v(s, -0.35, -0.1), rolled).0);
    }
    // leaves she has not stripped, at the free end
    let e = p[6];
    for (t, d) in [(0.0, v(-0.9, 0.0, 0.3)), (0.18, v(0.5, 0.2, -0.9)), (0.38, v(-0.6, -0.2, 0.8))] {
        o.extend(leaf(cfg, mix(e, p[5], t), v(0.0, -1.0, 0.2), d, 0.75));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = woven(cfg);
    ops.extend(material(cfg));
    ops.extend(clothes(cfg));
    ops.extend(legs(cfg));
    ops.extend(head(cfg));
    ops.extend(arms(cfg));
    let crown = body().head.p(0.0, 0.05, 2.3)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.115), DIAM)?, &[("crown", crown)])
}

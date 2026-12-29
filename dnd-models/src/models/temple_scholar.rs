//! Temple Scholar (#1755), aasimar, Medium NPC, 25 mm base: he reads aloud, a finger under the line. The line goes on beneath
//! the temple cat, which has gone to sleep on the left page; he knows that part by heart and does not wake it.
use crate::bases::base_dims;
use crate::geom::{basis, rot, v, M3, UP, V3};
use crate::kits::city::{brows, talking};
use crate::kits::folk::*;
use crate::kits::forest_folk::*;
use crate::kits::kimono::seiza;
use crate::kits::props::open_book;
use crate::sdf::{add, rod, sub, Cone, Cuboid, Ellipsoid, Op, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::{SQRT_2, TAU};

const DIAM: f64 = 25.0;
/// Height of the tiles over the base top.
const TILE: f64 = 0.5;
const KNEEL: V3 = v(0.4, 4.2, H + TILE - 0.1);
/// Middle of the open book, and how far its far edge is raised.
const BOOK: V3 = v(0.4, -4.7, H + 5.4);
const RAISED: f64 = 17.0;

fn body() -> Body {
    Body::sitting(KNEEL + v(0.0, 0.5, 3.2), M3::ID, rot(15.0, 0.0, 0.0), rot(25.0, 0.0, -10.0), 0.94)
}
/// The book: x toward his right, y up the page and away from him, z off the page.
fn book_axes() -> M3 {
    let (s, c) = RAISED.to_radians().sin_cos();
    M3([v(-1.0, 0.0, 0.0), v(0.0, -c, s), v(0.0, s, c)])
}

/// Tiles with eight-pointed stars, and crosses between them.
fn floor(cfg: &Cfg) -> Vec<Op> {
    let w = cfg.pick(0.17, 0.26);
    let star = move |x: f64, y: f64| {
        let cell = 5.2;
        let (u, t) = ((x / cell).round(), (y / cell).round());
        let (a, b) = ((x - u * cell).abs(), (y - t * cell).abs());
        let d = a.max(b).min((a + b) / SQRT_2) - 1.85; // the star: two squares, one on its corner
        let joint = d.abs().min(if d > 0.0 { (0.5 * cell - a.max(b)).abs() } else { 9.0 }).min((d + 0.75).abs() + 0.08);
        TILE - 0.17 * (1.0 - (joint / w).powi(2)).max(0.0)
    };
    vec![ground(base_dims(DIAM).2, 1.2, star)]
}

/// Folding stand of two boards that cross, with stars cut through them, and the book.
fn stand(cfg: &Cfg) -> Vec<Op> {
    let c = v(BOOK[0], BOOK[1], H + 2.55);
    let mut o = Vec::new();
    for s in [-1.0, 1.0] {
        let m = rot(-0.35 * RAISED, 0.0, 0.0) * rot(0.0, 42.0 * s, 0.0);
        let l = Local(c, m, 1.0);
        o.push(add(l.cuboid([0.0, 0.0, 0.0], [3.35, 1.75, cfg.pick(0.38, 0.5)], 0.18), 0.05));
        // feet, cut out in an arch, and the star
        o.push(sub(l.cone([s * 3.9, 0.0, -1.0], [s * 3.9, 0.0, 1.0], 1.35, 1.35), 0.08));
        for k in [0.0, 45.0] {
            let q = Local(l.p(-1.75 * s, 0.0, 0.0), m * rot(0.0, 0.0, k), 1.0);
            o.push(sub(q.cuboid([0.0, 0.0, 0.0], [0.5, 0.5, 1.2], 0.05), 0.03));
        }
        o.push(sub(l.cuboid([s * -1.75, 0.0, 0.0], [1.05, 1.3, 0.2], 0.05), 0.0));
        o.push(add(l.cuboid([s * -1.75, 0.0, 0.0], [1.1, 1.35, 0.24], 0.05), 0.02)); // thinner panel, closed behind the star
    }
    o.push(add(rod(c - v(0.0, 1.8, 0.0), c + v(0.0, 1.8, 0.0), 0.55), 0.1));
    let m = book_axes();
    let b = crate::sdf::Local { c: BOOK, r: m, s: 1.0 };
    o.extend(open_book(cfg, &b, 2.75, 2.15, 0.45));
    // the book rests on the upper ends of the boards
    for s in [-1.0, 1.0] {
        o.push(add(Cone(c + v(2.1 * s, 0.0, 1.7), BOOK + m * v(-1.6 * s, 0.0, -0.1), 0.6, 0.6), 0.1));
    }
    // ribbon out of the lower edge
    let q = |x: f64, y: f64, z: f64| BOOK + m * v(x, y, z);
    o.push(add(curve(&[q(0.15, 2.0, 0.5), q(0.2, 2.7, 0.3), q(0.5, 3.1, -0.9), q(0.35, 3.0, -2.2)], &[cfg.pick(0.32, 0.45)]), 0.08));
    // the cat, on the page to his left
    o.extend(sleeping_cat(cfg, &Local(q(-1.65, 0.1, 0.95), m * rot(0.0, 9.0, 168.0), 0.62)));
    o
}

/// Lamp on a post with a curled arm.
fn lamp(cfg: &Cfg) -> Vec<Op> {
    let c = at(-7.7, 1.2, TILE - 0.1);
    let r = cfg.pick(0.52, 0.6);
    let top = c + UP * 16.2;
    let mut o = vec![
        add(Cuboid(c + UP * 0.4, v(1.7, 1.7, 0.45), 0.15, rot(0.0, 0.0, 45.0)), 0.05),
        add(Cuboid(c + UP * 0.4, v(1.7, 1.7, 0.45), 0.15, M3::ID), 0.05),
        add(Cone(c + UP * 0.6, c + UP * 2.2, 1.15, r), 0.2),
        add(rod(c, top, r), 0.05),
        add(Sphere(c + UP * 5.2, r + 0.35), 0.1),
        add(Sphere(c + UP * 12.6, r + 0.35), 0.1),
    ];
    let e = v(0.62, -0.78, 0.0);
    let hook = top + e * 3.3 + UP * 0.5;
    o.push(add(curve(&[top - UP * 0.4, top + UP * 1.6 + e * 0.5, top + UP * 2.2 + e * 2.0, hook + e * 0.35 + UP * 0.6, hook - UP * 0.3], &[r, r, 0.5, 0.45, cfg.pick(0.4, 0.48)]), 0.1));
    o.push(add(curve(&[top - UP * 1.8, top - UP * 0.6 + e * 1.0, top + UP * 0.9 + e * 1.4, top + UP * 1.9 + e * 1.3], &[cfg.pick(0.34, 0.46)]), 0.1));
    // three chains to a bowl of glass in a metal ring
    let b = hook - UP * 4.4;
    let l = Local(b, rot(0.0, 0.0, 15.0), 1.0);
    o.push(add(Sphere(hook - UP * 0.5, 0.6), 0.06));
    for a in round(3, 0.5) {
        let q = l.p(1.25 * a.cos(), 1.25 * a.sin(), 0.1);
        o.push(add(rod(hook - UP * 0.5, q, cfg.pick(0.3, 0.44)), 0.05));
        o.push(add(Sphere(q, cfg.pick(0.44, 0.55)), 0.05));
    }
    o.push(add(turned(l, &[(-2.3, 0.35), (-1.9, 0.55), (-1.5, 0.45), (-1.1, 0.95), (-0.4, 1.35), (0.1, 1.3), (0.3, 1.2)]), 0.05));
    o.push(add(hoop(l.p(0.0, 0.0, 0.1), UP, 1.28, cfg.pick(0.29, 0.42)), 0.05));
    o.push(add(l.sphere([0.0, 0.0, -2.4], 0.45), 0.06));
    // the flame, up to the ring of the chains
    o.push(add(curve(&[l.p(0.0, 0.0, 0.1), l.p(0.1, 0.0, 1.2), l.p(-0.12, 0.0, 2.2), l.p(0.05, 0.0, 3.3)], &[0.62, 0.66, 0.45, cfg.pick(0.27, 0.45)]), 0.08));
    o
}

/// Books, ink and a pen case on the floor.
fn things(cfg: &Cfg) -> Vec<Op> {
    let c = at(7.0, -1.6, TILE - 0.05);
    let mut o = Vec::new();
    let mut z = 0.0;
    for (e, turn) in [([1.9, 1.45, 0.55], 14.0), ([1.75, 1.35, 0.5], -12.0)] {
        z += e[2];
        o.extend(book(cfg, &Local(c + UP * z, rot(0.0, 0.0, turn), 1.0), e));
        z += e[2] - 0.06;
    }
    let l = Local(c + v(-0.3, 0.1, z - 0.05), M3::ID, 1.0);
    o.push(add(turned(l, &[(0.0, 0.85), (0.5, 0.95), (1.0, 0.8), (1.3, 0.55), (1.6, 0.68)]), 0.05));
    o.push(sub(Sphere(l.p(0.0, 0.0, 1.75), 0.42), 0.04));
    o.push(add(l.cone([0.95, -0.9, 0.35], [-0.9, -1.15, 0.35], cfg.r_haft(0.4), cfg.pick(0.27, 0.45)), 0.05));
    // his slippers, set down side by side
    for (i, x) in [6.6, 8.3].into_iter().enumerate() {
        let s = Local(at(x, 4.4 + 0.2 * i as f64, TILE - 0.02), rot(0.0, 0.0, 6.0 - 9.0 * i as f64), 1.0);
        o.push(add(s.ell([0.0, 0.0, 0.2], [0.72, 1.65, 0.32]), 0.05));
        o.push(add(s.ell([0.0, -0.75, 0.42], [0.74, 0.95, 0.55]), 0.08));
        o.push(add(s.tube(&[[0.0, -1.5, 0.45], [0.0, -2.0, 0.65], [0.0, -2.05, 1.1]], &[0.42, 0.34, cfg.pick(0.27, 0.44)]), 0.1));
        o.push(sub(s.ell([0.0, 0.45, 0.7], [0.48, 0.95, 0.4]), 0.06));
    }
    o
}

fn clothes(cfg: &Cfg) -> Vec<Op> {
    let b = body();
    let mut o = seiza(cfg, &Local(KNEEL, M3::ID, 1.0));
    let j = b.jerkin(0.95, 0.12);
    let mut late = Vec::new();
    for z in [9.5, 10.1] {
        late.push(add(j.band(-180.0, 180.0, z, 0.1, cfg.pick(0.34, 0.45)), 0.06));
    }
    // crossed collar
    for s in [1.0, -1.0] {
        let line = j.line(&[(s * 150.0, 16.5), (s * 95.0, 16.4), (s * 48.0, 15.8), (s * 18.0, 14.2), (s * -12.0, 12.2), (s * -34.0, 10.4)], 0.1 + if s > 0.0 { 0.12 } else { 0.0 });
        late.push(add(curve(&line, &[cfg.pick(0.42, 0.52)]), 0.1));
    }
    if !cfg.fdm {
        for (a, z0, z1) in [(150.0, 15.0, 10.6), (172.0, 14.6, 10.6), (196.0, 14.8, 10.6), (216.0, 14.9, 10.6)] {
            late.push(sub(curve(&j.line(&[(a, z0), (0.5 * (a + 180.0), 0.5 * (z0 + z1)), (0.35 * a + 117.0, z1)], 0.0), &[0.08, 0.17, 0.1]), 0.2));
        }
    }
    o.push(add(j, 0.2));
    o.push(b.neck(0.95));
    o.extend(late);
    o
}

/// Shaved head, reading; behind it the ring of light on its rays.
fn head(cfg: &Cfg) -> Vec<Op> {
    let l = body().head;
    let mut o = face(cfg, &l, Mouth::Shut, (-0.08, -0.18), (0.45, 0.27), 0.25);
    o.extend(talking(cfg, &l, 0.4, 0.3));
    o.extend(brows(cfg, &l, [(0.6, 0.95), (0.6, 0.95)], 0.15));
    o.push(add(l.ell([0.0, 0.35, 0.4], [1.88, 2.0, 2.05]), 0.1));
    // mark on the forehead: a small star
    let q = l.p(0.0, -1.62, 1.38);
    for a in [0.0, 60.0, 120.0] {
        let (s, c) = f64::to_radians(a).sin_cos();
        let e = l.dir(s, -0.05, c) * 0.42;
        o.push(add(rod(q - e, q + e, cfg.pick(0.13, 0.24)), 0.02));
    }
    // pen of reed behind his right ear
    o.push(add(Cone(l.p(-2.1, -1.5, 0.65), l.p(-1.95, 1.7, 0.95), cfg.pick(0.27, 0.42), cfg.r_haft(0.36)), 0.06));
    // the ring
    let (c, n) = (l.p(0.0, 1.75, 0.9), l.dir(0.0, 1.0, 0.3).unit());
    let m = basis(n, UP);
    let r = 3.35;
    o.push(add(hoop(c, n, r, cfg.pick(0.36, 0.48)), 0.05));
    let k = cfg.choose(12, 8);
    for (i, a) in round(k, TAU / (2.0 * k as f64)).enumerate() {
        let e = m.0[0] * a.cos() + m.0[1] * a.sin();
        // toward the neck there are none
        if e.dot(l.dir(0.0, 0.0, 1.0)) < -0.8 {
            continue;
        }
        let far = r + if i % 2 == 0 { 0.95 } else { 0.55 };
        o.push(add(Cone(c + e * 0.9, c + e * far, cfg.pick(0.34, 0.46), cfg.pick(0.24, 0.4)), 0.06));
    }
    o
}

fn arms(cfg: &Cfg) -> Vec<Op> {
    let b = body();
    let robe: Sleeve = |c, j| wide_sleeve_on(c, j, 0.6, j[2] + (j[2] - j[1]).unit() * 0.4, 1.75, c.pick(0.55, 0.75));
    let m = book_axes();
    // right forefinger under the line
    let q = BOOK + m * v(1.35, 0.1, 0.95);
    let fwd = v(0.22, -0.86, -0.46).unit();
    let palm = q - fwd * 2.35;
    let mut o = open_arm(cfg, -1.0, b.shoulder(-1.0), palm, fwd, v(0.1, -0.45, -1.0), b.trunk.dir(-1.0, 0.2, -0.5), [(2.0, 1.1), (50.0, 1.0), (58.0, 1.0), (62.0, 0.95)], 0.7, robe).0;
    o.push(add(Cone(palm + fwd * 1.9, q, cfg.pick(0.27, 0.42), cfg.pick(0.27, 0.42)), 0.05));
    // left hand lifted as he speaks, the beads over it
    let c = b.trunk.p(4.6, -3.6, 13.6);
    let (f, p) = (b.trunk.dir(0.25, -0.75, 0.55), b.trunk.dir(-0.35, 0.45, 0.9));
    o.extend(open_arm(cfg, 1.0, b.shoulder(1.0), c, f, p, b.trunk.dir(0.8, 0.3, -1.0), [(8.0, 1.05), (16.0, 1.05), (24.0, 1.0), (30.0, 0.95)], 0.2, robe).0);
    let side = f.unit().cross(p.perp(f).unit());
    let (u, w) = (c + side * 0.85, c - side * 0.85);
    let n = cfg.choose(17, 11);
    let line = spline(&[u + UP * 0.3, u - UP * 1.0 + side * 0.35, c - UP * 3.6 + side * 0.3, c - UP * 4.4, c - UP * 3.6 - side * 0.3, w - UP * 1.0 - side * 0.35, w + UP * 0.3], 8);
    o.push(add(curve(&line.iter().step_by(4).copied().collect::<Vec<_>>(), &[cfg.pick(0.27, 0.42)]), 0.03));
    for i in 0..n {
        let k = i as f64 / (n - 1) as f64 * (line.len() - 1) as f64;
        let (a, t) = (k.floor() as usize, k.fract());
        let q = mix(line[a], line[(a + 1).min(line.len() - 1)], t);
        o.push(add(Sphere(q, cfg.pick(0.38, 0.52)), 0.02));
    }
    let q = c - UP * 4.4;
    o.push(add(Cone(q, q - UP * 1.7, cfg.pick(0.36, 0.46), cfg.pick(0.46, 0.55)), 0.06)); // tassel
    o.push(add(Ellipsoid(c + p.unit() * 0.42, v(0.95, 0.4, 0.4), basis(f, side)), 0.06)); // where they lie on the palm
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = floor(cfg);
    ops.extend(stand(cfg));
    ops.extend(lamp(cfg));
    ops.extend(things(cfg));
    ops.extend(clothes(cfg));
    ops.extend(head(cfg));
    ops.extend(arms(cfg));
    let crown = body().head.p(0.0, 0.05, 2.45)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.115), DIAM)?, &[("crown", crown)])
}

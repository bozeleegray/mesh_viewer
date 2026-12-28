//! Owl (#1090), Tiny, 25 mm base: a wizard's horned owl that has just landed on a stack of spell books with the mail.
use crate::bases::base_dims;
use crate::geom::{M3, UP, V3, basis, linspace, modulo, rot, v};
use crate::kits::courtly::{cyl, ring};
use crate::kits::loft::{Loft, cord, finish, ground, lock, vane};
use crate::mesh::no_specks;
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Func, Local, smax};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const DIAM: f64 = 25.0;
const B0: f64 = 0.3; // floorboards
/// books, bottom to top: center x, y, turn, half width, half depth, height
const BOOKS: [[f64; 6]; 3] = [[0.2, 0.9, 9.0, 5.6, 4.3, 2.3], [-0.2, 0.7, -17.0, 4.8, 3.7, 1.9], [0.5, 0.5, 5.0, 4.1, 3.2, 1.6]];
const TOP: f64 = B0 + (2.3 + 1.9 + 1.6);
/// tail end and neck of the body
const C0: V3 = v(0.2, 2.0, TOP + 1.5);
const C1: V3 = v(0.0, -0.2, TOP + 8.0);

fn local(c: V3, r: M3) -> Local {
    Local { c, r, s: 1.0 }
}

fn books(cfg: &Cfg, g: &mut Field) {
    let mut z = B0;
    for (n, &[x, y, a, w, d, h]) in BOOKS.iter().enumerate() {
        let l = local(v(x, y, z), rot(0.0, 0.0, a));
        let c = cfg.pick(0.6, 0.76); // board thickness
        let (lr, lc, fdm) = (l.r, l.c, cfg.fdm);
        let book = move |p: V3| {
            let [u, vv, q] = lr.inv(p - lc).0;
            let sheets = if fdm { 0.0 } else { 0.07 * (2.0 * PI * q / 0.4).cos() };
            let pages = (u.abs() - w + 0.36 + sheets).max(vv.abs() - d + 0.36 + sheets).max((q - h / 2.0).abs() - h / 2.0 + 0.1);
            let board = smax((u.abs() - w).max(vv.abs() - d), (((q - h / 2.0).abs() - h / 2.0 + c / 2.0).abs()) - c / 2.0, 0.12);
            let spine = (((u + w - 0.5) / 1.0).hypot((q - h / 2.0) * 1.6 / h) - 0.8).max(vv.abs() - d);
            pages.min(board).min(spine) * 0.85
        };
        g.add(Func(book, l.c - v(8.0, 8.0, 0.2), l.c + v(8.0, 8.0, h + 0.2)), 0.0);
        for t in [-0.66, -0.22, 0.22, 0.66] {
            // raised bands on the spine
            let band: Vec<V3> =
                linspace(-1.25, 1.25, 7).map(|q| l.p(v(-w + 0.5 - 0.8 * q.cos(), t * d, h / 2.0 + h / 2.0 * q.sin()))).collect();
            g.add(cord(&band, &[cfg.pick(0.24, 0.36); 7]), 0.05);
        }
        for su in [-1.0, 1.0] {
            // corner irons
            for sv in [-1.0, 1.0] {
                if su > 0.0 || n == 0 {
                    g.add(
                        l.cuboid(v(su * (w - 0.55), sv * (d - 0.55), h - c / 2.0), v(0.75, 0.75, c / 2.0 + 0.16), 0.12, M3::ID),
                        0.03,
                    );
                }
            }
        }
        if n == 0 {
            // clasps on the fore-edge
            for y in [-2.0, 2.0] {
                g.add(l.cuboid(v(w - 0.1, y, h / 2.0), v(cfg.pick(0.4, 0.55), 0.6, h / 2.0 + 0.05), 0.15, M3::ID), 0.04);
            }
        }
        z += h;
    }
    let l = local(v(BOOKS[1][0], BOOKS[1][1], B0 + BOOKS[0][5]), rot(0.0, 0.0, BOOKS[1][2]));
    let b = [v(1.0, -3.0, 0.95), v(1.1, -4.2, 0.9), v(1.3, -5.2, -0.4), v(1.1, -5.4, -1.9)].map(|p| l.p(p));
    for o in [-0.35, 0.0, 0.35] {
        // ribbon bookmark
        g.add(cord(&b.map(|p| p + l.r.0[0] * o), &[cfg.pick(0.32, 0.46); 4]), 0.06);
    }
}

fn body(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let rows = [
        (C0, 1.5, 1.3, 1.3),
        (v(0.1, 1.2, TOP + 3.0), 2.8, 2.3, 2.5),
        (v(0.0, 0.6, TOP + 5.0), 3.2, 2.6, 2.9),
        (v(0.0, 0.1, TOP + 7.0), 2.7, 2.3, 2.5),
        (C1, 2.2, 2.0, 2.0),
    ];
    f.add(Loft::new(&rows, v(0.0, 1.0, 0.2), 22), 0.2);
    for i in 0..5 {
        // tail
        let a = (i as f64 - 2.0) / 2.0;
        let p1 = v(1.7 * a, 4.6 - 0.3 * a * a, TOP - 1.9 + 0.4 * a * a);
        let (side, th, nrm) = (v(1.0, 0.0, 0.0), cfg.pick(0.4, 0.55), v(0.0, 1.0, 0.3));
        f.add(vane(v(0.7 * a, 2.2, TOP + 3.4), p1, 0.72, side, th, 0.2, nrm, 0.55, 10), 0.06);
    }
    let ax = (C1 - C0).unit();
    let bm = basis(ax, v(0.0, 1.0, 0.0));
    for r in 0..9 {
        // rows of feathers, bottom to neck
        let o = C0 + (C1 - C0) * (0.08 + 0.92 * r as f64 / 8.0);
        let n = 13;
        for j in 0..n {
            let a = 2.0 * PI * (j as f64 + 0.5 * (r % 2) as f64) / n as f64;
            let d = bm * v(a.sin(), a.cos(), 0.0);
            let Some(p) = f.surface_point(o, d, 4.0) else {
                continue;
            };
            let l = rng.uniform(1.6, 1.95);
            let d0 = (-ax + d * 0.35).unit();
            f.add(lock(cfg, p - d * 0.2, d0, l, 0.72, ax.cross(d), (-ax - d * 0.1).unit(), 0.34, 0.02), 0.09);
        }
    }
}

/// Its left wing, swung up and out.
fn raised_wing(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let (s, e, w, t_) = (v(2.0, 0.5, TOP + 6.6), v(5.2, 2.4, TOP + 7.0), v(7.4, 1.0, TOP + 11.6), v(8.0, 0.4, TOP + 13.8));
    let th = cfg.pick(0.4, 0.56);
    for i in 0..13 {
        // primaries from the hand, secondaries from the forearm
        let t = i as f64 / 12.0;
        let r = if t < 0.35 { t_ + (w - t_) * (t / 0.35) } else { w + (e - w) * ((t - 0.35) / 0.65) };
        let a = (64.0 - 112.0 * t).to_radians(); // fan from upward to downward
        let d = v(a.cos(), 0.16, a.sin()).unit();
        let l = 5.6 + 1.6 * (PI * (0.25 + 0.6 * t).min(1.0)).sin() - 1.4 * t;
        let mut end = r + d * l;
        let q = end[0].hypot(end[1]);
        if q > 11.5 {
            // the tips curl back instead of leaving the base
            end = v(end[0] * 11.5 / q, end[1] * 11.5 / q + 0.6, end[2] - 0.35 * (q - 11.5));
        }
        let o = v(0.0, 0.32 * (i % 2) as f64, 0.0);
        f.add(vane(r + o, end + o, 0.82, v(-d[2], 0.0, d[0]), th, 0.5, v(0.0, 1.0, 0.0), 0.5, 10), 0.03);
        let a0 = r + (end - r) * 0.3 + o - v(0.0, 0.36, 0.0);
        let a1 = r + (end - r) * 0.92 + o - v(0.0, 0.3, 0.0);
        f.add(Cone(a0, a1, cfg.pick(0.2, 0.26), cfg.pick(0.15, 0.22)), 0.08);
    }
    for i in 0..4 {
        // tertials close the gap to the body
        let t = i as f64 / 4.0;
        let r = s + (e - s) * (0.3 + 0.7 * t);
        let d = v(0.18 + 0.4 * t, 0.12, -1.0).unit();
        let p1 = r + d * (4.6 - 0.3 * i as f64);
        f.add(vane(r, p1, 0.85, v(1.0, 0.0, 0.0), th, 0.25, v(0.0, 1.0, 0.0), 0.55, 10), 0.08);
    }
    let arm = [s, (s + e) / 2.0 + v(0.0, 0.0, 0.2), e, (e + w) / 2.0 + v(-0.2, 0.0, 0.0), w, t_];
    f.add(cord(&arm, &[1.5, 1.3, 1.1, 1.0, 0.9, 0.6]), 0.35);
    let path = [s, e, w, t_];
    for (row, (off, l, wd, lift)) in [(0.9, 2.9, 0.8, 0.7), (0.2, 2.1, 0.7, 0.95), (-0.4, 1.4, 0.6, 1.0)].into_iter().enumerate()
    {
        for side in [1.0, -1.0] {
            for (j, n) in [3, 5, 3].into_iter().enumerate() {
                for i in 0..n {
                    let t = (i as f64 + 0.5 * (row % 2) as f64) / n as f64;
                    let p = path[j] + (path[j + 1] - path[j]) * t;
                    let a = ([-80.0, -40.0, 15.0][j] + [30.0, 50.0, 35.0][j] * t as f64).to_radians();
                    let d = v(a.cos(), 0.1 * side, a.sin()).unit();
                    let nr = v(0.0, side, 0.0);
                    let p0 = p + nr * lift * [0.75, 0.75, 0.55][j] + d * off;
                    let len = l * rng.uniform(0.9, 1.1);
                    let bend = (d - nr * 0.1).unit();
                    f.add(lock(cfg, p0, (d + nr * 0.12).unit(), len, wd, v(-d[2], 0.0, d[0]), bend, 0.34, 0.02), 0.09);
                }
            }
        }
    }
}

/// Its right wing, folded along the flank.
fn folded_wing(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let (s, t_) = (v(-2.7, -0.2, TOP + 7.0), v(-2.3, 3.0, TOP + 1.3));
    let rows = [
        (s, 0.8, 1.0, 1.0),
        (v(-3.3, 0.5, TOP + 5.4), 0.8, 1.8, 1.7),
        (v(-3.2, 1.6, TOP + 3.4), 0.65, 1.5, 1.4),
        (t_, 0.5, 0.7, 0.7),
    ];
    f.add(Loft::new(&rows, v(0.0, 1.0, 0.5), 16), 0.2);
    let out = v(-1.0, 0.1, 0.1).unit();
    for i in 0..5 {
        // long flight feathers, stacked toward the tail
        let t = i as f64 / 4.0;
        let a = v(-3.55 + 0.1 * t, 0.0 + 1.5 * t, TOP + 4.4 + 0.9 * t);
        let e = v(-2.75 + 0.55 * t, 3.4 + 1.0 * t, TOP - 0.7 + 1.0 * t);
        f.add(vane(a, e, 0.66, v(0.1, 0.8, 0.6), cfg.pick(0.4, 0.55), 0.35, out, 0.55, 10), 0.04);
    }
    for row in 0..4 {
        // coverts
        for i in 0..4 {
            let y = -1.2 + 0.95 * i as f64 + 0.4 * (row % 2) as f64 + 0.35 * row as f64;
            let z = TOP + 7.3 - 1.15 * row as f64 - 0.25 * i as f64;
            if let Some(p) = f.surface_point(v(-0.6, y * 0.6, z), v(-1.0, 0.3 * (y - 0.6), 0.0), 5.0) {
                let l = rng.uniform(1.7, 2.0);
                let d0 = v(-0.25, 0.45, -1.0).unit();
                let bend = v(0.1, 0.5, -1.0).unit();
                f.add(lock(cfg, p + v(0.15, 0.0, 0.0), d0, l, 0.66, v(0.0, 1.0, 0.4), bend, 0.34, 0.02), 0.09);
            }
        }
    }
}

/// Four toes with talons from the ankle a: d forward, up = away from what it stands on or holds.
fn foot(cfg: &Cfg, f: &mut Field, a: V3, d: V3, up: V3, l: f64, curl: f64) {
    let s = d.cross(up);
    for (ang, q) in [(-30.0_f64, 0.95), (0.0, 1.1), (30.0, 0.95), (180.0, 0.75)] {
        let t = ang.to_radians();
        let e = (d * t.cos() + s * t.sin()).unit();
        let (m, b) = (a + e * l * q * 0.55 + up * 0.12, a + e * l * q - up * 0.15 * curl);
        f.add(cord(&[a, m, b], &[0.6, 0.55, 0.48]), 0.1);
        let claw = [b, b + e * 0.45 - up * 0.1, b + e * 0.8 - up * 0.75 * curl];
        f.add(cord(&claw, &[0.42, 0.36, cfg.pick(0.25, 0.44)]), 0.05);
    }
}

fn legs(cfg: &Cfg, f: &mut Field) {
    let sc = v(-1.6, -4.6, TOP + 2.9); // middle of the scroll
    for (h, a) in [(v(1.3, 0.4, TOP + 2.9), v(1.4, -0.7, TOP + 0.55)), (v(-1.2, -0.2, TOP + 3.0), sc + v(0.1, 0.75, 0.75))] {
        f.add(Cone(h, a + (h - a) * 0.25, 1.55, 0.72), 0.45);
        f.add(Cone(h, a, 0.75, 0.6), 0.2);
        let ax = (a - h).unit();
        let m = basis(ax, v(0.0, 1.0, 0.3));
        for r in 0..3 {
            // feathered trousers
            for i in 0..7 {
                let q = 2.0 * PI * (i as f64 + 0.5 * (r % 2) as f64) / 7.0;
                let d = m * v(q.cos(), q.sin(), 0.0);
                let p = h + (a - h) * (0.15 + 0.22 * r as f64);
                let p0 = p + d * (1.3 - 0.25 * r as f64);
                f.add(lock(cfg, p0, (d * 0.3 + ax).unit(), 1.35, 0.55, ax.cross(d), (ax - d * 0.15).unit(), 0.34, 0.03), 0.1);
            }
        }
    }
    foot(cfg, f, v(1.4, -0.7, TOP + 0.5), v(0.1, -1.0, 0.0), v(0.0, 0.0, 1.0), 1.5, 1.0);
    // scroll with rolled ends, a cord and a wax seal, in the raised foot
    let ax = v(1.0, -0.12, 0.16).unit();
    let s = local(sc, basis(ax, v(0.0, 0.0, 1.0))); // local z along the scroll
    let r = cfg.pick(0.78, 0.9);
    f.add(cyl(&s, -2.5, 2.5, r, r, 0.12), 0.05);
    f.add(s.cuboid(v(-0.35, 0.72 * r, 0.0), v(0.75, 0.2, 2.42), 0.1, rot(0.0, 0.0, 18.0)), 0.06); // loose edge of the sheet
    for sg in [-1.0, 1.0] {
        let e = s.p(v(0.0, 0.0, sg * 2.5));
        f.sub(ring(&local(e, s.r), 0.0, r * 0.62, 0.11, 0.0, 0.0, 1.0), 0.03);
    }
    f.add(ring(&local(s.p(v(0.0, 0.0, 0.95)), s.r), 0.0, r, cfg.pick(0.24, 0.36), 0.0, 0.0, 1.0), 0.04);
    let c = s.p(v(0.35, -0.75 * r, 0.95)) + v(0.0, -0.25, 0.0);
    let d = local(c, basis(v(0.1, -1.0, -0.25), UP));
    let seal = cfg.pick(0.75, 0.85);
    f.add(cyl(&d, -0.3, 0.28, seal, seal, 0.12), 0.06);
    if !cfg.fdm {
        f.sub(ring(&d, 0.3, 0.42, 0.1, 0.0, 0.0, 1.0), 0.03);
    }
    for sg in [-1.0, 1.0] {
        let tie = [c, c + v(0.35 * sg, 0.05, -0.8), c + v(0.55 * sg, 0.1, -1.6)];
        f.add(cord(&tie, &[cfg.pick(0.3, 0.46); 3]), 0.05);
    }
    foot(cfg, f, sc + v(-0.45, 0.35, 0.95), v(-0.05, -1.0, 0.05).unit(), v(0.0, 0.1, 1.0), 0.95, 1.9);
}

/// Returns the crown of the head.
fn head(cfg: &Cfg, f: &mut Field, rng: &mut Rng) -> f64 {
    let k = local(v(-0.2, -0.7, TOP + 10.0), rot(0.0, 0.0, -20.0) * rot(0.0, -9.0, 0.0) * rot(5.0, 0.0, 0.0));
    f.add(k.ball(v(0.0, 0.2, 0.0), v(2.85, 2.45, 2.45)), 0.6);
    f.add(k.ball(v(0.0, -0.9, -0.2), v(2.35, 1.7, 2.0)), 0.3);
    // feathers over the crown and the back of the head
    for (r, (el, n)) in [(-28.0_f64, 13), (-2.0, 12), (24.0, 10), (50.0, 7)].into_iter().enumerate() {
        for i in 0..n {
            let a = 2.0 * PI * (i as f64 + 0.5 * (r % 2) as f64) / n as f64;
            let e = el.to_radians();
            let d = v(a.sin() * e.cos(), a.cos() * e.cos(), e.sin());
            if d[1] < -0.45 {
                continue;
            }
            let p = k.p(v(d[0] * 2.75, 0.2 + d[1] * 2.35, d[2] * 2.35));
            let down = v(0.0, 0.25, -1.0);
            let dn = k.r * (down - d * down.dot(d)).unit();
            let l = rng.uniform(1.4, 1.7);
            f.add(lock(cfg, p, (dn + k.r * d * 0.3).unit(), l, 0.66, dn.cross(k.r * d), dn, 0.34, 0.02), 0.09);
        }
    }
    for x in [-1.0, 1.0] {
        let n = v(x * 0.34, -1.0, 0.02).unit();
        let d = local(k.p(v(x * 1.18, -2.2, 0.05)), k.r * basis(n, UP));
        f.add(d.ball(v(0.0, 0.0, -0.2), v(1.5, 1.7, 0.6)), 0.12); // facial disc: a shallow dish with a feathered rim
        f.sub(d.ball(v(0.0, 0.0, 0.62), v(1.25, 1.42, 0.5)), 0.12);
        let m = cfg.choose(18, 12);
        for i in 0..m {
            let a = 2.0 * PI * i as f64 / m as f64;
            let (c, s) = (a.cos(), a.sin());
            if x * c * (if d.r.0[0][0] * x > 0.0 { 1.0 } else { -1.0 }) < -0.55 && s < 0.2 {
                continue; // the bill sits here
            }
            let at = v(1.38 * c, 1.56 * s, 0.12);
            f.add(d.ell(at, v(0.36, cfg.pick(0.22, 0.3), 0.3), rot(0.0, 0.0, a.to_degrees())), 0.06);
            if !cfg.fdm {
                f.sub(d.cone(v(0.85 * c, 0.95 * s, 0.24), v(1.2 * c, 1.36 * s, 0.32), 0.07, 0.07), 0.04);
            }
        }
        f.add(d.sphere(v(0.0, 0.0, -0.05), 0.82), 0.03); // eye: ball, ring of the iris, pupil
        let iris = local(d.p(v(0.0, 0.0, 0.6)), d.r);
        f.sub(ring(&iris, 0.0, cfg.pick(0.46, 0.44), cfg.pick(0.1, 0.13), 0.0, 0.0, 1.0), 0.02);
        // brow running up into the ear tuft
        let brow = [v(x * 0.2, -2.85, 0.35), v(x * 0.9, -2.75, 1.15), v(x * 1.75, -1.95, 1.8)].map(|q| k.p(q));
        f.add(cord(&brow, &[0.4, 0.42, 0.45]), 0.1);
        for (q, l, w) in [(0.0, 2.7, 0.62), (0.45, 2.2, 0.55), (-0.4, 2.1, 0.55)] {
            let p0 = k.p(v(x * (1.7 + 0.25 * q), -1.4 + q, 1.55));
            let d0 = k.r * v(x * 0.75, 0.15, 1.0).unit();
            let bend = k.r * v(x * 0.35, 0.4, 1.0).unit();
            f.add(lock(cfg, p0, d0, l, w, k.r * v(0.3, 1.0, 0.0), bend, 0.42, 0.03), 0.12);
        }
    }
    // bill
    let tip = cfg.pick(0.27, 0.42);
    let bill = [
        (k.p(v(0.0, -2.4, 0.35)), 0.42, 0.4, 0.4),
        (k.p(v(0.0, -3.05, -0.15)), 0.5, 0.48, 0.5),
        (k.p(v(0.0, -3.3, -0.85)), 0.38, 0.36, 0.4),
        (k.p(v(0.0, -3.1, -1.5)), tip, tip, tip),
    ];
    f.add(Loft::new(&bill, k.r * v(0.0, -1.0, 0.4), 14).cap(1.0), 0.06);
    for x in [-0.45, 0.0, 0.45] {
        // bristles under the bill
        let p0 = k.p(v(x, -2.35, -1.05));
        let (d0, side, bend) = (k.r * v(x * 0.6, -0.25, -1.0), k.r * v(1.0, 0.0, 0.0), k.r * v(x * 0.4, 0.2, -1.0));
        f.add(lock(cfg, p0, d0, 1.3, 0.42, side, bend, 0.34, 0.02), 0.08);
    }
    k.p(v(0.0, 0.2, 2.45))[2]
}

fn mouse(cfg: &Cfg, g: &mut Field, l: Local) {
    g.add(l.ball(v(0.0, 0.6, 0.85), v(0.95, 1.35, 0.95)), 0.05);
    g.add(l.ell(v(0.0, -0.55, 1.3), v(0.66, 0.85, 0.66), rot(-18.0, 0.0, 0.0)), 0.25);
    g.add(l.cone(v(0.0, -0.9, 1.35), v(0.0, -1.6, 1.5), 0.45, cfg.pick(0.24, 0.4)), 0.12);
    g.add(l.sphere(v(0.0, -1.68, 1.54), cfg.pick(0.24, 0.38)), 0.03);
    for x in [-1.0, 1.0] {
        g.add(l.ell(v(x * 0.62, -0.15, 1.95), v(0.55, cfg.pick(0.27, 0.4), 0.58), rot(-14.0, 0.0, -x * 12.0)), 0.05);
        if !cfg.fdm {
            g.sub(l.ball(v(x * 0.64, -0.4, 1.98), v(0.32, 0.14, 0.34)), 0.04);
        }
        g.add(l.sphere(v(x * 0.42, -1.0, 1.56), cfg.pick(0.2, 0.26)), 0.02);
        let paw = cfg.pick(0.27, 0.4);
        g.add(l.cone(v(x * 0.5, -0.5, 0.8), v(x * 0.35, -1.0, 0.45), paw, paw), 0.08);
        g.add(l.ball(v(x * 0.75, 0.7, 0.3), v(0.42, 0.75, 0.35)), 0.1);
    }
    let tail = [v(0.0, 1.8, 0.5), v(0.5, 2.7, 0.3), v(1.6, 3.0, 0.25), v(2.4, 2.3, 0.25)].map(|q| l.p(q));
    g.add(cord(&tail, &[cfg.pick(0.34, 0.5), cfg.pick(0.32, 0.48), cfg.pick(0.3, 0.46), cfg.pick(0.28, 0.45)]), 0.06);
}

fn base(cfg: &Cfg, g: &mut Field, r_top: f64) {
    let fdm = cfg.fdm;
    let boards = move |x: f64, y: f64| {
        let w = 3.1;
        let n = (x / w + 0.5).floor();
        let e = (0.5 - (x / w + 0.5 - (x / w + 0.5).floor() - 0.5).abs()) * w;
        let butt = (modulo(y + 5.3 * n + 7.0, 13.0) - 6.5).abs();
        let grain = if fdm { 0.0 } else { 0.05 * (7.0 * x + 0.9 * (0.6 * y + 2.0 * n).sin() + 1.7 * n).sin() };
        B0 + 0.04 * (5.0 * n).sin() + grain - 0.3 * (1.0 - e.min(butt) / 0.22).clamp(0.0, 1.0)
    };
    ground(g, r_top, boards);
    books(cfg, g);
    // candle, burnt low, in a dish
    let c = v(-8.2, 4.2, B0);
    let l = local(c, M3::ID);
    g.add(cyl(&l, -0.2, 0.55, 2.1, 2.1, 0.12), 0.03);
    g.add(ring(&local(c + v(0.0, 0.0, 0.55), M3::ID), 0.0, 1.95, 0.32, 0.0, 0.0, 1.0), 0.04);
    g.add(cyl(&l, 0.0, 5.2, 1.15, 1.15, 0.12), 0.1);
    for (i, h) in [2.6, 3.7, 1.8, 3.1, 2.2, 3.9, 2.9].into_iter().enumerate() {
        // runs of wax
        let a = 2.0 * PI * i as f64 / 7.0;
        let q = v(a.cos(), a.sin(), 0.0);
        let run =
            [c + q * 1.05 + v(0.0, 0.0, 5.05), c + q * 1.25 + v(0.0, 0.0, 5.1 - h * 0.6), c + q * 1.32 + v(0.0, 0.0, 5.0 - h)];
        g.add(cord(&run, &[0.3, 0.32, 0.42]), 0.12);
    }
    g.sub(Ellipsoid(c + v(0.0, 0.0, 5.35), v(0.8, 0.8, 0.4), M3::ID), 0.1);
    let wick = [c + v(0.0, 0.0, 4.9), c + v(0.0, 0.0, 5.8), c + v(0.1, 0.0, 6.6), c + v(-0.05, 0.0, 7.5)];
    g.add(cord(&wick, &[cfg.pick(0.35, 0.5), 0.62, 0.52, cfg.pick(0.27, 0.45)]), 0.05);
    // inkpot with a quill
    let c = v(7.4, -5.6, B0);
    let l = local(c, rot(0.0, 0.0, 20.0));
    g.add(l.cuboid(v(0.0, 0.0, 0.85), v(1.35, 1.35, 0.95), 0.3, M3::ID), 0.03);
    g.add(cyl(&l, 1.7, 2.35, 0.8, 0.8, 0.12), 0.08);
    g.add(ring(&local(l.p(v(0.0, 0.0, 2.35)), l.r), 0.0, 0.72, cfg.pick(0.26, 0.36), 0.0, 0.0, 1.0), 0.03);
    let (q0, q1) = (c + v(0.0, 0.0, 1.9), c + v(1.0, -1.3, 7.6));
    g.add(cord(&[q0, q0 + (q1 - q0) * 0.4 + v(0.15, 0.0, 0.0)], &[cfg.pick(0.33, 0.5); 2]), 0.05);
    let (side, th, nrm) = (v(1.0, 0.7, 0.0), cfg.pick(0.34, 0.52), v(-0.6, 0.8, 0.0));
    g.add(vane(q0 + (q1 - q0) * 0.28, q1, 0.8, side, th, 0.45, nrm, 0.35, 10), 0.05);
    // loose page with writing, under the inkpot
    let p = local(v(3.9, -8.2, B0 + 0.12), rot(2.0, 0.0, -14.0));
    let (pr, pc) = (p.r, p.c);
    let page = move |w: V3| {
        let [u, vv, q] = pr.inv(w - pc).0;
        let curl = 0.5 * ((-u - 1.2) / 1.2).clamp(0.0, 1.3).powi(2);
        let ink = if fdm {
            0.0
        } else {
            0.1 * f64::from((2.0 * PI * vv / 0.62).cos() > 0.55) * f64::from(u.abs() < 1.8) * f64::from(vv.abs() < 1.5)
        };
        (u.abs() - 2.4).max(vv.abs() - 1.95).max((q - curl - 0.22 + ink).max(-q - 0.6)) * 0.8
    };
    g.add(Func(page, p.c - v(3.4, 3.4, 0.9), p.c + v(3.4, 3.4, 1.6)), 0.0);
    mouse(cfg, g, Local { c: v(-6.2, -6.6, B0 - 0.05), r: rot(0.0, 0.0, 38.0), s: cfg.pick(1.0, 1.12) });
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1090;
    let mut rng = Rng::new(seed);
    let (r_b, _h, r_top) = base_dims(DIAM);
    let mut f = Field::new(v(-r_b, -r_b, -0.6), v(r_b, r_b, TOP + 21.0), cfg.vox(0.09));
    body(cfg, &mut f, &mut rng);
    folded_wing(cfg, &mut f, &mut rng);
    raised_wing(cfg, &mut f, &mut rng);
    legs(cfg, &mut f);
    let top = head(cfg, &mut f, &mut rng);
    let grow = cfg.pick(0.035, 0.03);
    f.map(|_, d| d - grow); // plumage a hair fuller, for the wall-thickness limit
    let mut g = f.like();
    base(cfg, &mut g, r_top);
    let m = finish(cfg, f, &g, DIAM)?;
    figure(no_specks(&m, 60)?, &[("top", top)])
}

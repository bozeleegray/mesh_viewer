//! Baker (#1685), Small NPC, 25 mm base: a halfling baker hauling the morning's loaves out of the oven on a long peel. A
//! mouse has come out with them, sitting on the best loaf, and the cat sleeps through it against the bread basket.
//! He stands on his right half of the base and leans back from the peel; the brick hearth is on his left.
use crate::bases::{base_dims, heightfield, Style};
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::folk::*;
use crate::kits::human::bare_foot_ops;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Func, Op, Sphere};
use crate::{union, Built, Cfg, Result};
use std::f64::consts::PI;

const DIAM: f64 = 25.0;
/// Top of the hearth above the base top.
const HEARTH: f64 = 4.4;
const COURSE: f64 = 1.1;

/// Where he stands, turned toward the hearth.
fn stand() -> Local {
    Local(at(-3.2, 2.6, 0.3), rot(0.0, 0.0, 40.0), 1.0)
}

/// Right hand, blade: the peel runs through both.
fn peel_ends() -> (V3, V3) {
    let b = stand();
    (b.p(-4.0, -0.6, 7.0), b.p(3.2, -10.6, 5.15))
}

/// Peel with three loaves, and the mouse. Frame of the blade: x along the peel, z up.
fn peel(cfg: &Cfg) -> Vec<Op> {
    let (hand, blade) = peel_ends();
    let ax = (blade - hand).unit();
    let y = UP.cross(ax).unit();
    let l = Local(blade, M3([ax, y, ax.cross(y)]), 1.0);
    let r = cfg.r_haft(0.45);
    let t = cfg.pick(0.32, 0.5);
    let m = l;
    // blade: a rounded board, drawn in toward the haft
    let board = move |p: V3| {
        let q = m.1.inv(p - m.0);
        let half = interp(q[0], &[(-4.6, 0.5), (-2.9, 2.3), (-1.4, 2.95), (3.1, 2.75)]);
        let corner = (q[0] - 2.1).max(0.0).hypot((q[1].abs() - half + 1.0).max(0.0)) - 1.0;
        let d = corner.max((q[1].abs() - half) * 0.8).max(-4.6 - q[0]);
        d.max((q[2].abs() - t) * 0.9)
    };
    let e = V3::splat(5.4);
    let mut o = vec![
        add(Func(board, l.0 - e, l.0 + e), 0.0),
        add(Cone(hand - ax * 4.4, l.p(-3.4, 0.0, 0.1), r, r), 0.15),
        add(Sphere(hand - ax * 4.4, r + 0.18), 0.08),
    ];
    for (x, w, turn) in [(1.35, -0.75, 20.0), (-1.35, 1.45, 65.0), (-1.75, -1.45, 40.0)] {
        // round loaves, slashed crosswise
        let c = Local(l.p(x, w, t + 0.75), l.1 * rot(0.0, 0.0, turn), 1.0);
        o.push(add(c.ell([0.0; 3], [1.6, 1.55, 1.15]), 0.06));
        for a in [0.0, 90.0f64] {
            let (s, k) = a.to_radians().sin_cos();
            let cut: Vec<[f64; 3]> = linspace(-0.95, 0.95, 7).map(|u| [u * k, u * s, 1.2 * (1.0 - (u / 1.6).powi(2)).sqrt()]).collect();
            o.push(sub(c.tube(&cut, &[cfg.pick(0.18, 0.24), cfg.pick(0.32, 0.38), cfg.pick(0.18, 0.24)]), 0.07));
        }
    }
    o.extend(mouse(cfg, l.p(1.35, -0.75, t + 1.8)));
    o
}

/// Mouse sitting up with a crumb, turned to the front.
fn mouse(cfg: &Cfg, c: V3) -> Vec<Op> {
    let l = Local(c, rot(0.0, 0.0, -20.0), cfg.pick(1.25, 1.45));
    let mut o = vec![
        add(l.ell([0.0, 0.15, 0.55], [0.72, 0.75, 0.85]), 0.1),
        add(l.ell([0.0, -0.05, 1.45], [0.55, 0.62, 0.52]), 0.18),
        add(l.cone([0.0, -0.3, 1.4], [0.0, -0.85, 1.28], 0.36, cfg.pick(0.17, 0.3)), 0.12),
        add(l.sphere([0.0, -0.72, 0.72], cfg.pick(0.32, 0.42)), 0.04), // crumb
        add(l.tube(&[[0.0, 0.7, 0.25], [0.5, 1.15, 0.0], [1.15, 0.9, -0.35], [1.5, 0.1, -0.75]], &[cfg.pick(0.33, 0.48), cfg.pick(0.32, 0.48)]), 0.1),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.ell_r([s * 0.52, 0.12, 1.98], [0.5, cfg.pick(0.27, 0.38), 0.5], rot(0.0, 0.0, s * 14.0)), 0.06));
        o.push(add(l.cone([s * 0.5, -0.25, 0.85], [s * 0.2, -0.68, 0.8], cfg.pick(0.22, 0.38), cfg.pick(0.2, 0.36)), 0.06));
        o.push(add(l.ell([s * 0.42, -0.5, 0.05], [0.24, 0.45, 0.2]), 0.08));
        if !cfg.fdm {
            o.push(sub(l.ell([s * 0.52, -0.1, 2.02], [0.25, 0.14, 0.25]), 0.04));
            o.push(add(l.sphere([s * 0.3, -0.48, 1.6], 0.13), 0.02));
        }
    }
    o
}

/// Edge of the oven hearth in brick, cut off by the edge of the base, with a fire burning at the back of it.
fn hearth(cfg: &Cfg) -> Vec<Op> {
    let m = Local(at(3.3, -2.6, 0.0), rot(0.0, 0.0, -14.0), 1.0);
    let depth = cfg.pick(0.2, 0.26);
    let wide = cfg.pick(0.16, 0.24);
    let f = move |p: V3| {
        let q = m.1.inv(p - m.0);
        let z = p[2] - H;
        let lip = if z > HEARTH - COURSE { 0.28 } else { 0.0 };
        let r = p[0].hypot(p[1]);
        // distance to each face, with the coordinate along it
        let faces = [(-q[0] - lip, q[1]), (-5.6 - lip - q[1], q[0]), (q[1] - 5.6 - lip, q[0]), (r - 11.2 - lip * 0.6, p[1].atan2(p[0]) * 11.2)];
        let (side, u) = faces.into_iter().fold((-1e3, 0.0), |a, b| if b.0 > a.0 { b } else { a });
        let joint = |x: f64, pitch: f64| ((x / pitch - (x / pitch).floor() - 0.5).abs() - 0.5).abs() * pitch;
        let top = z - HEARTH;
        let gap = if top > side {
            let row = (q[1] / 1.5).floor();
            joint(q[1], 1.5).min(joint(q[0] + 1.45 * row.rem_euclid(2.0), 2.9))
        } else {
            let row = (z / COURSE).floor();
            joint(z, COURSE).min(joint(u + 1.35 * row.rem_euclid(2.0), 2.7))
        };
        let g = depth * (1.0 - gap / wide).clamp(0.0, 1.0);
        smooth_max(side, top) * 0.85 + g * 0.85
    };
    let mut o = vec![add(Func(f, at(1.0, -11.8, -0.6), at(11.8, 7.0, HEARTH + 0.4)), 0.0)];
    // the fire, on two logs
    let c = at(7.6, 2.1, HEARTH);
    for (a, z) in [(18.0f64, 0.45), (-42.0, 0.95)] {
        let d = v(a.to_radians().cos(), a.to_radians().sin(), 0.12).unit();
        o.push(add(Disc(c - d * 2.1 + UP * z, c + d * 1.9 + UP * z, 0.62, 0.15), 0.06));
        if !cfg.fdm {
            o.push(sub(hoop(c - d * 2.1 + UP * z, d, 0.33, 0.07), 0.03));
        }
    }
    for (x, y, h, lx, ly) in [(0.0, 0.0, 4.6, 0.5, 0.2), (-0.95, 0.2, 3.1, -0.5, 0.1), (0.95, -0.2, 3.3, 0.5, -0.2), (0.1, -0.85, 2.5, -0.3, -0.3), (0.1, 0.95, 2.8, 0.2, 0.4)] {
        o.push(tongue(cfg, c + v(x, y, 0.8), v(lx, ly, 0.0), h, cfg.pick(0.62, 0.74)));
    }
    let mut rng = Rng::new(1685);
    for i in 0..9 {
        let (a, r) = (f64::from(i) * 0.7, rng.uniform(1.5, 2.2));
        let q = c + v(r * a.cos(), r * a.sin(), 0.2);
        if q[0].hypot(q[1]) < 10.4 {
            o.push(add(Cuboid(q, v(0.5, 0.45, 0.4), 0.1, rot(rng.uniform(0.0, 40.0), rng.uniform(0.0, 40.0), rng.uniform(0.0, 90.0))), 0.04)); // embers
        }
    }
    o
}

fn smooth_max(a: f64, b: f64) -> f64 {
    crate::sdf::smax(a, b, 0.2)
}

fn baker(cfg: &Cfg) -> Vec<Op> {
    let b = stand();
    // the trunk leans back over the hips, left shoulder forward
    let tm = b.1 * rot(0.0, 0.0, -18.0) * rot(-15.0, 0.0, 0.0);
    let t = Local(b.p(0.0, 0.0, 5.0) - tm * v(0.0, 0.0, 5.0), tm, 1.0);
    let mut o = Vec::new();
    // short trousers, bare hairy feet: the left one braced toward the hearth
    for (s, ankle, toe) in [(1.0, [2.3, -2.7, 1.3], [0.15, -1.0, 0.0]), (-1.0, [-2.0, 2.2, 1.3], [-0.65, -1.0, 0.0])] {
        let (hip, a, f) = (b.p(s * 1.35, 0.3, 4.7), b.p(ankle[0], ankle[1], ankle[2]), b.dir(toe[0], toe[1], toe[2]));
        let (k, a) = two_bone(hip, a, 2.35, 2.3, f);
        let d = (a - k).unit();
        let cuff = mix(k, a, 0.4);
        o.push(add(union![0.4; Cone(hip, k, 1.65, 1.4), Cone(k, cuff, 1.4, 1.3)], 0.3));
        o.push(add(hoop(cuff, d, 1.08, cfg.pick(0.34, 0.45)), 0.08));
        o.push(add(Cone(cuff, a, 0.95, 0.72), 0.1));
        let (body, det) = bare_foot_ops(cfg, a, f, H + 0.35, 1.18, 1.0);
        o.extend(body);
        o.extend(det);
        let l = Local(a, M3([UP.cross(f), -f, UP]), 1.0);
        for x in [-0.45, 0.0, 0.45] {
            // hair on the instep
            o.push(add(l.tube(&[[x, -0.5, 0.35], [x * 1.4, -1.15, 0.0], [x * 1.9, -1.65, -0.42]], &[cfg.pick(0.3, 0.46), cfg.pick(0.27, 0.46)]), 0.08));
        }
    }

    let shirt = Gown {
        rows: vec![[3.7, 2.85, 2.65, 0.0, 0.1], [5.5, 3.2, 3.0, 0.0, -0.25], [7.3, 3.0, 2.75, 0.0, -0.2], [9.0, 2.8, 2.1, 0.0, 0.1], [10.2, 2.3, 1.6, 0.0, 0.25], [11.0, 1.2, 1.1, 0.0, 0.15]],
        folds: |a: f64, z: f64| ((6.5 - z) / 3.0).clamp(0.0, 1.0) * 0.18 * (9.0 * a + (2.0 * a).sin()).cos(),
        frame: t,
    };
    let apron = Gown {
        rows: vec![[1.9, 3.3, 3.25, 0.0, -0.3], [3.7, 3.35, 3.2, 0.0, -0.2], [5.5, 3.52, 3.4, 0.0, -0.3], [7.3, 3.35, 3.15, 0.0, -0.22], [9.0, 3.1, 2.5, 0.0, 0.08], [9.8, 2.9, 2.2, 0.0, 0.15]],
        folds: |a: f64, z: f64| ((5.2 - z) / 3.0).clamp(0.0, 1.0) * 0.2 * (6.0 * a + 0.6).cos(),
        frame: t,
    };
    let (hx, hy) = (cfg.pick(2.55, 2.35), cfg.pick(2.5, 2.3));
    let half = |z: f64| interp(z, &[(1.9, 2.9), (5.6, 2.65), (6.7, 1.9), (9.8, 1.45)]);
    let front = Func(
        move |p: V3| {
            let q = t.1.inv(p - t.0);
            let hollow = (v(q[0], q[1] + 0.25, 0.0).zip(v(hx, hy, 1.0), |a, r| a / r).len() - 1.0) * 2.0;
            (q[0].abs() - half(q[2])).max(q[1] + 0.9).max(-hollow - 0.6 * (q[2] - 3.6).max(0.0))
        },
        t.0 - v(6.0, 6.0, 0.0),
        t.0 + v(6.0, 6.0, 12.0),
    );
    let bib = apron.line(&[(-31.0, 9.65), (0.0, 9.75), (31.0, 9.65)], 0.05);
    let belt = apron.band(-180.0, 180.0, 5.9, 0.0, cfg.pick(0.34, 0.48));
    // floury handprints
    let mut prints = Vec::new();
    for (deg, z, turn, s) in [(24.0, 7.6, -20.0f64, 1.0), (14.0, 3.9, 25.0, -1.0)] {
        let on = |x: f64, y: f64| {
            let (sn, cs) = turn.to_radians().sin_cos();
            let (x, y) = (s * x * cs - y * sn, s * x * sn + y * cs);
            apron.on(deg + x * 17.0, z + y, 0.0).0
        };
        let r = cfg.pick(0.2, 0.3);
        for (x, y) in [(-0.25, -0.15), (0.2, -0.15), (0.0, 0.15), (0.0, -0.35)] {
            prints.push(add(Sphere(on(x, y), r + 0.16), 0.06));
        }
        if !cfg.fdm {
            for (x, l) in [(-0.45, 0.95), (-0.15, 1.2), (0.16, 1.15), (0.46, 0.9)] {
                prints.push(add(Cone(on(x, 0.35), on(x * 1.45, l), 0.19, 0.18), 0.03));
            }
            prints.push(add(Cone(on(-0.5, -0.2), on(-1.0, 0.2), 0.19, 0.18), 0.03));
        }
    }
    let hem = shirt.band(-180.0, 180.0, 3.9, 0.0, cfg.pick(0.28, 0.42));
    let towel = apron.on(-72.0, 5.9, 0.2);
    o.push(add(shirt, 0.15));
    o.push(add(hem, 0.1));
    o.push(add(Clip(apron, front, 0.12), 0.05));
    o.push(add(curve(&bib, &[cfg.pick(0.27, 0.42)]), 0.08));
    o.push(add(belt, 0.1));
    o.extend(prints);
    for s in [-1.0, 1.0] {
        // neck strap, and the bow at the back
        o.push(add(t.tube(&[[s * 1.35, -1.95, 9.7], [s * 1.75, -0.9, 10.6], [s * 1.35, 0.9, 11.0], [0.0, 1.65, 10.7]], &[cfg.pick(0.33, 0.48)]), 0.12));
        o.push(add(t.tube(&[[0.0, 2.95, 5.9], [s * 0.9, 3.45, 6.6], [s * 1.6, 3.25, 6.0], [s * 0.8, 3.15, 5.6], [0.0, 2.95, 5.9]], &[cfg.pick(0.32, 0.5)]), 0.06));
        o.push(add(t.tube(&[[0.0, 2.95, 5.9], [s * 0.55, 3.2, 4.8], [s * 0.85, 3.1, 3.8]], &[cfg.pick(0.34, 0.5)]), 0.06));
    }
    // towel tucked into the apron string at his right hip
    let (p, n) = towel;
    let w = UP.cross(n).unit();
    for (i, x) in [-0.75, -0.25, 0.25, 0.75].into_iter().enumerate() {
        let len = 2.9 + 0.25 * (i % 2) as f64;
        o.push(add(curve(&[p + UP * 0.75 + w * (x * 0.5), p + n * 0.42 + UP * 0.35 + w * (x * 0.7), p + n * 0.3 - UP * 1.2 + w * x, p + n * 0.25 - UP * len + w * (x * 1.2)], &[cfg.pick(0.36, 0.48)]), 0.12));
    }

    // arms: sleeves rolled above the elbow
    let (rh, blade) = peel_ends();
    let ax = (blade - rh).unit();
    let lh = rh + ax * 4.5;
    for (s, hand, out, pole) in [(1.0, lh, b.dir(0.75, 0.1, 0.7), b.dir(1.0, 0.1, -0.6)), (-1.0, rh, b.dir(-0.75, 0.45, 0.35), b.dir(-0.8, 1.0, 0.1))] {
        let out = (out - ax * out.dot(ax)).unit();
        let sh = t.p(s * 2.55, 0.2, 9.45);
        let (e, w) = two_bone(sh, hand + out * 1.35, 3.15, 3.1, pole);
        let (d1, d2) = ((e - sh).unit(), (w - e).unit());
        let cuff = mix(sh, e, 0.68);
        o.push(add(union![0.4; Sphere(sh, 1.4), Cone(sh, cuff, 1.35, 1.3)], 0.35));
        for (z, r) in [(0.0, 1.05), (0.42, 0.98)] {
            o.push(add(hoop(cuff + d1 * z, d1, r, cfg.pick(0.38, 0.48)), 0.06));
        }
        let bend = (d2 - d1 * d1.dot(d2)).unit();
        o.push(add(union![0.4; Cone(cuff, e, 1.0, 0.92), Ellipsoid(mix(e, w, 0.32), v(1.08, 1.05, 1.35), basis(d2, bend)), Cone(e, w, 0.92, 0.66)], 0.12));
        o.push(add(Cone(w - d2 * 0.3, hand + out * 0.85, 0.68, 0.6), 0.15));
        o.extend(grip(cfg, hand, ax, out, cfg.r_haft(0.45), 1.05, 1.0));
    }

    o.extend(head(cfg, &t));
    o
}

/// Round face with its mouth open at the mouse, curls, whiskers, a floppy flour cap.
fn head(cfg: &Cfg, t: &Local) -> Vec<Op> {
    let l = Local(t.p(0.0, -1.35, 12.45), stand().1 * rot(9.0, 4.0, -6.0), 1.02);
    let mut o = vec![add(Cone(t.p(0.0, 0.2, 10.4), l.p(0.0, 0.3, -0.8), 1.35, 1.3), 0.35)];
    o.extend(face(cfg, &l, Mouth::Purse, (0.1, -0.12), (0.35, 0.44), 0.0));
    // full cheeks and a second chin
    for s in [-1.0, 1.0] {
        o.push(add(l.ell([s * 1.08, -1.35, -0.95], [0.72, 0.65, 0.62]), 0.25));
        o.extend(lock(cfg, &l, &[[s * 0.3, -2.08, 0.85], [s * 0.8, -2.1, 1.08], [s * 1.35, -1.7, 0.85]].map(|q| [q[0], q[1], q[2] + cfg.pick(0.0, 0.15)]), [0.0, 0.0, 1.0], 0.12, 2, (0.24, 0.2), 0.07)); // brows up
    }
    o.push(add(l.ell([0.0, -1.0, -2.2], [1.15, 0.85, 0.5]), 0.25));
    // "oh!"
    o.push(add(l.ell([0.0, -1.8, -1.32], [0.68, 0.5, 0.66]), 0.12));
    o.push(add(hoop(l.p(0.0, -2.24, -1.34), l.dir(0.0, 1.0, 0.12), 0.43, cfg.pick(0.2, 0.28)), 0.08));
    o.push(sub(l.ell([0.0, -2.45, -1.34], [0.33, 0.75, 0.38]), 0.05));
    // curls below the cap, and whiskers down the jaw
    let mut rng = Rng::new(85);
    let n = if cfg.fdm { 9 } else { 15 };
    for (row, (z, wide)) in [(0.75, 1.0), (-0.15, 1.03), (-1.0, 0.95)].into_iter().enumerate() {
        for a in linspace(62.0, 298.0, n - 2 * row) {
            let (s, c) = (a + rng.uniform(-4.0, 4.0)).to_radians().sin_cos();
            if row > 0 && c > 0.05 {
                continue; // the ears
            }
            let p = l.p(1.95 * wide * s, 0.15 - 2.1 * wide * c, z + rng.uniform(-0.12, 0.12));
            let out = l.dir(s, -c, 0.15);
            o.push(add(Sphere(p, cfg.pick(0.52, 0.66)), 0.1));
            if !cfg.fdm {
                o.push(sub(hoop(p + out * 0.45, out, 0.24, 0.08), 0.05));
            }
        }
    }
    for s in [-1.0, 1.0] {
        for (x, y, z, r) in [(1.72, -0.75, 0.35, 0.44), (1.72, -0.85, -0.35, 0.46), (1.62, -0.95, -1.05, 0.48), (1.38, -1.15, -1.65, 0.44)] {
            o.push(add(l.sphere([s * x, y, z], cfg.pick(r, r + 0.1)), 0.08));
        }
    }
    // cap: a band and a soft crown fallen to his right and back
    let ring = |r: f64, z: f64| -> Vec<[f64; 3]> { linspace(0.0, 2.0 * PI, 29).map(|a: f64| [r * a.sin(), 0.15 - 1.06 * r * a.cos(), z - 0.22 * a.cos().min(0.0).abs()]).collect() };
    o.push(add(l.tube(&ring(1.98, 1.42), &[cfg.pick(0.36, 0.46)]), 0.06));
    o.push(add(l.tube(&ring(1.95, 1.85), &[cfg.pick(0.36, 0.46)]), 0.06));
    o.push(add(union![0.7; l.ell([0.0, 0.2, 2.0], [1.95, 2.05, 0.9]), l.ell_r([-0.45, 0.5, 2.75], [2.55, 2.4, 0.98], rot(-8.0, -14.0, 0.0))], 0.1));
    for a in linspace(0.0, 330.0, if cfg.fdm { 8 } else { 14 }) {
        // gathers above the band
        let (s, c) = f64::to_radians(a + 7.0).sin_cos();
        o.push(sub(l.tube(&[[2.02 * s, 0.15 - 2.12 * c, 2.15], [2.35 * s - 0.25, 0.35 - 2.3 * c, 2.5 + 0.2 * -s], [2.25 * s - 0.4, 0.45 - 2.1 * c, 3.05 + 0.4 * -s]], &[0.16, 0.14, 0.08]), 0.14));
    }
    o
}

/// Bread basket with the cat asleep against it, and the tipped flour sack behind the hearth.
fn floor(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    // basket: withies woven round stakes
    let c = at(-6.3, -5.3, 0.0);
    let n = cfg.pick(9.0, 7.0);
    let rh = cfg.pick(0.62, 0.8);
    let weave = move |p: V3| {
        let q = p - c;
        let (r, a) = (q[0].hypot(q[1]), q[1].atan2(q[0]));
        let row = (q[2] / rh).floor();
        let z = (q[2] / rh - row - 0.5) * 2.0;
        let wave = 0.16 * (n * a + PI * row).cos();
        let bulge = 0.2 * (1.0 - z * z).max(0.0).sqrt();
        let r0 = 2.05 + 0.1 * q[2];
        ((r - r0 - wave - bulge) * 0.7).max(q[2] - 3.2).max(-((r - r0 + 0.65).max(2.3 - q[2])))
    };
    o.push(add(Func(weave, c + v(-3.0, -3.0, -0.4), c + v(3.0, 3.0, 3.4)), 0.0));
    for (k, a) in linspace(0.0, 2.0 * PI, 25).enumerate().take(24) {
        // plaited rim
        let q = |a: f64, u: f64| c + v(a.cos() * (2.3 + u), a.sin() * (2.3 + u), 3.25);
        let s = if k % 2 == 0 { 0.13 } else { -0.13 };
        o.push(add(Cone(q(a, s), q(a + 0.3, -s), cfg.pick(0.32, 0.46), cfg.pick(0.32, 0.46)), 0.04));
    }
    // long loaves standing in it, rolls between
    for (x, y, lx, ly, len) in [(-0.7, 0.8, -0.28, 0.22, 4.6), (0.65, 0.75, 0.22, 0.3, 3.9)] {
        let (p, d) = (c + v(x, y, 1.6), v(lx, ly, 1.0).unit());
        o.push(add(Cone(p, p + d * len, 0.82, 0.68), 0.05));
        let side = v(-0.3, -1.0, 0.0).unit();
        for u in linspace(0.45, 0.95, 4) {
            let q = p + d * (len * u) + side * 0.72;
            o.push(sub(Cone(q - v(0.35, 0.0, 0.18), q + v(0.35, 0.0, 0.18), 0.14, 0.14), 0.08));
        }
    }
    for (x, y, r) in [(-0.9, -0.85, 0.98), (0.75, -0.8, 1.0)] {
        let p = c + v(x, y, 3.2);
        o.push(add(Ellipsoid(p, v(r, r, 0.85), M3::ID), 0.05));
        o.push(sub(Cone(p + v(-0.45, -0.1, 0.9), p + v(0.45, -0.1, 0.9), 0.16, 0.16), 0.1));
    }
    o.extend(cat(cfg));

    // flour sack on its side, the mouth toward his heel
    let l = Local(at(4.7, 7.6, 1.75), rot(0.0, 0.0, -14.0), 1.0);
    let mut sack = vec![
        add(l.cuboid([1.3, 0.0, -0.1], [2.3, 1.95, 1.6], 1.15), 0.1),
        add(l.ell([1.4, 0.1, 0.35], [2.2, 1.7, 1.7]), 0.7),
        add(l.ell([-0.5, 0.0, -0.3], [2.1, 1.85, 1.5]), 0.7),
        add(l.cone([-1.6, 0.0, -0.4], [-2.7, 0.0, -0.4], 1.45, 1.5), 0.35),
    ];
    // turned-back mouth, full of flour
    sack.push(add(hoop(l.p(-3.0, 0.0, -0.35), l.dir(1.0, 0.0, 0.12), 1.4, cfg.pick(0.42, 0.5)), 0.08));
    sack.push(sub(l.ell([-4.5, 0.0, -0.35], [1.35, 1.0, 1.0]), 0.1));
    sack.push(add(l.tube(&[[3.45, -1.9, 0.1], [3.8, -0.9, 0.2], [3.85, 0.0, 0.1], [3.8, 0.9, 0.2], [3.45, 1.9, 0.1]], &[cfg.pick(0.34, 0.46)]), 0.12)); // sewn end
    // a patch on the upper side
    let patch = l.1 * rot(4.0, 3.0, 25.0);
    sack.push(add(Cuboid(l.p(1.6, -0.35, 1.93), v(0.85, 0.75, 0.24), 0.12, patch), 0.04));
    for (y, z) in [(-1.05, 1.3), (0.9, 1.4), (-1.75, 0.4), (-1.85, -0.5)] {
        sack.push(sub(l.tube(&[[-1.5, y * 0.75, z * 0.72 - 0.3], [-0.2, y * 1.05, z * 0.98 - 0.15], [0.7, y * 1.1, z * 1.08]], &[0.2, 0.17, 0.08]), 0.18));
    }
    o.extend(sack);
    // the spill, and the mouse's tracks through it
    o.push(add(Ellipsoid(l.p(-3.6, 0.0, -1.5), v(1.9, 1.5, 1.05), M3::ID), 0.3));
    o.push(add(Ellipsoid(l.p(-5.0, -0.4, -1.55), v(2.2, 1.9, 0.62), rot(0.0, 0.0, 12.0)), 0.5));
    if !cfg.fdm {
        for (i, x) in linspace(-6.4, -4.0, 5).enumerate() {
            let s = if i % 2 == 0 { 0.28 } else { -0.28 };
            let e = ((x + 5.0) / 2.2f64).powi(2);
            o.push(sub(l.sphere([x, -0.9 + s, -1.55 + 0.6 * (1.0 - e).max(0.1).sqrt()], 0.2), 0.05));
        }
    }
    o
}

/// The cat, curled up nose to tail.
fn cat(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(-1.4, -7.9, 0.2), rot(0.0, 0.0, 14.0), 1.0);
    let arc = |a0: f64, a1: f64, r: f64, z: f64, n: usize| -> Vec<[f64; 3]> {
        linspace(a0, a1, n).map(|a| { let (s, c) = a.to_radians().sin_cos(); [r * 1.2 * c, r * s, z] }).collect()
    };
    let mut o = vec![
        add(union![0.6; l.tube(&arc(200.0, -20.0, 1.45, 1.15, 9), &[1.05, 1.3, 1.45, 1.5, 1.35]), l.ell([0.1, 0.2, 0.8], [2.0, 1.5, 1.1])], 0.1),
        add(l.ell([1.75, -0.75, 1.0], [1.15, 1.2, 1.05]), 0.35), // haunch
        // tail along the front, its tip under the chin
        add(l.tube(&[[2.5, -0.6, 0.55], [2.0, -1.9, 0.5], [0.6, -2.35, 0.5], [-0.7, -2.4, 0.5]], &[cfg.pick(0.5, 0.58), 0.55, cfg.pick(0.52, 0.58), cfg.pick(0.4, 0.5)]), 0.08),
    ];
    // head on its paws, cheek down
    let h = Local(l.p(-1.35, -1.15, 1.35), l.1 * rot(12.0, 14.0, -22.0), 0.95);
    o.push(add(h.ell([0.0, 0.0, 0.0], [1.3, 1.08, 1.02]), 0.2));
    o.push(add(h.ell([0.0, -0.9, -0.35], [0.64, 0.48, 0.4]), 0.14));
    o.push(add(h.sphere([0.0, -1.36, -0.16], cfg.pick(0.16, 0.26)), 0.05));
    for s in [-1.0, 1.0] {
        o.push(add(h.cone([s * 0.75, 0.1, 0.6], [s * 1.12, 0.2, 1.5], 0.55, cfg.pick(0.24, 0.48)), 0.12));
        o.push(sub(h.cone([s * 0.86, -0.38, 0.85], [s * 1.08, -0.12, 1.35], 0.2, 0.1), 0.05));
        if !cfg.fdm {
            // shut eyes
            o.push(sub(h.tube(&[[s * 0.25, -1.08, 0.2], [s * 0.52, -1.02, 0.04], [s * 0.82, -0.82, 0.2]], &[0.1]), 0.03));
        }
        let x = -1.6 + s * 0.5;
        o.push(add(l.cone([x, -1.3, 0.45], [x - 0.15, -2.25, 0.4], 0.48, 0.5), 0.08)); // forepaws
    }
    if !cfg.fdm {
        for a in [150.0, 125.0, 100.0, 75.0, 50.0, 25.0f64] {
            // tabby stripes over the back
            let (s, c) = a.to_radians().sin_cos();
            o.push(sub(l.tube(&[[0.75 * c, 0.75 * s, 2.42], [1.75 * c, 1.5 * s, 2.62], [2.9 * c, 2.45 * s, 2.05], [3.35 * c, 2.85 * s, 1.2]], &[0.1, 0.15, 0.1]), 0.08));
        }
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let relief = heightfield(Style::Flagstone, 1685);
    let mut ops = vec![ground(base_dims(DIAM).2, 1.2, move |x, y| relief(x, y))];
    ops.extend(floor(cfg));
    ops.extend(hearth(cfg));
    ops.extend(baker(cfg));
    ops.extend(peel(cfg));
    Ok(finish(cfg, field(cfg, &ops, 0.12), DIAM)?.into())
}

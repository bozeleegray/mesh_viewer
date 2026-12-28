//! Lift Operator (#1777), Small NPC, 25 mm base: the cage is coming down too fast and the brake will not bite, so the
//! gnome hangs from its lever with all he weighs, which is not enough: both feet are off the ground, one braced against the
//! winch. A marmot has settled on the lever with his lunch and watches. The warning sign shows a gnome falling.
use crate::bases::{base_dims, heightfield, Style};
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::folk::*;
use crate::sdf::{add, smax, smin, sub, Cone, Cuboid, Ellipsoid, Func, Op, Prim, Sphere};
use crate::{union, Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 25.0;
/// Axle of the winch, running front to back: x, z. The gear is in front of the frame, the drum behind it.
const AXLE: (f64, f64) = (4.6, 6.3);
/// Plane of the front frame and of the lever.
const FRAME_Y: f64 = 1.6;
const POST_X: f64 = 8.5;
const PIVOT_Z: f64 = 14.3;
const SLOPE: f64 = 0.44;

/// Middle of the lever above x.
fn lever(x: f64) -> V3 {
    at(x, FRAME_Y, PIVOT_Z + SLOPE * (POST_X - x))
}
/// Pelvis and trunk: the hips swing away from the winch, the right shoulder is pulled up.
fn trunk() -> Local {
    Local(at(-5.1, 0.3, 7.2), rot(-3.0, 9.0, -4.0), 1.0)
}

/// Spur wheel with five spokes, its face toward -y.
fn gear(cfg: &Cfg, o: &mut Vec<Op>) {
    let c = at(AXLE.0, -0.25, AXLE.1);
    let (teeth, spoke) = (cfg.pick(18.0, 13.0), cfg.pick(0.42, 0.55));
    let wheel = move |p: V3| {
        let q = p - c;
        let (r, a, y) = (q[0].hypot(q[2]), q[2].atan2(q[0]), q[1].abs());
        let outer = 4.45 + 0.42 * (1.7 * (teeth * a).cos()).clamp(-1.0, 1.0);
        let rim = smax(((r - outer) * 0.75).max(3.3 - r), y - 0.8, 0.12);
        let u = TAU / 5.0;
        let b = (a + 0.3 + u / 2.0).rem_euclid(u) - u / 2.0;
        let arm = smax((r * b.sin().abs() - spoke - 0.05 * (3.6 - r)).max(r - 3.7), y - 0.5, 0.15);
        let hub = smax(r - 1.2, y - 0.95, 0.12);
        smin(smin(rim, arm, 0.25), hub, 0.3)
    };
    o.push(add(Func(wheel, c - v(5.1, 1.2, 5.1), c + v(5.1, 1.2, 5.1)), 0.02));
    let front = v(0.0, -1.0, 0.0);
    o.push(add(Disc(c, c + front * 1.45, 0.62, 0.12), 0.04));
    if !cfg.fdm {
        o.push(add(hoop(c + front * 0.72, front, 3.85, 0.16), 0.04));
        for a in round(5, 0.33) {
            o.push(add(Sphere(c + front * 0.8 + v(a.cos(), 0.0, a.sin()) * 0.88, 0.17), 0.02)); // bolts of the hub
        }
    }
}

/// Drum with its cable, the frame, the lever with the brake shoe, and the block that leads the cable away.
fn winch(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    let ax = |y: f64| at(AXLE.0, y, AXLE.1);
    let rc = cfg.pick(0.43, 0.56);
    o.push(add(Disc(ax(-0.5), ax(8.2), 0.62, 0.1), 0.0));
    o.push(add(Disc(ax(2.1), ax(6.5), 2.85, 0.1), 0.02));
    for (y, w) in [(2.6, cfg.pick(0.5, 0.6)), (6.3, cfg.pick(0.32, 0.52))] {
        o.push(add(Disc(ax(y - w), ax(y + w), 4.05, 0.12), 0.03));
    }
    let (y0, y1, n) = (3.4, 5.65, if cfg.fdm { 3 } else { 4 });
    for y in linspace(y0, y1, n) {
        o.push(add(hoop(ax(y), v(0.0, 1.0, 0.0), 3.0, rc), 0.04));
    }
    gear(cfg, &mut o);

    // timber frame: posts, bearers, braces, iron caps
    let mut timber = |x: f64, y: f64, z0: f64, z1: f64, w: f64| {
        o.push(add(Cuboid(at(x, y, (z0 + z1) / 2.0), v(w, w, (z1 - z0) / 2.0), 0.12, M3::ID), 0.05));
        if !cfg.fdm {
            for (dx, k) in [(-0.3, 0.0), (0.25, 0.8)] {
                // grain on the front
                o.push(sub(curve(&[at(x + dx, y - w, z0 + 1.6 + k), at(x + dx + 0.12, y - w, (z0 + z1) / 2.0), at(x + dx - 0.05, y - w, z1 - 0.8 - k)], &[0.09]), 0.03));
            }
        }
    };
    timber(0.75, FRAME_Y, -0.3, 8.6, 0.68);
    timber(POST_X, FRAME_Y, -0.3, 19.0, 0.72);
    timber(1.5, 7.6, -0.3, 8.0, 0.6);
    timber(7.5, 7.6, -0.3, 8.0, 0.6);
    for (y, x0, x1) in [(FRAME_Y - 0.05, 0.6, POST_X), (7.6, 1.5, 7.5)] {
        o.push(add(Cuboid(at((x0 + x1) / 2.0, y, AXLE.1), v((x1 - x0) / 2.0, 0.52, 0.8), 0.12, M3::ID), 0.05));
        o.push(add(Cuboid(at(AXLE.0, y, 0.55), v(3.9 - 0.15 * y, 0.6, 0.55), 0.12, M3::ID), 0.05));
    }
    o.push(add(Disc(ax(8.0), ax(8.5), 0.85, 0.1), 0.03));
    for (x, z) in [(0.75, 8.0), (0.75, 1.5), (POST_X, 10.6), (POST_X, 17.9)] {
        o.push(add(Cuboid(at(x, FRAME_Y, z), v(0.86, 0.86, 0.36), 0.08, M3::ID), 0.03));
        o.push(add(Sphere(at(x, FRAME_Y - 0.86, z), cfg.pick(0.22, 0.32)), 0.02));
    }

    // lever: flat iron by the pivot, round and wrapped where he hangs, a ball at the end
    let d = (lever(-1.0) - lever(0.0)).unit();
    let m = basis(d, UP);
    let r = cfg.pick(0.52, 0.66);
    let (a, b) = (lever(POST_X + 0.9), lever(1.2));
    o.push(add(Cuboid(mix(a, b, 0.5) - v(0.0, 0.35, 0.0), v(0.5, 0.75, (a - b).len() / 2.0), 0.12, M3([v(0.0, 1.0, 0.0), m.0[1], v(0.0, 1.0, 0.0).cross(m.0[1])])), 0.03));
    o.push(add(Cone(lever(1.8) - v(0.0, 0.2, 0.0), lever(0.2), 0.7, r), 0.1));
    o.push(add(Cone(lever(1.2), lever(-10.0), r, r), 0.08));
    o.push(add(Sphere(lever(-10.1), 0.98), 0.08));
    o.push(add(hoop(lever(-9.0), d, r + 0.05, cfg.pick(0.27, 0.36)), 0.05));
    let bolt = lever(POST_X) - v(0.0, 0.7, 0.0);
    o.push(add(Disc(bolt, bolt - v(0.0, 0.75, 0.0), 0.85, 0.1), 0.03));
    o.push(add(Disc(bolt, bolt - v(0.0, 1.05, 0.0), 0.42, 0.08), 0.03));
    // brake: rod, and a shoe on the wide flange
    let top = lever(4.3);
    let shoe_y = 2.45;
    o.push(add(Cone(top, at(4.5, shoe_y, 11.4), cfg.pick(0.5, 0.62), cfg.pick(0.5, 0.62)), 0.1));
    let c = at(AXLE.0, shoe_y, AXLE.1);
    let block = move |p: V3| {
        let q = p - c;
        let (r, a) = (q[0].hypot(q[2]), q[0].atan2(q[2]));
        smax((r - 5.0).max(3.95 - r), ((a.abs() - 0.5) * r).max(q[1].abs() - 0.68), 0.15)
    };
    o.push(add(Func(block, c + v(-3.0, -0.9, 2.5), c + v(3.0, 0.9, 5.2)), 0.04));
    o.push(add(Cone(at(4.5, shoe_y, 11.2), at(4.5, shoe_y, 12.1), 0.95, 0.6), 0.12));

    // the cable runs over a block behind him and down at the edge
    let s = at(-7.3, 4.6, 2.4);
    let y = v(0.0, 1.0, 0.0);
    o.push(add(Disc(s - y * 0.62, s + y * 0.62, 1.75, 0.1), 0.02));
    let e = cfg.pick(0.3, 0.5);
    for k in [-1.0, 1.0] {
        o.push(add(Disc(s + y * (0.8 * k - e), s + y * (0.8 * k + e), 2.1, 0.1), 0.02));
        o.push(add(Cuboid(s + v(0.0, 0.92 * k, -1.2), v(0.9, cfg.pick(0.36, 0.52), 1.5), 0.1, M3::ID), 0.05));
        o.push(add(Disc(s + y * (1.05 * k), s + y * (1.55 * k), 0.55, 0.1), 0.03));
    }
    let wrap = |deg: f64| s + v(deg.to_radians().cos(), 0.0, deg.to_radians().sin()) * 2.0;
    let from = ax(4.6) + v(-0.35, 0.0, 1.0).unit() * 3.0;
    let mut path = vec![from, mix(from, wrap(75.0), 0.5) - UP * 0.35];
    path.extend([75.0, 110.0, 150.0, 185.0].map(wrap));
    path.push(wrap(185.0) - UP * 2.4 - v(0.1, 0.0, 0.0));
    let line = spline(&path, 8);
    o.push(add(crate::sdf::Tube::new(&line, &vec![rc; line.len()], true), 0.05));
    if !cfg.fdm {
        // lay of the cable
        let mut run = 0.0;
        for w in line.windows(2) {
            run += (w[1] - w[0]).len();
            if run > 0.75 {
                run = 0.0;
                let b = basis(w[1] - w[0], UP);
                o.push(sub(curve(&[w[0] + b.0[0] * 0.45 - b.0[2] * 0.3, w[0] + b.0[1] * 0.45, w[0] - b.0[0] * 0.45 + b.0[2] * 0.3], &[0.09]), 0.03));
            }
        }
    }
    o
}

/// Signal bell on a bracket at the top of the post, its cord swinging.
fn bell(cfg: &Cfg) -> Vec<Op> {
    let p = |y: f64, z: f64| at(POST_X, FRAME_Y + y, z);
    let r = cfg.pick(0.42, 0.55);
    let c = p(-2.7, 16.9);
    let mut o = vec![
        add(curve(&[p(-0.4, 18.3), p(-1.4, 19.1), p(-2.5, 19.2), p(-2.7, 18.4)], &[r]), 0.08),
        add(Cone(p(-2.7, 18.6), p(-2.7, 17.7), r, r), 0.05),
    ];
    let lip = cfg.pick(1.36, 1.5);
    let shell = move |q: V3| {
        let (x, z) = ((q[0] - c[0]).hypot(q[1] - c[1]), q[2] - c[2]);
        let edge = interp(z, &[(-1.45, 1.6), (-1.1, lip), (-0.4, 1.1), (0.4, 0.98), (0.8, 0.75), (1.1, 0.3)]);
        smax((x - edge) * 0.8, (z - 1.1).max(-1.45 - z), 0.15)
    };
    o.push(add(Func(shell, c - V3::splat(1.9), c + V3::splat(1.9)), 0.04));
    if !cfg.fdm {
        o.push(sub(Ellipsoid(c - UP * 1.65, v(0.98, 0.98, 0.75), M3::ID), 0.05));
    }
    o.push(add(hoop(c - UP * 0.35, UP, 1.08, cfg.pick(0.17, 0.27)), 0.03));
    o.push(add(Cone(c, c - UP * 1.6, 0.36, 0.36), 0.05));
    o.push(add(Sphere(c - UP * 1.75, cfg.pick(0.52, 0.6)), 0.05));
    o
}

/// Triangular warning sign: a gnome in a pointed hat, falling.
fn sign(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(7.0, -6.0, 3.9), rot(-9.0, 5.0, 24.0), 1.0);
    let tri = |size: f64, y0: f64, y1: f64| {
        let e = V3::splat(size * 2.2);
        Func(move |p: V3| {
            let q = l.1.inv(p - l.0);
            let s = 0.75f64.sqrt();
            let d = [-q[2], s * q[0] + 0.5 * q[2], -s * q[0] + 0.5 * q[2]].into_iter().reduce(|a, b| smax(a, b, 0.5)).unwrap_or(0.0) - size;
            smax(d, (y0 - q[1]).max(q[1] - y1), 0.1)
        }, l.0 - e, l.0 + e)
    };
    let mut o = vec![
        add(l.cone([0.0, 0.5, 0.8], [0.0, 0.75, -4.4], cfg.pick(0.5, 0.62), cfg.pick(0.5, 0.62)), 0.05),
        add(tri(1.75, -0.32, cfg.pick(0.42, 0.95)), 0.03),
        sub(tri(1.32, -1.0, -0.1), 0.03),
    ];
    let r = cfg.pick(0.17, 0.27);
    let y = -0.14;
    let mut line = |a: [f64; 2], b: [f64; 2], r: f64| o.push(add(l.cone([a[0], y, a[1]], [b[0], y, b[1]], r, r), 0.02));
    // head down, arms and legs in the air
    line([-0.12, -0.05], [0.18, 0.55], r * 1.25);
    if cfg.fdm {
        line([0.18, 0.55], [0.1, 1.35], r);
        line([-0.12, -0.05], [-0.95, -0.35], r);
    } else {
        line([0.18, 0.55], [-0.05, 1.2], r);
        line([0.18, 0.55], [0.62, 0.95], r);
        line([-0.05, 0.05], [-0.72, 0.3], r);
        line([-0.05, 0.05], [0.72, -0.05], r);
    }
    o.push(add(l.sphere([-0.24, y, -0.35], cfg.pick(0.31, 0.38)), 0.02));
    o.push(add(l.cone([-0.32, y, -0.5], [-0.55, y, -1.0], cfg.pick(0.3, 0.36), cfg.pick(0.12, 0.26)), 0.02));
    // stones that hold the pole
    let f = l.p(0.0, 0.75, -4.0);
    for (i, a) in round(5, 0.4).enumerate() {
        let k = 0.75 + 0.12 * (i % 3) as f64;
        o.push(add(boulder(v(f[0] + a.cos(), f[1] + a.sin(), H + 0.35), v(k, k * 0.85, 0.65), rot(0.0, 0.0, 40.0 * i as f64), 60 + i as u64), 0.06));
    }
    o
}

/// Oil can knocked over in the rush, oil running out of the spout, and the big wrench beside it.
fn dropped(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(-1.0, -7.1, 1.55), rot(0.0, 0.0, 12.0), 1.0);
    let x = |x: f64| l.p(x, 0.0, 0.0);
    let mut o = vec![
        add(Disc(x(-0.2), x(1.9), 1.3, 0.12), 0.05),
        add(Cone(x(-0.3), x(-1.3), 1.15, 0.42), 0.06),
        add(l.tube(&[[-1.2, 0.0, 0.0], [-2.1, 0.0, 0.1], [-3.1, -0.05, -0.55]], &[0.42, cfg.pick(0.34, 0.5), cfg.pick(0.3, 0.5)]), 0.06),
        add(l.tube(&[[1.5, 0.35, 1.1], [1.55, 0.6, 1.95], [0.2, 0.6, 1.95], [0.1, 0.35, 1.1]], &[cfg.pick(0.3, 0.5)]), 0.05),
        add(Ellipsoid(l.p(-3.5, -0.1, -1.6), v(1.8, 1.35, 0.95), rot(0.0, 0.0, 12.0)), 0.12),
        add(Ellipsoid(l.p(-4.7, 0.5, -1.6), v(1.2, 1.05, 0.9), M3::ID), 0.15),
        add(Cone(l.p(-3.1, -0.05, -0.55), l.p(-3.25, -0.1, -1.2), cfg.pick(0.3, 0.5), 0.42), 0.1),
    ];
    for u in [0.0, 1.7] {
        o.push(add(hoop(x(u), l.dir(1.0, 0.0, 0.0), 1.24, cfg.pick(0.2, 0.3)), 0.03));
    }
    if !cfg.fdm {
        o.push(sub(Disc(x(1.75), x(2.5), 1.0, 0.05), 0.05));
    }
    o
}

/// Open-ended wrench in the frame l: handle along z, jaws at the top.
fn wrench(cfg: &Cfg, l: &Local, len: f64) -> Vec<Op> {
    let t = cfg.pick(0.3, 0.5);
    vec![
        add(l.cuboid([0.0, 0.0, len / 2.0], [cfg.pick(0.4, 0.55), t, len / 2.0], 0.15), 0.05),
        add(Disc(l.p(0.0, -t, len + 0.4), l.p(0.0, t, len + 0.4), 1.05, 0.1), 0.08),
        sub(l.cuboid([0.2, 0.0, len + 1.1], [0.42, 1.0, 0.85], 0.08), 0.03),
    ]
}

/// Marmot sitting up on the lever, a sandwich in its paws, eyes on the gnome.
fn marmot(cfg: &Cfg) -> Vec<Op> {
    let l = Local(lever(3.0) + v(0.0, -0.1, 0.5), rot(0.0, 0.0, -42.0), 1.05);
    let mut o = vec![
        add(union![0.6; l.ell([0.0, 0.2, 1.1], [1.45, 1.4, 1.35]), l.ell([0.0, 0.05, 2.4], [1.12, 1.05, 1.1]), l.ell([0.0, -0.25, 3.55], [0.95, 1.0, 0.85])], 0.12),
        add(l.ell([0.0, -1.05, 3.35], [0.58, 0.55, 0.45]), 0.15), // muzzle
        add(l.ell([0.0, -1.55, 3.55], [0.27, 0.2, 0.2]), 0.03),
        // bread, filling, bread
        add(l.cuboid([0.0, -1.5, 2.05], [0.85, 0.52, cfg.pick(0.24, 0.55)], 0.15), 0.03),
        add(l.tube(&[[0.7, 1.1, 0.5], [1.4, 1.75, 0.0], [2.2, 1.6, -0.5]], &[0.62, 0.72, 0.5]), 0.15), // tail
    ];
    if !cfg.fdm {
        o.push(add(l.cuboid([0.0, -1.55, 2.47], [0.98, 0.58, 0.2], 0.1), 0.02));
        o.push(add(l.cuboid([0.0, -1.5, 2.83], [0.8, 0.5, 0.2], 0.12), 0.02));
        o.push(sub(l.sphere([0.35, -2.1, 2.85], 0.36), 0.03)); // the first bite
        o.push(add(l.cuboid([0.0, -1.48, 3.05], [0.17, 0.15, 0.2], 0.05), 0.02)); // incisors
    }
    for s in [-1.0, 1.0] {
        o.push(add(l.ell([s * 0.62, -0.75, 3.35], [0.45, 0.5, 0.42]), 0.12)); // full cheeks
        o.push(add(l.ell([s * 0.75, 0.15, 4.2], [cfg.pick(0.32, 0.42), cfg.pick(0.27, 0.42), 0.36]), 0.06));
        o.push(add(l.cone([s * 1.0, -0.5, 2.55], [s * 0.72, -1.4, 2.15], cfg.pick(0.38, 0.48), cfg.pick(0.32, 0.46)), 0.08));
        o.push(add(l.ell([s * 1.0, -0.65, 0.75], [0.62, 0.9, 0.8]), 0.12)); // haunch
        o.push(add(l.ell([s * 0.8, -1.4, 0.2], [0.42, 0.75, 0.33]), 0.08));
        if !cfg.fdm {
            o.push(add(l.sphere([s * 0.52, -0.98, 3.88], 0.2), 0.02));
            o.push(sub(l.sphere([s * 0.55, -1.18, 3.9], 0.09), 0.01));
        }
    }
    if !cfg.fdm {
        // fur: short strokes down the back and flanks
        for (row, z) in [0.9, 1.6, 2.3, 3.0].into_iter().enumerate() {
            for i in 0..9 {
                let a = f64::to_radians(-112.0 + 28.0 * i as f64 + 14.0 * (row % 2) as f64);
                let q = |z: f64, k: f64| {
                    let r = interp(z, &[(0.3, 1.3), (1.1, 1.45), (2.4, 1.12), (3.5, 0.98)]) + k;
                    [r * a.sin(), 0.15 + r * a.cos(), z]
                };
                o.push(sub(l.tube(&[q(z + 0.35, 0.02), q(z - 0.3, 0.05)], &[0.1]), 0.04));
            }
        }
    }
    o
}

/// Sleeve or trouser leg creased round the joint c, across the direction `along`.
fn creased(limb: Union, c: V3, along: V3) -> impl Prim {
    let (lo, hi) = limb.bbox();
    Func(move |p: V3| {
        let q = p - c;
        limb.at(p) * 0.9 + 0.13 * (-q.dot(q) / 7.0).exp() * (4.6 * q.dot(along)).cos()
    }, lo, hi)
}

/// Boot in the frame l: ankle at the origin, toes toward -y, the leg toward +z.
fn boot(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let mut o = vec![
        add(union![0.35; l.ell([0.0, 0.1, -0.1], [0.95, 1.05, 1.0]), l.cone([0.0, -0.6, -0.25], [0.0, -1.75, -0.4], 0.9, 0.9), l.cone([0.0, 0.0, 0.0], [0.0, 0.05, 1.2], 0.88, 0.95)], 0.08),
        add(l.cuboid([0.0, -0.8, -1.12], [1.0, 1.95, 0.27], 0.2), 0.04),
        add(l.cuboid([0.0, 0.65, -1.42], [0.88, 0.55, 0.27], 0.12), 0.04),
        add(hoop(l.p(0.0, 0.05, 1.25), l.dir(0.0, 0.0, 1.0), 0.95, cfg.pick(0.3, 0.42)), 0.06),
    ];
    if !cfg.fdm {
        for (y, z) in [(-1.15, 0.52), (-0.75, 0.72), (-0.72, 1.05)] {
            o.push(add(l.cone([-0.45, y, z - 0.08], [0.45, y, z - 0.08], 0.15, 0.15), 0.03)); // laces
        }
        for (x, y) in [(-0.5, -2.1), (0.5, -2.1), (0.0, -1.5), (-0.5, -0.9), (0.5, -0.9)] {
            o.push(add(l.sphere([x, y, -1.4], 0.2), 0.02)); // hobnails
        }
    }
    o
}

fn legs(cfg: &Cfg) -> Vec<Op> {
    let t = trunk();
    let mut o = Vec::new();
    // left: straight against the post of the winch; right: kicking
    let post = 0.75 - 0.68;
    let brace = at(post - 1.55, FRAME_Y + 0.05, 4.1);
    let kick = at(-8.0, -2.3, 2.75);
    for (s, ankle, pole, toe, up) in [(1.0, brace, v(0.0, -1.0, 0.15), v(0.0, -0.25, 1.0), v(-1.0, 0.0, 0.1)), (-1.0, kick, v(-0.6, -1.0, 0.5), v(-0.55, -0.6, -0.42), v(0.0, 0.0, 0.0))] {
        let hip = t.p(s * 1.25, 0.0, 0.2);
        let (k, a) = two_bone(hip, ankle, 3.05, 3.0, pole);
        let shin = (a - k).unit();
        let u = if s > 0.0 { up.unit() } else { -shin };
        let y = -(toe - u * toe.dot(u)).unit();
        let l = Local(a, M3([y.cross(u), y, u]), 1.0);
        let cuff = a + u * 1.35;
        o.push(add(creased(union![0.5; Cone(hip, k, 1.6, 1.3), Cone(k, mix(k, cuff, 0.95), 1.28, 1.22)], k, (a - hip).unit()), 0.3));
        o.push(add(hoop(mix(k, cuff, 0.9), cuff - k, 1.12, cfg.pick(0.34, 0.46)), 0.08));
        if s < 0.0 {
            // patch on the knee
            let n = (pole - shin * pole.dot(shin)).unit();
            let m = M3([n.cross(shin).unit(), n, shin]);
            let f = Local(k + n * 1.05, m, 1.0);
            o.push(add(f.cuboid([0.0, 0.0, 0.0], [0.72, 0.4, 0.72], 0.15), 0.05));
        }
        o.extend(boot(cfg, &l));
    }
    o
}

fn body(cfg: &Cfg) -> Vec<Op> {
    let t = trunk();
    let rows = vec![[-0.9, 1.7, 1.5, 0.0, 0.1], [0.3, 2.45, 2.1, 0.0, 0.05], [1.6, 2.6, 2.45, 0.0, -0.25], [3.2, 2.45, 2.2, 0.0, -0.25], [4.7, 2.4, 1.85, 0.0, -0.05], [5.9, 2.05, 1.5, 0.0, 0.05], [6.9, 1.25, 1.15, 0.0, 0.05], [7.5, 0.9, 0.9, 0.0, 0.0]];
    let mut o = Vec::new();
    // overalls: a slack seat, bib in front and a lower one behind
    let bib = |a: f64| {
        let ease = |x: f64| x.clamp(0.0, 1.0).powi(2) * (3.0 - 2.0 * x.clamp(0.0, 1.0));
        2.35 + 2.75 * ease((0.86 - a.abs()) / 0.22) + 1.6 * ease((a.abs() - 2.3) / 0.3)
    };
    let out = cfg.pick(0.3, 0.36);
    let overalls = Gown {
        rows: rows.iter().map(|r| [r[0], r[1] + out, r[2] + out, r[3], r[4]]).collect(),
        folds: |a: f64, z: f64| 0.13 * ((2.4 - z) / 2.0).clamp(0.0, 1.0) * (5.0 * a + 2.2 * z).cos(),
        frame: t,
    };
    let edge = linspace(-PI, PI, 97).map(|a| overalls.on(a.to_degrees(), bib(a), -0.06).0).collect::<Vec<_>>();
    let straps = [-1.0, 1.0].map(|s| {
        let (a, b) = (overalls.on(s * 33.0, 4.65, 0.1).0, overalls.on(s * 162.0, 3.7, 0.1).0);
        curve(&[a, t.p(s * 1.4, -1.35, 6.2), t.p(s * 1.45, -0.1, 7.05), t.p(s * 1.35, 1.35, 6.1), b], &[cfg.pick(0.36, 0.5)])
    });
    let buttons = [-33.0, 33.0].map(|a| overalls.on(a, 4.55, 0.22));
    let pocket = overalls.line(&[(-19.0, 4.1), (-19.0, 2.75), (-10.0, 2.45), (10.0, 2.45), (19.0, 2.75), (19.0, 4.1), (0.0, 4.1), (-19.0, 4.1)], 0.05);
    let pen = overalls.on(9.0, 4.1, 0.25);
    let hips = [-74.0, 74.0].map(|a: f64| overalls.line(&[(a - 20.0, 1.7), (a, 1.3), (a + 18.0, 0.7)], 0.05));
    let loop_ = overalls.on(-118.0, 1.0, 0.45);
    let rag = overalls.on(143.0, 1.2, 0.2);
    o.push(add(overalls, 0.12));
    o.push(sub(Func(move |p: V3| {
        let q = t.1.inv(p - t.0);
        (bib(q[0].atan2(-q[1] - 0.15)) - q[2]) * 0.4
    }, t.p(0.0, 0.0, 5.0) - V3::splat(4.4), t.p(0.0, 0.0, 5.0) + V3::splat(4.4)), 0.05));
    // shirt, dragged up in creases toward the arms
    let shirt = Gown {
        rows,
        folds: |a: f64, z: f64| 0.09 * ((z - 2.0) / 2.0).clamp(0.0, 1.0) * (8.0 * a + 1.8 * z * a.signum()).cos(),
        frame: t,
    };
    o.push(add(shirt, 0.05));
    o.push(add(crate::sdf::Tube::new(&edge, &vec![cfg.pick(0.26, 0.4); edge.len()], true), 0.06));
    for s in straps {
        o.push(add(s, 0.06));
    }
    for (p, n) in buttons {
        o.push(add(Disc(p - n * 0.3, p + n * 0.2, cfg.pick(0.42, 0.52), 0.1), 0.03));
        if !cfg.fdm {
            o.push(sub(Sphere(p + n * 0.3, 0.17), 0.02));
        }
    }
    if !cfg.fdm {
        o.push(add(crate::sdf::Tube::new(&pocket, &[0.18; 8], true), 0.05));
        for h in hips {
            o.push(sub(curve(&h, &[0.14]), 0.05));
        }
        o.push(add(Cone(pen.0 - UP * 0.7, pen.0 + UP * 0.75, 0.26, 0.26), 0.04)); // pencil
    }
    // the wrench hangs from a loop at his right hip, a rag out of the back pocket
    let (p, n) = loop_;
    let down = t.dir(0.15, 0.0, -1.0);
    let x = down.cross(n).unit();
    let w = Local(p - down * 2.0, M3([x, down.cross(x), down]), 1.0);
    o.extend(wrench(cfg, &Local(w.p(0.0, 0.0, 0.0), w.1, 0.95), 4.2));
    o.push(add(hoop(p + n * 0.05, down, 0.62, cfg.pick(0.27, 0.4)), 0.05));
    let (p, n) = rag;
    let side = UP.cross(n).unit();
    for (i, x) in [-0.65, 0.0, 0.65].into_iter().enumerate() {
        o.push(add(curve(&[p + UP * 0.5 + side * (0.4 * x), p + n * 0.35 + side * (0.8 * x), p + n * 0.4 - UP * (1.6 + 0.4 * (i % 2) as f64) + side * (1.3 * x)], &[cfg.pick(0.4, 0.52)]), 0.12));
    }

    // arms: sleeves slid down to the elbow, hands over the lever
    let d = (lever(-1.0) - lever(0.0)).unit();
    let rh = cfg.pick(0.52, 0.66);
    for (s, x) in [(1.0, -1.45), (-1.0, -7.3)] {
        let c = lever(x);
        let back = v(0.0, 1.0, -0.1).unit();
        let m = basis(d, back);
        let wrist = c + m.0[1] * (rh + 0.35) - m.0[0] * 1.15;
        let sh = t.p(s * 2.0, 0.1, 5.75) + UP * 0.3;
        let (e, w) = two_bone(sh, wrist, 3.6, 3.5, v(s, -0.25, -0.1));
        let (d1, d2) = ((e - sh).unit(), (w - e).unit());
        let cuff = e + d2 * 0.25;
        o.push(add(creased(union![0.5; Sphere(sh - d1 * 0.2, 1.35), Cone(sh, e, 1.3, 1.1), Sphere(cuff, 1.08)], mix(sh, e, 0.6), d1), 0.35));
        o.push(add(hoop(cuff + d2 * 0.35, d2, 0.92, cfg.pick(0.36, 0.46)), 0.08));
        // straining forearm
        o.push(add(union![0.4; Cone(cuff, mix(e, w, 0.5), 0.78, 0.86), Cone(mix(e, w, 0.5), w, 0.86, 0.6)], 0.06));
        o.push(add(Cone(w, c + m.0[1] * (rh + 0.4) - m.0[0] * 0.2, 0.6, 0.55), 0.2));
        o.extend(grip(cfg, c, d, back, rh, 1.12, s));
    }
    o
}

/// Head between the arms: teeth clenched, eyes on the lever, moustache on end. Leather cap with its ear flaps flying,
/// goggles pushed up.
fn head(cfg: &Cfg) -> Vec<Op> {
    let t = trunk();
    let l = Local(t.p(0.05, -1.25, 9.05), t.1 * rot(-7.0, -4.0, 6.0), 1.0);
    let mut o = vec![add(Cone(t.p(0.0, 0.0, 6.6), l.p(0.0, 0.2, -0.8), 1.3, 1.2), 0.3)];
    o.extend(face(cfg, &l, Mouth::Grit, (0.08, 0.13), (0.95, 0.56), 0.0));
    for s in [-1.0, 1.0] {
        o.push(add(l.ell([s * 1.2, -1.35, -0.85], [0.68, 0.62, 0.62]), 0.2)); // cheeks blown up
        // brows drawn down to the nose
        o.extend(lock(cfg, &l, &[[s * 0.22, -2.2, 0.5], [s * 0.8, -2.2, 0.82], [s * 1.5, -1.8, 1.0]], [0.0, 0.0, 1.0], 0.13, 2, (0.29, 0.22), 0.07));
        o.extend(lock(cfg, &l, &[[s * 0.3, -2.35, -0.78], [s * 0.9, -2.35, -0.72], [s * 1.6, -2.1, -0.45], [s * 2.2, -1.9, 0.1]], [0.0, 0.0, 1.0], 0.1, 2, (0.27, 0.24), 0.08));
        // side whiskers down to the jaw
        for (i, z) in [0.1, -0.5, -1.05].into_iter().enumerate() {
            let k = i as f64;
            o.extend(lock(cfg, &l, &[[s * 1.72, -0.55 - 0.1 * k, z + 0.35], [s * (1.95 - 0.08 * k), -0.7 - 0.15 * k, z - 0.35], [s * (2.0 - 0.25 * k), -0.85 - 0.2 * k, z - 1.05]], [0.0, 1.0, 0.0], 0.28, 2, (0.32, 0.25), 0.08));
        }
    }
    // the clenched teeth, wide enough to show under the moustache
    o.push(add(l.ell([0.0, -1.7, -1.5], [1.1, 0.62, 0.62]), 0.15));
    o.push(sub(l.ell([0.0, -2.5, -1.5], [0.86, 0.42, 0.36]), 0.05));
    if !cfg.fdm {
        o.push(add(l.ell([0.0, -1.82, -1.5], [0.86, 0.42, 0.36]), 0.02));
        for x in [-0.42, 0.0, 0.42] {
            let y = -2.27 + 0.35 * x * x;
            o.push(sub(l.cone([x, y, -1.2], [x, y, -1.8], 0.12, 0.12), 0.02));
        }
        o.push(sub(l.tube(&[[-0.7, -2.08, -1.5], [0.0, -2.27, -1.5], [0.7, -2.08, -1.5]], &[0.12]), 0.02));
    }
    // tuft on the chin
    for x in [-0.45, 0.0, 0.45] {
        o.extend(lock(cfg, &l, &[[x, -1.8, -2.4], [x * 1.1, -2.1, -2.8], [x * 0.6, -2.15, -3.35 + 0.4 * x.abs()]], [1.0, 0.0, 0.0], 0.2, 2, (0.34, 0.25), 0.1));
    }
    // cap
    let cap = l.1 * rot(-10.0, 0.0, 0.0);
    let dome = union![0.3; Ellipsoid(l.p(0.0, 0.15, 0.95), v(2.12, 2.3, 1.85), cap)];
    o.push(add(Clip(dome, Cuboid(l.p(0.0, 0.15, 3.1), v(3.0, 3.2, 1.95), 0.1, cap), 0.1), 0.05));
    let k = Local(l.p(0.0, 0.15, 1.28), cap, 1.0);
    let ring: Vec<[f64; 3]> = linspace(0.0, TAU, 33).map(|a: f64| [2.12 * a.sin(), -2.28 * a.cos(), 0.0]).collect();
    o.push(add(k.tube(&ring, &[cfg.pick(0.36, 0.46)]), 0.06));
    if !cfg.fdm {
        for s in [-1.0, 0.0, 1.0] {
            // seams over the crown
            let p: Vec<[f64; 3]> = linspace(-62.0, 62.0, 9).map(|a: f64| { let (n, c) = a.to_radians().sin_cos(); [s * 1.25 * c, 2.32 * n, -0.32 + 1.87 * c * (1.0 - 0.12 * s.abs())] }).collect();
            o.push(sub(k.tube(&p, &[0.1]), 0.05));
        }
    }
    o.push(add(k.sphere([0.0, 0.1, 1.55], cfg.pick(0.36, 0.45)), 0.05));
    // flaps thrown out by the last jerk of the lever, their strings after them
    for s in [-1.0, 1.0] {
        let tip = [s * 3.5, 0.05, 0.05];
        o.push(add(l.ell_r([s * 2.65, 0.2, 0.62], [1.3, cfg.pick(0.36, 0.5), 0.98], rot(0.0, s * 32.0, s * 10.0)), 0.12));
        o.push(add(l.tube(&[tip, [s * 3.75, -0.2, -0.4], [s * 3.65, -0.4, -1.0]], &[cfg.pick(0.27, 0.48)]), 0.08));
    }
    // goggles over the band
    for s in [-1.0, 1.0] {
        let (n, c) = f64::to_radians(s * 21.0).sin_cos();
        let q = k.p(2.2 * n, -2.4 * c, 0.32);
        let d = k.dir(n, -c, 0.28);
        o.push(add(Disc(q - d * 0.4, q + d * 0.3, 0.8, 0.1), 0.04));
        o.push(add(hoop(q + d * 0.3, d, 0.66, cfg.pick(0.2, 0.32)), 0.03));
        if !cfg.fdm {
            o.push(sub(Disc(q + d * 0.18, q + d * 0.9, 0.46, 0.05), 0.03));
            o.push(add(Ellipsoid(q + d * 0.12, v(0.44, 0.44, 0.16), basis(d, UP)), 0.02));
        }
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let relief = heightfield(Style::Flagstone, 1777);
    let mut ops = vec![ground(base_dims(DIAM).2, 1.0, move |x, y| relief(x, y))];
    ops.extend(winch(cfg));
    ops.extend(bell(cfg));
    ops.extend(sign(cfg));
    ops.extend(dropped(cfg));
    ops.extend(marmot(cfg));
    ops.extend(legs(cfg));
    ops.extend(body(cfg));
    ops.extend(head(cfg));
    let mut f = field(cfg, &ops, 0.12);
    let fuller = cfg.pick(0.015, 0.06); // for the wall-thickness limit
    f.map(|_, d| d - fuller);
    Ok(finish(cfg, f, DIAM)?.into())
}

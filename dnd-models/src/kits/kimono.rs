//! Robes, sashes, pinned-up hair, straw sandals and the paper umbrella of the Japan-Inspired Village's people, for Rust figures
//! (Tea Master, Inn Hostess, Silk Merchant, Shrine Maiden; no Python original).
use crate::geom::{basis, linspace, v, UP, V3};
use crate::kits::city::combed;
use crate::kits::folk::{curve, grip, hoop, mix, two_bone, Disc, Gown, Local};
use crate::kits::rustic::Hold;
use crate::sdf::{add, smax, sub, Cone, Ellipsoid, Func, Op, Prim, Sphere, Tube};
use crate::{union, Cfg};
use std::f64::consts::TAU;

/// Two collars crossed on the breast, the left one on top, the edge of the under-robe inside each. top: height at the neck,
/// deep: how far below it they cross.
pub fn collar<F: Fn(f64, f64) -> f64 + Send + Sync>(cfg: &Cfg, g: &Gown<F>, top: f64, deep: f64) -> Vec<Op> {
    let r = cfg.pick(0.38, 0.5);
    let z = |k: f64| top - k * deep;
    let mut o = Vec::new();
    for (s, end) in [(-1.0, [(4.0, z(0.85)), (6.0, z(1.0))]), (1.0, [(-2.0, z(1.0)), (-30.0, z(1.45))])] {
        // under-robe, nearer to the throat
        o.push(add(curve(&g.line(&[(s * 150.0, top + 0.25), (s * 58.0, top + 0.05), (s * 20.0, z(0.42)), (s * 5.0, z(0.72))], 0.02), &[0.85 * r]), 0.08));
        let line = [(s * 180.0, top), (s * 130.0, top), (s * 70.0, z(0.1)), (s * 32.0, z(0.5)), end[0], end[1]];
        o.push(add(curve(&g.line(&line, 0.14), &[r]), 0.05));
    }
    o
}

/// Wide sash: the gown thickened by `out` between two heights, a cord round its middle with a flat knot in front.
pub fn obi<F: Fn(f64, f64) -> f64 + Send + Sync + 'static>(cfg: &Cfg, g: Gown<F>, z0: f64, z1: f64, out: f64) -> Vec<Op> {
    let m = 0.5 * (z0 + z1);
    let r = cfg.pick(0.31, 0.44);
    let cord = g.band(-180.0, 180.0, m, out, r);
    let edges = [z0 + 0.1, z1 - 0.1].map(|z| g.band(-180.0, 180.0, z, out - 0.12, cfg.pick(0.3, 0.42)));
    let (p, n) = g.on(0.0, m, out + 0.12);
    let (lo, hi) = g.bbox();
    let half = 0.5 * (z1 - z0);
    let band = move |p: V3| smax(g.at(p) - out, ((g.frame.local(p)[2] - m).abs() - half) * g.frame.s, 0.15);
    let mut o = vec![add(Func(band, lo - V3::splat(out), hi + V3::splat(out)), 0.04)];
    o.extend(edges.map(|e| add(e, 0.06)));
    o.push(add(cord, 0.05));
    o.push(add(Ellipsoid(p, v(0.62, 0.36, 0.42), basis(UP, n)), 0.05));
    o
}

/// The drum knot of a wide sash. l: its middle on the back, +y away from the back.
pub fn drum(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let r = cfg.pick(0.3, 0.44);
    let mut o = vec![
        add(l.cuboid([0.0, 0.35, -1.5], [1.15, 0.45, 1.05], 0.25), 0.1), // the end that hangs out below
        add(l.cuboid([0.0, 0.5, 0.15], [1.7, 0.85, 1.4], 0.5), 0.08),
        add(l.tube(&[[-1.75, 0.0, 0.1], [-1.5, 1.2, 0.1], [0.0, 1.4, 0.1], [1.5, 1.2, 0.1], [1.75, 0.0, 0.1]], &[r]), 0.05),
        add(l.tube(&[[-1.7, 0.1, 1.45], [0.0, 0.75, 1.65], [1.7, 0.1, 1.45]], &[0.42]), 0.12), // the pad that carries it
    ];
    if !cfg.fdm {
        // the turned cloth shows at both sides
        for s in [-1.0, 1.0] {
            o.push(sub(l.tube(&[[s * 1.72, 0.3, -0.8], [s * 1.72, 0.75, -0.3], [s * 1.72, 0.75, 0.7], [s * 1.72, 0.3, 1.0]], &[0.13]), 0.05));
        }
    }
    o
}

/// Sleeve with its long pocket hanging from elbow and forearm; the bare arm comes out of it at `cut` of the forearm. s: scale of
/// the arm, drop: how far the pocket hangs.
pub fn sleeve(cfg: &Cfg, joints: [V3; 3], cut: f64, s: f64, drop: f64) -> Vec<Op> {
    sleeve_flying(cfg, joints, cut, s, UP * -drop)
}

/// `sleeve` in motion: the pocket hangs or flies along `fall`, as far as that is long.
pub fn sleeve_flying(cfg: &Cfg, [sh, e, w]: [V3; 3], cut: f64, s: f64, fall: V3) -> Vec<Op> {
    let down = fall.unit();
    let d = (w - e).unit();
    let end = mix(e, w, cut);
    let mut o = vec![add(union![0.6 * s; Sphere(sh, 1.42 * s), Cone(sh, e, 1.4 * s, 1.3 * s), Cone(e, end, 1.3 * s, 1.25 * s)], 0.35)];
    let a = mix(e, sh, 0.25);
    let side = (end - a).cross(-down).unit();
    let n = cfg.choose(6, 5);
    let mut low = Vec::new();
    for i in 0..n {
        let u = i as f64 / (n - 1) as f64;
        let q = mix(a, end, u);
        let b = q + fall * (1.0 - 0.3 * (1.0 - u).powi(2));
        o.push(add(curve(&[q, mix(q, b, 0.55) + side * (0.16 * (4.4 * u).sin()), b], &[0.75 * s, 0.52, 0.5]), 0.45));
        low.push(b);
    }
    o.push(add(curve(&low, &[0.52]), 0.25));
    // open end, its rolled edge, the slit of the pocket
    o.push(sub(Cone(end + d * 0.5, end - d * 0.7, 0.92 * s, 0.75 * s), 0.08));
    o.push(add(hoop(end - d * 0.12, d, 1.2 * s, cfg.pick(0.3, 0.42)), 0.08));
    if !cfg.fdm {
        let f = d.with_z(0.0).unit() * 0.5;
        o.push(sub(curve(&[end + f + down * (1.3 * s), end + f + down * (fall.len() - 0.3)], &[0.14]), 0.06));
    }
    o.push(add(Cone(e, w, 0.85 * s, 0.62 * s), 0.08));
    o
}

/// Arm in such a sleeve with the hand closed round something. Returns the parts, the elbow and the wrist.
#[allow(clippy::too_many_arguments)]
pub fn arm(cfg: &Cfg, sh: V3, hold: Hold, pole: V3, cut: f64, s: f64, hand: f64, drop: f64) -> (Vec<Op>, V3, V3) {
    arm_flying(cfg, sh, hold, pole, cut, s, hand, UP * -drop)
}

/// `arm` in a `sleeve_flying`.
#[allow(clippy::too_many_arguments)]
pub fn arm_flying(cfg: &Cfg, sh: V3, hold: Hold, pole: V3, cut: f64, s: f64, hand: f64, fall: V3) -> (Vec<Op>, V3, V3) {
    let axis = hold.axis.unit();
    let out = hold.out.perp(axis);
    let (e, w) = two_bone(sh, hold.c + out * (hold.rh + 0.95 * hand), 4.1 * s, 3.9 * s, pole);
    let mut o = sleeve_flying(cfg, [sh, e, w], cut, s, fall);
    o.push(add(Cone(w - (w - e).unit() * 0.3, hold.c + out * (hold.rh + 0.45 * hand), 0.62 * s, 0.58 * hand), 0.15));
    o.extend(grip(cfg, hold.c, axis, out, hold.rh, hand, hold.thumb));
    (o, e, w)
}

/// Hair combed up into a rolled bun at the back of the crown, over the head of `faces::woman`.
pub fn updo(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let knot = [0.0, 1.75, 1.75];
    let mut o = combed(cfg, l, knot, 98.0);
    o.push(add(l.ell([0.0, 1.95, 2.0], [1.25, 1.05, 1.0]), 0.12));
    o.push(add(hoop(l.p(0.0, 1.6, 1.75), l.dir(0.0, 0.6, 0.8), 1.05, cfg.pick(0.34, 0.46)), 0.1));
    if !cfg.fdm {
        for x in [-0.6, 0.0, 0.6] {
            o.push(sub(l.tube(&[[x, 1.35, 2.95 - 0.3 * x * x], [1.1 * x, 2.2, 3.0 - 0.3 * x * x], [1.1 * x, 3.02 - 0.3 * x * x, 2.1]], &[0.1]), 0.05));
        }
    }
    o
}

/// Hairpin from a to b (local points of the head) with a knob at b.
pub fn pin(cfg: &Cfg, l: &Local, a: [f64; 3], b: [f64; 3], knob: f64) -> Vec<Op> {
    let r = cfg.pick(0.3, 0.44);
    vec![add(l.cone(a, b, r, r), 0.04), add(l.sphere(b, cfg.pick(knob, knob.max(0.52))), 0.05)]
}

/// Raised blossom of five petals on the cloth of a gown, `r` from its middle to the tip of a petal.
pub fn blossom<F: Fn(f64, f64) -> f64 + Send + Sync>(cfg: &Cfg, g: &Gown<F>, deg: f64, z: f64, r: f64) -> Vec<Op> {
    let (p, n) = g.on(deg, z, 0.0);
    let m = basis(n, UP);
    let mut o: Vec<Op> = (0..5).map(|i| {
        let (s, c) = (TAU * i as f64 / 5.0 + 0.3).sin_cos();
        let d = m.0[0] * s + m.0[1] * c;
        add(Ellipsoid(p + d * (0.6 * r), v(0.34 * r, cfg.pick(0.2, 0.3), 0.44 * r), basis(d, n)), 0.05)
    }).collect();
    o.push(if cfg.fdm { add(Sphere(p + n * 0.15, 0.3), 0.05) } else { sub(Sphere(p + n * 0.25, 0.2), 0.04) });
    o
}

/// Straw sandal, 3.2 units long, on z = 0 of l with its toe toward -y; with a foot in a split-toed sock if `worn`.
pub fn sandal(cfg: &Cfg, l: &Local, worn: bool) -> Vec<Op> {
    let mut o = vec![add(union![0.3; l.ell([0.0, 0.75, 0.2], [0.72, 0.9, 0.34]), l.ell([0.0, -0.75, 0.2], [0.82, 0.95, 0.34]), l.cuboid([0.0, 0.0, 0.2], [0.66, 0.9, 0.28], 0.15)], 0.03)];
    if worn {
        o.push(add(union![0.35; l.ell([0.0, 0.7, 0.85], [0.6, 0.75, 0.7]), l.ell([0.0, -0.5, 0.7], [0.66, 1.05, 0.45])], 0.05));
        if !cfg.fdm {
            o.push(sub(l.cone([-0.22, -1.6, 0.75], [-0.2, -0.95, 1.1], 0.11, 0.08), 0.04)); // the split toe
        }
    }
    let r = cfg.pick(0.27, 0.42);
    let h = if worn { 1.15 } else { 0.72 };
    for s in [-1.0, 1.0] {
        o.push(add(l.tube(&[[-0.1, -0.95, if worn { 0.95 } else { 0.45 }], [s * 0.4, -0.3, h], [s * 0.68, 0.45, 0.35]], &[r]), 0.06));
    }
    o
}

/// Open paper umbrella. u: z out of the crown, the origin in the middle of the rim; radius r, height `rise`, n ribs, the shaft
/// `shaft` long below the rim, of radius `haft`.
pub fn umbrella(cfg: &Cfg, u: Local, r: f64, rise: f64, n: usize, shaft: f64, haft: f64) -> Vec<Op> {
    let t = cfg.pick(0.42, 0.62);
    let k = n as f64;
    // the paper sags between the ribs
    let sag = move |x: f64, y: f64| 0.5 - 0.5 * (k * x.atan2(y)).cos();
    let paper = move |x: f64, y: f64| {
        let q = x.hypot(y) / r;
        rise * (1.0 - 0.85 * q - 0.15 * q * q) - 0.3 * q * sag(x, y)
    };
    let e = u.r.extent(v(r + 0.4, r + 0.4, rise + 1.2));
    let sheet = move |p: V3| {
        let q = u.local(p);
        smax(((q[2] - paper(q[0], q[1])).abs() - t) * 0.88, q[0].hypot(q[1]) - r + 0.28 * sag(q[0], q[1]), 0.18)
    };
    let mut o = vec![add(Func(sheet, u.c - e, u.c + e), 0.0)];
    let hem: Vec<V3> = linspace(0.0, TAU, 121).map(|a: f64| {
        let q = r - 0.22 - 0.28 * (0.5 - 0.5 * (k * a).cos());
        u.p(q * a.sin(), q * a.cos(), paper(q * a.sin(), q * a.cos()))
    }).collect();
    o.push(add(Tube::new(&hem, &[cfg.pick(0.48, 0.72); 121], true), 0.12));
    let up = u.r.0[2];
    o.push(add(u.cone([0.0, 0.0, rise - 0.3], [0.0, 0.0, -shaft], haft, haft), 0.1));
    o.push(add(Disc(u.p(0.0, 0.0, -1.0), u.p(0.0, 0.0, -2.0), haft + 0.42, 0.12), 0.06));
    for i in 0..n {
        let (s, c) = (TAU * i as f64 / k).sin_cos();
        let q = |a: f64, d: f64| [a * s, a * c, paper(a * s, a * c) + d];
        let b = cfg.pick(0.28, 0.42);
        o.push(add(u.cone(q(0.6, -t), q(r - 0.2, -t), b, b), 0.08));
        o.push(add(u.cone(q(1.0, t), q(r - 0.1, t), cfg.pick(0.16, 0.25), cfg.pick(0.16, 0.25)), 0.1));
        o.push(add(u.sphere(q(r, 0.0), cfg.pick(0.44, 0.64)), 0.1));
        if !cfg.fdm || i % 2 == 0 {
            let b = cfg.pick(0.31, 0.5);
            o.push(add(u.cone([0.5 * s, 0.5 * c, -1.5], q(0.58 * r, -t), b, b), 0.08));
        }
    }
    if !cfg.fdm {
        // painted ring
        for a in [0.62, 0.72] {
            let line: Vec<V3> = linspace(0.0, TAU, 97).map(|w: f64| { let (x, y) = (a * r * w.sin(), a * r * w.cos()); u.p(x, y, paper(x, y) + t + 0.02) }).collect();
            o.push(sub(Tube::new(&line, &[0.1; 97], true), 0.04));
        }
    }
    // oiled cap, tied
    o.push(add(u.cone([0.0, 0.0, rise - 0.1], [0.0, 0.0, rise + t + 0.6], 0.95, 0.6), 0.12));
    o.push(add(hoop(u.p(0.0, 0.0, rise + t + 0.3), up, 0.66, cfg.pick(0.24, 0.32)), 0.04));
    o.push(add(u.sphere([0.0, 0.0, rise + t + 0.95], 0.62), 0.08));
    o
}

/// Hips, thighs and shins of someone who sits on their heels in a closed robe, the feet in socks behind, soles up. b: on the mat
/// under the pelvis, -y ahead; the pelvis is 3.2 above it, the knees 6.2 ahead.
pub fn seiza(cfg: &Cfg, b: &Local) -> Vec<Op> {
    let mut o = vec![add(b.ell([0.0, 0.6, 3.1], [2.6, 2.3, 2.0]), 0.1)];
    for s in [-1.0, 1.0] {
        o.push(add(union![0.7; b.cone([s * 1.1, 0.3, 3.0], [s * 1.45, -4.6, 1.95], 1.8, 1.45), b.cone([s * 1.45, -4.5, 1.2], [s * 1.25, 1.4, 0.95], 1.25, 1.1)], 0.5));
        o.push(add(union![0.4; b.ell([s * 1.0, 2.7, 0.9], [0.75, 0.8, 0.72]), b.ell([s * 0.85, 3.9, 0.6], [0.7, 1.15, 0.5])], 0.12));
        if !cfg.fdm {
            o.push(sub(b.tube(&[[s * 1.62, 2.9, 0.95], [s * 1.52, 3.7, 0.6]], &[0.12]), 0.05)); // clasps of the sock
        }
        for (x0, z0, x1, z1) in [(1.9, 4.6, 2.2, 3.1), (2.6, 3.7, 2.75, 2.2)] {
            o.push(sub(b.tube(&[[s * x0, -0.6, z0], [s * (x0 + x1) * 0.52, -2.3, 0.5 * (z0 + z1)], [s * x1, -4.1, z1]], &[0.12, cfg.pick(0.22, 0.28), 0.12]), 0.2));
        }
        // hem round the knees and along the shins
        o.push(add(b.tube(&[[0.0, -5.85, 0.25], [s * 1.6, -5.85, 0.25], [s * 2.75, -4.9, 0.25], [s * 2.75, -1.5, 0.25], [s * 2.5, 1.2, 0.25], [s * 1.6, 2.2, 0.5]], &[0.44]), 0.3));
    }
    // cloth over the lap, the edge of the robe across it
    o.push(add(union![1.0; b.cone([-1.4, -3.9, 2.3], [1.4, -3.9, 2.3], 1.15, 1.15), b.ell([0.0, -1.8, 2.7], [2.4, 2.6, 1.7])], 0.6));
    o.push(add(b.tube(&[[0.9, -1.8, 4.25], [1.15, -3.6, 3.55], [1.25, -5.0, 2.75], [1.3, -5.75, 1.6], [1.4, -5.8, 0.3]], &[cfg.pick(0.32, 0.46)]), 0.1));
    o
}

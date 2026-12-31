//! Snails: the shell, and a whole one that crawls (Natural Stone Span, Giant Snail; no Python original).
use crate::geom::{linspace, v, V3};
use crate::kits::place::Local;
use crate::sdf::{add, bounds, sub, Func, Op, Prim, Tube};
use crate::Cfg;

/// Middle of the shell's coil in the frame of its snail, and its largest radius.
const COIL: [f64; 2] = [1.0, 7.4];
const COIL_R: f64 = 9.5;

/// Shell of a snail that crawls toward -x: from the mouth above the neck up over the front and the top, then down behind and
/// inward. Each turn is 1.9 times as large as the one inside it; the coil is 1.7 times as wide as high and slants toward -y.
pub fn shell(cfg: &Cfg, k: &Local) -> impl Prim + 'static {
    let (turns, n) = (2.6, 72);
    let (mut pts, mut rs) = (Vec::new(), Vec::new());
    for t in linspace(0.0, turns, n) {
        let out = COIL_R * 1.9_f64.powf(-t);
        let (s, c) = (230.0 - 360.0 * t).to_radians().sin_cos();
        pts.push(v(COIL[0] + 0.7 * out * c, -4.0 / 1.7 * (1.0 - out / COIL_R), COIL[1] + 0.7 * out * s));
        rs.push(0.3 * out);
    }
    let coil = Tube::new(&pts, &rs, true);
    let (lo, hi) = coil.bbox();
    let corners = (0..8).map(|i| {
        let q = v([lo, hi][i & 1][0], 1.7 * [lo, hi][i >> 1 & 1][1], [lo, hi][i >> 2][2]);
        (k.at(q), k.at(q))
    });
    let (lo, hi) = bounds(corners);
    // growth lines, on the large shell in resin only
    let line = if cfg.fdm || k.s < 1.0 { 0.0 } else { 0.11 };
    let k = *k;
    let f = move |p: V3| {
        let q = k.local(p);
        let (x, z) = (q[0] - COIL[0], q[2] - COIL[1]);
        let relief = line * (x.hypot(z) / 5.0).min(1.0) * (38.0 * z.atan2(x)).cos();
        (coil.at(v(q[0], q[1] / 1.7, q[2])) + relief) * k.s
    };
    Func(f, lo - V3::splat(0.2), hi + V3::splat(0.2))
}

/// A snail that crawls toward -x, k on the ground under its middle: 23 units long, 15 high. `big`: with folds and warts, grazing,
/// one eye bent down toward its right side.
pub fn snail(cfg: &Cfg, k: &Local, big: bool) -> Vec<Op> {
    let thin = |r: f64| cfg.r_feature(r * k.s) / k.s;
    let mut o = vec![add(k.ell([-1.2, 0.0, 0.5], [11.5, 3.6, 1.9]), 0.0)];
    if big && !cfg.fdm {
        // folds round the edge of the foot
        for a in linspace(0.0, std::f64::consts::TAU, 45).skip(1) {
            let (s, c) = a.sin_cos();
            let at = |f: f64, z: f64| [-1.2 + 11.5 * f * c, 3.6 * f * s, z];
            o.push(sub(k.cone(at(1.02, 0.4), at(0.75, 1.9), 0.17, 0.1), 0.06));
        }
    }
    o.push(add(k.cone([-5.0, 0.0, 2.6], [-10.0, 0.0, 3.3], 2.7, 2.0), 0.9 * k.s));
    o.push(add(k.ell([-10.9, 0.0, 3.1], [1.9, 1.9, 1.7]), 0.5 * k.s));
    if big && !cfg.fdm {
        // warts on the neck, in staggered rows
        for (i, u) in linspace(0.3, 0.95, 6).enumerate() {
            for a in linspace(-75.0, 75.0, 6) {
                let (s, c) = (a + if i % 2 == 0 { 0.0 } else { 15.0 }).to_radians().sin_cos();
                let r = 2.7 - 0.7 * u;
                o.push(add(k.sphere([-5.0 - 5.0 * u, r * s, 2.6 + 0.7 * u + r * c], 0.3), 0.12));
            }
        }
    }
    let left = [[-11.2, 0.9, 4.0], [-12.0, 1.5, 6.8], [-12.6, 2.2, 9.2]];
    let ahead = left.map(|[x, y, z]| [x, -y, z]);
    let aside = [[-11.0, -0.9, 4.0], [-10.9, -2.2, 7.0], [-10.3, -3.6, 8.4], [-9.6, -4.6, 7.8]];
    // stalk, and which way its eye looks
    for (path, look) in [(&left[..], [-1.0, 0.2, 0.1]), (if big { &aside[..] } else { &ahead[..] }, if big { [0.1, -0.7, -0.7] } else { [-1.0, -0.2, 0.1] })] {
        o.push(add(k.vine(path, &[0.62, 0.48, 0.44].map(thin)), 0.25 * k.s));
        let (q, r) = (path[path.len() - 1], thin(0.78).max(0.42 / k.s));
        o.push(add(k.sphere(q, r), 0.05));
        if big {
            let d = V3(look).unit() * r;
            o.push(sub(k.sphere([q[0] + d[0], q[1] + d[1], q[2] + d[2]], cfg.pick(0.27, 0.34)), 0.03));
        }
    }
    for s in [-1.0, 1.0] {
        o.push(add(k.cone([-11.9, 1.1 * s, 3.0], [-13.0, 2.3 * s, 3.1], thin(0.42), thin(0.36)), 0.15 * k.s));
    }
    o.push(add(shell(cfg, k), 0.15 * k.s));
    o
}

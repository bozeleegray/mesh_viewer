//! Plants and ropes round the people of the jungle, for Rust figures (Blowgun Hunter, Bridge Weaver, Canoe Paddler; no Python
//! original): buttress roots, broad leaves on stalks, orchids, twisted cable.
use crate::geom::{basis, linspace, v, UP, V3};
use crate::kits::folk::{curve, hoop, interp, mix, spline, H};
use crate::noise::Noise3;
use crate::sdf::{add, smax, sub, Cone, Ellipsoid, Func, Op, Prim, Sphere, Tube};
use crate::Cfg;
use std::f64::consts::TAU;

/// Buttress root: a wall of wood along the points (x, y) on the ground. `ridge`: its height over the base top by the fraction of
/// the way, from the trunk to the end. It is `thick` on each side at the foot and thinner at the ridge.
pub fn buttress(cfg: &Cfg, line: &[(f64, f64)], ridge: &'static [(f64, f64)], thick: f64, seed: u64) -> impl Prim {
    let way = spline(&line.iter().map(|&(x, y)| v(x, y, 0.0)).collect::<Vec<_>>(), 6);
    let mut run = vec![0.0];
    for w in way.windows(2) {
        run.push(run[run.len() - 1] + (w[1] - w[0]).len());
    }
    let total = run[run.len() - 1];
    let top = ridge.iter().map(|q| q.1).fold(0.0, f64::max);
    let (lo, hi) = way.iter().fold((way[0], way[0]), |(a, b), &p| (a.min(p), b.max(p)));
    let (worn, deep) = (Noise3::new(1.1, seed), cfg.pick(0.12, 0.08));
    let e = v(thick + 0.4, thick + 0.4, 0.0);
    Func(move |p: V3| {
        let q = v(p[0], p[1], 0.0);
        let (mut near, mut t) = (f64::INFINITY, 0.0);
        for (i, w) in way.windows(2).enumerate() {
            let d = w[1] - w[0];
            let u = ((q - w[0]).dot(d) / d.dot(d)).clamp(0.0, 1.0);
            let l = (q - w[0] - d * u).len();
            if l < near {
                (near, t) = (l, (run[i] + u * d.len()) / total);
            }
        }
        let (h, z) = (interp(t, ridge), p[2] - H);
        let wall = near - thick * (1.0 - 0.38 * (z / h.max(0.5)).clamp(0.0, 1.0));
        // the grain follows the ridge
        let grain = deep * (5.2 * (z + 0.55 * (top - h)) + 1.6 * worn.at(p)).cos();
        smax(wall + grain, z - h - 0.15 * worn.at(p), 0.45) * 0.75
    }, (lo - e).with_z(H - 0.6), (hi + e).with_z(H + top + 0.4))
}

/// Leaf as broad as a hand on a stalk from `root`: the stalk ends at `neck`, the blade hangs from there along `dir`, `len` long,
/// its upper side toward `up`; a midrib stands on it and side veins are cut into it.
pub fn broad_leaf(cfg: &Cfg, root: V3, neck: V3, dir: V3, up: V3, len: f64) -> Vec<Op> {
    let d = dir.unit();
    let n = up.perp(d);
    let x = d.cross(n);
    let t = cfg.pick(0.34, 0.5);
    let bend = UP * (-0.13 * len);
    let q = |u: f64| neck + d * (len * u) + bend * (u * u);
    let mut o = vec![add(curve(&[root, mix(root, neck, 0.55) + UP * 0.35, neck, q(0.2)], &[cfg.r_haft(0.5), cfg.r_haft(0.45), cfg.r_haft(0.45)]), 0.12)];
    // four overlapping sections: heart-shaped at the stalk, pointed at the end
    for (u, w, l) in [(0.16, 0.33, 0.22), (0.38, 0.38, 0.26), (0.6, 0.3, 0.26), (0.8, 0.16, 0.24)] {
        let e = (q(u + 0.1) - q(u - 0.1)).unit();
        o.push(add(Ellipsoid(q(u), v((w * len).max(t), t, l * len), basis(e, n)), 0.15));
    }
    let off = n * (0.75 * t);
    o.push(add(curve(&[q(0.0) + off * 0.5, q(0.35) + off, q(0.7) + off, q(0.98)], &[cfg.pick(0.24, 0.36), cfg.pick(0.22, 0.34), cfg.pick(0.18, 0.34)]), 0.06));
    if !cfg.fdm {
        for u in [0.12, 0.27, 0.42, 0.57] {
            for s in [-1.0, 1.0] {
                let w = len * (0.33 - 0.25 * (u - 0.2f64).abs());
                o.push(sub(curve(&[q(u) + x * (0.22 * s) + n * t, q(u + 0.14) + x * (0.85 * s * w) + n * (0.62 * t)], &[0.1]), 0.05));
            }
        }
    }
    o
}

/// Orchid at c that looks along n: five petals, a lip and a throat; s: radius.
pub fn orchid(cfg: &Cfg, c: V3, n: V3, s: f64) -> Vec<Op> {
    let m = basis(n, UP + v(0.02, 0.03, 0.0));
    let [x, y, z] = m.0;
    let t = cfg.pick(0.3, 0.46);
    let mut o = vec![add(Cone(c - z * 0.5, c + z * 0.1, cfg.r_haft(0.45), cfg.r_haft(0.4)), 0.08)];
    for (deg, w) in [(0.0f64, 0.34), (72.0, 0.44), (144.0, 0.32), (216.0, 0.32), (288.0, 0.44)] {
        let (a, b) = deg.to_radians().sin_cos();
        let d = (x * a + y * b + z * 0.22).unit();
        o.push(add(Ellipsoid(c + d * (0.55 * s), v((w * s).max(t), t, 0.56 * s), basis(d, z)), 0.05));
    }
    // the lip hangs forward and down
    o.push(add(Ellipsoid(c + z * (0.42 * s) - y * (0.28 * s), v((0.3 * s).max(t), t, 0.4 * s), basis(z - y * 0.7, y)), 0.06));
    if !cfg.fdm {
        o.push(sub(Sphere(c + z * (0.35 * s) + y * (0.12 * s), 0.17 * s), 0.04));
    }
    o
}

/// Cable of three strands along a line, about r thick on each side; `lay`: mm for one turn.
pub fn cable(cfg: &Cfg, p: &[V3], r: f64, lay: f64) -> Vec<Op> {
    let q = spline(p, 14);
    let core = Tube::new(&q, &vec![0.72 * r; q.len()], true);
    let mut o = vec![add(core, 0.1)];
    for k in 0..3 {
        let mut run = 0.0;
        let line: Vec<V3> = (0..q.len())
            .map(|i| {
                let d = (q[(i + 1).min(q.len() - 1)] - q[i.saturating_sub(1)]).unit();
                if i > 0 {
                    run += (q[i] - q[i - 1]).len();
                }
                let (s, c) = (TAU * (run / lay + k as f64 / 3.0)).sin_cos();
                let m = basis(d, UP + v(0.02, 0.01, 0.0));
                q[i] + (m.0[0] * s + m.0[1] * c) * (0.5 * r)
            })
            .collect();
        o.push(add(Tube::new(&line, &vec![0.52 * r; line.len()], true), cfg.pick(0.05, 0.12)));
    }
    o
}

/// Turns of cord round a cable or a pole at c, side by side along `axis`; r: radius of the pole.
pub fn lashing(cfg: &Cfg, c: V3, axis: V3, r: f64, n: usize) -> Vec<Op> {
    let t = cfg.pick(0.34, 0.46);
    let half = 0.5 * (n as f64 - 1.0) * 1.5 * t;
    linspace(-half, half, n).map(|x| add(hoop(c + axis.unit() * x, axis, r + 0.5 * t, t), 0.05)).collect()
}

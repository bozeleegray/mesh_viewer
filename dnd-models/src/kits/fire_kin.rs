//! What the two salamanders of #1076 (Fire Snake, Inferno Master; no Python original) have in common: the wedge-shaped head with its
//! fangs, a mane of fire, licks of flame and the spines along a tail.
use crate::geom::{linspace, tangents, v, UP, V3};
use crate::kits::folk::{curve, Local};
use crate::kits::legends::eye;
use crate::sdf::{add, sub, Cone, Op};
use crate::Cfg;

/// Lick of fire from a along d that bends upward to its tip. r: its radius near the root.
pub fn lick(cfg: &Cfg, a: V3, d: V3, len: f64, r: f64) -> Op {
    let d = d.unit();
    let p = [a - d * (0.5 * r), a + d * (0.35 * len) - UP * (0.06 * len), a + d * (0.65 * len) + UP * (0.1 * len), a + d * (0.85 * len) + UP * (0.38 * len)];
    add(curve(&p, &[0.9 * r, r, 0.65 * r, cfg.pick(0.24, 0.5)]), 0.18)
}

/// Head in the frame l: the origin in the middle of the skull, the snout 4.6 units in front of it (-y), 3.6 units wide. gape: how far the
/// lower jaw is dropped, in units.
pub fn head(cfg: &Cfg, l: &Local, gape: f64) -> Vec<Op> {
    let least = |r: f64, fdm: f64| (r * l.s).max(cfg.pick(0.16, fdm)) / l.s;
    let mut o = vec![
        add(l.ell([0.0, 0.3, 0.3], [1.85, 2.2, 1.55]), 0.2),
        add(l.cone([0.0, -1.2, 0.05], [0.0, -3.9, -0.25], 1.3, 0.72), 0.5 * l.s),
        add(l.cone([0.0, 0.2, -0.9], [0.0, -3.2, -1.25 - gape], 1.15, 0.6), 0.25 * l.s), // lower jaw
        sub(l.ell([0.0, -2.9, -0.95 - 0.45 * gape], [0.85, 1.9, 0.12 + 0.4 * gape]), 0.08 * l.s),
        add(l.tube(&[[0.0, -0.9, -1.0 - 0.45 * gape], [0.0, -2.6, -1.0 - 0.7 * gape], [0.0, -4.0, -0.7 - 0.6 * gape]], &[0.5, 0.4, least(0.2, 0.45)]), 0.05), // tongue
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.tube(&[[s * 0.35, -3.0, 0.45], [s * 0.95, -1.7, 1.05], [s * 1.6, -0.2, 1.25]], &[0.25, 0.45, 0.5]), 0.2 * l.s)); // brow
        o.push(add(l.ell([s * 1.35, 0.1, -0.6], [0.75, 1.1, 0.8]), 0.35 * l.s)); // jaw muscle
        o.extend(eye(cfg, l, [s * 0.98, -1.55, 0.42], 0.42, [s, -0.75, 0.1], [0.22, 0.75]));
        o.push(sub(l.sphere([s * 0.4, -4.45, 0.05], least(0.17, 0.25)), 0.04));
        // fangs, the front one longest
        for (i, y) in [-3.95, -3.1, -2.3].into_iter().enumerate() {
            let x = s * (0.55 + 0.14 * i as f64);
            let len = [0.95, 0.6, 0.5][i];
            o.push(add(l.cone([x, y, -0.6], [x, y - 0.1, -0.75 - len], least(0.24, 0.45), least(0.1, 0.32)), 0.04));
            if i > 0 {
                o.push(add(l.cone([0.9 * x, y + 0.5, -1.15 - gape], [0.9 * x, y + 0.4, -0.85 - gape + len], least(0.24, 0.45), least(0.1, 0.32)), 0.04));
            }
        }
    }
    o
}

/// Mane of fire round the back of a `head`: two rows of n licks, `len` units long.
pub fn mane(cfg: &Cfg, l: &Local, n: usize, len: f64) -> Vec<Op> {
    let mut o = Vec::new();
    for (row, y) in [0.7, 1.6].into_iter().enumerate() {
        for (i, a) in linspace(-115.0, 115.0, n - row).enumerate() {
            let (s, c) = a.to_radians().sin_cos();
            let k = len * (if (i + row) % 2 == 0 { 1.0 } else { 0.72 }) * l.s;
            o.push(lick(cfg, l.p(1.4 * s, y, 0.3 + 1.1 * c), l.dir(0.75 * s, 0.9, 0.75 * c), k, 0.62 * l.s));
        }
    }
    o
}

/// Spines on a tail along these points, at every `step`-th of them; back: where the back faces there.
pub fn spines(cfg: &Cfg, p: &[V3], r: &[f64], step: usize, back: impl Fn(usize) -> V3) -> Vec<Op> {
    let t = tangents(p);
    (step..p.len() - step)
        .step_by(step)
        .map(|i| {
            // the line may start at the tail: lean back toward its thin end
            let to_tip = if r[0] < r[r.len() - 1] { -t[i] } else { t[i] };
            let b = back(i).perp(t[i]);
            let q = p[i] + b * (0.75 * r[i]);
            add(Cone(q, q + (b + to_tip * 0.6).unit() * (0.35 * r[i] + 0.9), (0.3 * r[i]).max(cfg.pick(0.35, 0.55)), cfg.pick(0.2, 0.45)), 0.12)
        })
        .collect()
}

/// Floor of cooled lava over (x, y): plates with glowing seams between them that stand a little lower.
pub fn lava(cell: f64, seed: u64) -> impl Fn(f64, f64) -> f64 + Send + Sync + 'static {
    let n = crate::noise::Noise3::new(cell, seed);
    move |x, y| {
        let q = n.at(v(x, y, 0.0)).abs();
        0.3 + 0.5 * (q / 0.16).min(1.0) + 0.1 * n.at(v(1.9 * x, 1.9 * y, 7.0))
    }
}

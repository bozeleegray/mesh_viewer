//! Clothes of the arctic people, for Rust figures (Snow-Block Builder, Kayak Hunter; no Python original): fur trim.
use crate::geom::{linspace, M3, V3, v};
use crate::kits::folk::mix;
use crate::rng::Rng;
use crate::sdf::{add, Op, Tube};
use crate::Cfg;
use std::f64::consts::TAU;

/// Fur trim: a roll through `p` (closed) with tufts that point along `out` and droop by `down`.
pub fn fur(cfg: &Cfg, p: &[V3], out: &[V3], r: f64, l: f64, down: V3, seed: u64) -> Vec<Op> {
    let r = r.max(cfg.pick(0.42, 0.58));
    let l = l * cfg.pick(1.0, 0.45);
    let mut o = vec![add(Tube::new(p, &vec![r; p.len()], true), 0.12)];
    let mut rng = Rng::new(seed);
    let len: f64 = p.windows(2).map(|w| (w[1] - w[0]).len()).sum();
    if cfg.fdm && len < 9.0 {
        // cuffs and boot tops: the few tufts that fit would read as fingers
        o[0] = add(Tube::new(p, &vec![0.72; p.len()], true), 0.12);
        return o;
    }
    let rows = if cfg.fdm { 1 } else { 3 };
    let n = (len / cfg.pick(0.72, 0.95)) as usize;
    for row in 0..rows {
        for i in 0..n {
            let t = (i as f64 + row as f64 / rows as f64 + rng.uniform(-0.12, 0.12)).rem_euclid(n as f64) / n as f64 * (p.len() - 1) as f64;
            let (j, u) = (t as usize, t.fract());
            let k = (j + 1).min(p.len() - 1);
            let (q, x) = (mix(p[j], p[k], u), mix(out[j], out[k], u).unit());
            let side = (p[k] - p[j]).unit();
            let lift = [0.75, 0.2, 1.3][row];
            let d = (x * lift + down + side * rng.uniform(-0.3, 0.3)).unit();
            let a = q + x * (r * 0.3);
            let m = a + d * (r + l * 0.4);
            let e = m + (d + down * 0.5 + side * rng.uniform(-0.3, 0.3)).unit() * (l * rng.uniform(0.35, 0.6));
            let w = cfg.choose([0.46, 0.44, 0.26], [0.62, 0.6, 0.52]);
            o.push(add(Tube::new(&[a, m, e], &w, true), cfg.pick(0.09, 0.25)));
        }
    }
    o
}

/// Closed circle round an axis, and the directions out of it.
pub fn circle(c: V3, m: M3, rx: f64, ry: f64) -> (Vec<V3>, Vec<V3>) {
    linspace(0.0, TAU, 33).map(|a| (c + m * v(rx * a.sin(), -ry * a.cos(), 0.0), m * v(a.sin(), -a.cos(), 0.0))).unzip()
}

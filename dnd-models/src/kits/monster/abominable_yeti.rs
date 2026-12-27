//! Parts of `detailed/abominable_yeti.py` that other figures use.
use crate::geom::{v, V3};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{smax, Func, Prim};
use std::sync::Arc;

/// A block of ice: a convex lump of flat faces with chipped edges.
pub fn ice(c: V3, r: f64, seed: u64, squash: V3, n: usize) -> impl Prim {
    let mut rng = Rng::new(seed);
    let mut nn = Vec::new();
    for i in 0..n {
        // directions spread evenly over a sphere
        let z = 1.0 - 2.0 * (i as f64 + 0.5) / n as f64;
        let a = 2.399963 * i as f64 + rng.uniform(-0.25, 0.25);
        nn.push(
            (v((1.0 - z * z).sqrt() * a.cos(), (1.0 - z * z).sqrt() * a.sin(), z)
                + V3(std::array::from_fn(|_| rng.normal(0.0, 1.0))) * 0.12)
                .unit(),
        );
    }
    let off = rng.uniforms(0.82, 1.0, n).iter().map(|a| r * a).collect::<Vec<_>>();
    let n1 = Arc::new(Noise3::new(1.7, seed));
    let q = squash;
    let func_ = {
        let nn = nn.clone();
        let n1 = n1.clone();
        let off = off.clone();
        move |p: V3| {
            let (x, y, z) = ((p[0] - c[0]) / q[0], (p[1] - c[1]) / q[1], (p[2] - c[2]) / q[2]);
            let mut d = f64::NEG_INFINITY;
            for (vv, o) in nn.iter().copied().zip(&off) {
                let e = x * vv[0] + y * vv[1] + z * vv[2] - o;
                d = if d.is_finite() { smax(d, e, 0.12) } else { e };
            }
            (d + 0.1 * n1.at(p)) * 0.8 * q[0].min(q[1]).min(q[2])
        }
    };
    let e = q * (1.45 * r) + V3::splat(0.5);
    Func(func_, c - e, c + e)
}

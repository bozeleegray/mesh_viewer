//! Parts of `detailed/jormungandr.py` that other figures use.
use crate::geom::{rot, v, V3};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Displace, Ellipsoid, Field, Func, Ring};
use crate::Cfg;
use std::f64::consts::PI;
use std::sync::Arc;

/// Heaving sea over the whole base top, with wave crests and foam rings where the tubes [(points, radii)]
/// break the surface at level W. Also used by the Kraken.
pub fn sea_field(cfg: &Cfg, h: f64, r_top: f64, w: f64, seed: u64, rng: &mut Rng, tubes: &[(Vec<V3>, Vec<f64>)], crests: usize) -> Field {
    let mut sea = Field::new(v(-r_top, -r_top, h - 0.8), v(r_top, r_top, h + 4.5), cfg.vox(0.13));
    let nz = Arc::new(Noise3::new(2.2, seed + 1));
    let nf = Arc::new(Noise3::new(0.8, seed + 2));
    let water = {
        let (nz, nf) = (nz.clone(), nf.clone());
        move |p: V3| {
            let swell = 0.32 * (0.75 * p[0] + 0.35 * p[1] + 1.6 * nz.at(v(p[0], p[1], p[2] * 0.0))).sin()
                + 0.18 * (1.3 * p[1] - 0.5 * p[0]).sin()
                + 0.16 * nf.at(v(p[0], p[1], p[2] * 0.0));
            let rim = 0.5 * ((p[0] * p[0] + p[1] * p[1]).sqrt() - (r_top - 2.8)).max(0.0);
            (p[2] - (w - 0.15 + swell - rim)).max((p[0] * p[0] + p[1] * p[1]).sqrt() - (r_top - 0.5))
        }
    };
    sea.add(Func(water, v(-r_top, -r_top, h - 0.7), v(r_top, r_top, w + 1.0)), 0.0);
    let wave = || {
        let nf = nf.clone();
        move |p: V3| 0.3 * nf.at(p)
    };
    for j in 0..crests {
        // wave crests: curled ridges inside and outside the ring
        let a = j as f64 * 2.0 * PI / crests as f64 * 3.0 + rng.uniform(-0.3, 0.3);
        let rad = if j % 3 != 1 { v(rng.uniform(3.0, 11.0), 8.0, 20.6)[j % 3] } else { rng.uniform(4.0, 11.0) };
        let c = v(a.cos() * rad, a.sin() * rad, w);
        let yaw = a.to_degrees() + 90.0;
        sea.add(Displace(Ellipsoid(c, v(2.7, 0.9, 0.85), rot(0.0, 0.0, yaw)), wave(), 0.3), 0.7);
        sea.add(
            Displace(
                Ellipsoid(c + v(0.0, 0.0, 0.55) - v(a.cos(), a.sin(), 0.0) * 0.35, v(1.7, 0.6, 0.55), rot(0.0, 0.0, yaw)),
                wave(),
                0.3,
            ),
            0.35,
        );
    }
    for (p0, r) in tubes {
        // foam rings where coils break the surface
        for i in 1..p0.len() {
            let (a, b) = (p0[i - 1], p0[i]);
            if (a[2] - w) * (b[2] - w) < 0.0 {
                let q = a + (b - a) * (w - a[2]) / (b[2] - a[2]);
                sea.add(Displace(Ring(q, v(0.0, 0.0, 1.0).unit(), r[i] + 0.75, 0.6), wave(), 0.3), 0.35);
            }
        }
    }
    sea.map(|p, d| d.max(h - 0.6 - p[2]));
    sea.map(|p, d| d.max((p[0] * p[0] + p[1] * p[1]).sqrt() - (r_top - 0.3)));
    sea.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    sea
}

//! `campfire` (1x1): burning logs in a ring of stones, with two logs to sit on.
use crate::geom::{V3, rot, v};
use crate::kits::village::{arange, bx, solid, union};
use crate::kits::village_base::{PH, S, bark, plate};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Displace, Ellipsoid, Field, Sphere, add};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::Arc;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(7);
    let mut ops = Vec::new();
    let n = Arc::new(Noise3::new(0.9, 7));
    let turns: Vec<f64> = arange(0.0, 360.0, 40.0).into_iter().map(|a| (a + rng.uniform(-8.0, 8.0)).to_radians()).collect();
    for a in turns {
        let c = v(5.4 * a.cos(), 5.4 * a.sin(), PH + 0.5);
        let radii = v(rng.uniform(1.4, 1.8), rng.uniform(1.0, 1.3), 1.15);
        let n = n.clone();
        let stone = Ellipsoid(c, radii, rot(0.0, 0.0, a.to_degrees() + 90.0));
        ops.push(add(Displace(stone, move |p: V3| 0.18 * n.at(p), 0.2), 0.0));
    }
    let bark = bark(0.6, 10, 0.15);
    let apex = v(0.2, 0.1, PH + 6.6);
    for a in arange(0.0, 360.0, 72.0).into_iter().map(|a| (a + 15.0).to_radians()) {
        let foot = v(3.3 * a.cos(), 3.3 * a.sin(), PH + 0.5);
        ops.push(add(Displace(Cone(foot, apex + (foot - apex) * 0.08, 0.75, 0.55), bark.clone(), 0.2), 0.15));
    }
    let fl = Arc::new(Noise3::new(0.8, 11));
    let flames = [[0.0, 0.0, 11.5, 2.0], [1.2, -0.6, 8.5, 1.3], [-1.1, 0.8, 9.0, 1.3], [0.3, 1.3, 7.2, 1.0]];
    for (k, [ox, oy, hgt, rad]) in flames.into_iter().enumerate() {
        let tip = v(ox + rng.uniform(-1.0, 1.0), oy + rng.uniform(-1.0, 1.0), PH + hgt);
        let fl = fl.clone();
        let twist = move |p: V3| 0.35 * fl.at(v(p[0] + k as f64 * 7.0, p[1], p[2] * 0.6));
        ops.push(add(Displace(Cone(v(ox, oy, PH + 1.0), tip, rad, cfg.r_feature(0.35)), twist, 0.4), 0.6));
    }
    // seat logs
    for a in [60.0_f64, 230.0].map(f64::to_radians) {
        let c = v(9.0 * a.cos(), 9.0 * a.sin(), PH + 1.1);
        let d = v(-a.sin(), a.cos(), 0.0) * 4.2;
        ops.push(add(Displace(Cone(c - d, c + d, 1.25, 1.25), bark.clone(), 0.2), 0.0));
    }
    // embers
    for _ in 0..14 {
        let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(0.5, 3.6));
        ops.push(add(Sphere(v(r * a.cos(), r * a.sin(), PH + 0.1), rng.uniform(0.45, 0.7)), 0.15));
    }
    let f = &solid(Field::from_ops(&ops, cfg.vox(0.1), 0.6))
        ^ &bx(-S / 2.0, S / 2.0, -S / 2.0, S / 2.0, PH - 0.3, 40.0);
    Ok(Built { pieces: vec![("prop", union(&[plate(S, S), f]))], info: Vec::new() })
}

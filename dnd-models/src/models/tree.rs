//! `tree` (1x1): broad-leaved tree with spreading roots and a crown of leaf clumps.
use crate::geom::{V3, v};
use crate::kits::village::{bx, solid, union};
use crate::kits::village_base::{PH, S, bark, plate};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Displace, Field, Sphere, add};
use crate::{Built, Cfg, Result};
use std::sync::Arc;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(6);
    let bark = bark(0.8, 6, 0.22);
    let wood = |c: Cone, k: f64| add(Displace(c, bark.clone(), 0.25), k);
    let mut ops = vec![wood(Cone(v(0.0, 0.0, PH - 0.3), v(0.6, 0.4, PH + 24.0), 2.4, 1.2), 0.0)];
    for a in [20.0_f64, 110.0, 200.0, 290.0].map(f64::to_radians) {
        ops.push(wood(Cone(v(0.0, 0.0, PH + 2.5), v(a.cos() * 5.5, a.sin() * 5.5, PH + 0.1), 1.3, 0.55), 0.8));
    }
    let mut centers = vec![[0.5, 0.3, PH + 33.0, 7.0]];
    for [a, zr, ln] in [[40.0_f64, 15.0, 8.0], [160.0, 18.0, 7.5], [260.0, 20.0, 7.0], [330.0, 13.0, 6.5]] {
        let a = a.to_radians();
        let p0 = v(0.3, 0.2, PH + zr);
        let p1 = p0 + v(a.cos() * ln * 0.8, a.sin() * ln * 0.8, ln * 0.7);
        ops.push(wood(Cone(p0, p1, 0.95, cfg.r_haft(0.5)), 0.6));
        centers.push([p1[0], p1[1], p1[2] + 2.0, rng.uniform(4.6, 5.6)]);
    }
    for _ in 0..5 {
        centers.push([rng.uniform(-5.0, 5.0), rng.uniform(-5.0, 5.0), PH + rng.uniform(28.0, 38.0), rng.uniform(4.0, 5.0)]);
    }
    let leaf = Arc::new((Noise3::new(1.1, 7), Noise3::new(3.2, 8)));
    for [mut cx, mut cy, cz, r] in centers {
        let rr = cx.hypot(cy);
        if rr + r > 10.8 {
            (cx, cy) = (cx * (10.8 - r) / rr, cy * (10.8 - r) / rr);
        }
        let leaf = leaf.clone();
        let clump = move |p: V3| 0.45 * leaf.0.at(p) + 0.6 * leaf.1.at(p);
        ops.push(add(Displace(Sphere(v(cx, cy, cz), r), clump, 1.0), 1.2));
    }
    let t = &solid(Field::from_ops(&ops, cfg.vox(0.15), 0.6))
        ^ &bx(-S / 2.0, S / 2.0, -S / 2.0, S / 2.0, PH - 0.3, 80.0);
    Ok(Built { pieces: vec![("prop", union(&[plate(S, S), t]))], info: Vec::new() })
}

//! `haystack` (1x1): heap of straw with a hayfork stuck in it.
use crate::geom::{M3, v};
use crate::kits::village::{bx, rod, solid, union};
use crate::kits::village_base::{PH, S, plate};
use crate::noise::Noise3;
use crate::sdf::{Displace, Ellipsoid, Field, add};
use crate::{Built, Cfg, Result};
use std::sync::Arc;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let n = Arc::new((Noise3::new(1.0, 3), Noise3::new(2.6, 4)));
    // fine straw relief; FDM keeps the coarse lumps but not the thin crevices
    let fs = cfg.pick(0.22, 0.1);
    let heap = |x: f64, y: f64, z: f64, r: [f64; 3], k: f64| {
        let n = n.clone();
        let straw = move |p: crate::geom::V3| fs * n.0.at(v(p[0] * 3.0, p[1] * 3.0, p[2] * 0.3)) + 0.35 * n.1.at(p);
        add(Displace(Ellipsoid(v(x, y, PH + z), v(r[0], r[1], r[2]), M3::ID), straw, 0.6), k)
    };
    let ops = [
        heap(0.0, 0.0, 3.5, [9.2, 8.6, 6.0], 0.0),
        heap(0.3, 0.2, 8.0, [6.6, 6.2, 6.5], 2.0),
        heap(0.5, 0.3, 13.0, [3.0, 2.8, 2.4], 2.0),
    ];
    let hay = &solid(Field::from_ops(&ops, cfg.vox(0.13), 0.6)) ^ &bx(-30.0, 30.0, -30.0, 30.0, PH - 0.3, 60.0);
    let (a, b) = (v(2.0, -2.0, PH + 10.0), v(9.0, -8.5, PH + 19.0));
    let seg = cfg.seg(24);
    let mut parts = vec![plate(S, S), hay, rod(a, b, cfg.r_haft(0.5), seg)];
    parts.push(rod(a + v(-0.9, 0.0, 0.2), a + v(0.9, 0.0, 0.2), cfg.r_feature(0.4), seg));
    parts.extend([-0.8, 0.0, 0.8].map(|dx| rod(a + v(dx, 0.0, 0.0), a + v(dx * 1.4, -0.6, -3.0), cfg.r_feature(0.32), seg)));
    Ok(Built { pieces: vec![("prop", union(&parts))], info: Vec::new() })
}

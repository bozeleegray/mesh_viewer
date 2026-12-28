//! `rocks` (1x1): one large boulder and three smaller ones.
use crate::geom::{M3, V3, rot, v};
use crate::kits::village::{bx, solid, union};
use crate::kits::village_base::{PH, S, plate};
use crate::noise::Noise3;
use crate::sdf::{Displace, Ellipsoid, Field, add};
use crate::{Built, Cfg, Result};
use std::sync::Arc;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let n = Arc::new((Noise3::new(2.2, 11), Noise3::new(0.7, 12)));
    let rock = |x: f64, y: f64, z: f64, radii: V3, r: M3, k: f64| {
        let n = n.clone();
        let crag = move |p: V3| 0.7 * n.0.at(p) + 0.15 * n.1.at(p) - 0.35 * n.0.at(p * 1.7).abs();
        add(Displace(Ellipsoid(v(x, y, PH + z), radii, r), crag, 1.2), k)
    };
    let ops = [
        rock(-2.5, 1.0, 2.5, v(6.5, 5.0, 5.0), rot(0.0, 8.0, 20.0), 0.0),
        rock(5.0, -3.5, 1.6, v(3.8, 3.0, 3.2), rot(10.0, 0.0, -30.0), 0.4),
        rock(3.5, 6.0, 0.8, v(2.6, 2.2, 2.0), M3::ID, 0.3),
        rock(-7.0, -6.0, 0.5, v(1.6, 1.4, 1.3), M3::ID, 0.3),
    ];
    let r = &solid(Field::from_ops(&ops, cfg.vox(0.12), 0.6))
        ^ &bx(-S / 2.0, S / 2.0, -S / 2.0, S / 2.0, PH - 0.3, 40.0);
    Ok(Built { pieces: vec![("prop", union(&[plate(S, S), r]))], info: Vec::new() })
}

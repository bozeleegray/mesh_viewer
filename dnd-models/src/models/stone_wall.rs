//! `stone_wall` (1x1): dry-stone wall segment with coping stones on edge, on a narrow plate.
use crate::geom::{V3, rot, v};
use crate::kits::village::{bx, solid, union};
use crate::kits::village_base::{PH, S, plate};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cuboid, Displace, Field, add};
use crate::{Built, Cfg, Result};
use std::sync::Arc;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(5);
    let n = Arc::new(Noise3::new(0.9, 5));
    let stone = |c: Cuboid| {
        let n = n.clone();
        add(Displace(c, move |p: V3| 0.12 * n.at(p), 0.15), 0.0)
    };
    let mut ops = Vec::new();
    let mut z = PH - 0.2;
    let l = S / 2.0 - 0.4;
    while z < PH + 8.0 {
        let ch = rng.uniform(1.8, 2.6);
        let mut x = -l - rng.uniform(0.0, 2.0);
        while x < l {
            let ln = rng.uniform(2.6, 4.6);
            let (xa, xb) = (x.max(-l), (x + ln).min(l));
            if xb - xa > 1.0 {
                let r = rot(rng.uniform(-4.0, 4.0), rng.uniform(-6.0, 6.0), rng.uniform(-5.0, 5.0));
                let c = v((xa + xb) / 2.0, rng.uniform(-0.2, 0.2), z + ch / 2.0);
                ops.push(stone(Cuboid(c, v((xb - xa) / 2.0 - 0.15, rng.uniform(2.0, 2.4), ch / 2.0 - 0.1), 0.45, r)));
            }
            x += ln;
        }
        z += ch;
    }
    // coping stones on edge
    let mut x = -l;
    let (w0, w1) = (cfg.pick(1.0, 1.5), cfg.pick(1.6, 2.1));
    while x < l - 0.8 {
        let wd = rng.uniform(w0, w1);
        let r = rot(0.0, rng.uniform(-12.0, 12.0), 0.0);
        ops.push(stone(Cuboid(v(x + wd / 2.0, 0.0, z + 1.4), v(wd / 2.0 - 0.1, 2.2, 1.6), 0.35, r)));
        x += wd;
    }
    let wall = &solid(Field::from_ops(&ops, cfg.vox(0.1), 0.6)) ^ &bx(-S / 2.0, S / 2.0, -2.8, 2.8, PH - 0.3, 30.0);
    Ok(Built { pieces: vec![("prop", union(&[plate(S, 5.6), wall]))], info: Vec::new() })
}

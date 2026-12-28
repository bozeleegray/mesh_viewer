//! `fence` (1x1): three pointed posts with two rails on a narrow plate.
use crate::kits::village::{bx, diff, hull, union};
use crate::kits::village_base::{PH, S, plate};
use crate::rng::Rng;
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(4);
    let base = plate(S, 5.6);
    let mut posts = Vec::new();
    for x in [-10.4, 0.0, 10.4] {
        let p = bx(x - 0.9, x + 0.9, -0.9, 0.9, PH - 0.2, PH + 11.0);
        let tip = hull(&[
            bx(x - 0.9, x + 0.9, -0.9, 0.9, PH + 11.0, PH + 11.01),
            bx(x - 0.25, x + 0.25, -0.25, 0.25, PH + 12.4, PH + 12.41),
        ]);
        let grain = if cfg.fdm {
            vec![]
        } else {
            vec![&bx(x - 1.0, x + 1.0, -0.12, 0.12, PH + 1.0, PH + 10.5) - &bx(x - 0.7, x + 0.7, -1.0, 1.0, 0.0, 30.0)]
        };
        posts.push(&diff(&p, &grain) + &tip);
    }
    let mut rails = Vec::new();
    for z in [PH + 4.2, PH + 8.6] {
        for [xa, xb] in [[-11.3, 0.5], [-0.5, 11.3]] {
            let dz = rng.uniform(-0.3, 0.3);
            // rail half thickness; the rail's front face is at y = 0.9 - ht
            let ht = cfg.pick(0.6, 0.75);
            let mut r = bx(xa, xb, 0.9 - ht, 0.9 + ht, z - 0.7 + dz, z + 0.7 + dz);
            // one grain groove, 0.2 mm deep, along the middle of the front face (lands 0.59 mm)
            if !cfg.fdm {
                r = diff(&r, &[bx(xa - 1.0, xb + 1.0, 0.9 - ht - 0.1, 0.9 - ht + 0.2, z + dz - 0.11, z + dz + 0.11)]);
            }
            rails.push(r);
        }
    }
    Ok(Built { pieces: vec![("prop", union(&[vec![base], posts, rails].concat()))], info: Vec::new() })
}

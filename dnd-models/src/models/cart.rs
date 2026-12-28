//! `cart` (1x1): two-wheeled hand cart with two sacks.
use crate::geom::v;
use crate::kits::village::{arange, bx, cyl, cyl_x, diff, rod, sphere, union};
use crate::kits::village_base::{PH, S, plate};
use crate::{Built, Cfg, Manifold, Result};

fn wheel(cfg: &Cfg, x: f64, y: f64, zc: f64, r: f64, w: f64) -> Manifold {
    let rh = cfg.r_haft(0.45);
    let rim = &cyl_x(y, zc, r, x - w / 2.0, x + w / 2.0, cfg.seg(48)) - &cyl_x(y, zc, r - 0.9, x - 1.0, x + 1.0, cfg.seg(48));
    let hub = cyl_x(y, zc, 1.1, x - 1.1, x + 1.1, cfg.seg(48));
    let spokes = arange(0.0, 360.0, 45.0)
        .into_iter()
        .map(|a| (a + 22.5).to_radians())
        .map(|a| rod(v(x, y, zc), v(x, y + (r - 0.6) * a.cos(), zc + (r - 0.6) * a.sin()), rh, cfg.seg(24)))
        .collect::<Vec<_>>();
    union(&[vec![rim, hub], spokes].concat())
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let z0 = PH;
    let r = 4.8;
    let zc = z0 + r;
    let bed = bx(-4.6, 4.6, -6.5, 8.0, zc + 0.4, zc + 1.4);
    // side wall thickness
    let wi = cfg.pick(1.0, 1.3);
    // plank groove depth
    let gd = cfg.pick(0.3, 0.25);
    let sides = &bx(-4.6, 4.6, -6.5, 8.0, zc + 1.4, zc + 5.0) - &bx(-4.6 + wi, 4.6 - wi, -6.5 + wi, 8.0 - wi, zc + 1.2, zc + 6.0);
    let planks = [zc + 2.6, zc + 3.8]
        .into_iter()
        .map(|z| &bx(-5.0, 5.0, -7.0, 9.0, z - 0.15, z + 0.15) - &bx(-4.6 + gd, 4.6 - gd, -6.5 + gd, 8.0 - gd, 0.0, 30.0))
        .collect::<Vec<_>>();
    let stakes = {
        let mut o = Vec::new();
        for sx in [-1.0, 1.0] {
            for y in [-6.0, 1.0, 7.5] {
                o.push(bx(sx * 4.6 - 0.5, sx * 4.6 + 0.5, y - 0.5, y + 0.5, zc + 0.4, zc + 5.6));
            }
        }
        o
    };
    let axle = cyl_x(2.0, zc, 0.7, -6.4, 6.4, cfg.seg(48));
    let wheels = [-1.0, 1.0].into_iter().map(|sx| wheel(cfg, sx * 5.4, 2.0, zc, r, 1.2)).collect::<Vec<_>>();
    let rh = cfg.r_haft(0.55);
    let handles = [-1.0, 1.0]
        .into_iter()
        .map(|sx| rod(v(sx * 3.8, -6.0, zc + 1.0), v(sx * 3.8, -11.2, z0 + 0.7), rh, cfg.seg(24)))
        .collect::<Vec<_>>();
    let cross = rod(v(-3.8, -10.4, z0 + 1.6), v(3.8, -10.4, z0 + 1.6), rh, cfg.seg(24));
    let leg = bx(-0.6, 0.6, 6.6, 7.6, z0 - 0.1, zc + 0.5);
    let sack1 = sphere(1.0, cfg.seg(48)).scale(3.0, 2.4, 1.9).translate(-1.0, -2.0, zc + 3.0);
    let sack2 = sphere(1.0, cfg.seg(48)).scale(2.4, 2.8, 2.2).rotate(0.0, 0.0, 30.0).translate(1.2, 3.0, zc + 3.4);
    let tie = cyl(1.2, 3.0, zc + 5.3, 0.9, 0.9, 24);
    let body = diff(&union(&[vec![bed, sides], stakes].concat()), &planks);
    Ok(Built {
        pieces: vec![("prop", union(&[vec![plate(S, S), body, axle, cross, leg, sack1, sack2, tie], wheels, handles].concat()))],
        info: Vec::new(),
    })
}

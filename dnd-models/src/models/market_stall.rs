//! `market_stall` (2x1): counter with crates and bolts of cloth under a sloped canopy with raised stripes.
use crate::kits::village::{G, arange, bevel_plate, bx, cyl, cyl_x, cyl_y, diff, prism, sphere, union};
use crate::kits::village_walls::planks;
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (sx, sy) = (2.0 * G - 1.8, G - 1.8);
    let base = bevel_plate(-sx / 2.0, sx / 2.0, -sy / 2.0, sy / 2.0, 1.6, 0.6);
    let base = diff(
        &base,
        &arange(-sx / 2.0 + 3.0, sx / 2.0, 3.2)
            .into_iter()
            .map(|x| bx(x - 0.18, x + 0.18, -sy, sy, 1.3, 2.0))
            .collect::<Vec<_>>(),
    );
    let z0 = 1.6;
    let (yf, yb) = (-9.0, 9.0);
    let zf = 22.0;
    // canopy underside, 45 degrees
    let line = |y: f64| zf + (y - yf);
    let p = 1.8;
    let mut posts = [-21.5, 21.5]
        .into_iter()
        .map(|x| bx(x - p / 2.0, x + p / 2.0, yf - p / 2.0, yf + p / 2.0, z0, zf + 0.5))
        .collect::<Vec<_>>();
    posts.extend(
        [-21.5, 21.5]
            .into_iter()
            .map(|x| bx(x - p / 2.0, x + p / 2.0, yb - p / 2.0, yb + p / 2.0, z0, line(yb) + 0.5))
            .collect::<Vec<_>>(),
    );
    let counter = planks(-20.0, 20.0, z0, 13.0, -8.4, -3.4, true, 2.4, 0.3);
    let counter = &counter + &bx(-20.6, 20.6, -8.9, -3.0, 13.0, 13.0 + cfg.fdm_min(0.8, 1.2));
    let mut goods = Vec::new();
    for cx in [-14.0, -4.0] {
        // crate wall
        let cw = cfg.pick(0.5, 1.2);
        let crate_box = &planks(cx - 3.5, cx + 3.5, 13.8, 17.0, -8.0, -3.6, true, 2.0, 0.3)
            - &bx(cx - 3.5 + cw, cx + 3.5 - cw, -8.0 + cw, -3.6 - cw, 15.0, 18.0);
        goods.push(crate_box);
        goods.extend({
            let mut o = Vec::new();
            for a in [-2.0, 0.0, 2.0] {
                for b in [-0.9, 0.9] {
                    o.push(sphere(0.95, 16).translate(cx + a, -5.8 + b, 15.8));
                }
            }
            o
        });
    }
    goods.extend(
        (0..2)
            .into_iter()
            .map(|k| cyl_x(-6.0, 15.0 + 2.2 * k as f64, 1.4, 4.0 + 1.0 * k as f64, 12.0 + 1.0 * k as f64, cfg.seg(48)))
            .collect::<Vec<_>>(),
    );
    goods.extend([cyl_y(16.0, 15.5, 1.6, -8.0, -4.0, cfg.seg(48)), cyl(17.0, -6.0, 13.8, 1.5, 2.5, 24)]);
    // canopy: 1.2 mm slab, 45-degree underside, raised stripes, scalloped valance
    let tv = cfg.fdm_min(1.2, 1.5) * 2.0_f64.sqrt();
    let (ya, yb2) = (yf - 2.2, yb + 1.0);
    let xs = 23.0;
    // parallelogram section: both end faces perpendicular to the slope, so no 45-degree knife edges
    // point on the end face through (y, line(y)), dz above the underside
    let end = |y: f64, dz: f64| [y - dz / 2.0, line(y - dz / 2.0) + dz];
    let slab = prism(&[[ya, line(ya)], [yb2, line(yb2)], end(yb2, tv), end(ya, tv)], -xs, xs);
    let stripes = arange(-xs, xs - 1.0, 6.0)
        .into_iter()
        .map(|x| prism(&[end(ya, tv - 0.1), end(yb2, tv - 0.1), end(yb2, tv + 0.35), end(ya, tv + 0.35)], x, x + 3.0))
        .collect::<Vec<_>>();
    let val = bx(-xs, xs, ya - cfg.fdm_min(0.6, 1.1), ya + 0.1, line(ya) - 3.0, line(ya) + 0.6);
    let val = diff(
        &val,
        &arange(-xs + 3.0, xs, 6.0)
            .into_iter()
            .map(|x| cyl_y(x, line(ya) - 3.0, 1.5, ya - 2.0, ya + 1.0, cfg.seg(48)))
            .collect::<Vec<_>>(),
    );
    Ok(Built {
        pieces: vec![("stall", union(&[vec![base, counter, slab, val], posts, goods, stripes].concat()))],
        info: Vec::new(),
    })
}

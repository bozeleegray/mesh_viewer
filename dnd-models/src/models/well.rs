//! `well` (1x1): round stone well with a bucket on a windlass under a small shingled roof.
use crate::geom::{M3, v};
use crate::kits::village::{G, arange, bevel_plate, bx, cone, cyl, cyl_x, diff, minmax, place, prism, rod, union};
use crate::kits::village_walls::roof_rows;
use crate::rng::Rng;
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(7);
    let s = G - 1.8;
    let base = bevel_plate(-s / 2.0, s / 2.0, -s / 2.0, s / 2.0, 1.6, 0.6);
    let base = diff(
        &base,
        &arange(-s / 2.0 + 3.0, s / 2.0, 3.2).into_iter().map(|y| bx(-s, s, y - 0.18, y + 0.18, 1.3, 2.0)).collect::<Vec<_>>(),
    );
    let (ro, ri, z0, z1) = (8.0, 5.8, 1.6, 10.6);
    let ring = &cyl(0.0, 0.0, z0, ro, z1 - z0, cfg.seg(48)) - &cyl(0.0, 0.0, z0 - 1.0, ri, z1 - z0 + 2.0, cfg.seg(48));
    let mut cuts = Vec::new();
    for zc in arange(z0 + 3.0, z1, 3.0) {
        cuts.push(&cyl(0.0, 0.0, zc - 0.18, ro + 1.0, 0.36, cfg.seg(48)) - &cyl(0.0, 0.0, zc - 1.0, ro - 0.35, 2.0, cfg.seg(48)));
    }
    for k in 0..3 {
        let (za, zb) = (z0 + 3.0 * k as f64, z0 + 3.0 * (k + 1) as f64);
        for a in arange(0.0, 360.0, 360.0 / 9.0) {
            cuts.push(bx(-0.17, 0.17, ro - 0.35, ro + 1.0, za, zb).rotate(0.0, 0.0, a + (k * 20) as f64));
        }
    }
    let ring = diff(&ring, &cuts);
    let rim = &cyl(0.0, 0.0, z1, ro + 0.4, 1.0, cfg.seg(48)) - &cyl(0.0, 0.0, z1 - 1.0, ri - 0.2, 3.0, cfg.seg(48));
    let water = if !cfg.fdm {
        &cyl(0.0, 0.0, z0, ri + 0.1, 4.4, cfg.seg(48))
            + &union(
                &[1.8, 3.8]
                    .into_iter()
                    .map(|r| {
                        &cyl(0.0, 0.0, z0 + 4.4, r + 0.4, 0.25, cfg.seg(48)) - &cyl(0.0, 0.0, z0 + 4.0, r - 0.4, 1.0, cfg.seg(48))
                    })
                    .collect::<Vec<_>>(),
            )
    } else {
        &cyl(0.0, 0.0, z0, ri + 0.1, 4.4, cfg.seg(48))
            + &union(
                &[1.8, 3.8]
                    .into_iter()
                    .map(|r| {
                        &cyl(0.0, 0.0, z0 + 4.4, r + 0.6, 0.25, cfg.seg(48)) - &cyl(0.0, 0.0, z0 + 4.0, r - 0.6, 1.0, cfg.seg(48))
                    })
                    .collect::<Vec<_>>(),
            )
    };
    let zt = 34.0;
    let posts = [-7.2, 7.2].into_iter().map(|x| bx(x - 0.8, x + 0.8, -0.8, 0.8, z1, zt)).collect::<Vec<_>>();
    let axle = &cyl_x(0.0, 21.0, 0.8, -8.6, 8.6, cfg.seg(48))
        + &diff(
            &cyl_x(0.0, 21.0, 1.7, -3.0, 3.0, cfg.seg(48)),
            &arange(-2.5, 3.0, cfg.pick(0.8, 1.4))
                .into_iter()
                .map(|x| &cyl_x(0.0, 21.0, 2.0, x - 0.15, x + 0.15, cfg.seg(48)) - &cyl_x(0.0, 21.0, 1.5, -4.0, 4.0, cfg.seg(48)))
                .collect::<Vec<_>>(),
        );
    let rh = cfg.r_haft(0.45);
    let crank = &rod(v(8.6, 0.0, 21.0), v(8.6, 0.0, 17.6), rh, cfg.seg(24))
        + &rod(v(8.6, 0.0, 17.6), v(10.6, 0.0, 17.6), rh, cfg.seg(24));
    let bucket = &(&cone(0.0, -6.9, z1 + 1.0, 1.9, 2.2, 3.0, 32) + &cyl(0.0, -6.9, z1 + 1.9, 2.15, 0.5, 32))
        - &cyl(0.0, -6.9, z1 + 2.6, cfg.pick(1.6, 1.0), 2.0, 32);
    let handle = &rod(v(-2.0, -6.9, z1 + 3.9), v(0.0, -6.9, z1 + 5.4), rh, cfg.seg(24))
        + &rod(v(2.0, -6.9, z1 + 3.9), v(0.0, -6.9, z1 + 5.4), rh, cfg.seg(24));
    let rope = rod(v(0.0, -1.6, 21.0), v(0.0, -6.9, z1 + 5.4), rh, cfg.seg(24));
    // gable roof on the posts, 45 degrees, shingles
    let (ye, xe, t) = (8.0, 10.5, 1.6);
    let tv = t / 45.0_f64.to_radians().cos();
    let sf = 0.8;
    let slab = prism(
        &[
            [-ye, zt - ye + sf],
            [-ye + sf, zt - ye + sf],
            [0.0, zt],
            [ye - sf, zt - ye + sf],
            [ye, zt - ye + sf],
            [ye, zt - ye + tv],
            [0.0, zt + tv],
            [-ye, zt - ye + tv],
        ],
        -xe,
        xe,
    );
    let mut rows = Vec::new();
    for sgn in [-1.0, 1.0] {
        let dir = v(0.0, -sgn * 45.0_f64.to_radians().cos(), 45.0_f64.to_radians().sin());
        let n = v(0.0, sgn * 45.0_f64.to_radians().sin(), 45.0_f64.to_radians().cos());
        let big_x = dir.cross(n);
        let r = roof_rows(cfg, 2.0 * xe, ye / 45.0_f64.to_radians().cos(), "shingle", &mut rng, Some(2.6));
        rows.push(
            &place(&r, M3([dir, n, big_x]), v(0.0, sgn * ye, zt - ye + tv))
                ^ &bx(-xe, xe, minmax(0.0, sgn * ye)[0], minmax(0.0, sgn * ye)[1], 0.0, zt + 5.0),
        );
    }
    let ridge = cyl_x(0.0, zt + tv - 0.2, 1.0, -xe, xe, cfg.seg(48));
    Ok(Built {
        pieces: vec![(
            "well",
            union(&[vec![base, ring, rim, water, axle, crank, bucket, handle, rope, slab, ridge], posts, rows].concat()),
        )],
        info: Vec::new(),
    })
}

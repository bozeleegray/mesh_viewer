//! `chest` (1x1): banded treasure chest with a rounded lid, and four coins.
use crate::kits::village::{bx, cyl, cyl_x, diff, union};
use crate::kits::village_base::{PH, S, plate};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (l, wd, h) = (11.0, 7.0, 5.0);
    let z0 = PH;
    let body = bx(-l / 2.0, l / 2.0, -wd / 2.0, wd / 2.0, z0, z0 + h);
    let lid = &cyl_x(0.0, z0 + h, wd / 2.0, -l / 2.0, l / 2.0, cfg.seg(48)) ^ &bx(-l, l, -wd, wd, z0 + h, z0 + h + wd);
    let mut g =
        [z0 + 1.6, z0 + 3.3].into_iter().map(|z| bx(-l, l, -wd / 2.0 - 0.2, -wd / 2.0 + 0.25, z, z + 0.3)).collect::<Vec<_>>();
    g.extend(
        [z0 + 1.6, z0 + 3.3].into_iter().map(|z| bx(-l, l, wd / 2.0 - 0.25, wd / 2.0 + 0.2, z, z + 0.3)).collect::<Vec<_>>(),
    );
    g.extend([&bx(-l, l, -wd, wd, z0 + h - 0.15, z0 + h + 0.15) - &bx(-l / 2.0 + 0.6, l / 2.0 - 0.6, -wd, wd, 0.0, 50.0)]);
    let shell = diff(&union(&[body, lid]), &g);
    let mut bands = Vec::new();
    for x in [-l / 2.0 + 1.6, l / 2.0 - 1.6] {
        bands.push(bx(x - 0.6, x + 0.6, -wd / 2.0 - 0.35, wd / 2.0 + 0.35, z0, z0 + h));
        bands.push(&cyl_x(0.0, z0 + h, wd / 2.0 + 0.35, x - 0.6, x + 0.6, cfg.seg(48)) ^ &bx(-l, l, -wd, wd, z0 + h, 50.0));
    }
    let lock = bx(-1.1, 1.1, -wd / 2.0 - 0.5, -wd / 2.0, z0 + h - 2.2, z0 + h + 0.8);
    let hole = bx(-0.25, 0.25, -wd / 2.0 - 1.0, -wd / 2.0 - 0.2, z0 + h - 1.4, z0 + h - 0.4);
    let handles = [-1.0, 1.0]
        .into_iter()
        .map(|sx| {
            &cyl_x(
                0.0,
                z0 + h - 1.4,
                1.1,
                sx * l / 2.0 - (if sx > 0.0 { 0.4 } else { 0.0 }),
                sx * l / 2.0 + (if sx < 0.0 { 0.4 } else { 0.0 }),
                cfg.seg(48),
            ) - &cyl_x(0.0, z0 + h - 1.4, 0.55, -l, l, cfg.seg(48))
        })
        .collect::<Vec<_>>();
    let feet = {
        let mut o = Vec::new();
        for sx in [-1.0, 1.0] {
            for sy in [-1.0, 1.0] {
                o.push(bx(
                    sx * l / 2.0 - (if sx > 0.0 { 1.2 } else { 0.0 }),
                    sx * l / 2.0 + (if sx > 0.0 { 0.0 } else { 1.2 }),
                    sy * wd / 2.0 - (if sy > 0.0 { 1.2 } else { 0.0 }),
                    sy * wd / 2.0 + (if sy > 0.0 { 0.0 } else { 1.2 }),
                    z0 - 0.1,
                    z0 + 0.6,
                ));
            }
        }
        o
    };
    let coins = [[7.5, -6.0], [8.6, -4.4], [-8.0, 6.2], [8.0, 5.0]]
        .into_iter()
        .map(|[rx, ry]| cyl(rx, ry, PH - 0.1, 0.8, 0.5, 20))
        .collect::<Vec<_>>();
    Ok(Built {
        pieces: vec![("prop", &union(&[vec![plate(S, S), shell, lock], bands, handles, feet, coins].concat()) - &hole)],
        info: Vec::new(),
    })
}

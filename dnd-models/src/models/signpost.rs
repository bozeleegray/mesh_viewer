//! `signpost` (1x1): post with three pointed boards, stones at its foot.
use crate::geom::{M3, V3, v};
use crate::kits::village::{bx, cyl_y, diff, hull, hull_points, prism_on, union};
use crate::kits::village_base::{PH, S, plate};
use crate::rng::Rng;
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(10);
    let mut post = bx(-0.9, 0.9, -0.9, 0.9, PH - 0.2, PH + 24.0);
    // one grain line per face
    if !cfg.fdm {
        post = diff(&post, &[&bx(-1.0, 1.0, -0.12, 0.12, PH + 1.0, PH + 23.0) - &bx(-0.75, 0.75, -2.0, 2.0, 0.0, 40.0)]);
    }
    let cap = hull(&[
        bx(-1.2, 1.2, -1.2, 1.2, PH + 24.0, PH + 24.0 + cfg.fdm_min(0.4, 1.0)),
        bx(-0.2, 0.2, -0.2, 0.2, PH + 25.6, PH + 25.7),
    ]);
    let mut boards = Vec::new();
    for [z, ang] in [[PH + 21.5, 20.0], [PH + 18.0, 140.0], [PH + 14.5, 255.0]] {
        let (l, hh, t) = (9.6, 2.6, cfg.fdm_min(0.9, 1.4));
        let poly = [[0.0, -hh / 2.0], [l - 1.6, -hh / 2.0], [l, 0.0], [l - 1.6, hh / 2.0], [0.0, hh / 2.0]];
        // (a, b, e) -> (a, e, b)
        let b = prism_on(
            &poly,
            -t / 2.0,
            t / 2.0,
            M3([v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, 1.0, 0.0)]),
            V3::splat(0.0),
        );
        let b = &b ^ &bx(-1.0, l + 1.0, -t / 2.0, t / 2.0, -hh, hh);
        // lettering: two engraved lines 0.2 mm deep on each face (resin only; the lands would be < 1 mm in FDM)
        let lines = if cfg.fdm {
            vec![]
        } else {
            {
                let mut o = Vec::new();
                for zz in [-0.5, 0.5] {
                    for [y0, y1] in [[-t, -t / 2.0 + 0.2], [t / 2.0 - 0.2, t]] {
                        o.push(bx(1.4, l - 2.4, y0, y1, zz - 0.12, zz + 0.12));
                    }
                }
                o
            }
        };
        let nails = [-0.7, 0.7]
            .into_iter()
            .map(|zz| cyl_y(0.6, zz, cfg.fdm_min(0.3, 0.55), -t / 2.0 - 0.25, t / 2.0 + 0.25, 12))
            .collect::<Vec<_>>();
        let b = &diff(&b, &lines) + &union(&nails);
        boards.push(b.translate(0.8, 0.0, 0.0).rotate(0.0, 0.0, ang).translate(0.0, 0.0, z));
    }
    let mut rocks = Vec::new();
    for _ in 0..5 {
        let a = rng.uniform(0.0, 2.0 * PI);
        let c = v(2.2 * a.cos(), 2.2 * a.sin(), PH);
        let pts: [V3; 14] = std::array::from_fn(|_| {
            let p = c + rng.normal3(0.0, 1.0).zip(v(1.0, 1.0, 0.7), |a, b| a * b);
            p.with_z(p[2].max(PH - 0.3))
        });
        rocks.push(hull_points(&pts));
    }
    Ok(Built { pieces: vec![("prop", union(&[vec![plate(S, S), post, cap], boards, rocks].concat()))], info: Vec::new() })
}

//! `gravestones` (1x1): two leaning headstones, one behind a mound with flowers, and a stone cross.
use crate::kits::village::{bx, cyl_y, diff, sphere, union};
use crate::kits::village_base::{PH, S, plate};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let headstone = |w: f64, t: f64, h: f64| {
        let s = bx(-w / 2.0, w / 2.0, -t / 2.0, t / 2.0, 0.0, h - w / 2.0);
        let s = &s + &cyl_y(0.0, h - w / 2.0, w / 2.0, -t / 2.0, t / 2.0, cfg.seg(48));
        // border groove: outer and inner inset
        let (bi, ii) = (cfg.pick(0.7, 1.1), cfg.pick(1.2, 1.8));
        let border = &bx(
            -w / 2.0 + bi,
            w / 2.0 - bi,
            -t / 2.0 - 0.1,
            -t / 2.0 + 0.3,
            1.0,
            h - w / 2.0,
        ) + &cyl_y(0.0, h - w / 2.0, w / 2.0 - bi, -t / 2.0 - 0.1, -t / 2.0 + 0.3, cfg.seg(48));
        let inner = &bx(-w / 2.0 + ii, w / 2.0 - ii, -t, t, 1.5, h - w / 2.0)
            + &cyl_y(0.0, h - w / 2.0, w / 2.0 - ii, -t, t, cfg.seg(48));
        let groove = &border - &inner;
        let lines = cfg
            .choose(vec![h * 0.45, h * 0.55, h * 0.65], vec![h * 0.42, h * 0.62])
            .into_iter()
            .map(|z| bx(-w / 2.0 + 1.8, w / 2.0 - 1.8, -t / 2.0 - 0.1, -t / 2.0 + 0.3, z, z + 0.35))
            .collect::<Vec<_>>();
        diff(&s, &[vec![groove], lines].concat())
    };
    let a = headstone(6.5, cfg.fdm_min(1.6, 2.0), 10.5).rotate(-4.0, 0.0, 6.0).translate(-5.5, 2.0, PH - 0.4);
    let b = headstone(5.0, cfg.fdm_min(1.4, 2.0), 8.0).rotate(7.0, 0.0, -10.0).translate(5.5, 3.5, PH - 0.4);
    let cross = (&bx(-0.8, 0.8, -0.8, 0.8, 0.0, 11.0) + &bx(-3.2, 3.2, -0.8, 0.8, 6.6, 8.2)).rotate(0.0, -5.0, 0.0).translate(
        1.0,
        -6.5,
        PH - 0.4,
    );
    let cbase = bx(-2.2, 2.2, -1.6, 1.6, 0.0, 1.6).translate(1.0, -6.5, PH - 0.4);
    let mound = sphere(1.0, cfg.seg(64)).scale(2.6, 5.0, 1.3).translate(-5.5, -4.0, PH - 0.3);
    let flowers = [[-5.0, -3.2], [-5.9, -4.6], [-4.9, -5.2]]
        .into_iter()
        .map(|[x, y]| sphere(cfg.fdm_min(0.5, 0.65), 12).translate(x, y, PH + 1.0))
        .collect::<Vec<_>>();
    let prop = union(&[vec![plate(S, S), a, b, cross, cbase, mound], flowers].concat());
    Ok(Built { pieces: vec![("prop", prop)], info: Vec::new() })
}

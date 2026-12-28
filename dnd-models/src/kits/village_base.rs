//! Parts of the plain village houses that other sets use too (`buildings.py`).
use crate::geom::{V3, v};
use crate::kits::village::{FLOOR, G, Opening, arange, bevel_plate, bx, cyl, diff, revolve, section, union};
use crate::noise::Noise3;
use crate::{Cfg, Manifold};
use std::sync::Arc;

const INSET: f64 = 8.0;

/// Width of a house on n squares: the walls stand 4 mm inside the footprint.
pub fn wide(n: f64) -> f64 {
    n * G - INSET
}

/// Edge of the plate under a prop of one square (`props.py`).
pub const S: f64 = G - 1.8;
/// Height of that plate.
pub const PH: f64 = 1.4;

/// The beveled plate under a prop.
pub fn plate(sx: f64, sy: f64) -> Manifold {
    bevel_plate(-sx / 2.0, sx / 2.0, -sy / 2.0, sy / 2.0, PH, 0.5)
}

/// Noise stretched along Z: bark (`_grain` in `props.py`).
pub fn bark(cell: f64, seed: u64, amp: f64) -> impl Fn(V3) -> f64 + Clone + Send + Sync + 'static {
    let n = Arc::new(Noise3::new(cell, seed));
    move |p| amp * n.at(v(p[0] * 3.0, p[1] * 3.0, p[2] * 0.25))
}

pub fn door(u: f64, w: f64, h: f64, leaf: &'static str, kind: &'static str) -> Opening {
    Opening { kind, u, z0: FLOOR, w, h, leaf, ..Opening::default() }
}

pub fn win(u: f64, z0: f64, w: f64, h: f64, kind: &'static str, shutters: bool) -> Opening {
    Opening { kind, u, z0, w, h, shutters, ..Opening::default() }
}

pub fn barrel(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64) -> Manifold {
    let seg = cfg.seg(64);
    let b = revolve(
        &section(&[
            [0.0, 0.0],
            [r * 0.86, 0.0],
            [r * 0.95, h * 0.25],
            [r, h * 0.5],
            [r * 0.95, h * 0.75],
            [r * 0.86, h],
            [0.0, h],
        ]),
        seg,
    );
    // V-grooves between staves (a diamond prism centered on the surface: no thin fins)
    let staves = arange(0.0, 360.0, 360.0 / cfg.pick(16.0, 10.0))
        .into_iter()
        .map(|a| {
            bx(-0.22, 0.22, -0.22, 0.22, 0.4, h - 0.4).rotate(0.0, 0.0, 45.0).translate(0.0, r * 0.98, 0.0).rotate(0.0, 0.0, a)
        })
        .collect::<Vec<_>>();
    let b = diff(&b, &staves);
    let mut hoops = Vec::new();
    for zz in [h * 0.14, h * 0.86, h * 0.38, h * 0.62] {
        let rr = r * (if [h * 0.14, h * 0.86].contains(&zz) { 0.9 } else { 0.99 });
        // hoop height
        let hh = cfg.fdm_min(0.8, 1.2);
        hoops.push(cyl(0.0, 0.0, zz - hh / 2.0, rr + 0.3, hh, seg));
    }
    // head recess radius inside the chime (rim >= 1.2 mm in FDM)
    let ri = cfg.pick(r * 0.7, r * 0.86 - 1.2);
    let slats = if cfg.fdm {
        vec![]
    } else {
        [-1.3, 0.0, 1.3].into_iter().map(|yy| bx(-r, r, yy - 0.15, yy + 0.15, h - 0.6, h + 1.0)).collect::<Vec<_>>()
    };
    let lid = diff(&cyl(0.0, 0.0, h - 1.0, ri, 0.6, seg), &slats);
    let bung = cyl(ri * 0.5, 0.0, h - 0.6, cfg.fdm_min(0.55, 0.7), 0.5, 16);
    (&(&diff(&union(&[vec![b], hoops].concat()), &[cyl(0.0, 0.0, h - 0.5, ri, 1.0, seg)]) + &lid) + &bung).translate(x, y, z)
}

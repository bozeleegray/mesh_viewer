//! Domes, conical roofs and spires, from `village/vkit_dome.py`.
use crate::geom::linspace;
use crate::kits::village::{bx, ccw, cyl, diff, revolve, section, sphere, union, Opening, CLEAR};
use crate::kits::village_walls::opening_cut;
use crate::{Cfg, Manifold};
use std::f64::consts::PI;

/// Plug that drops into a drum bore. (x, y): bore axis; z: top of the drum; r_bore: bore radius;
/// depth: plug length. Returns (plug, cavity); the caller subtracts the cavity (a 45-degree cone, so the
/// plug prints on its bottom face without supports) from the union of plug and dome.
pub fn seat_plug(cfg: &Cfg, x: f64, y: f64, z: f64, r_bore: f64, depth: f64) -> [Manifold; 2] {
    let rp = r_bore - CLEAR;
    let plug = cyl(x, y, z - depth, rp, depth + 0.01, cfg.seg(96));
    let rc = rp - 2.0;
    let cavity = revolve(&section(&ccw(&[[0.0, -0.01], [rc, -0.01], [0.0, rc]])), cfg.seg(96)).translate(x, y, z - depth);
    [plug, cavity]
}

/// Outer silhouette of a hemisphere as a list of (r, z) tuples from (R, 0) up to (0, R).
pub fn profile(r: f64, n: usize) -> Vec<[f64; 2]> {
    let mut pts = linspace(0.0, PI / 2.0, n).map(|t| [r * t.cos(), r * t.sin()]).collect::<Vec<_>>();
    let last = pts.len() - 1;
    pts[last] = [0.0, r];
    pts
}

/// Solid dome of revolution. kind, R, H: as profile(); (x, y, z0): center of the springing circle;
/// seg: revolve segments (default config.seg(96)).
pub fn dome_solid(cfg: &Cfg, x: f64, y: f64, z0: f64, r: f64) -> Manifold {
    let pts = [vec![[0.0, 0.0]], profile(r, 24)].concat();
    revolve(&section(&ccw(&pts)), cfg.seg(96)).translate(x, y, z0)
}

/// Dome height above the springing: H if given, else the default for the kind (hemi R, pointed 1.35 R,
/// onion 1.9 R, cone 1.5 R).
pub fn height(kind: &str, r: f64) -> f64 {
    if kind == "hemi" {
        return r;
    }
    (match kind {
        "pointed" => 1.35,
        "onion" => 1.9,
        "cone" => 1.5,
        _ => unreachable!(),
    }) * r
}

/// Raised ribs over a dome. (x, y, z0): center of the springing circle; R, kind, H: as dome_solid;
/// n: number of ribs; w: rib width (default fdm_pick(1.0, 1.3)).
pub fn ribs(cfg: &Cfg, x: f64, y: f64, z0: f64, r: f64, kind: &str, n: i64) -> Manifold {
    let top = height(kind, r);
    let w = cfg.pick(1.0, 1.3);
    let outer = dome_solid(cfg, 0.0, 0.0, 0.0, r).scale((r + 0.6) / r, (r + 0.6) / r, (top + 0.6) / top);
    let inner = dome_solid(cfg, 0.0, 0.0, 0.0, r).scale((r - 0.5) / r, (r - 0.5) / r, (top - 0.5) / top);
    let shell = &(&outer - &inner) ^ &bx(-3.0 * r, 3.0 * r, -3.0 * r, 3.0 * r, 0.3, 0.86 * top);
    let rs = (0..n)
        .map(|k| &shell ^ &bx(-w / 2.0, w / 2.0, 0.0, 3.0 * r, -1.0, 3.0 * top).rotate(0.0, 0.0, 360.0 / n as f64 * k as f64))
        .collect::<Vec<_>>();
    union(&rs).translate(x, y, z0)
}

/// Lantern with blind arched openings and a cap. (x, y, z0): center of the base; r: radius; h: height
/// of the shaft; openings: number of arched openings. The lantern's top (where a finial goes) is at
/// z0 + h + 3.0.
pub fn lantern(cfg: &Cfg, x: f64, y: f64, z0: f64, r: f64, h: f64, openings: i64) -> Manifold {
    let lan = cyl(0.0, 0.0, z0, r, h, cfg.seg(48));
    let cuts = (0..openings)
        .map(|k| {
            opening_cut(
                cfg,
                &Opening { kind: "arch", u: 0.0, z0: z0 + 1.6, w: cfg.pick(1.8, 2.0), h: 3.6, ..Opening::default() },
                cfg.pick(-1.8, -2.4),
            )
            .translate(0.0, -r, 0.0)
            .rotate(0.0, 0.0, 360.0 / openings as f64 * k as f64)
        })
        .collect::<Vec<_>>();
    let lan = diff(&lan, &cuts);
    let cap = revolve(
        &section(&ccw(&[
            [0.0, z0 + h],
            [r + 0.6, z0 + h],
            [r + 0.6, z0 + h + cfg.pick(0.6, 1.2)],
            [r * 0.5, z0 + h + 3.0],
            [0.0, z0 + h + 3.0],
        ])),
        cfg.seg(48),
    );
    union(&[lan, cap]).translate(x, y, 0.0)
}

/// Finial standing on z at (x, y). kind: "ball_spike" or "orbs" (stacked orbs on a stem); s: scale.
pub fn finial(cfg: &Cfg, x: f64, y: f64, z: f64, s: f64) -> Manifold {
    let ball = sphere(0.9 * s, cfg.seg(24)).translate(x, y, z + 0.6 * s);
    let spike = cyl(x, y, z + 0.8 * s, cfg.pick(0.5, 0.6), 3.0 * s, cfg.seg(16));
    union(&[ball, spike])
}

/// Complete removable dome seated on a drum. (x, y): drum axis; zt: top of the drum; r_bore: drum bore
/// radius; R: dome radius; kind, H: as dome_solid; n_ribs: number of ribs (0 for none); lantern_r,
/// lantern_h: lantern radius (None for no lantern) and shaft height; finial_kind: finial kind or None;
/// plug_depth: plug length. Parts: plug, 45-degree foot flare, dome, ribs, lantern and finial.
pub fn dome_cap(
    cfg: &Cfg,
    x: f64,
    y: f64,
    zt: f64,
    r_bore: f64,
    r: f64,
    n_ribs: i64,
    lantern_r: f64,
    lantern_h: f64,
    plug_depth: f64,
) -> Manifold {
    let [plug, cavity] = seat_plug(cfg, 0.0, 0.0, zt, r_bore, plug_depth);
    let mut parts = vec![plug];
    let z0: f64;
    if r > r_bore {
        z0 = zt + (r - r_bore);
        parts.push(revolve(&section(&ccw(&[[0.0, zt - 0.01], [r_bore, zt - 0.01], [r, z0], [0.0, z0]])), cfg.seg(96)));
    } else {
        z0 = zt;
    }
    parts.push(dome_solid(cfg, 0.0, 0.0, z0, r));
    if n_ribs > 0 {
        parts.push(ribs(cfg, 0.0, 0.0, z0, r, "hemi", n_ribs));
    }
    let top = z0 + height("hemi", r);
    let ftop: f64;
    if lantern_r != 0.0 {
        parts.push(lantern(cfg, 0.0, 0.0, top - 1.2, lantern_r, lantern_h, 4));
        ftop = top - 1.2 + lantern_h + 3.0;
    } else {
        ftop = top - 0.2;
    }
    parts.push(finial(cfg, 0.0, 0.0, ftop, 1.0));
    diff(&union(&parts), &[cavity]).translate(x, y, 0.0)
}

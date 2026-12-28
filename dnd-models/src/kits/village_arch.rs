//! Arches, voussoirs, columns and arcades, from `village/vkit_arch.py`.
use crate::geom::modulo;
use crate::kits::village::{bx, cone, cyl, cyl_y, hull, minmax, union};
use crate::kits::village_walls::pointed_shape;
use crate::{Cfg, Manifold};
use std::f64::consts::PI;

pub const KINDS: [&str; 3] = ["round", "pointed", "horseshoe"];
/// largest round / horseshoe span printed upright
pub const MAX_BRIDGE: f64 = 18.0;

/// Free-standing column from z0 to z1, shaft radius r. base: square plinth (1.0 mm, 1.2 mm FDM;
/// r + 1.0 half width), a torus band (r + 0.6; 0.8 mm, 1.1 mm FDM) and a 45-degree chamfer to the
/// shaft. capital: a 45-degree echinus flaring by cap_out, a circle-to-square transition whose corners
/// rise at 45 degrees, and a square abacus slab (0.6 mm, 1.0 mm FDM) flat-topped at z1 (carries a
/// lintel, a floor or an arch springing).
pub fn column(cfg: &Cfg, x: f64, y: f64, z0: f64, z1: f64, r: f64, cap_out: f64) -> Manifold {
    let seg = cfg.seg(48);
    let r = cfg.fdm_min(r, 0.6);
    let mut parts: Vec<Manifold> = Vec::new();
    // plinth height
    let pb = cfg.pick(1.0, 1.2);
    let tr = cfg.pick(0.8, 1.1);
    parts.push(bx(x - r - 1.0, x + r + 1.0, y - r - 1.0, y + r + 1.0, z0, z0 + pb));
    parts.push(cyl(x, y, z0 + pb - 0.01, r + 0.6, tr, seg));
    parts.push(cone(x, y, z0 + pb + tr - 0.02, r + 0.6, r, 0.6, seg));
    let zb = z0 + pb + tr + 0.5;
    let ro = r + cap_out;
    let hs = cfg.pick(0.6, 1.0);
    let ha = ro * (2.0_f64.sqrt() - 1.0) + 0.05;
    let za = z1 - hs - ha;
    let ze = za - cap_out;
    parts.push(cone(x, y, ze, r, ro, cap_out + 0.01, seg));
    parts.push(hull(&[cyl(x, y, za, ro, 0.01, seg), bx(x - ro, x + ro, y - ro, y + ro, z1 - hs - 0.01, z1 - hs)]));
    parts.push(bx(x - ro, x + ro, y - ro, y + ro, z1 - hs - 0.02, z1));
    let zt = ze + 0.01;
    parts.push(cyl(x, y, zb - 0.01, r, zt - zb + 0.02, seg));
    union(&parts)
}

/// Height of the springing line: where the jambs end and the curved head begins.
pub fn springing(kind: &str, z0: f64, w: f64, h: f64) -> f64 {
    if kind == "round" {
        return z0 + h - w / 2.0;
    }
    z0 + h - w * 3.0_f64.sqrt() / 2.0
}

/// Solid arch outline extruded over y0..y1 (an opening cutter, or with grow > 0 the outer edge of
/// a voussoir ring). grow offsets the outline outward; the arcs stay concentric.
pub fn arch_shape(
    cfg: &Cfg,
    kind: &str,
    u_: f64,
    z0: f64,
    w: f64,
    h: f64,
    y0: f64,
    y1: f64,
    grow: f64,
    seg: Option<usize>,
) -> Manifold {
    let seg = seg.unwrap_or(cfg.seg(96));
    let g = grow;
    if kind == "pointed" {
        return pointed_shape(cfg, u_, z0, w, h, y0, y1, g, Some(seg));
    }
    let zs = springing(kind, z0, w, h);
    let jamb = bx(u_ - w / 2.0 - g, u_ + w / 2.0 + g, y0, y1, z0, zs);
    let head = cyl_y(u_, zs, w / 2.0 + g, y0, y1, seg);
    union(&[jamb, &head ^ &bx(u_ - w - g - 1.0, u_ + w + g + 1.0, y0 - 1.0, y1 + 1.0, z0, z0 + h + g + 1.0)])
}

/// Radial joint groove from radius r0 to r1 about (cx, cz) at ang degrees above +x.
pub fn joint(cx: f64, cz: f64, ang: f64, r0: f64, r1: f64, y0: f64, y1: f64, gw: f64) -> Manifold {
    let b = bx(r0, r1, y0, y1, -gw / 2.0, gw / 2.0);
    b.rotate(0.0, -ang, 0.0).translate(cx, 0.0, cz)
}

/// Crown height of the arch outline offset outward by grow (the extrados when grow = ring).
pub fn apex(kind: &str, z0: f64, w: f64, h: f64, grow: f64) -> f64 {
    if kind == "round" {
        return z0 + h + grow;
    }
    let zs = springing(kind, z0, w, h);
    zs + ((w + grow).powi(2) - (w / 2.0).powi(2)).sqrt()
}

/// Face-local voussoir ring round an arch opening: a band `ring` mm wide standing proud from y0
/// to y1 (y1 inside the wall), split into wedge stones by radial joint grooves 0.4 mm deep and 0.3 mm
/// wide (resin; the FDM ring is plain, as the kit's FDM faces are). n stones (odd, so a stone sits on the crown; default about 2.8 mm each
/// at mid-ring). key: a keystone 0.3 mm prouder than the ring, 0.2 mm past it at the crown. imposts:
/// impost blocks under the springing on both sides.
pub fn voussoirs(
    cfg: &Cfg,
    kind: &str,
    u_: f64,
    z0: f64,
    w: f64,
    h: f64,
    ring: f64,
    y0: f64,
    y1: f64,
    n: Option<f64>,
    key: bool,
    imposts: bool,
    seg: Option<usize>,
) -> Manifold {
    let seg = seg.unwrap_or(cfg.seg(96));
    let zs = springing(kind, z0, w, h);
    let outer = arch_shape(cfg, kind, u_, z0, w, h, y0, y1, ring, Some(seg));
    let inner = arch_shape(cfg, kind, u_, z0 - 1.0, w, h + 1.0, y0 - 1.0, y1 + 1.0, 0.0, Some(seg));
    let band = &(&outer - &inner) ^ &bx(u_ - w - ring - 2.0, u_ + w + ring + 2.0, y0 - 1.0, y1 + 1.0, zs, z0 + h + ring + 5.0);
    let gw = 0.3;
    let (gy0, gy1) = (y0 - 0.1, y0 + 0.4);
    let mut cuts: Vec<Manifold> = Vec::new();
    if kind == "pointed" {
        let rm = w + ring / 2.0;
        let m = ((PI / 3.0 * rm / 2.8).round_ties_even() as i64).max(2);
        for k in 1..m + 1 {
            let a = 60.0 * k as f64 / (m as f64 + 0.5);
            cuts.push(joint(u_ + w / 2.0, zs, 180.0 - a, w - 0.5, w + ring + 0.5, gy0, gy1, gw));
            cuts.push(joint(u_ - w / 2.0, zs, a, w - 0.5, w + ring + 0.5, gy0, gy1, gw));
        }
    } else {
        let (cx, cz, r_in, span) = (u_, zs, w / 2.0, 180.0);
        let mut stones = n.unwrap_or(0.0);
        if stones == 0.0 {
            stones = ((f64::to_radians(span) * (r_in + ring / 2.0) / 2.8).round_ties_even() as i64).max(5) as f64;
            stones += modulo(stones + 1.0, 2.0);
        }
        for k in 1..stones as i64 {
            cuts.push(joint(cx, cz, span * k as f64 / stones, r_in - 0.5, r_in + ring + 0.5, gy0, gy1, gw));
        }
    }
    // FDM: plain ring (0.4 mm joint steps read as thin)
    let mut parts = vec![if cfg.fdm { band.clone() } else { &band - &union(&cuts) }];
    let (za_in, za_out) = (apex(kind, z0, w, h, 0.0), apex(kind, z0, w, h, ring));
    if key {
        let kw = cfg.fdm_min(1.1, 1.3);
        let mut kb = bx(u_ - kw, u_ + kw, y0 - 0.3, y1, za_in - 0.2, za_out + 0.2);
        // follow the pointed apex: no ledge under the key
        if kind == "pointed" {
            kb = &kb - &arch_shape(cfg, kind, u_, z0 - 1.0, w, h + 1.0, y0 - 2.0, y1 + 2.0, 0.0, Some(seg));
        }
        parts.push(kb);
    }
    if imposts {
        let zi = zs;
        let iw = cfg.fdm_min(1.2, 1.2);
        for s in [-1.0, 1.0] {
            let [xa, xb] = minmax(u_ + s * (w / 2.0 - 0.01), u_ + s * (w / 2.0 + iw));
            parts.push(bx(xa, xb, y0 - 0.2, y1, zi - 1.4, zi));
        }
    }
    union(&parts)
}

/// Raise ValueError for a round or horseshoe span over MAX_BRIDGE (pointed arches have no limit).
pub fn check_span(kind: &str, w: f64) {
    if !KINDS.contains(&kind) {
        panic!("{kind}");
    }
    if kind != "pointed" && w > MAX_BRIDGE {
        panic!("{kind} arch span {w} mm exceeds 18 mm: use a pointed arch");
    }
}

/// Opening cutter through a wall of thickness t (3 mm past both faces).
pub fn arch_cut(cfg: &Cfg, kind: &str, u: f64, z0: f64, w: f64, h: f64, t: f64) -> Manifold {
    check_span(kind, w);
    arch_shape(cfg, kind, u, z0, w, h, -3.0, t + 3.0, 0.0, None)
}

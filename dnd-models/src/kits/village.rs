//! Building helpers, from `village/vkit.py` and the kits round it: so far what the felt-making yard uses. A part is a
//! solid; `union` joins a list of them (`U` in Python).
use crate::geom::{v, V3};
use crate::{Cfg, Manifold};
use manifold_csg::CrossSection;

/// Grid square.
pub const G: f64 = 25.4;
/// Wall thickness.
pub const T: f64 = 2.4;

/// Union of the parts that are not empty (`U`).
pub fn union(parts: &[Manifold]) -> Manifold {
    let parts: Vec<Manifold> = parts.iter().filter(|p| !p.is_empty()).cloned().collect();
    match parts.len() {
        0 => Manifold::empty(),
        1 => parts[0].clone(),
        _ => Manifold::batch_union(&parts),
    }
}

/// Box from its bounds (`box`).
pub fn bx(x0: f64, x1: f64, y0: f64, y1: f64, z0: f64, z1: f64) -> Manifold {
    Manifold::cube(x1 - x0, y1 - y0, z1 - z0, false).translate(x0, y0, z0)
}

pub fn at(m: &Manifold, p: V3) -> Manifold {
    m.translate(p[0], p[1], p[2])
}

pub fn sphere(r: f64, seg: usize) -> Manifold {
    Manifold::sphere(r, seg as i32)
}

/// Upright cylinder or cone from radius r to r2.
pub fn cone(x: f64, y: f64, z: f64, r: f64, r2: f64, h: f64, seg: usize) -> Manifold {
    Manifold::cylinder(h, r, r2, seg as i32, false).translate(x, y, z)
}

pub fn cyl(x: f64, y: f64, z: f64, r: f64, h: f64, seg: usize) -> Manifold {
    cone(x, y, z, r, r, h, seg)
}

/// Cylinder with its axis along +X.
pub fn cyl_x(cy: f64, cz: f64, r: f64, x0: f64, x1: f64, seg: usize) -> Manifold {
    Manifold::cylinder(x1 - x0, r, r, seg as i32, false).rotate(0.0, 90.0, 0.0).translate(x0, cy, cz)
}

pub fn rod(a: V3, b: V3, r: f64, seg: usize) -> Manifold {
    let l = (b - a).len();
    let d = (b - a) / l;
    let th = d[2].clamp(-1.0, 1.0).acos().to_degrees();
    let ph = d[1].atan2(d[0]).to_degrees();
    at(&Manifold::cylinder(l, r, r, seg as i32, false).rotate(0.0, th, ph), a)
}

/// Torus: a circle of radius cr, `sides` round, turned `seg` round the Z axis at radius r.
pub fn torus(r: f64, cr: f64, sides: usize, seg: usize) -> Manifold {
    Manifold::revolve(&CrossSection::circle(cr, sides as i32).translate(r, 0.0), seg as i32, 360.0)
}

/// Flat plate with a 45-degree top bevel.
pub fn bevel_plate(x0: f64, x1: f64, y0: f64, y1: f64, h: f64, bev: f64) -> Manifold {
    let lo = bx(x0, x1, y0, y1, 0.0, h - bev);
    let top = bx(x0 + bev, x1 - bev, y0 + bev, y1 - bev, h - 0.01, h);
    Manifold::batch_hull(&[lo, top])
}

/// Flat raised band from p0 to p1: half-width hw across, half-height hh along `normal` (`flat_rod`).
pub fn flat_rod(cfg: &Cfg, p0: V3, p1: V3, hw: f64, hh: f64, normal: V3) -> Manifold {
    let d = (p1 - p0).unit();
    let n = (normal - d * normal.dot(d)).unit();
    let s = d.cross(n);
    let m = [s[0], s[1], s[2], d[0], d[1], d[2], n[0], n[1], n[2], 0.0, 0.0, 0.0];
    let e = sphere(1.0, cfg.seg(16)).scale(hw, hw, hh).transform(&m);
    Manifold::batch_hull(&[at(&e, p0), at(&e, p1)])
}

#[derive(Clone, Copy)]
pub enum Axis {
    X,
    Y,
}

/// Torus of radius r and tube radius cr centered on the origin, its axis along X or Y (`_ring`).
pub fn ring(r: f64, cr: f64, axis: Axis) -> Manifold {
    let m = torus(r, cr, 8, 20);
    match axis {
        Axis::X => m.rotate(0.0, 90.0, 0.0),
        Axis::Y => m.rotate(90.0, 0.0, 0.0),
    }
}

/// Rope through the points: rods joined by spheres (`_rope`).
pub fn rope(pts: &[V3], rr: f64) -> Manifold {
    let mut parts: Vec<Manifold> = pts.windows(2).filter(|w| (w[1] - w[0]).len() > 0.05).map(|w| rod(w[0], w[1], rr, 8)).collect();
    parts.extend(pts.iter().take(pts.len().saturating_sub(1)).skip(1).map(|&p| at(&sphere(rr, 8), p)));
    union(&parts)
}

/// Rope lashing: two wraps (one thick one on FDM) round a vertical post of radius r at height z (`_lashing`).
pub fn lashing(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64) -> Manifold {
    let lr = cfg.pick(0.35, 0.55);
    let turns = if cfg.fdm { 1 } else { 2 };
    let ring = torus(r + lr * 0.4, lr, 8, 20);
    let wraps: Vec<Manifold> =
        (0..turns).map(|k| ring.translate(x, y, z + (k as f64 - (turns - 1) as f64 / 2.0) * lr * 1.8)).collect();
    union(&wraps)
}

/// Revolved jar or jug (solid), with a handle toward +X (`jar`).
pub fn jar(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64, handle: bool) -> Manifold {
    let rn = (0.5 * r).max(cfg.pick(0.6, 0.8));
    let fl = cfg.pick(0.4, 0.35);
    let rrim = rn + fl;
    let ft = cfg.pick(0.35, 0.9);
    let r = r.max(rrim + 0.3);
    let prof = vec![
        [0.0, -0.3],
        [0.75 * r, -0.3],
        [0.75 * r, 0.0],
        [r, 0.38 * h],
        [0.8 * r, 0.62 * h],
        [rn, 0.8 * h],
        [rn, h - ft - fl],
        [rrim, h - ft],
        [rrim, h],
        [0.0, h],
    ];
    let body = Manifold::revolve(&CrossSection::from_polygons(&[prof]), cfg.seg(32) as i32, 360.0).translate(x, y, z);
    let mut parts = vec![body];
    if handle {
        let hr = cfg.r_haft(0.45);
        let pts = [(rn - 0.2, 0.78 * h), (1.0 * r + hr, 0.76 * h), (1.1 * r + hr, 0.55 * h), (0.85 * r + hr * 0.5, 0.4 * h), (0.7 * r, 0.4 * h)];
        parts.extend(pts.windows(2).map(|w| rod(v(x + w[0].0, y, z + w[0].1), v(x + w[1].0, y, z + w[1].1), hr, cfg.seg(12))));
        parts.extend(pts[1..pts.len() - 1].iter().map(|a| sphere(hr, cfg.seg(12)).translate(x + a.0, y, z + a.1)));
    }
    union(&parts)
}

/// The part of m within half-sizes hx x hy (`_clip`).
pub fn clip(m: &Manifold, hx: f64, hy: f64) -> Manifold {
    m.intersection(&bx(-hx, hx, -hy, hy, -1.0, 300.0))
}

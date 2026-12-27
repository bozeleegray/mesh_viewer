//! Props that buildings of several sets share.
use crate::geom::{linspace, v, V3};
use crate::kits::village::{at, bx, diff, hull, rod, sphere, union};
use crate::{Cfg, Manifold};

pub fn anvil(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let body = bx(-2.4, 2.4, -1.2, 1.2, 1.5, 3.4);
    let waist = hull(&[bx(-1.3, 1.3, -0.9, 0.9, 1.0, 1.1), bx(-2.0, 2.0, -1.1, 1.1, 1.5, 1.6)]);
    let foot = hull(&[bx(-2.2, 2.2, -1.5, 1.5, 0.0, 0.5), bx(-1.3, 1.3, -0.9, 0.9, 1.0, 1.05)]);
    let horn = hull(&[bx(2.3, 2.4, -1.0, 1.0, 2.2, 3.4), sphere(0.35, 16).translate(5.0, 0.0, 3.1)]);
    let face = bx(-2.4, 2.4, -1.2, 1.2, 3.3, 3.5);
    let hardy = bx(-1.9, -1.3, -0.3, 0.3, 3.0, 3.6);
    let hammer =
        &rod(v(-0.6, -0.4, 3.5), v(1.8, -0.8, 3.6), cfg.r_haft(0.45), cfg.seg(24)) + &bx(-1.7, -0.3, -1.0, 0.2, 3.5, 4.3);
    diff(&union(&[body, waist, foot, horn, face, hammer]), &[hardy]).translate(x, y, z)
}

/// Pole ladder from foot center p0 to top center p1 (3D points). Rails stand width apart
/// (perpendicular to the ladder in plan) and run `extend` mm past p1 as handholds.
pub fn ladder(cfg: &Cfg, p0: [f64; 3], p1: [f64; 3], width: f64, rungs: i64, r_rail: f64, r_rung: f64, extend: f64) -> Manifold {
    let (p0, p1) = (V3(p0), V3(p1));
    let ax = p1 - p0;
    let l = ax.len();
    let u_ = ax / l;
    let mut side = u_.cross(v(0.0, 0.0, 1.0));
    if side.len() < 1e-06 {
        side = v(1.0, 0.0, 0.0);
    }
    let side = side / side.len() * (width / 2.0);
    let (rr, rg) = (cfg.r_haft(r_rail), cfg.r_haft(r_rung));
    let top = p1 + u_ * extend;
    let mut parts = vec![rod(p0 - side, top - side, rr, cfg.seg(24)), rod(p0 + side, top + side, rr, cfg.seg(24))];
    for k in 1..rungs + 1 {
        let c = p0 + ax * (k as f64 / (rungs as f64 + 1.0));
        parts.push(rod(c - side * 1.05, c + side * 1.05, rg, cfg.seg(24)));
    }
    union(&parts)
}

/// Rope from a to b (3D points) hanging in a parabola `sag` mm below the chord at mid-span.
pub fn walks_rope(cfg: &Cfg, a: [f64; 3], b: [f64; 3], sag: f64, r: f64, step: f64) -> Manifold {
    let (a, b) = (V3(a), V3(b));
    let n = (((b - a).len() / step).ceil() as i64).max(4) as usize;
    let pts = linspace(0.0, 1.0, n + 1).map(|t| a + (b - a) * t - v(0.0, 0.0, sag * 4.0 * t * (1.0 - t))).collect::<Vec<_>>();
    let s = cfg.seg(12);
    let mut parts = pts.windows(2).map(|w| (w[0], w[1])).map(|(p, q)| rod(p, q, r, s)).collect::<Vec<_>>();
    for p in pts[1..pts.len() - 1].iter().copied() {
        parts.push(at(&sphere(r, s), p));
    }
    union(&parts)
}

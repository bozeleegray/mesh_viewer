//! Shared feature builders for the human-headed species variants (#1320).
use crate::Cfg;
use crate::geom::{V3, basis, v};
use crate::heroes::core::Hero;
use crate::kits::{common, human};
use crate::sdf::{Cone, Ellipsoid, Field, Local, Op, add};

/// Leaf-pointed ears from the ear root, swept up and back. Returns ops.
pub fn pointed_ear_ops(cfg: &Cfg, hero: &Hero, p: Local, length: f64, up: f64, back: f64, width: f64) -> Vec<Op> {
    let (hs, rh) = (hero.hs, hero.rh);
    let mut ops: Vec<Op> = Vec::new();
    for sx in [-1.0, 1.0] {
        let root = p.p(v(sx * 1.92, 0.25, -0.3));
        let tip = root + rh * v(sx * 0.95 * length, back * length, up * length) * hs;
        let nr = (rh * v(sx * 0.4, -1.0, 0.1)).unit();
        ops.push(add(
            Ellipsoid(root.lerp(tip, 0.4), v(width * hs, cfg.pick(0.34, 0.5), 0.72 * length * hs), basis(tip - root, nr)),
            0.12,
        ));
        ops.push(add(Cone(root.lerp(tip, 0.5), tip, cfg.r_feature(0.3), cfg.r_feature(0.2)), 0.1));
    }
    ops
}

pub fn surface_line(f: &Field, origin: V3, dirs: &[V3], t_max: f64) -> Vec<V3> {
    let mut out: Vec<V3> = Vec::new();
    for d in dirs.iter().copied() {
        let q = f.surface_point(origin, d, t_max);
        if let Some(q) = q {
            out.push(q);
        }
    }
    out
}

/// Surface points of the head along rays from the head centre toward local points.
pub fn head_line(f: &Field, hero: &Hero, p: Local, locs: &[V3], t_max: f64) -> Vec<V3> {
    let c = p.p(v(0.0, 0.1, -0.2));
    surface_line(f, c, &locs.iter().copied().map(|q| (p.p(q) - c).unit()).collect::<Vec<_>>(), t_max * hero.hs)
}

/// A sunken seam along surface points with raised cross-stitches every 0.45 mm.
pub fn stitch_seam(cfg: &Cfg, f: &mut Field, pts: &[V3], s: f64) {
    for (a, b) in pts.windows(2).map(|q| (q[0], q[1])) {
        if (b - a).len() > 1.5 {
            continue;
        }
        f.sub(Cone(a, b, 0.08, 0.08), 0.03);
        let d = (b - a).unit();
        let n = human::grad(f, (a + b) / 2.0);
        let side = d.cross(n).unit();
        let l = (b - a).len();
        for t in common::arange(0.2, l, 0.45) {
            let c = a + d * t;
            if !cfg.fdm {
                f.add(Cone(c - side * 0.28 * s, c + side * 0.28 * s, cfg.r_feature(0.07), cfg.r_feature(0.07)), 0.02);
            }
        }
    }
}

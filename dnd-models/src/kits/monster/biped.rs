//! Parts of `detailed/biped.py` that other figures use.
use crate::geom::{basis, v, V3};
use crate::sdf::{Cone, Cuboid, Field, Op, Sphere};
use crate::Cfg;

/// Outward normal of field f at p (central differences).
pub fn grad(f: &Field, p: V3) -> V3 {
    let g = v(
        f.sample(p + v(f.h, 0.0, 0.0)) - f.sample(p - v(f.h, 0.0, 0.0)),
        f.sample(p + v(0.0, f.h, 0.0)) - f.sample(p - v(0.0, f.h, 0.0)),
        f.sample(p + v(0.0, 0.0, f.h)) - f.sample(p - v(0.0, 0.0, f.h)),
    );
    if g.len() > 1e-9 {
        g.unit()
    } else {
        v(0.0, -1.0, 0.0)
    }
}

pub fn lerp(a: V3, b: V3, t: f64) -> V3 {
    a + (b - a) * t
}

/// Surface points of f for rays [(origin, direction)], offset off along the outward normal.
pub fn rays_points(f: &Field, rays: &[(V3, V3)], off: f64, t_max: f64) -> Vec<(V3, V3)> {
    let mut pts = Vec::new();
    for &(o, d) in rays {
        let p = f.surface_point(o, d, t_max);
        if let Some(p) = p {
            pts.push((p + grad(f, p) * off, grad(f, p)));
        }
    }
    pts
}

/// Flat strap through surface points [(p, n)]: one rounded box per segment, its thickness along the
/// surface normal. rivets: number of studs per segment (0 for none).
pub fn strap(cfg: &Cfg, f: &mut Field, pts_n: &[(V3, V3)], width: f64, thick: f64, k: f64, closed: bool, rivets: usize, rivet_r: f64) {
    let seq = [pts_n, if closed { &pts_n[..1] } else { &[] }].concat();
    let thick = cfg.fdm_min(thick, 1.1);
    let width = cfg.fdm_min(width, 1.05);
    for ((a, na), (b, nb)) in seq.windows(2).map(|w| (w[0], w[1])) {
        let l = (b - a).len();
        if l < 1e-06 {
            continue;
        }
        let n = (na + nb).unit();
        let m = basis(b - a, n); // columns: width, normal, length
        let emb = 0.8; // the strap reaches this far below the surface, so it never stands off as a thin plate
        f.add(
            Cuboid(
                (a + b) / 2.0 + n * (thick * 0.75 - emb) / 2.0,
                v(width / 2.0, (thick * 0.75 + emb) / 2.0, l / 2.0 + width * 0.35),
                0.2f64.min(thick * 0.45),
                m,
            ),
            k,
        );
        for j in 0..rivets {
            let t = (j as f64 + 0.5) / rivets as f64;
            f.add(Sphere(lerp(a, b, t) + n * (thick * 0.75), cfg.r_feature(rivet_r)), 0.04);
        }
    }
}

/// Tube (round cones) through a polyline of points; one radius per point.
pub fn tube(f: &mut Field, pts: &[V3], rs: &[f64], k: f64, cut: bool) {
    for i in 0..pts.len() - 1 {
        f.apply_ops(&[Op { cut, prim: Box::new(Cone(pts[i], pts[i + 1], rs[i], rs[i + 1])), k }]);
    }
}

//! Weapons with flat blades (`arms.py`).
use crate::geom::{linspace, v, M3, V3};
use crate::kits::fur::first_hit;
use crate::kits::insect::polygon;
use crate::kits::prims::{Blade, Plate};
use crate::kits::{biped, pose};
use crate::noise::Noise2;
use crate::sdf::{add, rod, Cone, Cuboid, Field, Func, Op, Prim, Ring, Sphere};
use crate::Cfg;
use std::f64::consts::PI;

/// Dagger whose grip centre is c; blade along +axis; `flat`: blade face normal. Returns ops.
pub fn dagger_ops(cfg: &Cfg, c: V3, axis: V3, flat: V3, blade: f64, s: f64, guard: bool) -> Vec<Op> {
    let ax = axis.unit();
    let nn = (flat - ax * flat.dot(ax)).unit();
    let wd = nn.cross(ax);
    let rh = cfg.r_haft(0.45);
    let t = cfg.pick(0.66, 1.15);
    let g0 = c + ax * 1.0 * s;
    let tip = g0 + ax * blade * s;
    let pts = vec![g0 + ax * 0.1, g0 + ax * blade * 0.35 * s, g0 + ax * blade * 0.75 * s, tip];
    let wmin = cfg.pick(0.0, 0.55); // FDM: blade at least 1.1 mm wide
    let hw = vec![(0.42 * s).max(wmin), (0.4 * s).max(wmin), (0.3 * s).max(wmin), 0.0];
    let mut ops = vec![add(Cone(c - ax * 1.0 * s, g0, rh * 0.95, rh), 0.0), add(Blade::new(&pts, &hw, t, nn), 0.05)]; // grip
    if guard {
        ops.push(add(Cone(g0 - wd * 0.95 * s, g0 + wd * 0.95 * s, cfg.r_feature(0.3) * s, cfg.r_feature(0.3) * s), 0.08));
        for sgn in [-1.0, 1.0] {
            ops.push(add(Sphere(g0 + wd * sgn * 0.98 * s, cfg.r_feature(0.36) * s), 0.06));
        }
    }
    ops.push(add(Sphere(c - ax * 1.15 * s, 0.5 * s), 0.08)); // pommel

    // central ridge on both faces
    for sg in [-1.0, 1.0] {
        ops.push(add(
            Cone(
                g0 + ax * 0.2 * s + nn * sg * (t * 0.5 - 0.05),
                g0 + ax * blade * 0.8 * s + nn * sg * (t * 0.5 - 0.05),
                0.09 * s,
                0.05 * s,
            ),
            0.05,
        ));
    }
    ops
}

/// Longsword with its point at `tip`, the blade running from the point back along +ax to the guard.
/// t, te: optional blade and edge thickness (default: the print target's). Returns (guard centre,
/// grip centre, pommel centre).
pub fn longsword(cfg: &Cfg, f: &mut Field, tip: V3, ax: V3, flat: V3, blade: f64, grip: f64, t: Option<f64>, te: Option<f64>) -> (V3, V3, V3) {
    let ax = ax.unit();
    let nn = (flat - ax * flat.dot(ax)).unit();
    let wd = nn.cross(ax);
    let g = tip + ax * blade;
    let hw = cfg.pick(0.68, 0.75);
    let t = t.unwrap_or(cfg.pick(0.66, 1.15));
    let te = te.unwrap_or(cfg.pick(0.22, 0.75));
    let poly = [(0.0, 0.0), (2.6, -hw * 0.75), (blade * 0.5, -hw * 0.88), (blade, -hw), (blade, hw), (blade * 0.5, hw * 0.88), (2.6, hw * 0.75)];
    f.add(Plate::new(tip, ax, wd, &poly, t).beveled(te, 0.55, &[true, true, true, false, true, true, true]).rounded(0.04), 0.0);
    // fuller down both faces
    if !cfg.fdm {
        for sg in [-1.0, 1.0] {
            f.sub(Cone(g - ax * 0.5 + nn * sg * (t * 0.5 + 0.06), g - ax * blade * 0.62 + nn * sg * (t * 0.5 + 0.06), 0.15, 0.1), 0.04);
        }
    }
    // ricasso block
    f.add(Cuboid(g + ax * 0.25, v(0.8, 0.45, 0.32), 0.14, M3([wd, nn, ax])), 0.05);
    // cross-guard: a bar with quillons flaring and dipping toward the blade
    let rq = cfg.r_feature(0.33);
    let q = linspace(-2.8, 2.8, 9).map(|x| g + ax * 0.55 + wd * x - ax * 0.08 * x * x).collect::<Vec<_>>();
    let mut rs = [rq; 9];
    (rs[0], rs[8]) = (rq * 1.25, rq * 1.25);
    biped::tube(f, &q, &rs, 0.05, false);
    for e in [q[0], q[8]] {
        f.add(Sphere(e, rq * 1.35), 0.05);
    }
    f.add(Cuboid(g + ax * 0.6, v(0.55, 0.42, 0.35), 0.15, M3([wd, nn, ax])), 0.06); // écusson
    let gc = g + ax * (0.9 + grip / 2.0);
    let rg = cfg.r_haft(0.45);
    f.add(Cone(g + ax * 0.8, g + ax * (0.9 + grip), rg * 1.05, rg * 0.95), 0.04);
    if !cfg.fdm {
        pose::grip_wrap(f, gc, ax, grip * 0.9, rg, 5.0, 1.0);
    }
    let pc = g + ax * (1.6 + grip);
    // wheel pommel: a disc with a raised boss on each face
    f.add(rod(pc - nn * 0.45, pc + nn * 0.45, 0.85), 0.1);
    f.add(Ring(pc, nn.unit(), 0.82, cfg.r_feature(0.3)), 0.05);
    for sg in [-1.0, 1.0] {
        f.add(Sphere(pc + nn * sg * 0.35, 0.42), 0.08);
    }
    f.add(Cone(g + ax * (0.9 + grip), pc, rg * 0.9, rg * 0.8), 0.05);
    f.add(Sphere(pc + ax * 0.9, cfg.r_feature(0.3)), 0.06); // peen
    (g, gc, pc)
}

/// Halberd standing on its butt at B, shaft along ax for `length`, axe blade toward blade_dir.
/// Returns the socket top point.
pub fn halberd(cfg: &Cfg, f: &mut Field, b: V3, ax: V3, blade_dir: V3, length: f64, rs: f64) -> V3 {
    let ax = ax.unit();
    let bd = (blade_dir - ax * blade_dir.dot(ax)).unit();
    let side = ax.cross(bd); // blade face normal
    let tt = b + ax * length;
    let pts = linspace(0.0, length, 8).map(|t| b + ax * t).collect::<Vec<_>>();
    biped::tube(f, &pts, &[rs], 0.0, false);
    f.add(Cone(b - ax * 0.05, b + ax * 1.1, rs * 1.25, rs * 1.15), 0.08); // iron butt cap
    f.add(Ring(b + ax * 1.15, ax.unit(), rs * 1.1, cfg.r_feature(0.2)), 0.05);
    let sock0 = tt - ax * 6.0; // socket and langets start here
    let t_te = cfg.pick(0.5, 1.1);
    let t_body = cfg.pick(0.85, 1.4);
    // langets: two iron strips down the shaft on the blade-side and back-side faces, riveted
    for sg in [-1.0, 1.0] {
        let lc = sock0 - ax * 2.6 + bd * sg * (rs * 0.7);
        let strip = [(-3.2, -0.42), (3.2, -0.35), (3.2, 0.35), (-3.2, 0.42)];
        f.add(Plate::new(lc, ax, side, &strip, cfg.fdm_min(0.36, 1.05)).rounded(0.08), 0.04);
        if !cfg.fdm {
            for z in [-2.4, -0.6, 1.2] {
                f.add(Sphere(lc + ax * z + bd * sg * 0.22, 0.2), 0.03);
            }
        }
    }
    f.add(Cone(sock0 - ax * 0.4, tt + ax * 0.2, rs * 1.2, rs * 1.1), 0.06); // socket
    for z in [0.0, 5.5] {
        f.add(Ring(sock0 + ax * z, ax.unit(), rs * 1.22, cfg.r_feature(0.22)), 0.04);
        // collars
    }
    // axe blade: a plate on the blade side, a crescent cutting edge, a beard below
    let c = sock0 + ax * 2.6;
    // sample the crescent on the far edge for a smooth curve
    let arc = linspace(0.0, 1.0, 9).map(|t| (3.2 - 7.0 * t, 4.0 + 1.75 * (PI * t).sin().max(0.0).powf(0.8))).collect::<Vec<_>>();
    let edge = &arc[1..arc.len() - 1];
    let poly = [&[(-0.9, 0.3), (3.0, 0.3), (4.2, 2.0), (3.6, 3.6)], edge, &[(-3.8, 4.0), (-2.6, 3.0), (-1.4, 1.5)]].concat();
    let mask = [&[false, false, false, true], &vec![true; edge.len()][..], &[true, false, false]].concat();
    f.add(Plate::new(c, ax, bd, &poly, t_body).beveled(t_te, 1.4, &mask), 0.08);
    if !cfg.fdm {
        // a pierced heart-shaped hole near the socket, as on period halberds
        let hc = c + ax * 0.6 + bd * 2.0;
        f.sub(Cone(hc - side * 1.0 + ax * 0.25, hc + side * 1.0 + ax * 0.25, 0.42, 0.42), 0.03);
        f.sub(Cone(hc - side * 1.0 - ax * 0.35, hc + side * 1.0 - ax * 0.35, 0.3, 0.3), 0.03);
    }
    // back spike (fluke): tapered, curving down
    let bp = c + ax * 1.0;
    let fluke = [(-0.6, -0.2), (0.8, -0.2), (0.4, -2.1), (-0.5, -3.5), (-0.9, -1.9)];
    f.add(Plate::new(bp, ax, bd, &fluke, t_body).beveled(t_te, 0.9, &[false, true, true, true, false]), 0.08);
    // top spike: two crossed bevelled plates (a four-sided section), long and tapering
    let sp0 = tt + ax * 0.1;
    let spike = if !cfg.fdm {
        vec![(-0.1, -0.55), (5.5, -0.32), (8.2, 0.0), (5.5, 0.32), (-0.1, 0.55)]
    } else {
        vec![(-0.1, -0.6), (5.5, -0.5), (8.0, -0.25), (8.0, 0.25), (5.5, 0.5), (-0.1, 0.6)]
    };
    let mut mask = vec![true; spike.len()];
    mask[spike.len() - 1] = false;
    for nrm in [side, bd] {
        let blade = Plate::new(sp0, ax, nrm.cross(ax), &spike, cfg.pick(0.9, 1.3));
        f.add(blade.beveled(cfg.pick(0.5, 1.0), 0.45, &mask), 0.05);
    }
    f.add(Cone(tt - ax * 0.2, tt + ax * 0.9, rs * 1.15, rs * 0.75), 0.06);
    tt
}

/// Rivet heads at the first surface crossing along each (origin, direction). Returns their number.
pub fn rivet_grid(f: &mut Field, rays: &[(V3, V3)], r: f64, t_max: f64, sink: f64) -> usize {
    let mut n = 0;
    for &(o, d) in rays {
        if let Some(q) = first_hit(f, o, d, t_max) {
            f.add(Sphere(q - d.unit() * sink, r), 0.04);
            n += 1;
        }
    }
    n
}

/// Forged axe blade in the plane of the haft: `outline` given in (a, b) = (along the haft `d` from the eye, out along
/// `e`), the faces across `n`. Lens section: the half thickness rises from te / 2 at the edge along a ground bevel
/// to the body, which tapers from t.0 at the eye to t.1 at b = t.2; a light hammered texture on the faces.
pub fn axe_blade(eye: V3, axes: [V3; 3], outline: &[[f64; 2]], t: (f64, f64, f64), te: f64, bevel: f64, seed: u64) -> impl Prim {
    let m = axes.map(V3::unit);
    let hammer = Noise2::new(0.45, seed);
    let (mut lo, mut hi) = (eye, eye);
    for q in outline {
        for (da, db) in [(-0.3, -0.3), (-0.3, 0.3), (0.3, -0.3), (0.3, 0.3)] {
            for c in [-t.0, t.0] {
                let p = eye + m[0] * (q[0] + da) + m[1] * (q[1] + db) + m[2] * c;
                (lo, hi) = (lo.zip(p, f64::min), hi.zip(p, f64::max));
            }
        }
    }
    let outline = outline.to_vec();
    let blade = move |p: V3| {
        let [a, b, n] = m.map(|k| k.dot(p - eye));
        let d2 = polygon([a, b], &outline);
        let body = t.0 + (t.1 - t.0) * (b / t.2).clamp(0.0, 1.0) + 0.05 * hammer.at(a, b);
        let half = (te / 2.0 + bevel * (-d2).max(0.0)).min(body / 2.0);
        d2.max((n.abs() - half) * 0.85)
    };
    Func(blade, lo, hi)
}

//! Limbs, gripping hands, straps and ropes of posed figures. From `detailed/biped.py`.
use crate::geom::{basis, frame, linspace, v, M3, UP, V3};
use crate::sdf::{add, rod, Cone, Cuboid, Ellipsoid, Field, Op, Sphere};
use crate::Cfg;
use std::f64::consts::PI;

/// Tapered segments through joints, with a joint sphere at each inner joint.
pub fn limb_ops(joints: &[V3], radii: &[f64], k: f64, knuckle: f64) -> Vec<Op> {
    let mut ops = Vec::new();
    for i in 0..(joints.len() - 1) {
        ops.push(add(Cone(joints[i], joints[i + 1], radii[i], radii[i + 1]), k));
        if i + 2 < joints.len() {
            ops.push(add(Sphere(joints[i + 1], radii[i + 1] * knuckle), k * 0.6));
        }
    }
    ops
}

/// Hand gripping a haft of radius rh at c: fingers wrapped round the haft, back of the hand toward
/// `out`, thumb over the fingers. s: hand scale (1.0 is a 3.2 mm long human hand).
pub fn grip_ops(cfg: &Cfg, c: V3, axis: V3, out: V3, rh: f64, s: f64, n_fingers: usize, spacing: Option<f64>) -> Vec<Op> {
    let (u, vv, w) = frame(axis, out);
    let sp = spacing.unwrap_or(0.62 * s);
    let rf = cfg.pick(0.34 * s, (0.34 * s).max(0.5));
    let mut ops = vec![add(Ellipsoid(c + vv * (rh + 0.55 * s), v(0.95, 0.7, 1.35) * s, M3([u, vv, w])), 0.3 * s)];
    let z0 = -sp * (n_fingers as f64 - 1.0) / 2.0;
    for kf in 0..n_fingers {
        let z = z0 + sp * (kf as f64);
        let rr = rh + rf * 0.9;
        let pts = linspace(-30.0, 250.0, 7).map(f64::to_radians).map(|a| c + w * z + (vv * a.cos() + u * a.sin()) * rr).collect::<Vec<_>>();
        for (a, b) in pts.windows(2).map(|w| (w[0], w[1])) {
            ops.push(add(rod(a, b, rf), 0.1 * s));
        }
    }
    // thumb over the fingers
    ops.push(add(rod(c + vv * rh + u * (rh + 0.2 * s) + w * (z0 - 0.3 * s), c - u * (rh + 0.25 * s) + w * (z0 + 0.35 * s), 0.36 * s), 0.15 * s));
    ops
}

/// Surface points of f, with their normals, for rays (origin, direction), offset off along the normal.
pub fn rays_points(f: &Field, rays: &[(V3, V3)], off: f64, t_max: f64) -> Vec<(V3, V3)> {
    let hit = |&(o, d): &(V3, V3)| f.surface_point(o, d, t_max).map(|p| (p + f.normal(p) * off, f.normal(p)));
    rays.iter().filter_map(hit).collect()
}

/// Flat strap through surface points [(p, n)]: one rounded box per segment, its thickness along the
/// surface normal. rivets: number of studs per segment (0 for none).
pub fn strap(cfg: &Cfg, f: &mut Field, pts_n: &[(V3, V3)], width: f64, thick: f64, k: f64, closed: bool, rivets: usize, rivet_r: f64) {
    let mut seq = pts_n.to_vec();
    if closed {
        seq.extend(pts_n.first());
    }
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
                (thick * 0.45).min(0.2),
                m,
            ),
            k,
        );
        for j in 0..rivets {
            let t = (j as f64 + 0.5) / (rivets as f64);
            f.add(Sphere(a.lerp(b, t) + n * (thick * 0.75), cfg.r_feature(rivet_r)), 0.04);
        }
    }
}

/// Tube of cones through a polyline of points, one radius per point, added (or cut) one cone at a time.
pub fn tube(f: &mut Field, pts: &[V3], rs: &[f64], k: f64, cut: bool) {
    let rs = |i: usize| rs[i.min(rs.len() - 1)];
    for i in 0..pts.len().saturating_sub(1) {
        let c = Cone(pts[i], pts[i + 1], rs(i), rs(i + 1));
        if cut {
            f.sub(c, k);
        } else {
            f.add(c, k);
        }
    }
}

/// `tube` with the same radius everywhere.
pub fn tube_even(f: &mut Field, pts: &[V3], r: f64, k: f64, cut: bool) {
    tube(f, pts, &vec![r; pts.len()], k, cut);
}

/// Two-strand twisted rope along a polyline: two helical strands of spheres of radius r around the
/// centre line (pitch `twist` strand diameters). Returns ops.
pub fn rope_ops(pts: &[V3], r: f64, twist: f64) -> Vec<Op> {
    let mut l = vec![0.0];
    for w in pts.windows(2) {
        l.push(l[l.len() - 1] + (w[1] - w[0]).len());
    }
    let full = l[l.len() - 1];
    let n = ((full / (r * 0.55)) as usize).max(4);
    let mut ops = Vec::new();
    for i in 0..n + 1 {
        let t = full * i as f64 / n as f64;
        let j = (l.partition_point(|&at| at <= t) - 1).min(pts.len() - 2);
        let q = pts[j] + (pts[j + 1] - pts[j]) * ((t - l[j]) / (l[j + 1] - l[j]).max(1e-9));
        let (u, vv, _) = frame(pts[j + 1] - pts[j], UP);
        let a = 2.0 * PI * t / (twist * 2.0 * r);
        for s in [0.0, PI] {
            ops.push(add(Sphere(q + (u * (a + s).cos() + vv * (a + s).sin()) * (0.62 * r), r * 0.78), 0.05));
        }
    }
    ops
}

/// A closed fist: `fwd` from the wrist to the knuckles, `up` the back of the hand.
pub fn fist_ops(c: V3, fwd: V3, up: V3, s: f64) -> Vec<Op> {
    let m = basis(fwd, up);
    let p = |x: f64, y: f64, z: f64| c + m * v(x, y, z) * s;
    let mut ops = vec![add(Ellipsoid(c, v(0.95, 0.85, 1.0) * s, m), 0.2 * s)];
    for k in 0..4 {
        let x = -0.62 + 0.41 * k as f64;
        ops.push(add(Sphere(p(x, 0.3, 0.78), 0.31 * s), 0.12 * s));
        ops.push(add(rod(p(x, 0.2, 0.95), p(x, -0.45, 0.88), 0.3 * s), 0.1 * s));
    }
    ops.push(add(rod(p(-0.95, -0.1, -0.2), p(-0.5, -0.65, 0.6), 0.31 * s), 0.12 * s));
    ops
}

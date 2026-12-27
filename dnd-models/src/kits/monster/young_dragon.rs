//! Parts of `detailed/young_dragon.py` that other figures use.
use crate::geom::{basis, interp, linspace, rot, v, M3, V3};
use crate::kits::limbs::FlatCone;
use crate::kits::monster::{membrane, parts};
use crate::sdf::{add, sub, Cone, Ellipsoid, Field, Op, Prim, Tube};
use crate::Cfg;

/// Centripetal-free (uniform) Catmull-Rom through pts; returns a dense (N, 3) array.
pub fn catmull(pts: &[V3], n_per: usize) -> Vec<V3> {
    let p = pts;
    let p = [vec![p[0] * 2.0 - p[1]], p.to_vec(), vec![p[p.len() - 1] * 2.0 - p[p.len() - 2]]].concat();
    let mut out = Vec::new();
    for i in 1..p.len() - 2 {
        let (p0, p1, p2, p3) = (p[i - 1], p[i], p[i + 1], p[i + 2]);
        for t in (0..n_per).map(|i| i as f64 / n_per as f64) {
            let (t2, t3) = (t * t, t * t * t);
            out.push(
                (p1 * 2.0 + (-p0 + p2) * t + (p0 * 2.0 - p1 * 5.0 + p2 * 4.0 - p3) * t2 + (-p0 + p1 * 3.0 - p2 * 3.0 + p3) * t3) * 0.5,
            );
        }
    }
    out.push(p[p.len() - 2]);
    out
}

/// Seamless limb through its joints (realism pass): a Catmull-Rom spline through the joints swept by
/// exact round cones, the radius eased between the joint radii, with optional (u, extra) swellings for
/// knuckles, so there is no joint ball or crease between segments.
pub fn limb_tube(joints: &[V3], radii: &[f64], n_per: usize, swell: &[(f64, f64)]) -> impl Prim {
    let q = catmull(joints, n_per);
    let m = q.len() - 1;
    let knots = linspace(0.0, 1.0, joints.len()).collect::<Vec<_>>();
    let us = linspace(0.0, 1.0, m + 1).collect::<Vec<_>>();
    let rs = us
        .iter()
        .map(|&a| interp(a, &knots, radii) + swell.iter().map(|(u0, extra)| extra * (-((a - u0) / 0.06).powi(2)).exp()).sum::<f64>())
        .collect::<Vec<_>>();
    Tube::new(&q, &rs, true)
}

/// Dragon head. c: cranium centre; R: local-to-world rotation (local -Y forward, +Z up).
/// Returns (body ops, detail ops, info).
pub fn head_ops(cfg: &Cfg, c: V3, rm: M3, jaw_open: f64) -> (Vec<Op>, Vec<Op>, HeadOpsInfo) {
    let cc = c;
    let p = |q: V3| cc + rm * q;
    let e = |q: V3, rad: V3, rr: Option<M3>| Ellipsoid(p(q), rad, rr.map_or(rm, |rr| rm * rr));
    let hinge = v(0.0, 1.0, -1.15);
    let rj = rot(jaw_open, 0.0, 0.0);
    let jj = |q: V3| p(hinge + rj * (q - hinge));
    let ej = |q: V3, rad: V3| Ellipsoid(jj(q), rad, rm * rj);
    let t_fin = cfg.pick(0.7, 1.1);
    let (mut body, mut det) = (Vec::new(), Vec::new());
    body.push(add(e(v(0.0, 0.6, 0.25), v(2.25, 2.55, 1.95), None), 0.0)); // cranium
    body.push(add(e(v(0.0, -2.9, -0.05), v(1.65, 2.9, 1.25), None), 0.9)); // muzzle
    body.push(add(e(v(0.0, -5.7, -0.15), v(1.28, 1.25, 1.0), None), 0.6)); // snout tip
    body.push(add(Cone(p(v(0.0, -6.1, 0.7)), p(v(0.0, -1.4, 1.6)), 0.42, 0.55), 0.45)); // nasal ridge
    for sx in [-1.0, 1.0] {
        body.push(add(e(v(sx * 1.3, -1.25, 1.1), v(0.75, 1.75, 0.55), Some(rot(0.0, sx * 10.0, sx * 8.0))), 0.45)); // brow ridge
        body.push(add(e(v(sx * 1.55, -0.9, -0.65), v(0.95, 1.7, 1.05), None), 0.55)); // cheek / jaw muscle
        body.push(add(e(v(sx * 0.62, -6.35, 0.5), v(0.42, 0.55, 0.36), None), 0.3));
        // nostril flare
    }
    body.push(sub(e(v(0.0, -3.6, -1.35), v(1.2, 3.4, 0.42), Some(rot(jaw_open * 0.45, 0.0, 0.0))), 0.15)); // gape
    body.push(add(ej(v(0.0, -2.4, -1.75), v(1.4, 3.6, 0.62)), 0.35)); // lower jaw
    body.push(add(ej(v(0.0, -5.5, -1.75), v(0.95, 0.9, 0.55)), 0.3)); // chin
    body.push(add(ej(v(0.0, -1.6, -1.35), v(0.75, 2.2, 0.25)), 0.12)); // tongue root
    body.push(add(e(v(0.0, 1.6, -1.6), v(1.4, 1.6, 1.0), None), 0.7)); // throat

    // ---- crisp details (after the scale pass)
    for sx in [-1.0, 1.0] {
        det.push(sub(Ellipsoid(p(v(sx * 0.62, -6.72, 0.55)), v(0.2, 0.26, 0.17), rm * rot(25.0, 0.0, sx * 25.0)), 0.06));
        // nostrils
    }
    // forked tongue
    for sx in [-1.0, 1.0] {
        det.extend(parts::bezier_tube_ops(
            jj(v(0.0, -3.4, -1.25)),
            jj(v(sx * 0.15, -4.8, -1.0)),
            jj(v(sx * 0.45, -5.9, -0.7)),
            cfg.r_feature(0.32),
            cfg.tip(0.12),
            6,
            0.06,
        ));
    }
    // teeth: upper row pointing down, lower row pointing up, longer fangs at the front
    let n_t = if cfg.fdm { 5 } else { 7 };
    for sx in [-1.0, 1.0] {
        for i in 0..n_t {
            let u = i as f64 / (n_t as f64 - 1.0);
            let y = -6.3 + 4.9 * u;
            let x = sx * (0.95 + 0.45 * u);
            let l = if i == 1 { 0.95 } else { 0.6 - 0.15 * u };
            det.push(add(Cone(p(v(x, y, -0.95)), p(v(x * 0.97, y - 0.08, -0.95 - l)), cfg.r_feature(0.24), cfg.tip(0.08)), 0.04));
            let yl = -5.9 + 4.6 * u;
            let xl = sx * (0.82 + 0.4 * u);
            let ll = if i == 1 { 0.85 } else { 0.5 - 0.12 * u };
            det.push(add(Cone(jj(v(xl, yl, -1.3)), jj(v(xl * 0.97, yl - 0.06, -1.3 + ll)), cfg.r_feature(0.22), cfg.tip(0.08)), 0.04));
        }
    }
    // main horns: swept back from the top of the skull, with growth rings
    let mut horns = Vec::new();
    for sx in [-1.0, 1.0] {
        let b0 = p(v(sx * 1.15, 1.3, 1.45));
        let b1 = p(v(sx * 1.8, 4.1, 2.4));
        let b2 = p(v(sx * 2.2, 7.0, 1.4));
        horns.push([b0, b1, b2]);
        det.extend(parts::bezier_tube_ops(b0, b1, b2, 0.82, cfg.tip(0.14), 14, 0.3));
        let horn = membrane::bezier(b0, b1, b2);
        for t in [0.18, 0.32, 0.46, 0.6] {
            let q = horn(t);
            let r = 0.82 + (cfg.tip(0.14) - 0.82) * t;
            let dq = (horn(t + 0.01) - q).unit();
            det.push(sub(Ellipsoid(q, v(r + 0.25, r + 0.25, 0.08), basis(dq, v(0.0, 0.0, 1.0))), 0.05));
        }
        // cheek horns: three short spikes along the back of the jaw, pointing back and out
        for (j, (y, z, l)) in [(0.3, -1.0, 1.2), (1.3, -0.75, 1.5), (2.3, -0.45, 1.25)].into_iter().enumerate() {
            let a = p(v(sx * 1.95, y, z));
            det.push(add(Cone(a, a + rm * v(sx * 0.55, l, -0.15 * j as f64), cfg.r_feature(0.42), cfg.tip(0.1)), 0.15));
        }
        // fan frill behind the jaw: three webbed fins
        for (j, (dy, dz)) in [(3.0, -1.6), (3.2, -0.6), (2.8, 0.5)].into_iter().enumerate() {
            let a = p(v(sx * 1.85, 1.4, -0.9 + 0.35 * j as f64));
            let b = a + rm * v(sx * 0.9, dy, dz);
            det.push(add(FlatCone::new(a, b, 0.75, cfg.r_feature(0.22), t_fin, rm * v(0.0, -dz, dy)).rounded(0.3 * t_fin), 0.2));
            det.push(add(Cone(a, b, cfg.r_feature(0.3), cfg.tip(0.12)), 0.08)); // fin ray
        }
    }
    // chin frill: a keel of short fins under the lower jaw
    for j in 0..3 {
        let a = jj(v(0.0, -4.6 + 1.3 * j as f64, -2.1));
        let b = a + rm * rj * v(0.0, 0.9, -1.0 + 0.15 * j as f64);
        det.push(add(FlatCone::new(a, b, 0.6, cfg.r_feature(0.2), t_fin, rm * v(0.0, 1.0, 0.0)).rounded(0.3 * t_fin), 0.15));
    }
    // skull crest: small spikes along the midline behind the brow
    for j in 0..4 {
        let a = p(v(0.0, 1.0 + 1.0 * j as f64, 1.75 - 0.25 * j as f64));
        det.push(add(
            FlatCone::new(a, a + rm * v(0.0, 0.75, 0.75 - 0.1 * j as f64), 0.5, cfg.r_feature(0.15), t_fin, rm * v(0.0, 1.0, 0.0))
                .rounded(0.3 * t_fin),
            0.12,
        ));
    }
    let eyes = [-1.0, 1.0].into_iter().map(|sx| [p(v(sx * 0.4, -1.4, 0.6)), rm * v(sx * 0.85, -0.45, 0.25).unit()]).collect::<Vec<_>>();
    let info = HeadOpsInfo { eyes, top: p(v(0.0, -0.6, 0.6)), mouth0: p(v(0.0, -0.8, -1.2)), mouth1: p(v(0.0, -5.4, -1.3)), horns };
    (body, det, info)
}

/// Eyes set into the surface: a point inside the head and the direction the eye looks in, for each.
pub fn eye_details(f: &mut Field, eyes: &[[V3; 2]]) {
    for &[o, d] in eyes {
        let Some(p) = f.surface_point(o, d, 40.0) else {
            continue;
        };
        let n = d.unit();
        let re = basis(n, v(0.0, 0.0, 1.0));
        f.sub(Ellipsoid(p + n * 0.05, v(0.62, 0.42, 0.42), re), 0.1); // socket under the brow
        f.add(Ellipsoid(p - n * 0.2, v(0.5, 0.36, 0.36), re), 0.04); // almond eye
        f.sub(Ellipsoid(p + n * 0.12, v(0.12, 0.34, 0.12), re), 0.03); // slit pupil
    }
}

/// Hooked claw from a along d, curling toward down.
pub fn claw_ops(cfg: &Cfg, a: V3, d: V3, down: V3, l: f64, r0: f64) -> Vec<Op> {
    let m = a + d * l * 0.6 + down * l * 0.05;
    let e = a + d * l * 0.85 + down * l * 0.6;
    parts::bezier_tube_ops(a, m, e, cfg.r_feature(r0), cfg.tip(0.1), 7, 0.05)
}

pub struct HeadOpsInfo {
    pub eyes: Vec<[V3; 2]>,
    pub top: V3,
    pub mouth0: V3,
    pub mouth1: V3,
    pub horns: Vec<[V3; 3]>,
}

//! Parts of `detailed/canine.py` that other figures use.
use crate::geom::{basis, linspace, v, M3, V3};
use crate::sdf::{add, sub, Cone, Ellipsoid, Field, Op, Sphere};
use crate::Cfg;

/// Columns (side, toe direction, dorsal) for a paw.
pub fn paw_frame(f: V3, u: V3) -> M3 {
    let (f, u) = (f.unit(), u.unit());
    let u = (u - f * u.dot(f)).unit();
    M3([f.cross(u), f, u])
}

/// Paw whose sole centre is c; f: toe direction, u: dorsal direction, s: scale.
/// Returns (body ops, detail ops). Detail ops (claws, pads, toe clefts) go after the fur pass.
/// side: +1 left paw, -1 right paw (puts the dewclaw on the inner side).
pub fn paw_ops(cfg: &Cfg, c: V3, f: V3, u: V3, s: f64, front: bool, side: f64, pads: bool, spread: f64) -> [Vec<Op>; 2] {
    let m = paw_frame(f, u);
    let p = |q: V3| c + m * q * s;
    let (mut body, mut det) = (Vec::new(), Vec::new());
    body.push(add(Ellipsoid(p(v(0.0, -0.1, 0.6)), v(0.92, 1.15, 0.62) * s, m), 0.0));
    let xs = vec![-0.58, -0.2, 0.2, 0.58].iter().map(|&a| a * spread).collect::<Vec<_>>();
    let fy = [0.78, 1.02, 1.02, 0.78];
    for (x, y) in xs.iter().copied().zip(fy) {
        // four toes
        body.push(add(Sphere(p(v(x, y, 0.42)), 0.4 * s), 0.18 * s));
        det.push(add(Cone(p(v(x, y + 0.3, 0.5)), p(v(x * 1.05, y + 0.62, 0.12)), cfg.r_feature(0.2 * s), cfg.r_feature(0.12 * s)), 0.05));
    }
    for x in [-0.39, 0.0, 0.39] {
        // clefts between the toes on the dorsal side
        det.push(sub(Cone(p(v(x * spread, 0.65, 0.95)), p(v(x * spread, 1.35, 0.55)), 0.09 * s, 0.09 * s), 0.08 * s));
    }
    if front {
        // dewclaw on the inner side, above the paw
        let dx = -side * 0.78;
        body.push(add(Sphere(p(v(dx, -0.35, 1.45)), 0.3 * s), 0.15 * s));
        det.push(add(Cone(p(v(dx * 1.05, -0.2, 1.4)), p(v(dx * 1.12, 0.1, 1.05)), cfg.r_feature(0.16 * s), cfg.r_feature(0.1 * s)), 0.04));
    }
    if pads {
        // metacarpal pad and four digital pads on the sole (visible on a raised paw)
        det.push(add(Ellipsoid(p(v(0.0, -0.05, 0.08)), v(0.52, 0.42, 0.22) * s, m), 0.06 * s));
        for (x, y) in xs.iter().copied().zip(fy) {
            det.push(add(Ellipsoid(p(v(x * 0.95, y - 0.02, 0.1)), v(0.27, 0.27, 0.16) * s, m), 0.04 * s));
        }
    }
    [body, det]
}

/// Eyes and snarl wrinkles placed on the actual (furred) surface: each is found by marching from
/// a point inside the head along a direction to the zero crossing of the field.
pub fn surface_details(field: &mut Field, info: &HeadInfo) {
    let s = info.s;
    for [o, d] in info.eyes.iter().copied() {
        let Some(p) = field.surface_point(o, d, 40.0) else {
            continue;
        };
        let n = d.unit();
        let re = basis(n, v(0.0, 0.0, 1.0)); // columns: across the eye, up, out of the head
        field.sub(Ellipsoid(p + n * 0.08 * s, v(0.5, 0.32, 0.4) * s, re), 0.12 * s); // almond socket
        field.add(Sphere(p - n * 0.3 * s, 0.3 * s), 0.04 * s); // eyeball, set in under the lids
    }
    for [o, d0, d1] in info.grooves.iter().copied() {
        surface_groove(field, o, d0, d1, 0.12 * s, 0.1 * s, 9, 0.0);
    }
    for [o, d0, d1] in info.scar.iter().copied() {
        surface_groove(field, o, d0, d1, 0.15 * s, 0.08 * s, 9, 0.0);
    }
}

/// Groove that follows the surface: points projected from o along directions swept from d0 to d1,
/// joined by cones of radius r centred `depth` below the surface.
pub fn surface_groove(field: &mut Field, o: V3, d0: V3, d1: V3, r: f64, k: f64, n: usize, depth: f64) {
    let (d0, d1) = (d0.unit(), d1.unit());
    let mut pts = Vec::new();
    for t in linspace(0.0, 1.0, n) {
        let d = (d0 * (1.0 - t) + d1 * t).unit();
        let p = field.surface_point(o, d, 40.0);
        if let Some(p) = p {
            pts.push(p - d * depth);
        }
    }
    for (a, b) in pts.windows(2).map(|w| (w[0], w[1])) {
        field.sub(Cone(a, b, r, r), k);
    }
}

/// What the surface pass over a head needs: rays to the eyes, sweeps of the snarl wrinkles and scars, and the scale.
#[derive(Clone, Default)]
pub struct HeadInfo {
    pub s: f64,
    pub eyes: Vec<[V3; 2]>,
    pub grooves: Vec<[V3; 3]>,
    pub scar: Vec<[V3; 3]>,
    // landmarks, for the coat to follow
    pub nose: V3,
    pub muzzle0: V3,
    pub muzzle1: V3,
    pub jaw0: V3,
    pub jaw1: V3,
    pub brow: V3,
    pub skull: V3,
    pub nape: V3,
}

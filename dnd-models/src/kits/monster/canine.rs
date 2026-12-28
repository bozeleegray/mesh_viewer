//! Parts of `detailed/canine.py` that other figures use.
use crate::geom::{basis, linspace, rot, v, M3, V3};
use crate::kits::bones::bezier_tube;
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

/// Snarling head of a heavy-jawed dog or hyena (`canine.head_ops`) without its ears. c: cranium center; r: local-to-world turn
/// (local -Y is forward); s: scale; w: skull width factor; mh: jaw and muzzle mass factor. Returns its body and details.
pub fn head_ops(cfg: &Cfg, c: V3, r: M3, s: f64, w: f64, jaw_open: f64, mh: f64) -> (Vec<Op>, Vec<Op>, HeadInfo) {
    let cc = c;
    let pp = |q: V3| cc + r * q * s;
    let rl = |rx: f64, ry: f64, rz: f64| r * rot(rx, ry, rz);
    let ee = |q: V3, rad: V3, rr: Option<M3>| Ellipsoid(pp(q), rad * s, rr.unwrap_or(r));
    let (mut body, mut det, mut eyes, mut grooves) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    body.push(add(ee(v(0.0, 0.1, 0.0), v(1.85 * w, 2.05, 1.7), None), 0.0)); // cranium
    body.push(add(ee(v(0.0, 1.3, 0.75), v(0.5 * w, 1.0, 0.45), None), 0.4 * s)); // sagittal crest / occiput
    body.push(add(ee(v(0.0, -1.5, 0.35), v(1.45 * w, 1.0, 0.95), None), 0.5 * s)); // stop / brow
    for sx in [-1.0, 1.0] {
        body.push(add(ee(v(sx * 1.28 * w, -0.9, -0.55), v(1.0 * w, 1.25, 0.95), None), 0.5 * s)); // cheeks
        body.push(add(ee(v(sx * 1.55 * w, 0.3, -0.9), v(0.85 * w, 1.3, 1.0), Some(rl(0.0, 0.0, sx * 15.0))), 0.5 * s)); // cheek ruff
    }
    // upper muzzle: three ellipsoids tapering to the nose
    for (q, rad) in [(v(0.0, -2.65, -0.25), v(1.05 * mh, 1.05, 0.95 * mh)), (v(0.0, -3.7, -0.4), v(0.8 * mh, 0.95, 0.7 * mh)), (v(0.0, -4.6, -0.45), v(0.6 * mh, 0.6, 0.55 * mh))] {
        body.push(add(ee(q, rad, None), 0.45 * s));
    }
    // snarl: lip curl rolls along both sides of the upper jaw
    for sx in [-1.0, 1.0] {
        body.extend(bezier_tube(pp(v(sx * 0.98 * mh, -2.2, -0.55)), pp(v(sx * 0.9 * mh, -3.5, -0.48)), pp(v(sx * 0.5 * mh, -4.75, -0.62)), 0.22 * s, 0.17 * s, 8, 0.2 * s));
    }
    // open mouth: carve the gap below the upper jaw (the lower jaw is added after)
    let rm = rl(jaw_open * 0.5, 0.0, 0.0);
    body.push(sub(Ellipsoid(pp(v(0.0, -3.9, -1.25)), v(0.82 * mh, 2.2, 0.42) * s, rm), 0.12 * s));
    // lower jaw, hinged below the ear and rotated down by jaw_open
    let jt = |q: V3| pp(v(0.0, -1.0, -0.9) + rot(jaw_open, 0.0, 0.0) * (q - v(0.0, -1.0, -0.9)));
    let rj = rl(jaw_open, 0.0, 0.0);
    for (q, rad) in [(v(0.0, -2.3, -1.45), v(0.92 * mh, 1.2, 0.55 * mh)), (v(0.0, -3.45, -1.55), v(0.72 * mh, 1.0, 0.45 * mh)), (v(0.0, -4.35, -1.55), v(0.55 * mh, 0.55, 0.38 * mh))] {
        body.push(add(Ellipsoid(jt(q), rad * s, rj), 0.3 * s));
    }
    body.push(add(Ellipsoid(jt(v(0.0, -3.3, -1.15)), v(0.45 * mh, 1.25, 0.22) * s, rj), 0.1 * s)); // tongue
    // crisp details
    det.push(add(ee(v(0.0, -4.98, -0.16), v(0.48 * mh, 0.36, 0.34), None), 0.12 * s)); // nose leather
    for sx in [-1.0, 1.0] {
        det.push(sub(Sphere(pp(v(sx * 0.2, -5.33, -0.2)), 0.13 * s), 0.05 * s)); // nostrils
    }
    det.push(sub(Cone(pp(v(0.0, -5.36, -0.28)), pp(v(0.0, -5.05, -0.62)), 0.06 * s, 0.06 * s), 0.05 * s)); // philtrum
    for sx in [-1.0, 1.0] {
        // eye: projected onto the surface after the fur pass (see surface_details); furrowed brow
        eyes.push([pp(v(sx * 0.3 * w, -0.9, 0.3)), r * v(sx * 0.62 * w, -1.0, 0.18).unit()]);
        body.push(add(Ellipsoid(pp(v(sx * 0.72 * w, -1.75, 0.95)), v(0.6, 0.32, 0.22) * s, rl(0.0, sx * 25.0, sx * 18.0)), 0.25 * s));
        // snarl wrinkles on the muzzle side, from the nose bridge back toward the cheek (grooves)
        for k in 0..2 {
            let o = pp(v(0.0, -3.1 - 0.5 * k as f64, -0.35));
            grooves.push([o, r * v(sx * 0.75, -0.2, 1.0).unit(), r * v(sx * 1.0, 0.3, 0.15).unit()]);
        }
        // gums along the upper jaw edge, and along the lower jaw
        det.extend(bezier_tube(pp(v(sx * 0.86 * mh, -2.4, -0.92)), pp(v(sx * 0.8 * mh, -3.6, -0.92)), pp(v(sx * 0.38 * mh, -4.8, -0.92)), 0.24 * s, 0.2 * s, 7, 0.08 * s));
        det.extend(bezier_tube(jt(v(sx * 0.7 * mh, -2.5, -1.0)), jt(v(sx * 0.62 * mh, -3.6, -1.08)), jt(v(sx * 0.3 * mh, -4.55, -1.08)), 0.22 * s, 0.18 * s, 7, 0.08 * s));
        // canines (upper down, lower up), carnassial / premolar row
        det.push(add(Cone(pp(v(sx * 0.56 * mh, -4.15, -0.9)), pp(v(sx * 0.5 * mh, -4.28, -1.75)), cfg.r_feature(0.31 * s), cfg.tip(0.08 * s)), 0.05 * s));
        det.push(add(Cone(jt(v(sx * 0.44 * mh, -4.0, -1.05)), jt(v(sx * 0.42 * mh, -3.85, -0.35)), cfg.r_feature(0.3 * s), cfg.tip(0.08 * s)), 0.05 * s));
        for k in 0..3 {
            let yk = -3.55 + 0.45 * k as f64;
            det.push(add(Cone(pp(v(sx * 0.72 * mh, yk, -0.92)), pp(v(sx * 0.72 * mh, yk + 0.05, -1.3)), cfg.r_feature(0.24 * s), cfg.tip(0.1 * s)), 0.04 * s));
            det.push(add(Cone(jt(v(sx * 0.58 * mh, yk + 0.1, -1.05)), jt(v(sx * 0.58 * mh, yk + 0.1, -0.72)), cfg.r_feature(0.22 * s), cfg.tip(0.1 * s)), 0.04 * s));
        }
    }
    for k in 0..3 {
        // snarl wrinkles across the top of the muzzle (grooves)
        let o = pp(v(0.0, -2.8 - 0.45 * k as f64, -0.3));
        grooves.push([o, r * v(-0.5, 0.0, 1.0).unit(), r * v(0.5, 0.0, 1.0).unit()]);
    }
    for k in 0..6 {
        // incisors, upper and lower
        let x = (-0.45 + 0.18 * k as f64) * mh;
        det.push(add(Sphere(pp(v(x, -4.82 + 0.06 * (k as f64 - 2.5).abs(), -0.98)), cfg.r_feature(0.17 * s)), 0.04 * s));
        det.push(add(Sphere(jt(v(x * 0.85, -4.55 + 0.05 * (k as f64 - 2.5).abs(), -0.98)), cfg.r_feature(0.15 * s)), 0.04 * s));
    }
    let info = HeadInfo {
        s,
        eyes,
        grooves,
        nose: pp(v(0.0, -5.1, -0.2)),
        muzzle0: pp(v(0.0, -2.4, -0.4)),
        muzzle1: pp(v(0.0, -4.9, -0.6)),
        jaw0: jt(v(0.0, -2.3, -1.3)),
        jaw1: jt(v(0.0, -4.5, -1.3)),
        brow: pp(v(0.0, -1.6, 0.6)),
        skull: pp(v(0.0, 0.4, 0.3)),
        ..HeadInfo::default()
    };
    (body, det, info)
}

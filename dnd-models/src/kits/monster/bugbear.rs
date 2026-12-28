//! Parts of `detailed/bugbear.py` that other figures use.
use crate::Cfg;
use crate::geom::{V3, basis, v};
use crate::kits::monster::num::arange;
use crate::kits::place::frame;
use crate::sdf::{Cone, Ellipsoid, Field, Op, Prim, Sphere, add, sub};

/// Unit component of d perpendicular to axis.
fn perp(d: V3, axis: V3) -> V3 {
    let a = axis.unit();
    (d - a * d.dot(a)).unit()
}

/// Ellipsoid along segment a-b at fraction t (radii: side, `up`-ward, along the segment).
pub fn seg_ell(a: V3, b: V3, t: f64, radii: V3, off: V3, up: V3) -> impl Prim {
    Ellipsoid(a + (b - a) * t + off, radii, frame(b - a, perp(up, b - a)))
}

/// First zero crossing walking out from o (inside) along d, or None (Field.surface_point returns
/// the last one, which can be on a neighbouring limb).
pub fn first_hit(f: &Field, o: V3, d: V3, t_max: f64) -> Option<V3> {
    let d = d.unit();
    let ts = arange(0.0, t_max, f.h * 0.5).collect::<Vec<_>>();
    let vals = ts.iter().map(|&t| f.sample(o + d * t)).collect::<Vec<_>>();
    let i = (1..ts.len()).find(|&i| vals[i - 1] < 0.0 && vals[i] >= 0.0)?;
    Some(o + d * (ts[i - 1] + (ts[i] - ts[i - 1]) * vals[i - 1] / (vals[i - 1] - vals[i])))
}

/// Broad, digitigrade-ish clawed foot: raised heel, long instep to a broad ball pad, four knuckled
/// toes. Returns (body ops, detail ops).
pub fn foot_ops(cfg: &Cfg, ankle: V3, fwd: V3, s: f64, ground: f64) -> (Vec<Op>, Vec<Op>) {
    let a = ankle;
    let fw = v(fwd[0], fwd[1], 0.0).unit();
    let sd = fw.cross(v(0.0, 0.0, 1.0));
    let g = ground;
    let up = v(0.0, 0.0, 1.0);
    let mm = basis(v(0.0, 0.0, 1.0), fw);
    let at = |p: V3, z: f64| v(p[0], p[1], g + z * s);
    let ball = at(a + fw * 2.1 * s, 0.85);
    // raised heel instep broad sole ball pad
    let mut ops = vec![
        add(Ellipsoid(at(a - fw * 0.45 * s, 1.45), v(1.0, 1.0, 1.15) * s, mm), 0.5),
        add(Cone(a - up * 0.3 * s, ball, 1.15 * s, 1.0 * s), 0.5),
        add(Ellipsoid(at(a + fw * 1.6 * s, 0.75), v(1.75, 1.35, 0.8) * s, mm), 0.5),
        add(Ellipsoid(at(a + fw * 2.2 * s, 0.4), v(1.65, 0.95, 0.55) * s, mm), 0.4),
    ];
    let mut det = Vec::new();
    for (x, ln) in [(-1.25, 1.2), (-0.42, 1.5), (0.42, 1.5), (1.25, 1.2)] {
        let root = at(ball + fw * 0.55 * s + sd * x * s, 0.75);
        let kn = at(root + fw * 0.6 * ln * s + sd * x * 0.08 * s, 0.95);
        let tp = at(root + fw * ln * s + sd * x * 0.15 * s, 0.55);
        ops.push(add(Cone(root, kn, 0.6 * s, 0.53 * s), 0.2));
        ops.push(add(Sphere(kn, 0.55 * s), 0.12));
        ops.push(add(Cone(kn, tp, 0.53 * s, 0.45 * s), 0.12));
        let c0 = tp + fw * 0.15 * s + up * 0.2 * s;
        let c1 = c0 + fw * 0.55 * s + up * 0.0;
        let c2 = v((c1 + fw * 0.45 * s)[0], (c1 + fw * 0.45 * s)[1], g - 0.6); // the point buried in the ground
        det.push(add(Cone(c0, c1, cfg.r_feature(0.33 * s), cfg.r_feature(0.25 * s)), 0.05)); // hooked claws
        det.push(add(Cone(c1, c2, cfg.r_feature(0.3 * s), cfg.tip(0.2)), 0.04));
    }
    for x in [-0.84, 0.0, 0.84] {
        // clefts between the toes
        let m = at(ball + fw * 1.0 * s + sd * x * s, 1.1);
        det.push(sub(Cone(m - fw * 0.5 * s, m + fw * 1.0 * s - up * 0.25 * s, 0.13 * s, 0.13 * s), 0.06));
    }
    (ops, det)
}

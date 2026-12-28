//! Parts of the bulls (`detailed/minotaur.py`): head, horns and cloven hooves.
use crate::Cfg;
use crate::geom::{M3, UP, V3, basis, linspace, rot, v};
use crate::sdf::{Cone, Cuboid, Ellipsoid, Func, Op, Prim, Ring, Sphere, add, smax, sub};
use std::f64::consts::PI;
/// A point of the bull head in the world: the head's frame, with the muzzle short and blunt.
pub fn on_bull_head(c: V3, r: M3, s: f64, q: V3) -> V3 {
    let y = if q[1] > -1.5 { q[1] } else { -1.5 + (q[1] + 1.5) * 0.68 };
    c + r * (v(q[0], y, q[2]) * s)
}

/// Bull head facing local -Y. Returns its body and its details, without the horns.
pub fn bull_head(cfg: &Cfg, c: V3, r: M3, s: f64, jaw_open: f64) -> (Vec<Op>, Vec<Op>) {
    let p = |q: V3| on_bull_head(c, r, s, q);
    let e = |q: V3, rad: V3| Ellipsoid(p(q), rad * s, r);
    let (mut body, mut det) = (Vec::new(), Vec::new());
    body.extend([
        add(e(v(0.0, 0.2, 0.4), v(2.5, 2.6, 2.3)), 0.0),
        add(e(v(0.0, -1.2, 1.3), v(2.3, 1.6, 1.1)), 0.7),
        add(e(v(0.0, -3.0, -0.4), v(1.75, 1.9, 1.45)), 0.9),
        add(e(v(0.0, -4.6, -0.9), v(1.9, 1.3, 1.4)), 0.6),
        add(e(v(0.0, -5.6, -1.0), v(2.0, 0.6, 1.3)), 0.4),
    ]); // wide nose pad
    for sx in [-1.0, 1.0] {
        body.push(add(e(v(sx * 1.85, -1.6, 0.45), v(0.75, 0.9, 0.65)), 0.4)); // brow over the side-set eye
        body.push(add(e(v(sx * 1.9, -0.4, -0.9), v(0.95, 1.6, 1.3)), 0.6)); // cheek / masseter
        body.push(add(e(v(sx * 1.3, -5.0, -0.8), v(0.65, 0.75, 0.7)), 0.3)); // nostril wing
    }
    // lower jaw, hinged behind the cheek and dropped for the bellow
    let piv = v(0.0, -0.6, -1.2);
    let rj = rot(jaw_open, 0.0, 0.0);
    let j = |q: V3| p(piv + rj * (q - piv));
    body.push(sub(Ellipsoid(p(v(0.0, -4.3, -1.9)), v(1.25, 2.2, 0.45) * s, r * rot(jaw_open * 0.5, 0.0, 0.0)), 0.15));
    body.push(add(Ellipsoid(j(v(0.0, -2.6, -2.15)), v(1.45, 2.3, 0.75) * s, r * rj), 0.5));
    body.push(add(Ellipsoid(j(v(0.0, -4.4, -2.1)), v(1.1, 1.0, 0.6) * s, r * rj), 0.4));
    body.push(add(Ellipsoid(j(v(0.0, -4.3, -1.62)), v(1.0, 0.5, 0.32) * s, r * rj), 0.2)); // lower lip rim
    // tongue lying in the floor of the mouth, behind the lip, its tip curled up against the lower teeth
    det.push(add(Ellipsoid(j(v(0.0, -2.9, -1.72)), v(0.72, 1.25, 0.26) * s, r * rj * rot(-6.0, 0.0, 0.0)), 0.12));
    det.push(add(Ellipsoid(j(v(0.0, -3.85, -1.6)), v(0.55, 0.38, 0.22) * s, r * rj), 0.08));
    det.push(sub(Cone(j(v(0.0, -2.0, -1.47)), j(v(0.0, -3.8, -1.37)), 0.07 * s, 0.07 * s), 0.03)); // median groove of the tongue
    for sx in [-1.0, 1.0] {
        // flat grinding teeth showing in the gape
        for k in 0..3 {
            det.push(add(Ellipsoid(p(v(sx * 0.95, -4.0 - 0.55 * k as f64, -1.85)), v(0.28, 0.25, 0.22) * s, r), 0.04));
        }
    }
    // nostrils, eyes, brows
    for sx in [-1.0, 1.0] {
        det.push(sub(Ellipsoid(p(v(sx * 0.8, -6.15, -0.75)), v(0.42, 0.35, 0.3) * s, r * rot(0.0, 0.0, sx * 30.0)), 0.12));
        det.push(add(Sphere(p(v(sx * 2.15, -2.0, 0.25)), 0.5 * s), 0.08)); // eye
        det.push(add(e(v(sx * 2.1, -2.05, 0.68), v(0.62, 0.55, 0.22)), 0.12)); // heavy upper lid
        det.push(sub(Cone(p(v(sx * 0.9, -6.1, -1.4)), p(v(sx * 0.2, -6.15, -1.75)), 0.08 * s, 0.08 * s), 0.04)); // nose-pad crease
    }
    det.push(sub(Cone(p(v(0.0, -6.15, -0.6)), p(v(0.0, -6.1, -1.7)), 0.1 * s, 0.1 * s), 0.05)); // median groove of the nose
    // horizontal ears below the horn roots
    for sx in [-1.0, 1.0] {
        let (b0, tip) = (p(v(sx * 2.3, 0.3, 0.9)), p(v(sx * 4.1, 0.7, 0.4)));
        det.push(add(Cone(b0, tip, 0.85 * s, cfg.r_feature(0.3)), 0.3));
        det.push(sub(Ellipsoid((b0 + (tip - b0) * 0.55) + r * v(0.0, -0.38, 0.0) * s, v(0.85, 0.3, 0.42) * s, r), 0.1)); // ear cup, opening forward
    }
    (body, det)
}

/// Horn along a quadratic Bezier with an oval cross-section (flattened along up, the poll's normal), tapering to a point; flattening eases toward round at the tip.
pub fn oval_horn(cfg: &Cfg, h0: V3, h1: V3, h2: V3, r0: f64, up_: V3, flat0: f64, n: usize) -> Vec<Op> {
    let ts = linspace(0.0, 1.0, n).collect::<Vec<f64>>();
    let pts = ts.iter().map(|&t| h0 * (1.0 - t).powi(2) + h1 * (2.0 * (1.0 - t) * t) + h2 * (t * t)).collect::<Vec<_>>();
    let mut ops = Vec::new();
    for (i, t) in (ts[..ts.len() - 2]).iter().copied().enumerate() {
        let tg = (pts[i + 1] - pts[i]).unit();
        let seg = (pts[i + 1] - pts[i]).len();
        let r = (r0 * (1.0 - t).powf(1.15)).max(cfg.tip(0.2));
        let fl = flat0 + (1.0 - flat0) * t;
        ops.push(add(Ellipsoid(pts[i], v(r, r * fl, seg * 1.1 + 0.1), basis(tg, up_)), 0.25));
    }
    ops.push(add(
        Cone(
            pts[pts.len() - 3],
            pts[pts.len() - 1] + (pts[pts.len() - 1] - pts[pts.len() - 2]).unit() * 0.2,
            (r0 * (1.0 - ts[ts.len() - 3]).powf(1.15)).max(cfg.tip(0.2)),
            cfg.tip(0.16),
        ),
        0.1,
    ));
    ops
}

/// Shaggy fetlock over a cloven hoof standing on the ground plane g. Returns (ops, det).
pub fn cloven_hoof(cfg: &Cfg, ankle: V3, fwd: V3, g: f64, s: f64) -> (Vec<Op>, Vec<Op>) {
    let a = ankle;
    let f = v(fwd[0], fwd[1], 0.0).unit();
    let sd = f.cross(v(0.0, 0.0, 1.0));
    let b = basis(v(0.0, 0.0, 1.0), f);
    let c = v(a[0], a[1], g) + f * 0.8 * s;
    let ops = vec![
        add(Cone(a, c + v(0.0, 0.0, 2.3 * s) - f * 0.6 * s, 2.15 * s, 1.95 * s), 0.8),
        add(Ellipsoid(a - f * 1.4 * s - v(0.0, 0.0, 0.6 * s), v(1.4, 1.3, 1.6) * s, b), 0.7),
    ]; // pastern
    let mut det = Vec::new();
    for sxx in [-1.0, 1.0] {
        // two claws of the cloven hoof, flat-soled, toes rounded
        let q = c + sd * sxx * 1.05 * s;
        det.push(add(Ellipsoid(q + v(0.0, 0.0, 0.9 * s), v(1.15, 2.2, 1.35) * s, b * rot(-12.0, 0.0, 0.0)), 0.25));
        det.push(add(Ellipsoid(q + f * 0.9 * s + v(0.0, 0.0, 0.35 * s), v(0.95, 1.2, 0.6) * s, b), 0.3));
    }
    det.push(sub(Cuboid(c + f * 1.6 * s + v(0.0, 0.0, 0.9 * s), v(0.14, 1.6, 1.6) * s, 0.05, b), 0.06)); // the cleft
    det.push(add(Ring(c + v(0.0, 0.0, 2.25 * s), UP, 1.95 * s, cfg.r_feature(0.22)), 0.1)); // coronet band
    for sxx in [-1.0, 1.0] {
        // dewclaws behind
        det.push(add(Ellipsoid(a - f * 2.4 * s + sd * sxx * 0.8 * s - v(0.0, 0.0, 1.3 * s), v(0.45, 0.5, 0.55) * s, b), 0.12));
    }
    (ops, det)
}

/// One curl of hair or fleece (`lamassu.Curl`): a boss of radius r flattened along its outward direction n, with a spiral cut into
/// it. turn: +1 or -1, the way it winds.
pub fn curl(cfg: &Cfg, c: V3, n: V3, r: f64, turn: f64, phase: f64, flat: f64) -> impl Prim {
    let m = basis(n, v(0.05, 0.1, 1.0));
    let core = Ellipsoid(c, v(r, r, r * flat), m);
    let (amp, pitch) = (cfg.pick(0.17, 0.1) * (r / 0.7).min(1.0), r * 0.72);
    let (lo, hi) = core.bbox();
    let spiral = move |p: V3| {
        let V3([a, b, w]) = m.inv(p - c);
        let rho = a.hypot(b);
        let s = (2.0 * PI * rho / pitch + turn * b.atan2(a) + phase).cos();
        let cut = if w > -0.1 * r { amp * (0.5 - 0.5 * s) * (rho / (0.25 * r)).clamp(0.0, 1.0) } else { 0.0 };
        (core.at(p) + cut) * 0.8
    };
    Func(spiral, lo, hi)
}

/// Cloven hoof standing at c (sole center), toes toward the -Y of `turn` (`lamassu._hoof`).
pub fn standing_hoof(c: V3, turn: M3, r: f64, ht: f64) -> impl Prim {
    let hoof = move |p: V3| {
        let V3([x, y, z]) = turn.inv(p - c);
        let q = (z / ht).clamp(0.0, 1.0);
        let y = y - 0.55 * q;
        let k = (x / (r * (1.0 - 0.2 * q))).hypot(y / (r * (1.18 - 0.36 * q)));
        let d = smax((k - 1.0) * r * 0.85, (z - ht).max(-z - 0.3), 0.35);
        let slit = (x.abs() - (0.13 + 0.12 * (1.0 - q))).max(y + 0.1);
        smax(d + 0.03 * (2.0 * PI * z / 0.62).cos(), -slit, 0.15) * 0.85
    };
    let e = (r * 1.5 + 0.6) * if turn.0[0][0].abs() > 0.999 { 1.0 } else { 1.2 };
    Func(hoof, c - v(e, e, 0.4), c + v(e, e, ht.max(1.9)))
}

/// Raised daisy rosette of the Assyrian palaces, h high, facing n (`lamassu._rosette`).
pub fn rosette(c: V3, n: V3, r: f64, petals: f64, h: f64) -> impl Prim {
    let m = basis(n, UP);
    let daisy = move |p: V3| {
        let V3([a, b, w]) = m.inv(p - c);
        let rho = a.hypot(b);
        let p = (petals * b.atan2(a) / 2.0).cos().abs();
        let top = h * if rho < 0.27 * r { 1.15 } else { (0.35 + 0.65 * p.sqrt()) * ((rho - 0.27 * r) / 0.12).clamp(0.2, 1.0) };
        smax(rho - r * (0.88 + 0.12 * p), (w - top).max(-w - 0.5), 0.1) * 0.7
    };
    let q = v(r, r, h * 1.2 + 0.5);
    let e = V3([0, 1, 2].map(|i| (0..3).map(|j| m.0[j][i].abs() * q[j]).sum()));
    Func(daisy, c - e, c + e)
}

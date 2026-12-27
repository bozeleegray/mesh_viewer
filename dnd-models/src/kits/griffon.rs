//! Parts of the griffon (`detailed/griffon.py`): eagle head, taloned foot, feathered wing.
use crate::Cfg;
use crate::geom::{M3, V3, v};
use crate::kits::parts::Band;
use crate::sdf::{Cone, Ellipsoid, Op, Sphere, add, sub};

/// Radius of a feature built at the 25 mm scale and printed at x1.9: at least the minimum feature after scaling.
fn rs(cfg: &Cfg, r: f64) -> f64 {
    r.max(cfg.pick(0.16, 0.27))
}

/// Eagle head in its frame (local -Y forward). Returns ops.
pub fn eagle_head_ops(cfg: &Cfg, c: V3, r: M3) -> Vec<Op> {
    let p = |q: V3| c + r * q;
    let e = |q: V3, rr: V3| Ellipsoid(p(q), rr, r);
    let mut ops = vec![
        add(e(v(0.0, 0.2, 0.35), v(1.35, 1.75, 1.35)), 0.0),
        add(e(v(0.0, -0.85, 0.0), v(1.1, 1.15, 1.0)), 0.5),
        add(e(v(0.0, -1.95, 0.0), v(0.62, 1.05, 0.62)), 0.35),
        add(Cone(p(v(0.0, -2.4, 0.0)), p(v(0.0, -3.0, -0.15)), 0.5, 0.42), 0.25),
        add(Cone(p(v(0.0, -3.0, -0.15)), p(v(0.0, -3.3, -0.8)), 0.42, cfg.r_feature(0.16)), 0.15),
        add(Cone(p(v(0.0, -1.55, -0.62)), p(v(0.0, -2.45, -1.25)), 0.48, rs(cfg, 0.22)), 0.2), // lower mandible, dropped wide
        sub(Cone(p(v(0.0, -1.45, -0.42)), p(v(0.0, -2.75, -0.72)), 0.28, 0.16), 0.08),         // the gape
        add(Cone(p(v(0.0, -1.5, -0.72)), p(v(0.0, -2.15, -0.95)), rs(cfg, 0.17), rs(cfg, 0.12)), 0.05), // tongue
        add(Cone(p(v(0.0, -2.15, -0.95)), p(v(0.0, -2.4, -0.82)), rs(cfg, 0.12), rs(cfg, 0.1)), 0.03), // its curled tip
        add(e(v(0.0, -1.6, 0.42), v(0.62, 0.32, 0.3)), 0.15),
    ]; // cere
    for sx in [-1.0, 1.0] {
        ops.push(sub(Sphere(p(v(sx * 0.4, -2.05, 0.28)), cfg.r_feature(0.11)), 0.02)); // nostril
        ops.push(add(Sphere(p(v(sx * 0.78, -1.05, 0.42)), 0.3), 0.05)); // eye
        ops.push(add(e(v(sx * 0.72, -1.1, 0.8), v(0.48, 0.6, 0.2)), 0.12)); // heavy brow
        for j in 0..3 {
            // swept-back crest feathers
            let b = p(v(sx * (0.35 + 0.35 * j as f64), 1.1, 1.0 - 0.25 * j as f64));
            ops.push(add(
                Cone(
                    b,
                    p(v(sx * (0.6 + 0.5 * j as f64), 3.0 - 0.3 * j as f64, 1.5 - 0.4 * j as f64)),
                    cfg.r_feature(0.42),
                    cfg.r_feature(0.2),
                ),
                0.15,
            ));
        }
    }
    ops
}

/// Eagle foot at c: a scaly pad, three forward toes and a hind toe, each with a hooked talon.
pub fn talon_ops(cfg: &Cfg, c: V3, fwd: V3, raised: bool) -> Vec<Op> {
    let f = v(fwd[0], fwd[1], 0.0).unit();
    let sd = v(-f[1], f[0], 0.0);
    let up_ = v(0.0, 0.0, 1.0);
    let mut ops = vec![add(Sphere(c, 0.62), 0.3)];
    let toes = [(f - sd * 0.6, 1.0), (f, 1.0), (f + sd * 0.6, 1.0), (-f, 0.7)];
    for &(d, ln) in &toes {
        let d = d.unit();
        let (k1, k2, tp) = if raised {
            let k1 = c + d * 0.9 * ln + up_ * 0.15;
            let k2 = k1 + (d - up_ * 0.3).unit() * 0.8 * ln;
            (k1, k2, k2 + (d * 0.4 - up_).unit() * 1.15)
        } else {
            let k1 = c + d * 0.9 * ln - up_ * 0.2;
            let k2 = k1 + d * 0.8 * ln - up_ * 0.1;
            (k1, k2, k2 + (d * 0.6 - up_).unit() * 1.0)
        };
        ops.extend([
            add(Cone(c, k1, 0.34, 0.3), 0.15),
            add(Sphere(k1, 0.31), 0.08),
            add(Cone(k1, k2, 0.3, 0.28), 0.1),
            add(Cone(k2, tp, 0.3, rs(cfg, 0.1)), 0.05),
        ]);
    }
    ops
}

/// Feathered wing raised high round the shoulder `sh`: arm bones, coverts, secondaries and a fan of primaries.
pub fn feather_wing_ops(cfg: &Cfg, sx: f64, sh: V3) -> Vec<Op> {
    let z = |x: f64, y: f64, zz: f64| sh + v(sx * x, y, zz);
    let (el, wr, hd) = (z(2.5, 1.5, 2.2), z(4.7, 0.9, 4.6), z(6.1, 0.1, 7.0));
    let span = (hd - wr).unit();
    let nrm = span.cross(v(0.0, 1.0, -0.6)).unit() * sx;
    let mut back = nrm.cross(span).unit() * sx;
    if back[1] < 0.0 {
        back = -back;
    }
    let mut ops =
        vec![add(Cone(sh, el, 0.62, 0.48), 0.3), add(Cone(el, wr, 0.48, 0.38), 0.2), add(Cone(wr, hd, 0.38, 0.28), 0.15)];
    let hh = cfg.pick(0.17, 0.27);
    let vane = |c: V3, d: V3, half: f64, w: f64| Band::new(c, nrm, half, w, hh, Some(d));
    // a feather with its shaft standing on both faces
    let feather = |ops: &mut Vec<Op>, root: V3, d: V3, l: f64, w: f64, off: f64| {
        ops.push(add(vane(root + d * l * 0.5 + nrm * off, d, l * 0.5, w), 0.03));
        for sg in [-1.0, 1.0] {
            let (a, b) = (root + d * 0.15 + nrm * (off + sg * hh * 0.8), root + d * l * 0.9 + nrm * (off + sg * hh * 0.6));
            ops.push(add(Cone(a, b, rs(cfg, 0.11), rs(cfg, 0.08)), 0.02));
        }
    };
    for i in 0..9 {
        // primaries, each vane a step over the next
        let (t, off) = (i as f64 / 8.0, 0.09 * i as f64);
        let root = hd + (wr - hd) * t * 0.9;
        let ph = (6.0 + 74.0 * t).to_radians();
        let d = (span * ph.cos() + back * ph.sin()).unit();
        let l = (4.3 - 1.1 * t) * if i % 2 == 1 { 1.0 } else { 0.94 };
        feather(&mut ops, root, d, l, 0.48, off);
        if i < 5 {
            // the tips of the outer ones narrow to separate fingers
            ops.push(add(vane(root + d * (l + 0.5) + nrm * off, d, 0.65, 0.3), 0.03));
        }
    }
    for i in 0..7 {
        // secondaries along the forearm
        let t = i as f64 / 6.0;
        feather(&mut ops, wr + (el - wr) * t, (back - span * 0.15).unit(), 3.2 - 0.4 * t, 0.55, -0.09 * i as f64);
    }
    for (row, ln, n, w) in [(0.0, 1.7, 9, 0.5), (1.0, 1.0, 8, 0.42)] {
        // greater and lesser coverts on both faces
        for i in 0..n {
            let root = hd + (el - hd) * (i as f64 / (n as f64 - 1.0)) + back * (0.15 + 0.35 * row);
            let d = (back - span * 0.1).unit();
            for sg in [-1.0, 1.0] {
                ops.push(add(vane(root + d * ln * 0.5 + nrm * sg * (hh * (2.0 + 1.6 * row)), d, ln * 0.5, w), 0.04));
            }
        }
    }
    for i in 0..3 {
        // tertials by the body
        let d = (back + v(0.0, 0.0, -0.3)).unit();
        ops.push(add(vane(el + (sh - el) * (i as f64 / 3.0) + d * 1.2, d, 1.3, 0.55), 0.05));
    }
    for (a, b) in [(sh, el), (el, wr), (wr, hd)] {
        // marginal coverts over the arm
        let m = (a + b) / 2.0 + back * 0.45;
        ops.push(add(Band::new(m, nrm, (b - a).len() * 0.6, 0.75, hh + 0.12, Some((b - a).unit())), 0.3));
    }
    ops
}

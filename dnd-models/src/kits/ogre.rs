//! Parts of the Ogre (`ogre.py`) that other giants share: its head and its grip.
use crate::Cfg;
use crate::geom::{M3, V3, basis, frame, linspace, rot, v};
use crate::kits::bones;
use crate::kits::common::arange;
use crate::sdf::{Cone, Ellipsoid, Op, Sphere, add, sub};

/// Big, fleshy human-shaped ear set low beside the jaw hinge: a thick shell tilted back, a rolled
/// helix rim, the antihelix ridge inside it, a hollow concha, a tragus and a heavy hanging lobe, the
/// rim knotted by old cauliflower swellings. P maps head-local points; returns detail ops.
fn ear_ops(cfg: &Cfg, pp: &dyn Fn(V3) -> V3, rr: M3, s: f64, sx: f64) -> Vec<Op> {
    let rl = rot(0.0, 0.0, -sx * 28.0) * rot(-12.0, 0.0, 0.0); // ear tilt in head-local axes
    let re = rr * rl;
    let t = cfg.pick(0.42, 0.6);
    let c = v(sx * 3.25, 0.55, -0.2);
    let qq = |q: V3| pp(c + rl * q); // ear-local (x out of the head) to world
    // shell root
    let mut ops = vec![
        add(Ellipsoid(qq(v(0.0, 0.0, 0.0)), v(t, 1.05, 1.55) * s, re), 0.3),
        add(Ellipsoid(qq(v(-sx * 0.35, -0.25, -0.15)), v(0.55, 0.7, 1.0) * s, re), 0.4),
    ];
    let loc = |a: f64, r: f64, x: f64| v(sx * x, 0.95 * r * a.sin(), 1.45 * r * a.cos());
    let rim = arange(-35.0, 200.0, 18.0).map(|a| qq(loc(a.to_radians(), 1.0, 0.2))).collect::<Vec<_>>();
    for (p0, p1) in rim.windows(2).map(|w| (w[0], w[1])) {
        ops.push(add(Cone(p0, p1, cfg.r_feature(0.26 * s), cfg.r_feature(0.26 * s)), 0.1)); // helix
    }
    let anti = arange(10.0, 150.0, 28.0).map(|a| qq(loc(a.to_radians(), 0.55, 0.3))).collect::<Vec<_>>();
    for (p0, p1) in anti.windows(2).map(|w| (w[0], w[1])) {
        ops.push(add(Cone(p0, p1, cfg.r_feature(0.17 * s), cfg.r_feature(0.17 * s)), 0.08)); // antihelix
    }
    ops.push(add(Sphere(qq(v(sx * 0.1, 0.25, -1.75)), cfg.r_feature(0.55 * s)), 0.25)); // heavy lobe
    ops.push(add(Sphere(qq(v(sx * 0.3, -0.8, -0.35)), cfg.r_feature(0.28 * s)), 0.1)); // tragus
    for a in [40.0_f64, 120.0] {
        // cauliflower swellings on the rim
        ops.push(add(Sphere(qq(loc(a.to_radians(), 1.0, 0.2)), cfg.r_feature(0.36 * s)), 0.15));
    }
    if !cfg.fdm {
        ops.push(sub(Ellipsoid(qq(v(sx * 0.5, -0.15, -0.35)), v(0.25, 0.45, 0.55) * s, re), 0.1)); // concha
        ops.push(sub(Ellipsoid(qq(v(sx * 0.5, 0.35, 0.75)), v(0.2, 0.35, 0.4) * s, re), 0.08)); // fossa
    }
    ops
}

/// Ogre head. c: cranium centre; R: local-to-world rotation (local -Y forward); s: scale.
/// Returns the parts of the body and the details, which go in after the skin.
pub fn head_ops(cfg: &Cfg, c: V3, rrr: M3, s: f64) -> (Vec<Op>, Vec<Op>) {
    let cc = c;
    let pp = |q: V3| cc + rrr * (q * s);
    let ee = |q: V3, rad: V3| Ellipsoid(pp(q), rad * s, rrr);
    let (mut body, mut det) = (Vec::new(), Vec::new());
    body.push(add(ee(v(0.0, 0.6, 0.4), v(3.4, 3.5, 3.2)), 0.0)); // low, sloping cranium
    body.push(add(ee(v(0.0, -2.45, 1.15), v(2.9, 1.05, 0.95)), 0.7)); // heavy brow ridge, sloping back into the forehead
    for sx in [-1.0, 1.0] {
        body.push(add(ee(v(sx * 1.5, -2.85, 0.95), v(1.35, 0.9, 0.8)), 0.45)); // brow bosses over the eyes
        body.push(add(ee(v(sx * 2.55, -2.2, 0.65), v(0.75, 0.8, 0.7)), 0.5)); // brow ends over the outer eye corners
        body.push(add(ee(v(sx * 2.25, -2.45, -0.45), v(0.9, 0.85, 0.75)), 0.5)); // cheekbones under the eyes
        body.push(add(ee(v(sx * 2.0, -1.8, -0.8), v(1.5, 1.6, 1.4)), 0.6)); // heavy cheeks
        body.push(add(ee(v(sx * 2.3, -1.2, -2.3), v(1.3, 1.8, 1.3)), 0.6)); // jaw muscles (masseter)
    }
    body.push(add(ee(v(0.0, -2.3, -0.9), v(2.0, 1.6, 1.2)), 0.7)); // upper jaw / muzzle
    body.push(add(ee(v(0.0, -3.65, -0.15), v(1.35, 0.85, 0.85)), 0.4)); // broad flat nose
    for sx in [-1.0, 1.0] {
        body.push(add(ee(v(sx * 0.8, -3.6, -0.45), v(0.6, 0.6, 0.5)), 0.25)); // flared nostril wings
    }
    body.push(add(Cone(pp(v(0.0, -3.1, 0.85)), pp(v(0.0, -3.7, 0.15)), 0.6 * s, 0.75 * s), 0.4)); // nose bridge
    body.push(add(ee(v(0.0, -2.5, -2.45), v(3.0, 2.2, 1.5)), 0.7)); // massive lower jaw
    body.push(add(ee(v(0.0, -3.8, -2.85), v(2.0, 1.1, 1.05)), 0.6)); // jutting, squared chin
    body.push(add(ee(v(0.0, -4.2, -1.7), v(2.1, 0.6, 0.48)), 0.3)); // lower lip, in front of the upper
    // details (after the skin pass)
    for sx in [-1.0, 1.0] {
        det.push(sub(Sphere(pp(v(sx * 0.48, -4.45, -0.4)), 0.3 * s), 0.12)); // nostrils
        det.push(sub(ee(v(sx * 1.3, -3.1, 0.22), v(0.75, 0.55, 0.55)), 0.2)); // deep eye sockets under the brow
        det.push(add(Sphere(pp(v(sx * 1.3, -2.85, 0.2)), 0.4 * s), 0.05)); // small eyes, set deep
        det.push(sub(Sphere(pp(v(sx * 1.3, -3.25, 0.2)), 0.13 * s), 0.03)); // pupil
        det.push(add(ee(v(sx * 1.3, -3.02, 0.5), v(0.62, 0.3, cfg.pick(0.18, 0.3))), 0.1)); // heavy, drooping upper lids
        det.push(add(ee(v(sx * 1.3, -3.02, -0.14), v(0.58, 0.27, cfg.pick(0.15, 0.28))), 0.1)); // baggy lower lids
        det.push(add(ee(v(sx * 1.35, -2.85, -0.55), v(0.7, 0.35, 0.28)), 0.2)); // eye bags
        // nasolabial furrows
        det.push(sub(Cone(pp(v(sx * 1.3, -3.85, -0.5)), pp(v(sx * 2.2, -3.3, -1.7)), 0.12 * s, 0.12 * s), 0.06));
        // tusks: from the lower jaw, curving up and out past the upper lip
        det.extend(bones::bezier_tube(
            pp(v(sx * 1.2, -4.0, -1.8)),
            pp(v(sx * 1.65, -4.7, -1.0)),
            pp(v(sx * 1.85, -4.3, 0.45)),
            cfg.r_feature(0.6),
            cfg.tip(0.17),
            8,
            0.1,
        ));
        det.extend(ear_ops(cfg, &pp, rrr, s, sx));
        det.push(add(ee(v(sx * 2.55, -2.9, -2.6), v(1.0, 1.2, 1.15)), 0.6)); // sagging jowls beside the chin
        det.push(add(ee(v(sx * 2.35, -0.6, 1.5), v(0.9, 1.5, 1.1)), 0.6)); // temples
        for k in 0..3 {
            // crow's feet fanning from the outer eye corner
            let a = (-35.0 + 30.0 * k as f64).to_radians();
            let o = v(sx * 2.05, -2.55, 0.25);
            let d = v(sx * a.cos() * 0.75, 0.55, a.sin() * 0.75);
            det.push(sub(Cone(pp(o), pp(o + d), 0.07 * s, 0.04 * s), 0.04));
        }
        // philtrum ridges
        det.push(sub(Cone(pp(v(sx * 0.25, -4.15, -0.75)), pp(v(sx * 0.3, -4.2, -1.15)), 0.08 * s, 0.08 * s), 0.05));
        det.push(add(ee(v(sx * 1.2, -3.7, -1.25), v(0.95, 0.45, 0.32)), 0.25)); // thick upper lip over the tusk roots
    }
    for k in 0..4 {
        // stubby lower teeth between the tusks
        let x = -0.6 + 0.4 * k as f64;
        det.push(add(
            Cone(pp(v(x, -4.25, -1.7)), pp(v(x, -4.35, -1.25)), cfg.r_feature(0.24 * s), cfg.r_feature(0.18 * s)),
            0.04,
        ));
    }
    // mouth line behind the lower lip
    det.push(sub(Cone(pp(v(-1.8, -3.6, -1.3)), pp(v(1.8, -3.6, -1.3)), 0.16 * s, 0.16 * s), 0.08));
    for k in 0..3 {
        // wavy forehead furrows, arching over the brow, deepest in the middle
        let z0 = 1.95 + 0.38 * k as f64;
        let mut pts = Vec::new();
        for xx in linspace(-1.9 + 0.3 * k as f64, 1.9 - 0.3 * k as f64, 7) {
            let yy = -3.0 + 0.32 * k as f64 + 0.13 * xx * xx;
            pts.push(pp(v(xx, yy, z0 + 0.12 * (2.3 * xx + k as f64).sin() - 0.05 * xx * xx)));
        }
        for (a, b) in pts.windows(2).map(|w| (w[0], w[1])) {
            det.push(sub(Cone(a, b, 0.1 * s, 0.1 * s), 0.05));
        }
    }
    // frown lines at the glabella
    det.push(sub(Cone(pp(v(-0.25, -3.35, 1.85)), pp(v(-0.15, -3.25, 1.3)), 0.09 * s, 0.09 * s), 0.05));
    det.push(sub(Cone(pp(v(0.25, -3.35, 1.85)), pp(v(0.15, -3.25, 1.3)), 0.09 * s, 0.09 * s), 0.05));
    det.push(sub(Cone(pp(v(1.1, -2.0, 3.2)), pp(v(2.4, -0.2, 2.8)), 0.13 * s, 0.13 * s), 0.06)); // old scar across the scalp
    (body, det)
}

/// Huge hand gripping a haft of radius rh at c, back of the hand toward `out`: four fingers of three phalanges wrapped
/// round the haft, a fleshy heel and thumb pad, and the thumb over the index and middle fingers at the `thumb_end`
/// (-1 / +1 along axis). wrist: forearm end to bridge to.
pub fn grip(cfg: &Cfg, c: V3, axis: V3, out: V3, rh: f64, wrist: Option<V3>, thumb_end: f64) -> Vec<Op> {
    let (u, vv, w) = frame(axis, out);
    let mm = M3([u, vv, w]);
    // back of the hand heel of the palm
    let mut ops = vec![
        add(Ellipsoid(c + vv * (rh + 0.85) + u * 0.2, v(1.75, 1.05, 2.75), mm), 0.6),
        add(Ellipsoid(c - u * (rh + 0.55) + vv * 0.5, v(1.0, 1.4, 2.4), mm), 0.6),
    ];
    if let Some(wrist) = wrist {
        ops.push(add(Cone(wrist, c + vv * (rh + 0.6) - w * thumb_end * 0.6, 1.75, 1.55), 0.8));
    }
    for k in 0..4 {
        // k = 0 index ... 3 little finger
        let z = -thumb_end * (-1.95 + 1.3 * k as f64);
        let rr = [0.68, 0.7, 0.66, 0.58][k];
        let ln = [1.0, 1.06, 1.0, 0.86][k];
        let r0 = rh + rr * 0.95;
        let ring = |a: f64, r: f64| c + w * z + (vv * a.cos() + u * a.sin()) * r;
        let angs = [-30.0_f64, 30.0 + 40.0 * ln, 110.0 + 55.0 * ln, 160.0 + 85.0 * ln].map(f64::to_radians);
        ops.push(add(Sphere(ring(angs[0], r0 + 0.18), rr * 1.22), 0.15)); // knuckle
        for (p, q) in angs.windows(2).map(|w| (w[0], w[1])) {
            ops.push(add(Cone(ring(p, r0), ring(q, r0), rr, rr * 0.92), 0.1));
        }
        for q in angs[1..3].iter().copied() {
            ops.push(add(Sphere(ring(q, r0 + 0.06), rr * 1.06), 0.08)); // finger joints
            if !cfg.fdm {
                // knuckle-skin wrinkles over the joints
                ops.push(sub(
                    Cone(ring(q, r0 + rr * 0.95) - w * rr * 0.7, ring(q, r0 + rr * 0.95) + w * rr * 0.7, 0.07, 0.07),
                    0.03,
                ));
            }
        }
        let tip = ring(angs[3], r0 + rr * 0.55);
        if !cfg.fdm {
            ops.push(add(Ellipsoid(tip, v(0.42, 0.42, 0.2), basis((tip - c - w * z).unit(), w)), 0.05)); // thick nail
        }
    }
    let zt = thumb_end * 2.6;
    let t0 = c - u * (rh + 0.7) + vv * 0.4 + w * zt;
    let t1 = c - vv * (rh + 0.85) - u * 0.2 + w * thumb_end * 1.5;
    let t2 = c - vv * (rh + 0.55) + u * (rh * 0.7 + 0.4) + w * thumb_end * 0.9;
    // thumb pad thumb over the fingers
    ops.push(add(Ellipsoid(c - u * (rh + 0.8) + vv * 0.2 + w * thumb_end * 2.4, v(1.1, 1.2, 1.5), mm), 0.5));
    ops.push(add(Cone(t0, t1, 0.85, 0.78), 0.2));
    ops.push(add(Cone(t1, t2, 0.78, 0.68), 0.12));
    ops.push(add(Sphere(t1, 0.86), 0.1));
    if !cfg.fdm {
        ops.push(add(Ellipsoid(t2 - vv * 0.45, v(0.45, 0.2, 0.5), basis(-vv, w)), 0.05)); // thumbnail
    }
    ops
}

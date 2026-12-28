//! Ogre (#75), Large, 50 mm base: lumbering forward in mid stride, left leg leading, left fist swinging,
//! the right hand dragging a tree-trunk greatclub whose head scrapes the ground behind it.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, Pair, UP, V3, basis, frame, linspace, rot, v};
use crate::kits::common::arange;
use crate::kits::fur::Coat;
use crate::kits::fur::FurRegion;
use crate::kits::monster::bugbear::seg_ell;
use crate::kits::parts::{Panel, Slab, membrane, polyline};
use crate::kits::{biped, bones, outfit, parts};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Op, Sphere, add, bounds, ops_bounds, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

/// Unit component of d perpendicular to axis.
fn perp(d: V3, axis: V3) -> V3 {
    let a = axis.unit();
    (d - a * d.dot(a)).unit()
}

/// Big, fleshy human-shaped ear set low beside the jaw hinge: a thick shell tilted back, a rolled
/// helix rim, the antihelix ridge inside it, a hollow concha, a tragus and a heavy hanging lobe, the
/// rim knotted by old cauliflower swellings. P maps head-local points; returns detail ops.
fn ear_ops(cfg: &Cfg, pp: impl Fn(V3) -> V3, rr: M3, s: f64, sx: f64) -> Vec<Op> {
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
    let rim = arange(-35.0, 200.0, 18.0).map(f64::to_radians).map(|a| qq(loc(a, 1.0, 0.2))).collect::<Vec<_>>();
    for (p0, p1) in rim.windows(2).map(|w| (w[0], w[1])) {
        ops.push(add(Cone(p0, p1, cfg.r_feature(0.26 * s), cfg.r_feature(0.26 * s)), 0.1)); // helix
    }
    let anti = arange(10.0, 150.0, 28.0).map(f64::to_radians).map(|a| qq(loc(a, 0.55, 0.3))).collect::<Vec<_>>();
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
/// Returns (body ops, detail ops, info).
fn head_ops(cfg: &Cfg, c: V3, rrr: M3, s: f64) -> (Vec<Op>, Vec<Op>, Vec<(V3, V3)>) {
    let cc = c;
    let pp = |q: V3| cc + rrr * (q * s);
    let ee = |q: V3, rad: V3, rr: Option<M3>| Ellipsoid(pp(q), rad * s, rr.map_or(rrr, |rr| rrr * rr));
    let (mut body, mut det) = (Vec::new(), Vec::new());
    body.push(add(ee(v(0.0, 0.6, 0.4), v(3.4, 3.5, 3.2), None), 0.0)); // low, sloping cranium
    body.push(add(ee(v(0.0, -2.45, 1.15), v(2.9, 1.05, 0.95), None), 0.7)); // heavy brow ridge, sloping back into the forehead
    for sx in [-1.0, 1.0] {
        body.push(add(ee(v(sx * 1.5, -2.85, 0.95), v(1.35, 0.9, 0.8), None), 0.45)); // brow bosses over the eyes
        body.push(add(ee(v(sx * 2.55, -2.2, 0.65), v(0.75, 0.8, 0.7), None), 0.5)); // brow ends over the outer eye corners
        body.push(add(ee(v(sx * 2.25, -2.45, -0.45), v(0.9, 0.85, 0.75), None), 0.5)); // cheekbones under the eyes
        body.push(add(ee(v(sx * 2.0, -1.8, -0.8), v(1.5, 1.6, 1.4), None), 0.6)); // heavy cheeks
        body.push(add(ee(v(sx * 2.3, -1.2, -2.3), v(1.3, 1.8, 1.3), None), 0.6)); // jaw muscles (masseter)
    }
    body.push(add(ee(v(0.0, -2.3, -0.9), v(2.0, 1.6, 1.2), None), 0.7)); // upper jaw / muzzle
    body.push(add(ee(v(0.0, -3.65, -0.15), v(1.35, 0.85, 0.85), None), 0.4)); // broad flat nose
    for sx in [-1.0, 1.0] {
        body.push(add(ee(v(sx * 0.8, -3.6, -0.45), v(0.6, 0.6, 0.5), None), 0.25)); // flared nostril wings
    }
    body.push(add(Cone(pp(v(0.0, -3.1, 0.85)), pp(v(0.0, -3.7, 0.15)), 0.6 * s, 0.75 * s), 0.4)); // nose bridge
    body.push(add(ee(v(0.0, -2.5, -2.45), v(3.0, 2.2, 1.5), None), 0.7)); // massive lower jaw
    body.push(add(ee(v(0.0, -3.8, -2.85), v(2.0, 1.1, 1.05), None), 0.6)); // jutting, squared chin
    body.push(add(ee(v(0.0, -4.2, -1.7), v(2.1, 0.6, 0.48), None), 0.3)); // lower lip, in front of the upper
    // details (after the skin pass)
    for sx in [-1.0, 1.0] {
        det.push(sub(Sphere(pp(v(sx * 0.48, -4.45, -0.4)), 0.3 * s), 0.12)); // nostrils
        det.push(sub(ee(v(sx * 1.3, -3.1, 0.22), v(0.75, 0.55, 0.55), None), 0.2)); // deep eye sockets under the brow
        det.push(add(Sphere(pp(v(sx * 1.3, -2.85, 0.2)), 0.4 * s), 0.05)); // small eyes, set deep
        det.push(sub(Sphere(pp(v(sx * 1.3, -3.25, 0.2)), 0.13 * s), 0.03)); // pupil
        det.push(add(ee(v(sx * 1.3, -3.02, 0.5), v(0.62, 0.3, cfg.pick(0.18, 0.3)), None), 0.1)); // heavy, drooping upper lids
        det.push(add(ee(v(sx * 1.3, -3.02, -0.14), v(0.58, 0.27, cfg.pick(0.15, 0.28)), None), 0.1)); // baggy lower lids
        det.push(add(ee(v(sx * 1.35, -2.85, -0.55), v(0.7, 0.35, 0.28), None), 0.2)); // eye bags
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
        det.extend(ear_ops(cfg, pp, rrr, s, sx));
        det.push(add(ee(v(sx * 2.55, -2.9, -2.6), v(1.0, 1.2, 1.15), None), 0.6)); // sagging jowls beside the chin
        det.push(add(ee(v(sx * 2.35, -0.6, 1.5), v(0.9, 1.5, 1.1), None), 0.6)); // temples
        for k in 0..3 {
            // crow's feet fanning from the outer eye corner
            let a = (-35.0 + 30.0 * k as f64).to_radians();
            let o = v(sx * 2.05, -2.55, 0.25);
            let d = v(sx * a.cos() * 0.75, 0.55, a.sin() * 0.75);
            det.push(sub(Cone(pp(o), pp(o + d), 0.07 * s, 0.04 * s), 0.04));
        }
        // philtrum ridges
        det.push(sub(Cone(pp(v(sx * 0.25, -4.15, -0.75)), pp(v(sx * 0.3, -4.2, -1.15)), 0.08 * s, 0.08 * s), 0.05));
        det.push(add(ee(v(sx * 1.2, -3.7, -1.25), v(0.95, 0.45, 0.32), None), 0.25)); // thick upper lip over the tusk roots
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
    let _rng = Rng::new(7);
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
    let info = [v(0.7, -1.0, 0.15), v(-0.9, -0.8, -0.35), v(-0.4, -0.6, 0.8), v(1.0, 0.1, 0.4), v(0.5, -0.9, -0.5)]
        .into_iter()
        .map(|d| (cc, rrr * d.unit()))
        .collect::<Vec<_>>();
    (body, det, info)
}

/// Heavy arm through shoulder, elbow and wrist. Returns (ops, elbow crease info).
fn arm_ops([ss, ee, ww]: [V3; 3], sx: f64) -> (Vec<Op>, (V3, V3, V3)) {
    let (ua, fa) = (ee - ss, ww - ee);
    let (fr_u, out_u) = (perp(v(0.0, -1.0, 0.0), ua), perp(v(sx, 0.0, 0.0), ua));
    let (fr_f, out_f) = (perp(v(0.0, -1.0, 0.0), fa), perp(v(sx, 0.0, 0.0), fa));
    // elbow no wider than the arm round it (read as a sausage link) deltoid cap deltoid insertion biceps triceps olecranon brachioradialis ridge tendons narrowing to the wrist forearm extensors flexors thick, flattened wrist
    let ops = vec![
        add(Cone(ss, ee, 2.9, 2.0), 1.0),
        add(Sphere(ee, 1.85), 0.6),
        add(Cone(ee, ww, 2.1, 1.45), 0.8),
        add(seg_ell(ss, ee, 0.12, v(3.6, 3.7, 3.6), out_u * 0.9 + v(0.0, 0.0, 0.6), v(0.0, -1.0, 0.0)), 1.2),
        add(seg_ell(ss, ee, 0.36, v(2.4, 2.5, 2.7), out_u * 1.4, v(0.0, -1.0, 0.0)), 0.9),
        add(seg_ell(ss, ee, 0.58, v(2.2, 2.2, 3.0), fr_u * 1.05, v(0.0, -1.0, 0.0)), 0.8),
        add(seg_ell(ss, ee, 0.45, v(2.3, 2.3, 3.6), -fr_u * 1.0, v(0.0, -1.0, 0.0)), 0.8),
        add(Sphere(ee - fr_u * 1.45, 0.95), 0.4),
        add(seg_ell(ee, ww, 0.12, v(1.5, 1.4, 2.6), out_f * 1.1 + fr_f * 0.6 + ua.unit() * 0.6, v(0.0, -1.0, 0.0)), 0.7),
        add(seg_ell(ee, ww, 0.7, v(1.5, 1.2, 2.2), fr_f * 0.15, v(0.0, -1.0, 0.0)), 0.6),
        add(seg_ell(ee, ww, 0.25, v(2.5, 2.3, 3.0), out_f * 0.5 - fr_f * 0.2, v(0.0, -1.0, 0.0)), 0.8),
        add(seg_ell(ee, ww, 0.3, v(2.0, 2.0, 2.6), fr_f * 0.6 - out_f * 0.4, v(0.0, -1.0, 0.0)), 0.7),
        add(seg_ell(ee, ww, 0.95, v(1.65, 1.2, 1.2), v(0.0, 0.0, 0.0), v(0.0, -1.0, 0.0)), 0.5),
    ];
    (ops, (ee, fr_u, ua))
}

/// Massive leg through hip, knee and ankle.
fn leg_ops2([hp, kk, aa]: [V3; 3], sx: f64) -> Vec<Op> {
    let (th, sh) = (kk - hp, aa - kk);
    let (fr_t, fr_s) = (perp(v(0.0, -1.0, 0.0), th), perp(v(0.0, -1.0, 0.0), sh));
    let out_t = perp(v(sx, 0.0, 0.0), th);
    // thigh mass quadriceps vastus medialis kneecap hamstrings outer thigh (vastus lateralis) calf, outer head calf, inner head (lower, fuller) Achilles tendon tibial crest down the shin shin thick ankle inner ankle bone outer ankle bone, lower
    vec![
        add(Cone(hp, kk, 4.4, 2.9), 1.0),
        add(Sphere(kk, 2.95), 0.6),
        add(Cone(kk, aa, 2.8, 2.25), 0.8),
        add(seg_ell(hp, kk, 0.38, v(4.4, 4.6, 5.4), out_t * 0.3, v(0.0, -1.0, 0.0)), 1.2),
        add(seg_ell(hp, kk, 0.62, v(3.2, 2.6, 3.8), fr_t * 1.6, v(0.0, -1.0, 0.0)), 0.9),
        add(seg_ell(hp, kk, 0.72, v(2.0, 2.2, 3.0), fr_t * 0.6 - out_t * 1.9, v(0.0, -1.0, 0.0)), 0.8),
        add(Ellipsoid(kk + fr_s * 2.1 - sh * 0.04, v(1.35, 1.0, 1.4), basis(fr_s, v(0.0, 0.0, 1.0))), 0.7),
        add(seg_ell(hp, kk, 0.55, v(3.4, 2.8, 4.6), -fr_t * 1.5, v(0.0, -1.0, 0.0)), 0.9),
        add(seg_ell(hp, kk, 0.45, v(2.2, 3.0, 4.2), out_t * 2.0, v(0.0, -1.0, 0.0)), 0.8),
        add(seg_ell(kk, aa, 0.3, v(1.7, 2.1, 3.2), -fr_s * 1.4 + out_t * 0.9, v(0.0, -1.0, 0.0)), 0.7),
        add(seg_ell(kk, aa, 0.34, v(1.9, 2.3, 3.4), -fr_s * 1.5 - out_t * 0.9, v(0.0, -1.0, 0.0)), 0.7),
        add(Cone(kk - fr_s * 1.4 + sh * 0.55, aa - fr_s * 1.35, 1.2, 0.95), 0.9),
        add(seg_ell(kk, aa, 0.45, v(1.2, 1.3, 3.4), fr_s * 1.45, v(0.0, -1.0, 0.0)), 0.5),
        add(seg_ell(kk, aa, 0.5, v(1.9, 1.6, 3.0), fr_s * 0.7 - out_t * 0.3, v(0.0, -1.0, 0.0)), 0.7),
        add(Sphere(aa, 2.35), 0.8),
        add(Sphere(aa - out_t * 1.75 + v(0.0, 0.0, 0.3), 0.85), 0.4),
        add(Sphere(aa + out_t * 1.8 - v(0.0, 0.0, 0.2), 0.8), 0.4),
    ]
}

/// Clenched fist: knuckles toward fwd, back of the hand toward up.
fn fist_ops(c: V3, fwd: V3, up: V3, s: f64) -> Vec<Op> {
    let mm = basis(fwd, up); // columns: side, up, fwd
    let pp = |q: V3| c + mm * q * s;
    let mut ops = vec![add(Ellipsoid(pp(v(0.0, 0.0, 0.0)), v(1.95, 1.6, 2.0) * s, mm), 0.4)];
    for k in 0..4 {
        let x = -1.3 + 0.86 * k as f64;
        ops.push(add(Sphere(pp(v(x, 0.75, 1.6)), 0.66 * s), 0.15)); // big knuckles
        ops.push(add(Cone(pp(v(x, 0.5, 1.95)), pp(v(x, -0.85, 1.85)), 0.6 * s, 0.6 * s), 0.15)); // curled fingers
        ops.push(add(Cone(pp(v(x, -0.85, 1.85)), pp(v(x, -1.25, 0.6)), 0.55 * s, 0.55 * s), 0.15));
        ops.push(add(Sphere(pp(v(x, -0.15, 2.32)), 0.42 * s), 0.12)); // middle finger joints
    }
    ops.push(add(Cone(pp(v(-1.95, -0.2, -0.5)), pp(v(-1.0, -1.4, 1.3)), 0.66 * s, 0.66 * s), 0.25)); // thumb across the fingers
    ops.push(add(Ellipsoid(pp(v(-1.4, -0.4, -0.5)), v(0.9, 1.0, 1.3) * s, mm), 0.4)); // thumb pad
    ops
}

/// Huge hand gripping a haft of radius rh at c, back of the hand toward out: four fingers of three
/// phalanges each wrapped round the haft (knuckles, finger joints, nails; the outer fingers shorter
/// and the little finger thinner), a fleshy palm heel and thumb pad, and the thumb wrapped over the
/// index and middle fingers at the thumb_end (-1 / +1 along axis). wrist: forearm end to bridge to.
fn grip_ops(cfg: &Cfg, c: V3, axis: V3, out: V3, rh: f64, wrist: V3, thumb_end: f64) -> Vec<Op> {
    let (u, vv, w) = frame(axis, out);
    let mm = M3([u, vv, w]);
    // back of the hand heel of the palm
    let mut ops = vec![
        add(Ellipsoid(c + vv * (rh + 0.85) + u * 0.2, v(1.75, 1.05, 2.75), mm), 0.6),
        add(Ellipsoid(c - u * (rh + 0.55) + vv * 0.5, v(1.0, 1.4, 2.4), mm), 0.6),
    ];
    ops.push(add(Cone(wrist, c + vv * (rh + 0.6) - w * thumb_end * 0.6, 1.75, 1.55), 0.8));
    for k in 0..4 {
        // k = 0 index ... 3 little finger
        let z = -thumb_end * (-1.95 + 1.3 * k as f64);
        let rr = [0.68, 0.7, 0.66, 0.58][k];
        let ln = [1.0, 1.06, 1.0, 0.86][k];
        let r0 = rh + rr * 0.95;
        let ring = |a: f64, r: f64| c + w * z + (vv * a.cos() + u * a.sin()) * r;
        let angs = [-30.0_f64, 30.0 + 40.0 * ln, 110.0 + 55.0 * ln, 160.0 + 85.0 * ln]
            .into_iter()
            .map(|q| q.to_radians())
            .collect::<Vec<_>>();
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

/// Broad flat bare foot: sole on the ground below the ankle, five toes with toenails.
/// side: +1 left foot, -1 right foot (puts the big toe on the inner side).
fn foot_ops(cfg: &Cfg, ankle: V3, fwd: V3, side: f64, s: f64) -> (Vec<Op>, Vec<Op>) {
    let a = ankle;
    let f = v(fwd[0], fwd[1], 0.0).unit();
    let sd = f.cross(v(0.0, 0.0, 1.0)) * side; // toward the inner side
    let g = a[2] - 3.0 * s;
    let c = a + f * 1.5 * s;
    let bb = basis(v(0.0, 0.0, 1.0), f);
    let flat = |p: V3, rad: V3| Ellipsoid(v(p[0], p[1], g + rad[2] * 0.75), rad * s, bb);
    // broad sole heel instep
    let mut ops = vec![
        add(flat(c, v(2.9, 3.6, 1.3)), 0.8),
        add(flat(a - f * 0.6 * s, v(2.1, 1.9, 1.55)), 0.8),
        add(Ellipsoid(a + f * 1.1 * s - v(0.0, 0.0, 1.2 * s), v(2.0, 2.4, 1.4) * s, bb), 0.9),
    ];
    let mut det = Vec::new();
    let mut tips = Vec::new();
    for (x, r, ln) in [(1.75, 0.92, 1.5), (0.75, 0.72, 1.55), (-0.1, 0.68, 1.4), (-0.9, 0.64, 1.2), (-1.7, 0.6, 1.0)] {
        let mut root = c + f * 2.4 * s + sd * x * s;
        let mut tip = root + f * ln * s + sd * x * 0.12 * s;
        (root[2], tip[2]) = (g + r * s * 1.1, g + r * s * 0.95);
        ops.push(add(Cone(root, tip, r * s * 1.05, r * s), 0.25));
        tips.push((tip, r));
        // toenail
        det.push(add(
            Ellipsoid(
                tip - f * r * 0.15 * s + v(0.0, 0.0, r * 0.6 * s),
                v(r * 0.62, r * 0.55, cfg.pick(0.22, 0.35)) * s,
                basis(v(0.0, 0.0, 1.0), f),
            ),
            0.06,
        ));
    }
    for ((t0, _), (t1, _)) in tips.windows(2).map(|w| (w[0], w[1])) {
        // clefts between the toes
        let m = (t0 + t1) / 2.0 + f * 0.4 * s;
        det.push(sub(Cone(m - f * 1.2 * s + v(0.0, 0.0, 0.3), m + f * 1.0 * s + v(0.0, 0.0, 0.3), 0.17 * s, 0.17 * s), 0.08));
    }
    (ops, det)
}

/// Where the greatclub is (grip; frame with the haft along the third column), and the places along and round it (degrees) of
/// its knot holes and nails.
struct Club {
    g: V3,
    m: M3,
    knots: [(f64, f64); 3],
    nails: Vec<(f64, f64)>,
}

/// Tree-trunk greatclub from just above the grip to its head. Returns (ops, info).
fn club_ops(grip: V3, head_end: V3, seed: u64) -> (Vec<Op>, Club) {
    let (g, e) = (grip, head_end);
    let ax = (e - g).unit();
    let (u, vv, _) = frame(ax, UP);
    let ll = (e - g).len();
    let bark = FurRegion::new(&[], ax, 0.42, 5.0, 0.2, seed);
    let bark = std::sync::Arc::new(bark);
    let disp = move |p: V3| bark.value(p);
    let n2 = Noise3::new(2.5, seed + 3);
    let pp = |t: f64, du: f64, dv: f64| g + ax * t + u * du + vv * dv;
    let stations = [
        [-2.6, 1.45, 0.0, 0.0],
        [2.5, 1.6, 0.1, 0.0],
        [ll * 0.42, 2.0, -0.35, 0.2],
        [ll * 0.7, 2.55, 0.25, -0.2],
        [ll - 3.0, 3.25, 0.0, 0.1],
        [ll - 0.8, 2.9, 0.0, 0.0],
    ];
    let mut ops = Vec::new();
    for ([t0, r0, a0, b0], [t1, r1, a1, b1]) in stations.windows(2).map(|w| (w[0], w[1])) {
        ops.push(add(Displace(Cone(pp(t0, a0, b0), pp(t1, a1, b1), r0, r1), disp.clone(), 0.3), 0.8));
    }
    ops.push(add(
        Displace(
            Ellipsoid(pp(ll - 2.6, 0.0, 0.0), v(3.5, 3.4, 3.0), M3([u, vv, ax])),
            move |p: V3| disp(p) + 0.3 * n2.at(p),
            0.6,
        ),
        1.0,
    ));
    // lopped branch stubs
    for (t, ang, ln, r) in
        [(ll * 0.5_f64, 40.0_f64, 2.2_f64, 0.85_f64), (ll * 0.78, 200.0, 1.8, 0.95), (ll * 0.25, 290.0, 1.4, 0.7)]
    {
        let d = u * ang.to_radians().cos() + vv * ang.to_radians().sin();
        let base = pp(t, 0.0, 0.0);
        ops.push(add(Cone(base, base + d * (2.0 + ln) + ax * 0.9, r * 1.3, r), 0.5));
        ops.push(sub(Sphere(base + d * (2.0 + ln + 0.75) + ax * 0.9, 0.75 * r), 0.1)); // saw-cut face, slightly dished
    }
    let knots = [(ll * 0.35, 120.0), (ll * 0.6, 330.0), (ll * 0.15, 60.0)];
    let nails = (0..10).map(|k| (ll - 4.6 + 1.6 * (k % 4) as f64, 37.0 + 360.0 * k as f64 / 9.3)).collect();
    let info = Club { g, m: M3([u, vv, ax]), knots, nails };
    (ops, info)
}

fn club_details(cfg: &Cfg, f: &mut Field, info: Club) {
    let (g, M3([u, vv, ax])) = (info.g, info.m);
    for (t, ang) in info.knots {
        let d = u * ang.to_radians().cos() + vv * ang.to_radians().sin();
        let Some(p) = f.surface_point(g + ax * t, d, 6.0) else { continue };
        f.add(Ellipsoid(p, v(0.9, 0.9, 1.3), basis(d, ax)), 0.4); // knot swelling
        f.sub(Ellipsoid(p + d * 0.75, v(0.42, 0.42, 0.65), basis(d, ax)), 0.12); // knot hole
    }
    for (t, ang) in info.nails {
        let d = u * ang.to_radians().cos() + vv * ang.to_radians().sin();
        let Some(p) = f.surface_point(g + ax * t, d, 8.0) else { continue };
        let n = (d + ax * 0.15).unit();
        f.add(Cone(p - n * 0.4, p + n * 1.7, cfg.r_feature(0.34), cfg.tip(0.12)), 0.05); // iron spike
        f.add(Ellipsoid(p, v(0.55, 0.55, 0.15), basis(n, ax)), 0.05); // clenched burr where it exits
    }
}

/// Skin crease traced over the surface: rays from o along dirs; optional rolled fold
/// (offset vector) bulging beside the crease.
fn crease(f: &mut Field, o: V3, dirs: &[V3], r: f64, depth: f64, roll: Option<V3>, t_max: f64) {
    let mut pts = Vec::new();
    for d in dirs.iter().copied() {
        let d = d.unit();
        if let Some(p) = f.surface_point(o, d, t_max) {
            pts.push((p, d));
        }
    }
    for ((a, da), (b, db)) in pts.windows(2).map(|w| (w[0], w[1])) {
        if (b - a).len() > 3.0 {
            continue;
        }
        if let Some(roll) = roll {
            f.add(Cone(a + roll - da * 0.25, b + roll - db * 0.25, 0.55, 0.55), 0.35);
        }
        f.sub(Cone(a + da * depth, b + db * depth, r, r), r * 0.6);
    }
}

/// Ray directions on a horizontal-ish arc (azimuth from -Y, degrees).
fn fan(center_az: f64, span: f64, el: f64, n: usize, up_tilt: f64) -> Vec<V3> {
    let mut out = Vec::new();
    for a in linspace(center_az - span / 2.0, center_az + span / 2.0, n).map(f64::to_radians).collect::<Vec<_>>() {
        let e = el.to_radians();
        out.push(v(a.sin() * e.cos(), -a.cos() * e.cos(), e.sin() + up_tilt));
    }
    out
}

/// Coarse body hair: a short groove at each surface point hit from o along dirs, lying along flow
/// (projected onto the surface) with a little random scatter in angle and length.
fn hair_patch(cfg: &Cfg, f: &mut Field, o: V3, dirs: Vec<V3>, flow: V3, rng: &mut Rng, ln: f64, r: f64, depth: f64) {
    if cfg.fdm {
        return;
    }
    for d in dirs {
        let Some(p) = f.surface_point(o, d, 12.0) else { continue };
        let n = f.normal(p);
        let fl = perp(flow + rng.normal3(0.0, 0.35), n);
        let ll = ln * rng.uniform(0.6, 1.3);
        let a = p + n * depth - fl * ll * 0.5;
        let b = p + n * depth + fl * ll * 0.5;
        f.sub(Cone(a, b, r, r * 0.5), 0.03);
    }
}

/// n random unit directions within half_deg of axis.
fn cone_dirs(axis: V3, half_deg: f64, n: usize, rng: &mut Rng) -> Vec<V3> {
    let axis = axis.unit();
    let (u, vv, w) = frame(axis, UP);
    let mut out = Vec::new();
    for _ in 0..n {
        let th = half_deg.to_radians() * rng.unit().sqrt();
        let ph = rng.uniform(0.0, 2.0 * PI);
        out.push((w * th.cos() + (u * ph.cos() + vv * ph.sin()) * th.sin()).unit());
    }
    out
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 75;
    let diam = 50.0;
    let (_, hh, _) = base_dims(diam);
    let h = cfg.vox(0.15);
    let (mut ops, mut det) = (Vec::new(), Vec::new());
    let z_at = |z: f64| hh + z;
    // torso: overhanging belly, sagging chest, hunched back, trapezius sloping into the neck
    // belly sagging lower belly chest back hump trapezius thick neck neck rolls at the nape pelvis
    ops.push(add(Ellipsoid(v(0.0, -3.0, z_at(25.5)), v(8.6, 8.2, 8.8), M3::ID), 0.0));
    ops.push(add(Ellipsoid(v(0.0, -4.4, z_at(22.0)), v(7.6, 6.6, 5.2), M3::ID), 2.0));
    ops.push(add(Ellipsoid(v(0.0, 0.2, z_at(33.5)), v(9.6, 6.4, 6.0), M3::ID), 2.5));
    ops.push(add(Ellipsoid(v(0.0, 3.0, z_at(38.0)), v(7.5, 4.5, 4.5), M3::ID), 2.5));
    ops.push(add(Ellipsoid(v(0.0, 1.6, z_at(41.0)), v(7.0, 4.3, 3.6), M3::ID), 2.0));
    ops.push(add(Ellipsoid(v(0.0, -1.2, z_at(42.8)), v(4.9, 4.4, 3.4), M3::ID), 1.5));
    ops.push(add(Ellipsoid(v(0.0, 1.9, z_at(42.9)), v(3.9, 1.7, 1.0), M3::ID), 1.0));
    ops.push(add(Ellipsoid(v(0.0, 1.2, z_at(44.2)), v(3.0, 1.5, 0.8), M3::ID), 0.9));
    ops.push(add(Ellipsoid(v(0.0, 1.0, z_at(20.5)), v(7.5, 5.5, 4.5), M3::ID), 2.5));
    for sx in [-1.0, 1.0] {
        // sagging pectorals shoulders trapezius slope love handles lats buttocks
        ops.push(add(Ellipsoid(v(sx * 3.6, -4.6, z_at(32.0)), v(3.7, 2.1, 2.6), M3::ID), 1.5));
        ops.push(add(Sphere(v(sx * 9.6, 0.6, z_at(37.8)), 3.9), 2.0));
        ops.push(add(Cone(v(sx * 2.4, 0.4, z_at(43.6)), v(sx * 8.4, 0.9, z_at(39.8)), 2.6, 2.3), 2.0));
        ops.push(add(Ellipsoid(v(sx * 6.6, 0.4, z_at(22.5)), v(3.0, 4.2, 3.6), M3::ID), 2.0));
        ops.push(add(Ellipsoid(v(sx * 7.4, 2.2, z_at(32.0)), v(2.2, 3.0, 4.8), M3::ID), 2.5));
        ops.push(add(Ellipsoid(v(sx * 3.4, 3.8, z_at(19.5)), v(3.6, 3.0, 3.6), M3::ID), 1.5));
    }
    for sx in [-1.0, 1.0] {
        // neck and shoulder girdle
        // sternocleidomastoid cords collarbones shoulder blades spinal erectors of the lower back serratus / ribcage at the flank
        ops.push(add(Cone(v(sx * 3.2, -1.6, z_at(45.4)), v(sx * 1.0, -4.9, z_at(39.6)), 1.05, 0.85), 0.9));
        ops.push(add(Cone(v(sx * 1.4, -3.6, z_at(38.6)), v(sx * 7.4, -1.6, z_at(39.6)), 0.6, 0.5), 1.4));
        ops.push(add(Ellipsoid(v(sx * 4.4, 4.9, z_at(35.0)), v(3.2, 1.5, 4.2), rot(0.0, 0.0, sx * 10.0)), 1.5));
        ops.push(add(Ellipsoid(v(sx * 2.0, 4.6, z_at(26.0)), v(1.6, 1.6, 6.0), M3::ID), 1.6));
        ops.push(add(Ellipsoid(v(sx * 7.6, -2.8, z_at(28.8)), v(1.8, 2.6, 3.4), M3::ID), 1.6));
    }
    let head_c = v(0.0, -3.7, z_at(46.6)); // raised and forward a little off the chest (second realism pass)
    let head_r = rot(4.0, 0.0, 0.0) * rot(0.0, 0.0, -6.0);
    let (hb, hd, hinfo) = head_ops(cfg, head_c, head_r, 1.22);
    ops.extend(hb);
    det.extend(hd);
    // legs (stride: left forward, right back) and feet
    let legs = Pair([
        [v(-5.0, 0.8, z_at(20.0)), v(-5.6, 2.8, z_at(11.2)), v(-5.6, 5.4, z_at(3.1))],
        [v(5.0, 0.5, z_at(20.0)), v(5.8, -3.5, z_at(11.5)), v(5.6, -4.3, z_at(3.1))],
    ]);
    for sx in [1.0, -1.0] {
        let jt = legs[sx];
        ops.extend(leg_ops2(jt, sx));
        let (fo, fd) = foot_ops(cfg, jt[2], v(0.1 * sx, -1.0, 0.0), sx, 1.1);
        ops.extend(fo);
        det.extend(fd);
    }
    // arms: right hanging, dragging the club; left swinging forward with a clenched fist
    let arms = Pair([
        [v(-9.6, 0.6, z_at(37.8)), v(-12.6, 1.4, z_at(27.0)), v(-12.6, -0.2, z_at(18.2))],
        [v(9.6, 0.6, z_at(37.8)), v(12.2, -3.0, z_at(29.0)), v(11.6, -7.2, z_at(22.8))],
    ]);
    let mut elbows = Vec::new();
    for sx in [-1.0, 1.0] {
        let jt = arms[sx];
        let (ao, el) = arm_ops(jt, sx);
        ops.extend(ao);
        elbows.push(el);
    }
    ops.extend(fist_ops(v(11.4, -8.6, z_at(20.9)), v(0.0, -0.75, -0.65), v(0.6, -0.5, 0.6), 1.2));
    let fist_r = v(-12.7, -0.9, z_at(16.0));
    let club_end = v(-12.2, 16.6, z_at(2.3)); // the head drags on the ground
    let (c_ops, cinfo) = club_ops(fist_r, club_end, seed);
    let grip = grip_ops(cfg, fist_r, club_end - fist_r, v(-1.0, -0.2, 0.3), 1.55, arms[-1.0][2], -1.0);
    // field
    let (lo, hi) = {
        let (lo, hi) = bounds([ops_bounds(&ops), ops_bounds(&c_ops), ops_bounds(&grip)]);
        (lo - V3::splat(2.0), hi + V3::splat(2.0))
    };
    let mut f = Field::new(lo, hi, h);
    f.apply_ops(&ops); // windows sized to the largest later blend radius (#99)
    // hide: subtle large-scale variation and faint fine texture in a band around the skin
    let (n_a, n_b) = (Noise3::new(5.0, seed), Noise3::new(1.2, seed + 1));
    f.ripple(0.8, |p: V3| 0.2 * n_a.at(p) + 0.025 * n_b.at(p));
    f.apply_each(&det);
    // skin folds: under the belly, under the pectorals, neck rolls, elbow creases
    // belly underside
    crease(&mut f, v(0.0, -3.0, z_at(25.5)), &fan(0.0, 200.0, -42.0, 21, 0.0), 0.3, 0.15, Some(v(0.0, 0.0, 0.55)), 15.0);
    for sx in [-1.0, 1.0] {
        // under the pectorals
        crease(&mut f, v(sx * 3.6, -2.0, z_at(31.0)), &fan(sx * 10.0, 70.0, -48.0, 8, 0.0), 0.22, 0.1, None, 15.0);
    }
    for (z, span) in [(z_at(43.6), 80.0), (z_at(44.8), 60.0)] {
        // creases between the neck rolls
        crease(&mut f, v(0.0, -1.2, z), &fan(180.0, span, 0.0, 15, 0.0), 0.22, 0.06, None, 8.0);
    }
    crease(&mut f, v(0.0, -1.6, z_at(41.6)), &fan(0.0, 90.0, -10.0, 9, 0.0), 0.2, 0.1, None, 15.0); // under the double chin
    for (ee, fr_u, ua) in elbows.iter().copied() {
        for off in [-0.35, 0.35] {
            let o = ee + ua.unit() * off;
            let side = fr_u.cross(ua).unit();
            let dirs = linspace(-0.9, 0.9, 6).map(|t| (fr_u + side * t).unit()).collect::<Vec<_>>();
            crease(&mut f, o, &dirs, 0.17, 0.08, None, 15.0);
        }
    }
    let mut rng_h = Rng::new(seed + 9);
    for sx in [-1.0, 1.0] {
        if let Some(nip) = f.surface_point(v(sx * 3.8, -2.0, z_at(31.0)), v(sx * 0.15, -1.0, -0.25), 40.0) {
            let nnn = f.normal(nip);
            f.add(Ellipsoid(nip - nnn * 0.25, v(0.8, 0.8, 0.32), basis(nnn, v(0.0, 0.0, 1.0))), 0.3); // areola
            f.add(Sphere(nip, 0.28), 0.1); // nipple
        }
        // fat folds at the flanks above the belt, over the love handles
        crease(&mut f, v(sx * 4.0, 0.6, z_at(23.6)), &fan(sx * 100.0, 45.0, -8.0, 7, 0.0), 0.3, 0.14, None, 15.0);
    }
    // spine furrow down the back between the erectors
    let rays = linspace(23.0, 38.5, 6).map(|z| (v(0.0, 0.0, z_at(z)), v(0.0, 1.0, 0.05))).collect::<Vec<_>>();
    let pts = biped::rays_points(&f, &rays, 0.0, 12.0).into_iter().map(|(p, nn)| p + nn * 0.5).collect::<Vec<_>>();
    if pts.len() > 2 {
        biped::tube_even(&mut f, &pts, 0.7, 0.9, true);
    }
    // veins over the biceps and down the forearms; healed scars on the chest and the left upper arm
    for (i, sx) in [-1.0, 1.0].into_iter().enumerate() {
        let [ss, eee, ww] = arms[sx];
        outfit::vein(
            cfg,
            &mut f,
            eee + (ww - eee) * 0.05,
            ww - eee,
            (ww - eee).len() * 0.85,
            [(if sx < 0.0 { -110.0 } else { 110.0_f64 }).to_radians(), 0.35],
            seed + i as u64,
            0.2,
        );
        outfit::vein(
            cfg,
            &mut f,
            ss + (eee - ss) * 0.35,
            eee - ss,
            (eee - ss).len() * 0.55,
            [(-90.0_f64).to_radians(), 0.3],
            seed + 11 + i as u64,
            0.2,
        );
    }
    outfit::scar(
        cfg,
        &mut f,
        &(0..7)
            .map(|k| (v(0.0, -1.0, z_at(36.4 - 0.9 * k as f64)), v(-0.7 + 0.25 * k as f64, -1.0, 0.0).unit()))
            .collect::<Vec<_>>(),
        0.13,
        true,
    );
    let (a_s, a_e) = (arms[1.0][0], arms[1.0][1]);
    outfit::scar(
        cfg,
        &mut f,
        &(0..5)
            .map(|k| (a_s + (a_e - a_s) * (0.25 + 0.08 * k as f64), v(1.0, -0.4 + 0.3 * k as f64, 0.4).unit()))
            .collect::<Vec<_>>(),
        0.13,
        true,
    );
    // coarse hair: on the breastbone and down the belly line, the forearms and the shins
    hair_patch(
        cfg,
        &mut f,
        v(0.0, -1.0, z_at(34.5)),
        cone_dirs(v(0.0, -1.0, 0.05), 26.0, 70, &mut rng_h),
        v(0.0, 0.0, -1.0),
        &mut rng_h,
        1.0,
        0.075,
        0.05,
    );
    hair_patch(
        cfg,
        &mut f,
        v(0.0, -2.0, z_at(24.5)),
        cone_dirs(v(0.0, -1.0, -0.15), 10.0, 18, &mut rng_h),
        v(0.0, 0.0, -1.0),
        &mut rng_h,
        0.8,
        0.075,
        0.05,
    );
    for sx in [-1.0, 1.0] {
        let jt = arms[sx];
        let (eee, ww) = (jt[1], jt[2]);
        for t in linspace(0.15, 0.85, 6) {
            let o = eee + (ww - eee) * t;
            hair_patch(
                cfg,
                &mut f,
                o,
                cone_dirs(perp(v(sx, -0.3, 0.2), ww - eee), 55.0, 7, &mut rng_h),
                ww - eee,
                &mut rng_h,
                0.8,
                0.075,
                0.05,
            );
        }
    }
    for sx in [1.0, -1.0] {
        let jt = legs[sx];
        let (kk, aa) = (jt[1], jt[2]);
        for t in linspace(0.15, 0.8, 5) {
            hair_patch(
                cfg,
                &mut f,
                kk + (aa - kk) * t,
                cone_dirs(perp(v(sx * 0.6, -1.0, 0.0), aa - kk), 70.0, 7, &mut rng_h),
                aa - kk,
                &mut rng_h,
                0.85,
                0.075,
                0.05,
            );
        }
        // creases behind the knee
        crease(&mut f, kk + v(0.0, 0.5, 0.4), &fan(180.0, 70.0, 0.0, 6, 0.0), 0.2, 0.08, None, 15.0);
    }
    // navel
    if let Some(nav) = f.surface_point(v(0.0, -3.0, z_at(24.0)), v(0.0, -1.0, 0.05), 40.0) {
        f.sub(Ellipsoid(nav + v(0.0, -0.2, 0.0), v(0.55, 0.5, 0.8), M3::ID), 0.2);
    }
    // a few warts on the face and shoulders only
    let mut rng = Rng::new(seed);
    let mut wart_rays = hinfo;
    for sx in [-1.0, 1.0] {
        for d in [v(sx * 0.6, -0.2, 0.8), v(sx * 0.9, 0.3, 0.35), v(sx * 0.4, 0.6, 0.7)] {
            wart_rays.push((v(sx * 9.6, 0.6, z_at(37.8)), d.unit()));
        }
    }
    for (o, d) in wart_rays.iter().copied() {
        if let Some(p) = f.surface_point(o, d, 15.0) {
            f.add(Sphere(p - d * 0.12, rng.uniform(0.3, 0.45)), 0.12);
        }
    }
    // belt: a thick leather strap with a buckle and knotted cords
    let mut belt = Vec::new();
    for a in arange(0.0, 360.0, 5.0).map(f64::to_radians).collect::<Vec<_>>() {
        let dz = -1.2 * (-a.sin()).max(0.0); // dips under the belly at the front
        let dirv = v(a.cos(), a.sin(), 0.0);
        if let Some(p) = f.surface_point(v(0.0, 0.8, z_at(19.3) + dz), dirv, 15.0) {
            belt.push((p, dirv.unit()));
        }
    }
    // crude hide strap: uneven width, its two edges stitched with a running thong
    let mut wob = Rng::new(seed + 4);
    let wave = wob.uniform(0.0, 6.0);
    let hw =
        linspace(0.0, 5.0 * PI, belt.len()).map(|t| 1.25 + 0.18 * (t + wave).sin() + wob.normal(0.0, 0.05)).collect::<Vec<_>>();
    let mut edges = Vec::new();
    for (i, ((a, na), (b, nb))) in belt.iter().copied().zip(belt.iter().copied().cycle().skip(1)).enumerate() {
        let tang = b - a;
        let ls = tang.len();
        if ls < 1e-06 {
            continue;
        }
        let nrm = ((na + nb) / 2.0).unit();
        let tang = (tang - nrm * tang.dot(nrm)).unit();
        let up = tang.cross(nrm);
        let _rb = M3([tang, nrm, up]);
        edges.push(((a + b) / 2.0, nrm, tang, up, hw[i]));
    }
    for ((m0, n0, _, u0, w0), (m1, n1, _, u1, w1)) in edges.iter().copied().zip(edges.iter().copied().cycle().skip(1)) {
        let q = vec![m0 + n0 * 0.45 + u0 * w0, m1 + n1 * 0.45 + u1 * w1, m1 + n1 * 0.45 - u1 * w1, m0 + n0 * 0.45 - u0 * w0];
        f.add(Slab([q[0], q[1], q[2]], 1.2), 0.04);
        f.add(Slab([q[0], q[2], q[3]], 1.2), 0.04);
    }
    if !cfg.fdm {
        for (j, (m, nrm, tang, up, w)) in edges.iter().copied().enumerate() {
            if j % 2 == 1 {
                continue;
            }
            for e in [-1.0, 1.0] {
                let q = m + nrm * 0.98 + up * e * (w - 0.38);
                f.sub(Cone(q - tang * 0.22, q + tang * 0.22, 0.075, 0.075), 0.02); // stitches along the edges
            }
        }
    }
    // buckle at the front, a little off-centre
    let facing =
        |d: V3| belt.iter().copied().max_by(|a, b| a.1.dot(d.unit()).total_cmp(&b.1.dot(d.unit()))).expect("a belt goes round");
    let (bp, bn) = facing(v(-0.25, -1.0, 0.0));
    let bt = v(0.0, 0.0, 1.0).cross(bn).unit();
    let rb = M3([bt, bn, bt.cross(bn)]);
    let bc = bp + bn * 1.15;
    f.add(Cuboid(bc, v(1.7, cfg.pick(0.42, 0.6), 1.75), 0.25, rb), 0.1);
    f.sub(Cuboid(bc + bn * cfg.pick(0.35, 0.6), v(cfg.pick(1.0, 0.85), 0.4, cfg.pick(1.05, 0.9)), 0.15, rb), 0.05);
    f.add(Cone(bc + bt * 1.3 + bn * 0.05, bc - bt * 0.4 + bn * 0.1, cfg.r_haft(0.35), cfg.r_haft(0.35)), 0.05); // prong
    // strap end tucked and hanging
    f.add(
        Cuboid(bp + bn * 0.8 - bt * 3.0 - v(0.0, 0.0, 1.4), v(0.95, cfg.pick(0.4, 0.6), 2.2), 0.3, rot(0.0, 0.0, 0.0) * rb),
        0.2,
    );
    // rawhide thongs knotted at the hips, the loose ends hanging
    for sx in [-1.0, 1.0] {
        let (kp, kn) = facing(v(sx, -0.35, 0.0));
        let kc = kp + kn * 1.15;
        f.add(Ellipsoid(kc, v(0.8, 0.75, 0.7), M3::ID), 0.2);
        f.add(Ellipsoid(kc + v(sx * 0.45, -0.3, 0.25), v(0.55, 0.5, 0.45), M3::ID), 0.15); // second throw of the knot
        for (j, (dx, ln)) in [(-0.4, 3.4), (0.45, 2.6)].into_iter().enumerate() {
            let a0 = kc + v(dx, -0.2, -0.4);
            biped::tube(
                &mut f,
                &[a0, a0 + v(sx * 0.3, -0.25, -ln * 0.5), a0 + v(sx * 0.15 + 0.2 * j as f64, -0.1, -ln)],
                &[cfg.r_haft(0.42), cfg.r_haft(0.38), cfg.r_haft(0.32)],
                0.12,
                false,
            );
        }
    }
    // loincloth: two hide flaps hanging from the belt in irregular folds, the hem torn into tatters
    let th = cfg.pick(1.0, 1.2);
    let nl = 19;
    let flap = |y_top: fn(f64) -> f64, y_bot: fn(f64) -> f64, z_top: f64, z_bot: f64, half: f64, sgn: f64, sd: u64| {
        let mut rr = Rng::new(sd);
        let ph = [0; 3].map(|_| rr.uniform(0.0, 6.3));
        let prof = |x: f64| (1.3 * x + ph[0]).sin() + 0.6 * (2.9 * x + ph[1]).sin() + 0.3 * (5.1 * x + ph[2]).sin();
        let tatter = rr.uniforms(-0.6, 0.6, nl);
        let mut lines = Vec::new();
        for i in 0..nl {
            let x = (-1.0 + 2.0 * i as f64 / (nl as f64 - 1.0)) * half;
            let fold = prof(x) * sgn;
            // ragged hem: long tongues with torn notches between them
            let tongue = 0.9 * (i as f64 * 1.9 + ph[0]).sin().max(0.0).powi(3);
            let zb = z_bot + tatter[i] - tongue + 0.25 * x / half;
            let pts = vec![
                v(x, y_top(x), z_top),
                v(x * 1.03, y_top(x) + sgn * 0.6 + fold * 0.25, z_top - 2.5),
                v(x * 1.06, y_bot(x) + fold * 0.7, (z_top + zb) / 2.0 - 1.0),
                v(x * 1.1, y_bot(x) + sgn * 0.25 + fold, zb),
            ];
            lines.push(polyline(&pts));
        }
        let mut out = Vec::new();
        for w in lines.windows(2) {
            out.extend(membrane(
                &w[0],
                &w[1],
                Panel { t: th, nu: 12, nv: 1, sag: 0.0, hint: v(0.0, sgn, 0.0), ..Panel::default() },
            ));
        }
        out
    };
    let front = flap(|x: f64| -6.2 - 0.03 * x, |x: f64| -7.4 - 0.08 * (x + 3.6), z_at(18.6), z_at(8.4), 3.9, -1.0, seed + 21);
    let back = flap(|_x: f64| 6.6, |x: f64| 7.9 - 0.12 * x, z_at(19.4), z_at(9.5), 4.4, 1.0, seed + 22);
    f.apply_each(&front);
    f.apply_each(&back);
    // torn notches and a couple of holes in the hide
    for (x, y, z, r) in
        [(-1.6, -7.9, z_at(8.2), 0.65), (1.4, -8.3, z_at(8.0), 0.55), (0.2, 8.4, z_at(9.4), 0.65), (-2.8, 8.3, z_at(9.7), 0.5)]
    {
        f.sub(Ellipsoid(v(x, y, z), v(r * 0.7, 1.5, r * 1.6), M3::ID), 0.12);
    }
    if !cfg.fdm {
        // a stitched repair across the back flap
        let seam = biped::rays_points(
            &f,
            &linspace(-3.0, 2.6, 8).map(|x| (v(x, 4.0, z_at(14.0) + 0.25 * x), v(0.0, 1.0, 0.0))).collect::<Vec<_>>(),
            0.05,
            8.0,
        )
        .into_iter()
        .map(|(p, _)| p)
        .collect::<Vec<_>>();
        for (p0, p1) in seam.windows(2).map(|w| (w[0], w[1])) {
            f.sub(Cone(p0, p1, 0.1, 0.1), 0.04);
            let mm = (p0 + p1) / 2.0;
            f.sub(Cone(mm + v(0.0, 0.0, -0.45), mm + v(0.0, 0.0, 0.45), 0.08, 0.08), 0.03);
        }
    }
    let mut trophies = Vec::new();
    trophies.extend(parts::small_skull(cfg, v(8.7, -1.2, z_at(14.6)), -60.0, -10.0, 0.0, 0.72, true, None));
    trophies.extend(parts::small_skull(cfg, v(-3.6, 8.6, z_at(15.0)), 180.0 + 20.0, -5.0, 0.0, 0.6, true, None));
    trophies.extend(bones::bone(cfg, v(-8.4, -1.2, z_at(17.0)), v(-8.9, -0.4, z_at(11.2)), 0.5, 0.75));
    trophies.extend(bones::bone(cfg, v(-8.2, 1.4, z_at(17.0)), v(-9.4, -1.6, z_at(11.6)), 0.5, 0.75));
    for [a, b] in [
        [v(8.4, -1.0, z_at(18.6)), v(8.7, -1.2, z_at(16.2))],
        [v(-3.6, 8.2, z_at(19.0)), v(-3.6, 8.6, z_at(16.4))],
        [v(-8.0, -0.3, z_at(19.0)), v(-8.5, -0.3, z_at(16.6))],
    ] {
        trophies.push(add(Cone(a, b, cfg.r_haft(0.45), cfg.r_haft(0.45)), 0.15)); // cords from the belt
    }
    f.apply_each(&trophies);
    // club and gripping hand
    f.apply_each(&c_ops);
    club_details(cfg, &mut f, cinfo);
    f.apply_each(&grip);
    f.floor(hh - 0.6);
    let m_body = f.to_solid()?;
    let top = f.surface_point(head_c, v(0.0, 0.0, 1.0), 40.0).ok_or("no skin where top belongs")?;
    let head_top = top[2] - hh;
    let base = textured_base(diam, Style::Flagstone, seed, cfg)?;
    figure(base.union(&m_body), &[("head_top", head_top)])
}

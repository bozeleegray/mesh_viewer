//! Parts of `detailed/bugbear.py` that other figures use.
use crate::Cfg;
use crate::geom::{M3, V3, basis, frame as axes, linspace, v};
use crate::kits::fur::Cap;
use crate::kits::limbs::FlatCone;
use crate::kits::monster::biped::tube;
use crate::kits::monster::num::arange;
use crate::kits::place::frame;
use crate::sdf::{Cone, Ellipsoid, Field, Op, Prim, Sphere, add, sub};
use std::f64::consts::PI;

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

/// Cupped ear from b0 to tip, its bowl opening toward n_hint: rounded blade with a hollowed bowl
/// (rolled rim left round it), inner fold and tragus, and a tuft of long hairs at the tip.
fn ear_ops(cfg: &Cfg, b0: V3, tip: V3, n_hint: V3) -> Vec<Op> {
    let e = (tip - b0).unit();
    let ll = (tip - b0).len();
    let n = perp(n_hint, e);
    let s = n.cross(e);
    let t = cfg.pick(1.15, 1.4);
    let mm = M3([s, n, e]);
    // rounded tip thick root
    let mut ops = vec![
        add(FlatCone::new(b0, b0 + (tip - b0) * 0.72, 1.4, 1.0, t, s).rounded(0.4 * t), 0.3),
        add(Ellipsoid(b0 + (tip - b0) * 0.66, v(1.05, t * 0.5, 0.62 * ll * 0.5), mm), 0.3),
        add(Ellipsoid(b0 + e * 0.1 * ll - n * 0.1, v(1.2, 0.8, 0.9), mm), 0.4),
    ];
    ops.push(sub(Ellipsoid(b0 + e * 0.46 * ll + n * (t * 0.5 + 0.25), v(0.62, 0.55, 0.36 * ll), mm), 0.15)); // the bowl
    // inner fold
    ops.push(add(
        Cone(
            b0 + e * 0.2 * ll + n * t * 0.15 - s * 0.2,
            b0 + e * 0.6 * ll + n * t * 0.2 + s * 0.1,
            cfg.r_feature(0.26),
            cfg.r_feature(0.18),
        ),
        0.12,
    ));
    ops.push(add(Sphere(b0 + e * 0.12 * ll + n * t * 0.4 + s * 0.35, 0.36), 0.1)); // tragus
    for j in 0..cfg.choose(3, 1) {
        // short tuft of hairs off the rounded tip
        let sp = if !cfg.fdm { (j as f64 - 1.0) * 0.3 } else { 0.0 };
        let o = b0 + e * 0.8 * ll;
        ops.push(add(
            Cone(o, tip + e * (0.25 + 0.15 * (j % 2) as f64) + s * sp - n * 0.1, cfg.r_feature(0.3), cfg.tip(0.16)),
            0.08,
        ));
    }
    ops
}

/// Cranium of `head_ops`: center and radii in the frame of the head.
pub const CRANIUM: (V3, V3) = (v(0.0, 0.3, 0.3), v(2.4, 2.6, 2.35));

/// Operations of the head, and the parts of it whose fur differs.
pub struct Head {
    pub body: Vec<Op>,
    pub det: Vec<Op>,
    pub ears: Vec<Op>,
    pub lips: Cap,
    pub muzzle: Cap,
    pub nose: Cap,
    pub skull: Cap,
}

/// Bearish goblinoid head (local -Y forward).
pub fn head_ops(cfg: &Cfg, c: V3, rr: M3) -> Head {
    let pp = |q: V3| c + rr * q;
    let ee = |q: V3, rad: V3| Ellipsoid(pp(q), rad, rr);
    // heavy brow ridge short broad muzzle broad nose bridge lower jaw, dropped open chin jowls and cheek ruff
    let mut body = vec![
        add(ee(CRANIUM.0, CRANIUM.1), 0.0),
        add(ee(v(0.0, -1.95, 0.95), v(2.3, 0.95, 0.75)), 0.5),
        add(ee(v(0.0, -2.75, -0.6), v(1.6, 1.45, 1.05)), 0.7),
        add(Cone(pp(v(0.0, -2.4, 0.55)), pp(v(0.0, -3.6, -0.15)), 0.6, 0.72), 0.4),
        add(ee(v(0.0, -2.4, -1.95), v(1.2, 1.3, 0.55)), 0.4),
        add(ee(v(0.0, -3.15, -2.1), v(0.8, 0.55, 0.45)), 0.3),
        add(ee(v(0.0, 0.3, -1.4), v(2.3, 2.0, 1.6)), 0.8),
    ];
    for sx in [-1.0, 1.0] {
        body.push(add(ee(v(sx * 1.6, -1.1, -0.7), v(1.0, 1.1, 1.0)), 0.6)); // cheeks
        body.push(add(ee(v(sx * 0.95, -2.2, 1.0), v(0.85, 0.65, 0.55)), 0.3)); // brow bosses
        body.push(add(ee(v(sx * 0.72, -3.4, -1.15), v(0.75, 0.8, 0.55)), 0.3)); // upper lip, heavy flews
    }
    let mut det = Vec::new();
    det.push(add(ee(v(0.0, -4.0, -0.3), v(0.98, 0.42, 0.55)), 0.15)); // wide, flat nose pad
    det.push(sub(Cone(pp(v(0.0, -4.45, -0.05)), pp(v(0.0, -4.4, -0.75)), 0.08, 0.08), 0.05)); // septum groove
    for sx in [-1.0, 1.0] {
        det.push(add(ee(v(sx * 0.7, -3.92, -0.45), v(0.38, 0.36, 0.36)), 0.15)); // flared nostril wings
        det.push(sub(ee(v(sx * 0.43, -4.38, -0.48), v(0.26, 0.2, 0.16)), 0.06)); // nostrils
        det.push(sub(Sphere(pp(v(sx * 0.95, -2.55, 0.35)), 0.45), 0.12)); // deep eye sockets
        det.push(add(Sphere(pp(v(sx * 0.95, -2.38, 0.33)), 0.3), 0.04)); // small eyes
        det.push(add(Ellipsoid(pp(v(sx * 0.95, -2.5, 0.6)), v(0.45, 0.22, cfg.pick(0.14, 0.28)), rr), 0.06)); // heavy lids
        det.push(sub(Cone(pp(v(sx * 0.25, -3.05, 1.0)), pp(v(sx * 0.18, -3.15, 0.45)), 0.08, 0.08), 0.05)); // frown furrows
        det.push(sub(Cone(pp(v(sx * 1.15, -2.55, -1.35)), pp(v(sx * 0.85, -3.35, -1.55)), 0.11, 0.11), 0.06)); // mouth corners
        // upper fangs
        det.push(add(
            Cone(pp(v(sx * 0.6, -3.6, -1.2)), pp(v(sx * 0.63, -3.66, -1.85)), cfg.r_feature(0.28), cfg.tip(0.17)),
            0.05,
        ));
        // lower fangs
        det.push(add(
            Cone(pp(v(sx * 0.62, -3.3, -2.05)), pp(v(sx * 0.68, -3.5, -1.3)), cfg.r_feature(0.29), cfg.tip(0.17)),
            0.05,
        ));
    }
    det.push(sub(Ellipsoid(pp(v(0.0, -3.0, -1.6)), cfg.choose(v(0.8, 1.05, 0.26), v(0.7, 0.8, 0.22)), rr), 0.12)); // open mouth
    let mut ears = Vec::new();
    for sx in [-1.0, 1.0] {
        // cupped ears, up and back, the bowls opening forward and out
        ears.extend(ear_ops(cfg, pp(v(sx * 2.0, 0.6, 1.3)), pp(v(sx * 3.4, 1.6, 3.05)), rr * v(sx * 0.45, -1.0, 0.2)));
    }
    Head {
        body,
        det,
        ears,
        lips: (pp(v(-0.9, -3.4, -1.5)), pp(v(0.9, -3.4, -1.5)), 0.6),
        muzzle: (pp(v(0.0, -2.6, -0.8)), pp(v(0.0, -4.3, -0.6)), 1.3),
        nose: (pp(v(0.0, -4.0, -0.3)), pp(v(0.0, -4.4, -0.5)), 0.85),
        skull: (pp(v(0.0, 1.5, 0.3)), pp(v(0.0, -2.0, 0.6)), 2.8),
    }
}

/// Muscled long arm through shoulder, elbow and wrist.
pub fn arm_ops([ss, ee, ww]: [V3; 3]) -> Vec<Op> {
    let (ua, fa) = (ee - ss, ww - ee);
    let fl_u = perp(fa, ua); // flexion side of the upper arm (toward the forearm)
    let fl_f = perp(-ua, fa); // flexion side of the forearm
    let out_f = fa.cross(fl_f).unit();
    // deltoid cap biceps triceps olecranon forearm mass flexors flattened wrist
    vec![
        add(Cone(ss, ee, 1.65, 1.3), 0.7),
        add(Sphere(ee, 1.35), 0.5),
        add(Cone(ee, ww, 1.45, 0.9), 0.6),
        add(seg_ell(ss, ee, 0.1, v(2.0, 2.0, 2.2), v(0.0, 0.0, 0.0), v(0.0, -1.0, 0.0)), 0.9),
        add(seg_ell(ss, ee, 0.55, v(1.3, 1.3, 2.2), fl_u * 0.65, v(0.0, -1.0, 0.0)), 0.6),
        add(seg_ell(ss, ee, 0.45, v(1.4, 1.4, 2.6), -fl_u * 0.6, v(0.0, -1.0, 0.0)), 0.6),
        add(Sphere(ee - fl_u * 0.95, 0.75), 0.4),
        add(seg_ell(ee, ww, 0.27, v(1.55, 1.45, 2.1), out_f * 0.4 + fl_f * 0.3, v(0.0, -1.0, 0.0)), 0.6),
        add(seg_ell(ee, ww, 0.35, v(1.3, 1.25, 1.9), -out_f * 0.35 + fl_f * 0.1, v(0.0, -1.0, 0.0)), 0.5),
        add(seg_ell(ee, ww, 0.93, v(1.05, 0.8, 0.9), v(0.0, 0.0, 0.0), fl_f), 0.4),
    ]
}

/// Big clawed hand gripping a bar of radius rh at c: back of the hand toward `out`, four
/// three-segment fingers with knuckles wrapped round the bar to angle a1, a claw at each fingertip,
/// thumb over the index finger at the `thumb_end` (+1 / -1 along axis) end. Returns (ops, claw ops).
pub fn grip_hand_ops(cfg: &Cfg, c: V3, axis: V3, out: V3, rh: f64, a1: f64, thumb_end: f64) -> (Vec<Op>, Vec<Op>) {
    let (u, vv, w) = axes(axis, out);
    let rf = cfg.pick(0.42, 0.52);
    let sp = 0.86;
    let mut ops = vec![add(Ellipsoid(c + vv * (rh + 0.75), v(1.15, 0.8, 1.75), M3([u, vv, w])), 0.35)];
    let mut claws = Vec::new();
    let rr = rh + rf * 0.95;
    let ring = |z: f64, a: f64, r: f64| c + w * z + (vv * a.cos() + u * a.sin()) * r;
    for kf in 0..4 {
        let z = (kf as f64 - 1.5) * sp;
        let (a0, j1, j2) = ((-35.0_f64).to_radians(), 60.0_f64.to_radians(), 145.0_f64.to_radians());
        let ae = a1.to_radians();
        ops.push(add(Sphere(ring(z, a0, rr + 0.22), rf * 1.18), 0.15)); // knuckle
        for [p, q] in [[a0, j1], [j1, j2], [j2, ae]] {
            ops.push(add(Cone(ring(z, p, rr), ring(z, q, rr), rf, rf), 0.1));
        }
        for q in [j1, j2] {
            ops.push(add(Sphere(ring(z, q, rr + 0.05), rf * 1.08), 0.08)); // finger joints
        }
        let tp = ring(z, ae, rr);
        let tg = vv * -ae.sin() + u * ae.cos(); // direction of increasing angle
        let inward = -(vv * ae.cos() + u * ae.sin());
        let p1 = tp + tg * 0.55 + inward * 0.05;
        claws.push(add(Cone(tp - tg * 0.1, p1, cfg.r_feature(0.3), cfg.r_feature(0.22)), 0.05));
        claws.push(add(Cone(p1, p1 + tg * 0.35 + inward * 0.35, cfg.r_feature(0.22), cfg.tip(0.14)), 0.04));
    }
    let zt = thumb_end * (1.5 * sp + 0.2);
    let t0 = c + vv * (rh + 0.5) + u * (rh + 0.5) + w * (zt - thumb_end * 0.4);
    let t1 = c + vv * 0.1 - u * (rh + 0.55) + w * (zt + thumb_end * 0.15);
    ops.push(add(Cone(t0, t1, 0.5, 0.42), 0.2)); // thumb over the index finger
    // thumb pad
    ops.push(add(
        Ellipsoid(c + vv * (rh + 0.4) + u * (rh + 0.4) + w * (zt - thumb_end * 0.9), v(0.75, 0.6, 0.9), M3([u, vv, w])),
        0.3,
    ));
    let tgt = (t1 - t0).unit();
    claws.push(add(Cone(t1, t1 + tgt * 0.55 - vv * 0.3, cfg.r_feature(0.28), cfg.tip(0.1)), 0.05));
    (ops, claws)
}

/// Broad, digitigrade-ish clawed foot: raised heel, long instep to a broad ball pad, four knuckled
/// toes. Returns (body ops, detail ops).
pub fn foot_ops(cfg: &Cfg, a: V3, fwd: V3, s: f64, g: f64) -> (Vec<Op>, Vec<Op>) {
    let fw = v(fwd[0], fwd[1], 0.0).unit();
    let sd = fw.cross(v(0.0, 0.0, 1.0));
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
    for [x, ln] in [[-1.25, 1.2], [-0.42, 1.5], [0.42, 1.5], [1.25, 1.2]] {
        let root = at(ball + fw * 0.55 * s + sd * x * s, 0.75);
        let kn = at(root + fw * 0.6 * ln * s + sd * x * 0.08 * s, 0.95);
        let tp = at(root + fw * ln * s + sd * x * 0.15 * s, 0.55);
        ops.push(add(Cone(root, kn, 0.6 * s, 0.53 * s), 0.2));
        ops.push(add(Sphere(kn, 0.55 * s), 0.12));
        ops.push(add(Cone(kn, tp, 0.53 * s, 0.45 * s), 0.12));
        let c0 = tp + fw * 0.15 * s + up * 0.2 * s;
        let c1 = c0 + fw * 0.55 * s + up * 0.0;
        let c2 = v(c1[0] + fw[0] * 0.45 * s, c1[1] + fw[1] * 0.45 * s, g - 0.6); // the point buried in the ground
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

/// Spiked ball of iron at hc on a wrapped haft held at g.
pub fn morningstar(cfg: &Cfg, f: &mut Field, g: V3, hc: V3) {
    let d = (hc - g).unit();
    let rh = cfg.r_haft(0.6);
    tube(f, &[g - d * 2.6, hc - d * 1.0], &[rh * 1.1, rh], 0.05, false); // haft
    f.add(Sphere(g - d * 2.7, rh * 1.4), 0.1); // knob
    for t in arange(-2.2, 1.8, 0.24) {
        // grip wrap
        f.add(Cone(g + d * t, g + d * (t + 0.16), rh + 0.13, rh + 0.13), 0.04);
    }
    f.add(Cone(hc - d * 2.3, hc - d * 1.2, rh + 0.3, rh + 0.38), 0.05); // iron collar
    let rhh = 1.55;
    f.add(Sphere(hc, rhh), 0.3);
    let u = (if d[2].abs() < 0.95 { d.cross(v(0.0, 0.0, 1.0)) } else { d.cross(v(1.0, 0.0, 0.0)) }).unit();
    let vv = d.cross(u);
    for ax in [u, vv] {
        // iron bands round the ball
        let ring = linspace(0.0, 360.0, 19)
            .map(f64::to_radians)
            .collect::<Vec<_>>()
            .into_iter()
            .map(|a| hc + (d * a.cos() + ax * a.sin()) * (rhh * 1.02))
            .collect::<Vec<_>>();
        tube(f, &ring, &[cfg.r_feature(0.24); 19], 0.04, false);
    }
    let n_sp = 14;
    let ga = PI * (3.0 - 5.0_f64.sqrt());
    for i in 0..n_sp {
        // spikes on a Fibonacci sphere, none pointing back down the haft
        let z = 1.0 - 2.0 * (i as f64 + 0.5) / n_sp as f64;
        if z < -0.75 {
            continue;
        }
        let r = (1.0 - z * z).sqrt();
        let dv = (d * z + (u * (ga * i as f64).cos() + vv * (ga * i as f64).sin()) * r).unit();
        f.add(Cone(hc + dv * (rhh - 0.2), hc + dv * (rhh + 1.1), cfg.r_feature(0.5), cfg.tip(0.22)), 0.08);
    }
}

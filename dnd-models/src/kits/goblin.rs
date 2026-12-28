//! Hands and feet of goblins, long-fingered and clawed. From `detailed/goblin_scimitar.py`.
use crate::geom::{basis, frame, v, M3, V3};
use crate::kits::claws::digit;
use crate::kits::ghoul::seg;
use crate::sdf::{add, Cone, Ellipsoid, Op, Sphere};
use crate::Cfg;

/// Long-toed goblin foot: heel, a long instep with extensor tendons, the Achilles tendon, and four long
/// toes of waisted phalanges with knuckle swellings (imp `_digit`), raised at the first knuckle and curling
/// down so the hooked claws dig into the ground. side: +1 left, -1 right (the big toe on the inside).
/// Returns (body ops, detail ops).
pub fn foot_ops(cfg: &Cfg, aa: V3, fwd: V3, ground: f64, side: f64, heel_lift: f64, s: f64, shin: V3) -> (Vec<Op>, Vec<Op>) {
    let fw = v(fwd[0], fwd[1], 0.0).unit();
    let sd = v(0.0, 0.0, 1.0).cross(fw) * side; // toward the inside of the foot
    let up = v(0.0, 0.0, 1.0);
    let g = ground;
    let on = |q: V3, z: f64| v(q[0], q[1], g + z);
    let heel = on(aa - fw * 0.5 * s, 0.36 + heel_lift);
    let ball = on(aa + fw * 1.65 * s, 0.32);
    let m = basis(up, fw);
    let instep = [[0.0, 0.38 * s, 0.34 * s, 0.0], [0.45, 0.5 * s, 0.3 * s, 0.0], [1.0, 0.62 * s, 0.28 * s, 0.0]];
    let ops = vec![
        add(Ellipsoid(heel, v(0.42, 0.5, 0.38) * s, m), 0.25),
        add(seg(cfg, aa, ball + up * 0.05, up, &instep, None), 0.3), // instep, widening
        add(Ellipsoid(ball, v(0.7, 0.42, 0.32) * s, m), 0.2),        // ball of the foot
        add(Cone(aa + shin.unit() * 1.1 - fw * 0.3, heel + up * 0.15 - fw * 0.05, 0.2, 0.24), 0.15), // Achilles tendon
    ];
    let mut det = Vec::new();
    let rt = cfg.pick(0.29, 0.5);
    let toes = [(0.42, -12.0_f64, 1.5, 1.1), (0.14, -3.0, 1.6, 1.0), (-0.15, 7.0, 1.45, 0.94), (-0.42, 17.0, 1.2, 0.88)]; // offset, splay, length, girth
    for (x, ang, ln, gth) in toes {
        let a = ang.to_radians();
        let d = (fw * a.cos() - sd * a.sin()).unit();
        let mut root = ball + sd * x * s + fw * 0.05;
        root[2] = g + (rt * gth).max(cfg.pick(0.29, 0.5)) + 0.04;
        let l = ln * s;
        let d0 = (d + up * 0.32).unit(); // raised first knuckle
        let ax = up.cross(d).unit(); // positive curl bends the toe down
        det.push(add(Ellipsoid(root, v(0.28 * gth, 0.3, 0.26), basis(up, d)), 0.12)); // metatarsal head
        digit(cfg, &mut det, root, d0, ax, &[l * 0.4, l * 0.33, l * 0.27], rt * gth, 24.0, 0.42 * s, 55.0, up);
        if !cfg.fdm {
            // extensor tendon from the ankle to the knuckle
            det.push(add(Cone(aa.lerp(ball, 0.3) + up * 0.22, root + up * 0.2 - d * 0.1, 0.09, 0.08), 0.08));
        }
    }
    (ops, det)
}

/// Goblin hand gripping a bar of radius rh at c: back of the hand toward `out`, long three-segment
/// fingers (four on resin, three on FDM) with knuckles wrapped round the bar, pointed nails, the thumb
/// over the index finger at the `thumb_end` (+1 / -1 along axis) end. Returns ops.
pub fn grip_hand_ops(cfg: &Cfg, c: V3, axis: V3, out: V3, rh: f64, thumb_end: f64, a1: f64) -> Vec<Op> {
    let (u, vv, w) = frame(axis, out);
    let nf = cfg.choose(4, 3);
    let rf = cfg.pick(0.3, 0.5);
    let sp = cfg.pick(0.56, 0.98);
    let mh = M3([u, vv, w]);
    let mut ops = vec![add(Ellipsoid(c + vv * (rh + 0.5), v(0.75, 0.45, nf as f64 * sp * 0.55 + 0.15), mh), 0.25)];
    let rr = rh + rf * 0.95;
    let ring = |z: f64, a: f64, r: f64| c + w * z + (vv * a.cos() + u * a.sin()) * r;
    for kf in 0..nf {
        let z = (kf as f64 - (nf as f64 - 1.0) / 2.0) * sp;
        let [a0, j1, j2, ae] = [-35.0_f64, 55.0, 140.0, a1].map(|q| q.to_radians());
        ops.push(add(Sphere(ring(z, a0, rr + 0.12), rf * 1.18), 0.1)); // knuckle
        for (p, q) in [(a0, j1), (j1, j2), (j2, ae)] {
            ops.push(add(Cone(ring(z, p, rr), ring(z, q, rr), rf, rf), 0.06));
        }
        for q in [j1, j2] {
            ops.push(add(Sphere(ring(z, q, rr + 0.04), rf * 1.1), 0.05)); // finger joints
        }
        let tp = ring(z, ae, rr);
        let tg = vv * -ae.sin() + u * ae.cos();
        let inward = -(vv * ae.cos() + u * ae.sin());
        // nail
        ops.push(add(Cone(tp, tp + tg * 0.32 + inward * 0.12, cfg.r_feature(0.24), cfg.tip(0.07)), 0.04));
        if !cfg.fdm {
            // tendon over the back of the hand
            ops.push(add(Cone(c + vv * (rh + 0.9) + w * z * 0.5, ring(z, a0, rr + 0.25), 0.1, 0.1), 0.08));
        }
    }
    let zt = thumb_end * ((nf as f64 - 1.0) / 2.0 * sp + 0.25);
    let t0 = c + vv * (rh + 0.35) + u * (rh + 0.35) + w * (zt - thumb_end * 0.35);
    let t1 = c + vv * 0.05 - u * (rh + 0.4) + w * (zt + thumb_end * 0.1);
    ops.push(add(Cone(t0, t1, 0.36, 0.3), 0.12)); // thumb over the index finger
    ops.push(add(Sphere(t0.lerp(t1, 0.45) + (t0.lerp(t1, 0.45) - c).unit() * 0.12, 0.3), 0.06)); // thumb knuckle
    ops.push(add(Cone(t1, t1 - u * 0.25 - vv * 0.15 + w * thumb_end * 0.05, cfg.r_feature(0.22), cfg.tip(0.07)), 0.04));
    ops
}

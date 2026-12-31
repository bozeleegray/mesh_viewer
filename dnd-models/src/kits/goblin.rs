//! Goblins: a head for those that take part in another monster's scene (big ears, long nose, a mood on its face), and long-fingered,
//! clawed hands and feet (from `detailed/goblin_scimitar.py`).
use crate::geom::{basis, frame, linspace, rot, v, M3, V3};
use crate::kits::claws::digit;
use crate::kits::ghoul::seg;
use crate::kits::limbs::FlatCone;
use crate::kits::sculpt::Local;
use crate::sdf::{add, smin, sub, Cone, Ellipsoid, Op, Prim, Sphere};
use crate::Cfg;

#[derive(Clone, Copy, PartialEq)]
pub enum Mood {
    /// Eyes squeezed shut, teeth clenched.
    Wince,
    /// Eyes wide open, a small round mouth.
    Stare,
    /// Wide awake under slanting brows, a wide grin of crooked teeth.
    Grin,
}

/// The head faces -Y of k, its middle at the origin, about 4 units wide. `ears`: where the ear tips are, (out, back, up).
pub fn head(cfg: &Cfg, k: &Local, mood: Mood, ears: [f64; 3]) -> Vec<Op> {
    head_ears(cfg, k, mood, [ears; 2])
}

/// `head` with each ear by itself: first the one at x < 0, the goblin's right.
pub fn head_ears(cfg: &Cfg, k: &Local, mood: Mood, tips: [[f64; 3]; 2]) -> Vec<Op> {
    let fat = |r: f64| r.max(cfg.pick(0.0, 0.42));
    let mut o = vec![
        add(k.ell([0.0, 0.25, 0.4], [2.1, 2.15, 1.85]), 0.0),
        add(k.ell([0.0, -0.7, -0.9], [1.65, 1.45, 1.15]), 0.45),
        add(k.ell([0.0, -1.1, -1.8], [1.1, 0.95, 0.65]), 0.35), // chin
    ];
    for (s, ears) in [(-1.0, tips[0]), (1.0, tips[1])] {
        o.push(add(k.ell([1.2 * s, -1.4, -0.45], [0.68, 0.6, 0.5]), 0.25)); // cheek
        let root = [1.75 * s, 0.35, 0.3];
        let (p, q) = (k.p(root[0], root[1], root[2]), k.p(ears[0] * s, ears[1], ears[2]));
        let wide = k.dir(-0.25 * s * ears[2], 0.1, 1.0);
        o.push(add(FlatCone::new(p, q, 1.25 * k.s, cfg.pick(0.32, 0.5), cfg.pick(0.85, 1.1), wide).rounded(0.25), 0.3));
        let hollow = p.lerp(q, 0.36) + k.dir(0.0, -1.0, 0.0) * 0.42;
        o.push(sub(Ellipsoid(hollow, v(0.62, 0.36, 1.5) * k.s, basis(q - p, k.dir(0.0, -1.0, 0.0))), 0.12));
    }
    match mood {
        Mood::Wince => {
            for s in [-1.0, 1.0] {
                // the lids pressed together: two pads with a deep fold between them, crow's feet
                o.push(add(k.ell([0.85 * s, -1.75, 0.55], [0.72, 0.42, 0.42]), 0.1));
                o.push(sub(k.vine(&[[0.3 * s, -2.3, 0.2], [0.9 * s, -2.25, 0.36], [1.65 * s, -1.75, 0.18]], &[0.17, 0.2, 0.15]), 0.05));
                if !cfg.fdm {
                    for z in [0.55, -0.12] {
                        o.push(sub(k.cone([1.45 * s, -1.85, 0.25], [2.0 * s, -1.2, z], 0.13, 0.1), 0.04));
                    }
                }
                o.push(add(k.vine(&[[0.3 * s, -1.95, 1.6], [0.95 * s, -2.0, 1.25], [1.8 * s, -1.3, 0.85]], &[0.3, 0.38, 0.28].map(fat)), 0.12));
            }
            // clenched teeth between drawn lips
            o.push(sub(k.ell([0.0, -2.1, -1.5], [1.3, 0.85, 0.56]), 0.08));
            let n = cfg.choose(6, 4);
            for (x, up) in linspace(-0.85, 0.85, n).flat_map(|x| [(x, true), (x, false)]) {
                if up || !cfg.fdm {
                    let z = if cfg.fdm { -1.5 } else if up { -1.24 } else { -1.76 };
                    let w = cfg.pick(0.155, 0.24);
                    o.push(add(k.cuboid([x, -1.5 + 0.3 * x * x, z], [w, 0.32, cfg.pick(0.23, 0.45)], 0.06), 0.02));
                }
            }
        }
        Mood::Stare => {
            for s in [-1.0, 1.0] {
                o.push(sub(k.ell([0.95 * s, -2.0, 0.55], [0.98, 0.7, 1.0]), 0.12));
                o.push(add(k.sphere([0.95 * s, -1.5, 0.55], 0.92), 0.03));
                o.push(sub(k.sphere([0.85 * s, -2.42, 0.7], cfg.pick(0.27, 0.32)), 0.03));
                // ridge that carries the brow, which reaches past the skull
                o.push(add(k.ell([1.05 * s, -0.95, 1.65], [0.8, 0.75, 0.36]), 0.15));
                o.push(add(k.vine(&[[0.35 * s, -1.6, 1.95], [1.05 * s, -1.45, 1.8], [1.85 * s, -0.9, 1.2]], &[0.26, 0.32, 0.24].map(fat)), 0.12));
            }
            o.push(sub(k.ell([0.0, -2.05, -1.5], [0.5, 0.6, 0.42]), 0.08));
        }
        Mood::Grin => {
            for s in [-1.0, 1.0] {
                o.push(sub(k.ell([0.95 * s, -2.0, 0.5], [0.8, 0.6, 0.72]), 0.1));
                o.push(add(k.sphere([0.92 * s, -1.5, 0.5], 0.74), 0.03));
                o.push(sub(k.sphere([0.84 * s, -2.24, 0.5], cfg.pick(0.24, 0.3)), 0.03));
                o.push(add(k.vine(&[[0.25 * s, -2.1, 0.85], [0.95 * s, -2.1, 1.3], [1.95 * s, -1.2, 1.75]], &[0.3, 0.4, 0.26].map(fat)), 0.1));
                o.push(add(k.vine(&[[0.4 * s, -1.95, 0.0], [1.0 * s, -2.0, -0.18], [1.7 * s, -1.5, 0.15]], &[0.2, 0.26, 0.18].map(fat)), 0.1));
            }
            // the grin, up to the cheeks, and its teeth
            let lip = [[-1.75, -1.5, -0.8], [-1.05, -2.0, -1.38], [0.0, -2.3, -1.6], [1.05, -2.0, -1.38], [1.75, -1.5, -0.8]];
            o.push(sub(k.vine(&lip, &[0.16, 0.4, 0.5, 0.4, 0.16]), 0.06));
            let n = cfg.choose(6, 3);
            for (i, x) in linspace(-1.0, 1.0, n).enumerate() {
                let (y, z) = (-1.95 + 0.38 * x * x, -1.58 + 0.24 * x * x);
                let lean = 0.1 * (2.3 * i as f64).sin();
                let t = cfg.pick(0.2, 0.34);
                if i % 2 == 0 || cfg.fdm {
                    o.push(add(k.cone([x, y, z + 0.5], [x + lean, y - 0.08, z - 0.26], t, 0.6 * t), 0.02));
                } else {
                    o.push(add(k.cone([x, y, z - 0.5], [x + lean, y - 0.08, z + 0.24], t, 0.6 * t), 0.02));
                }
            }
        }
    }
    // nose
    let long = match mood {
        Mood::Wince => 1.0,
        Mood::Stare => 0.6,
        Mood::Grin => 1.25,
    };
    o.push(add(k.vine(&[[0.0, -1.7, 0.4], [0.0, -1.8 - 0.8 * long, 0.1], [0.0, -1.9 - 1.5 * long, -0.1]], &[0.4, 0.46, 0.42]), 0.15));
    for s in [-1.0, 1.0] {
        o.push(add(k.ell_r([0.4 * s, -1.75 - 0.7 * long, -0.15], [0.34, 0.42, 0.3], rot(20.0, 0.0, 0.0)), 0.1));
    }
    o
}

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

/// Hips, belly and chest of a standing goblin, blended; the soles are at the origin of its frame.
#[derive(Clone, Copy)]
pub struct Trunk(pub Local, [Ellipsoid; 3]);

impl Trunk {
    pub fn new(k: Local) -> Trunk {
        let chest = k.ell_r([0.0, -0.05, 7.8], [2.0, 1.45, 1.7], rot(9.0, 0.0, 0.0));
        Trunk(k, [k.ell([0.0, 0.4, 4.5], [1.7, 1.45, 1.3]), k.ell([0.0, -0.15, 5.9], [1.8, 1.75, 1.5]), chest])
    }
    pub fn at(&self, p: V3) -> f64 {
        let [hips, belly, chest] = self.1.map(|e| e.at(p));
        smin(smin(hips, belly, 0.5), chest, 0.5)
    }
    /// Point `out` over the skin at height z, at an angle from the front toward its left.
    pub fn on(&self, w: f64, z: f64, out: f64) -> V3 {
        let (c, d) = (self.0.p(0.0, 0.05, z), self.0.dir(w.sin(), -w.cos(), 0.0));
        let (mut near, mut far) = (0.0, 4.0);
        for _ in 0..30 {
            let r = 0.5 * (near + far);
            if self.at(c + d * r) < 0.0 {
                near = r
            } else {
                far = r
            }
        }
        c + d * (near + out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Eyes, brows and ears hold on to the head in every mood, also at the scale of the largest heads.
    #[test]
    fn faces_are_whole() {
        for mood in [Mood::Wince, Mood::Stare, Mood::Grin] {
            for s in [0.8, 1.0, 1.2] {
                let k = Local::new(v(0.0, 0.0, 6.0), M3::ID, s);
                crate::kits::gith::assert_whole(50.0, |cfg| head(cfg, &k, mood, [3.7, 1.0, 1.7]));
            }
        }
    }
}

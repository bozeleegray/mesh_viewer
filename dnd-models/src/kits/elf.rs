//! Fine elven features and long leaf ears over a head of `kits::bandit`. From `detailed/elf_wizard.py`.
use crate::geom::{basis, linspace, v, V3};
use crate::kits::human::Joints;
use crate::sdf::{add, rod, sub, Cone, Ellipsoid, Op, Sphere};
use crate::Cfg;
use std::f64::consts::PI;

/// Fine elven features over the naturalistic head: high cheekbones over hollow cheeks, a narrow pointed
/// chin, a slim nose bridge, arched brows; and long leaf ears. Returns (face ops, ear ops).
pub fn face_ops(cfg: &Cfg, jt: &Joints) -> (Vec<Op>, Vec<Op>) {
    let (s, rr) = (jt.hs, jt.rh);
    let p = |q: V3| jt.on_head(q);
    let e = |q: V3, r: V3| Ellipsoid(p(q), r * s, rr);
    let mut ops = vec![
        add(Sphere(p(v(0.0, -1.95, -2.08)), 0.36 * s), 0.3), // narrow pointed chin
        add(Cone(p(v(0.0, -2.2, 0.25)), p(v(0.0, -2.5, -0.55)), 0.17 * s, 0.2 * s), 0.1), // slim, straight bridge
    ];
    for sx in [-1.0, 1.0] {
        ops.push(add(e(v(sx * 1.02, -1.62, -0.32), v(0.5, 0.42, 0.26)), 0.22)); // high cheekbones
                                                                                // soft hollow under the cheekbone
        ops.push(sub(e(v(sx * 1.0, -2.0, -1.0), v(0.3, 0.18, 0.32)), 0.25));
        // finely arched brows
        if !cfg.fdm {
            let br =
                linspace(0.2, 1.15, 5).map(|x| p(v(sx * x, -2.17 + 0.12 * x * x, 0.47 + 0.2 * (PI * (x / 1.15).min(1.0)).sin()))).collect::<Vec<_>>();
            for (a_, b_) in br.windows(2).map(|w| (w[0], w[1])) {
                ops.push(add(rod(a_, b_, 0.085 * s), 0.04));
            }
        }
    }
    let mut ears = Vec::new();
    for sx in [-1.0, 1.0] {
        let base = p(v(sx * 1.9, 0.2, -0.35));
        let tip = p(v(sx * 2.95, 1.05, 0.3));
        let mid = base.lerp(tip, 0.45) + jt.rh * v(sx * 0.15, 0.0, 0.0) * s;
        let nrm = (jt.rh * v(sx * 1.0, -0.25, 0.1)).unit();
        let m = basis(nrm, tip - base); // columns: across, along, normal
        ears.push(add(Ellipsoid(base.lerp(tip, 0.42), v(0.62 * s, 1.15 * s, cfg.pick(0.34, 0.5)), m), 0.15));
        ears.push(add(Cone(base, mid, 0.5 * s, 0.42 * s), 0.12));
        ears.push(add(Cone(mid, tip, 0.48 * s, cfg.r_feature(0.16)), 0.15));
        if !cfg.fdm {
            ears.push(sub(Ellipsoid(base.lerp(mid, 0.55) + nrm * 0.36, v(0.28, 0.5, 0.1) * s, m), 0.08));
        }
    }
    (ops, ears)
}

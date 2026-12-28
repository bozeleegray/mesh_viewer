//! Parts of the satyrs (`detailed/satyr.py`): cloven hoof and small pointed leaf.
use crate::geom::{basis, v, UP, V3};
use crate::kits::limbs::FlatCone;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Field, Op};
use crate::Cfg;

/// Cloven hoof from the pastern end `top` to the center of the sole `bottom`: a coronet band, two toes tilted forward
/// and a cleft between them. Returns (body ops, the cleft).
pub fn hoof_ops(cfg: &Cfg, top: V3, bottom: V3, fwd: V3) -> (Vec<Op>, Op) {
    let fw = v(fwd[0], fwd[1], 0.0).unit();
    let sd = fw.cross(UP);
    let mut ops = vec![
        add(Cone(top + UP * 0.2, bottom + UP * 0.55 + fw * 0.15, 0.72, 0.8), 0.25),
        add(Cone(top - UP * 0.05, top + UP * 0.3, 0.86, 0.86), 0.12), // coronet band
    ];
    for s in [-1.0, 1.0] {
        // toe, sloping to the front
        let c = bottom + sd * s * 0.43 + fw * 0.35 + UP * 0.55;
        ops.push(add(Ellipsoid(c, v(0.5, 0.46, 0.95), basis(UP * 0.55 + fw * 0.85, sd * s)), 0.18));
    }
    (ops, sub(Cuboid(bottom + fw * 0.95 + UP * 0.55, v(cfg.pick(0.08, 0.17), 0.8, 0.75), 0.04, basis(UP, fw)), 0.04))
}

/// Small pointed leaf from base to tip, `r` its half width, `t` thick, its flat face toward `face`.
pub fn leaf(cfg: &Cfg, f: &mut Field, base: V3, tip: V3, face: V3, r: f64, t: f64, vein: bool) {
    let side = face.unit().cross((tip - base).unit());
    f.add(FlatCone::new(base, tip, r, cfg.tip(0.08), t, side), 0.06);
    f.add(FlatCone::new(base, base + (tip - base) * 0.55, r * 0.4, r * 0.85, t, side), 0.15); // broad lobe
    if vein && !cfg.fdm {
        let out = face.unit() * t * 0.5;
        f.sub(Cone(base + out, base + (tip - base) * 0.85 + out, 0.05, 0.05), 0.02);
    }
}

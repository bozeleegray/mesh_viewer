//! Parts of `detailed/parts.py` that other figures use.
use crate::geom::{linspace, v, M3, V3};
use super::loft::cord;
use crate::sdf::{self, Field};
use crate::Cfg;

/// Open-faced helmet with a nasal, a riveted brow band and a dent (`_helmet` of `detailed/dire_worg.py`). Add it before the
/// ground: hollowing it cuts what it lies on.
pub fn dented_helmet(cfg: &Cfg, f: &mut Field, c: V3, mm: M3) {
    let ll = sdf::Local { c: c, r: mm, s: 1.0 };
    f.add(ll.ell(v(0.0, 0.0, 0.0), v(2.0, 2.25, 2.3), M3::ID), 0.05);
    f.sub(ll.cuboid(v(0.0, 0.0, -3.0), v(4.0, 4.0, 2.0), 0.0, M3::ID), 0.03);
    f.add(ll.cone(v(0.0, 0.0, 2.0), v(0.0, 0.0, 2.9), 0.5, cfg.pick(0.25, 0.42)), 0.12);
    f.sub(ll.ell(v(0.0, -0.4, -1.2), v(1.35, 1.75, 1.5), M3::ID), 0.08);
    f.add(
        cord(
            &linspace(-2.6, 2.6, 15).map(|a| ll.p(v(2.05 * a.sin(), 2.3 * -a.cos(), -0.55))).collect::<Vec<_>>(),
            &vec![0.36; 15],
        ),
        0.05,
    );
    f.add(ll.cuboid(v(0.0, -2.2, -1.1), v(0.36, 0.34, 1.0), 0.12, M3::ID), 0.06);
    for a in linspace(-2.2, 2.2, 7) {
        f.add(ll.sphere(v(2.35 * a.sin(), -2.6 * a.cos(), -0.55), 0.28), 0.04);
    }
    f.sub(ll.sphere(v(1.9, -0.6, 1.9), 0.9), 0.25);
}

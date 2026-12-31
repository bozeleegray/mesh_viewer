//! Ants as large as a boot, from `candy_confectioner`.
use crate::Cfg;
use crate::geom::{V3, basis, rot, v};
use crate::kits::candy;
use crate::sdf::{Cone, Local, Op, Ring, Tube, add, sub};

/// An ant 4.6 mm long at size 1. It stands on `at`, its back toward `up`, and heads for `ahead`; `land` moves the ends of
/// its legs onto what it walks on, `gait` (-1 or 1) says which three legs are forward.
pub struct Ant {
    pub at: V3,
    pub ahead: V3,
    pub up: V3,
    pub size: f64,
    pub gait: f64,
}

impl Ant {
    pub fn frame(&self) -> Local {
        Local { c: self.at, r: basis(self.up, self.ahead), s: self.size }
    }
    pub fn parts(&self, cfg: &Cfg, land: impl Fn(V3) -> V3) -> Vec<Op> {
        let l = self.frame();
        let leg = cfg.r_feature(0.3 * self.size);
        let mut ops = vec![
            add(l.ball(v(0.0, -1.4, 1.0), v(0.86, 1.15, 0.78)), 0.0),
            add(l.sphere(v(0.0, -0.3, 0.8), 0.38), 0.15),
            add(l.ball(v(0.0, 0.45, 0.88), v(0.5, 0.8, 0.5)), 0.12),
            add(l.ball(v(0.0, 1.5, 1.0), v(0.68, 0.62, 0.52)), 0.1),
        ];
        // bands of the abdomen
        for (y, r) in [(-1.15, 0.86), (-1.75, 0.8)] {
            ops.push(sub(Ring(l.p(v(0.0, y, 1.0)), l.r.0[1], r * self.size, 0.1), 0.05));
        }
        for sx in [-1.0, 1.0] {
            // feet: front, middle, hind
            for (i, (root, knee, foot)) in [
                (v(0.3, 0.8, 0.85), v(1.05, 1.35, 1.2), v(1.6, 1.85, 0.0)),
                (v(0.35, 0.4, 0.85), v(1.25, 0.35, 1.3), v(1.95, 0.3, 0.0)),
                (v(0.3, 0.0, 0.85), v(1.15, -0.75, 1.3), v(1.75, -1.5, 0.0)),
            ].into_iter().enumerate() {
                let step = v(0.0, if (i % 2 == 0) == (sx * self.gait > 0.0) { 0.22 } else { -0.22 }, 0.0);
                let q = [root, knee + step * 0.5, foot + step].map(|q| l.p(v(sx * q[0], q[1], q[2])));
                ops.push(add(Tube::new(&[q[0], q[1], land(q[2])], &[leg; 3], false), 0.06));
            }
            // elbowed antennae, held out to the sides
            let feeler = [v(0.3, 1.8, 1.25), v(0.95, 2.25, 1.6), v(1.2, 2.85, 1.3)].map(|q| l.p(v(sx * q[0], q[1], q[2])));
            ops.push(add(Tube::new(&feeler, &[leg; 3], false), 0.06));
            ops.push(add(l.sphere(v(sx * 0.52, 1.7, 1.18), 0.24), 0.03)); // eye
            // jaws
            ops.push(add(Cone(l.p(v(sx * 0.35, 1.95, 0.85)), l.p(v(sx * 0.12, 2.35, 0.75)), leg, cfg.r_feature(0.24 * self.size)), 0.05));
        }
        candy::stout_ops(cfg, &mut ops);
        ops
    }
    /// A sugar cube carried over the head.
    pub fn cube(&self) -> Op {
        add(self.frame().cuboid(v(0.0, 1.6, 2.0), V3::splat(0.72), 0.12, rot(8.0, 0.0, 14.0)), 0.05)
    }
}

//! What the dead leave on a cave floor: a shortsword (`sword_ops` of `detailed/grick.py`) and a lantern (`_lantern` of
//! `detailed/rug_of_smothering.py`), both lying down.
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::arthro::Podomere;
use crate::kits::monster::imp::Cyl;
use crate::sdf::{add, rod, sub, Cone, Ellipsoid, Func, Local, Op, Ring, Tube};
use crate::Cfg;
use std::f64::consts::PI;

/// Shortsword lying from pommel p to tip q.
pub fn shortsword(cfg: &Cfg, p: V3, q: V3) -> Vec<Op> {
    let y = (q - p).unit();
    let x = y.cross(UP).unit();
    let l = Local { c: p, r: M3([x, y, x.cross(y)]), s: 1.0 };
    let n = (q - p).len();
    let grip = cfg.r_feature(0.33);
    let mut ops =
        vec![add(l.sphere(V3::default(), 0.52), 0.0), add(l.cone(v(0.0, 0.3, 0.0), v(0.0, 2.0, 0.0), grip, grip), 0.03)];
    ops.extend([0.65, 1.05, 1.45, 1.85].map(|y0| add(Ring(l.p(v(0.0, y0, 0.0)), y, 0.27, 0.13), 0.02))); // wrap
    ops.push(add(l.cuboid(v(0.0, 2.2, 0.0), v(1.35, 0.32, 0.38), 0.12, M3::ID), 0.03));
    let (slope, wide, thick) = (cfg.pick(1.1, 0.7), cfg.pick(0.72, 0.95), cfg.pick(0.45, 0.6));
    let r = l.r;
    let blade = move |g: V3| {
        let d = r.inv(g - p);
        let w = ((n - d[1]) * 0.55).min(wide);
        ((d[0].abs() + slope * d[2].abs() - w) * 0.67).max(d[2].abs() - thick).max(2.2 - d[1])
    };
    let guard = l.p(v(0.0, 2.0, 0.0));
    ops.push(add(Func(blade, guard.min(q) - V3::splat(1.0), guard.max(q) + V3::splat(1.0)), 0.02));
    if !cfg.fdm {
        ops.push(sub(l.cone(v(0.0, 2.9, 0.5), v(0.0, n - 2.0, 0.5), 0.14, 0.14), 0.04));
        // fuller
    }
    ops
}

/// A dropped lantern on its side about c, its axis turned by yaw degrees: base and cap plates, a glass with a flame's
/// bulge between four bars, a vent cone and a bail.
pub fn lantern(cfg: &Cfg, c: V3, yaw: f64) -> Vec<Op> {
    let r = rot(0.0, 0.0, yaw);
    let (ax, sd) = (r.0[0], r.0[1]);
    let plate = cfg.pick(0.36, 0.55);
    let mut ops = vec![
        add(Cyl::new(c - ax * 2.4, ax, 1.75, plate, 0.12), 0.0),
        add(Cyl::new(c - ax * 1.9, ax, 1.35, 0.4, 0.12), 0.05),
        add(Cyl::new(c + ax * 1.9, ax, 1.7, plate, 0.12), 0.0),
        add(Ellipsoid(c - ax * 0.1, v(2.1, 1.15, 1.15), r), 0.05), // glass
    ];
    for i in 0..4 {
        let t = PI / 4.0 + PI / 2.0 * i as f64;
        let o = (sd * t.cos() + UP * t.sin()) * 1.4;
        ops.push(add(rod(c - ax * 2.3 + o, c + ax * 1.8 + o, cfg.pick(0.32, 0.5)), 0.04));
    }
    ops.push(add(Podomere::plain(cfg, c + ax * 2.0, c + ax * 3.4, 1.45, 1.05, 0.62), 0.05)); // vent cone
    ops.push(add(Cone(c + ax * 3.3, c + ax * 3.7, 0.55, 0.55), 0.05));
    let bail = linspace(0.0, PI, 21).map(|t| {
        let q = c + ax * 1.9 + sd * (t.cos() * 1.75) + (ax * 0.75 - UP * 0.25) * (2.9 * t.sin());
        v(q[0], q[1], q[2].max(c[2] - 1.35))
    });
    ops.push(add(Tube::new(&bail.collect::<Vec<_>>(), &[cfg.pick(0.34, 0.5); 21], false), 0.05));
    ops
}

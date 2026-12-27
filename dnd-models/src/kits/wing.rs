//! Bat-like wings (`detailed/bone_devil.py`).
use crate::Cfg;
use crate::geom::{V3, linspace, v};
use crate::kits::parts::{Panel, membrane, polyline};
use crate::sdf::{Cone, Op, Sphere, add};

/// Cones from point to point, the radius falling evenly from r0 to r1 but not under 0.3 mm (`_tube`).
fn tube(ops: &mut Vec<Op>, pts: &[V3], r0: f64, r1: f64, k: f64) {
    let r = |i: usize| (r0 + (r1 - r0) * i as f64 / (pts.len() - 1) as f64).max(0.3);
    ops.extend((1..pts.len()).map(|i| add(Cone(pts[i - 1], pts[i], r(i - 1), r(i)), k)));
}

/// Half-raised bony wing on side sx: arm, three finger bones and whole membranes between them.
pub fn bony_wing(cfg: &Cfg, sx: f64, root: V3, t_mem: f64) -> Vec<Op> {
    let vv = |x: f64, y: f64, z: f64| root + v(sx * x, y, z);
    let el = vv(5.0, 3.6, 5.0);
    let wr = vv(9.0, 4.4, 10.0);
    let tips = [vv(13.0, 1.6, 13.0), vv(16.0, 4.0, 7.0), vv(15.0, 6.0, 0.5), vv(10.0, 5.4, -5.5)];
    let mut ops = Vec::new();
    tube(&mut ops, &[root, el], 1.1, 0.8, 0.4);
    tube(&mut ops, &[el, wr], 0.8, 0.6, 0.2);
    ops.push(add(Sphere(el, 0.95), 0.2));
    ops.push(add(Sphere(wr, 0.8), 0.2));
    ops.push(add(Cone(wr, wr + v(sx * 0.6, -1.0, 1.4), 0.5, cfg.r_feature(0.3)), 0.1)); // thumb claw
    let mut lines = Vec::new();
    for tp in tips.into_iter().take(3) {
        let mid = (wr + tp) / 2.0 + v(0.0, 0.8, 0.4);
        let pts = linspace(0.0, 1.0, 9).map(|u| wr * (1.0 - u).powi(2) + mid * (2.0 * (1.0 - u) * u) + tp * (u * u)).collect::<Vec<_>>();
        tube(&mut ops, &pts, 0.5, cfg.r_feature(0.34), 0.08);
        for (jj, rr) in [(3, 0.62), (6, 0.5)] {
            // knuckled finger joints
            ops.push(add(Sphere(pts[jj], rr), 0.12));
        }
        let tg = (pts[pts.len() - 1] - pts[pts.len() - 2]).unit();
        ops.push(add(
            Cone(pts[pts.len() - 1], pts[pts.len() - 1] + tg * 0.9 + v(0.0, 0.0, -0.5), cfg.r_feature(0.36), cfg.r_feature(0.3)),
            0.05,
        )); // a hooked claw at the tip
        lines.push(pts);
    }
    lines.push(vec![root + v(sx * 0.6, 1.0, -3.0), root + v(sx * 1.6, 2.2, -8.0), tips[3]]);
    let hint = v(0.0, 1.0, 0.0);
    for a in 0..3 {
        let (aa, b) = (polyline(&lines[a]), polyline(&lines[a + 1]));
        ops.extend(membrane(aa, b, Panel { t: t_mem, nu: 9, nv: 4, scallop: 0.22, sag: 0.9, hint, ..Default::default() }));
    }
    let fore = polyline(&[root, (root + wr) / 2.0 + v(0.0, -0.4, 0.6), wr]);
    let panel = Panel { t: t_mem, nu: 6, nv: 2, sag: 0.2, hint, closed: true, ..Default::default() };
    ops.extend(membrane(polyline(&[root, el, wr]), fore, panel));
    ops
}

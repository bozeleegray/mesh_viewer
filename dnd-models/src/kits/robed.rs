//! Head, hair, slender hand and hanging sleeve of the robed spirits (`detailed/rusalka.py`).
use crate::geom::{linspace, rot, v, M3, V3};
use crate::kits::human::Pchip;
use crate::kits::limbs::limb;
use crate::kits::monster::num::{arclen, gradient, Cells};
use crate::sdf::{add, smax, sub, Cone, Ellipsoid, Func, Local, Op, Prim};
use crate::Cfg;
use std::f64::consts::PI;

/// Slender hand from the wrist along d, the palm facing `palm`; curls: total bend of each finger in degrees, index first;
/// thumb: +1 if the thumb lies on the side `palm` x d, else -1.
#[allow(clippy::too_many_arguments)]
pub fn hand(cfg: &Cfg, wr: V3, d: V3, palm: V3, curls: [f64; 4], spread: f64, s: f64, thumb: f64) -> Vec<Op> {
    let d = d.unit();
    let pn = (palm - d * palm.dot(d)).unit();
    let sd = pn.cross(d) * thumb;
    let r = cfg.pick(0.33, 0.56) * s;
    let c = wr + d * 0.95 * s;
    let mut ops = vec![
        add(Cone(wr - d * 0.6, wr + d * 0.3, 0.5 * s, 0.47 * s), 0.2),
        add(Ellipsoid(c, v(0.92, cfg.pick(0.46, 0.62), 1.05) * s, M3([sd, pn, d])), 0.2),
    ];
    for (i, (curl, len)) in curls.into_iter().zip([0.85, 0.95, 0.88, 0.7]).enumerate() {
        let at = i as f64;
        let f = (d + sd * spread * (1.5 - at)).unit();
        let mut pts = vec![c + sd * (0.68 - 0.46 * at) * s + d * (0.72 - 0.06 * (at - 1.0).abs()) * s];
        for (bend, part) in [(0.2, 1.0), (0.55, 0.72), (1.0, 0.55)] {
            let b = curl.to_radians() * bend;
            pts.push(pts[pts.len() - 1] + (f * b.cos() + pn * b.sin()) * len * part * s);
        }
        ops.push(add(limb(&pts, &[r * 1.05, r, r * 0.95, r * 0.88], 3), 0.05));
    }
    let p = wr + d * 0.55 * s + sd * 0.55 * s;
    let pts = [p, p + (sd * 0.55 + d * 0.5 + pn * 0.25) * s, p + (sd * 0.72 + d * 1.25 + pn * 0.45) * s];
    ops.push(add(limb(&pts, &[r * 1.25, r * 1.1, r * 0.92], 3), 0.1));
    ops
}

/// Wide wet sleeve hanging from the line pts (shoulder side first) by drop[i] below it; open at the wrist end.
pub fn sleeve(cfg: &Cfg, pts: &[V3], drop: &[f64], seed: f64) -> impl Prim + 'static {
    let level = |p: &V3| v(p[0], p[1], 0.0);
    let along = arclen(&pts.iter().map(level).collect::<Vec<_>>());
    let along = along.iter().map(|l| l / along[along.len() - 1]).collect::<Vec<_>>();
    let curve = |y: Vec<f64>| Pchip::new(along.clone(), y);
    let xyz = [0, 1, 2].map(|i| curve(pts.iter().map(|p| p[i]).collect()));
    let fall = curve(drop.to_vec());
    let ss = linspace(0.0, 1.0, 700).collect::<Vec<_>>();
    let line = ss.iter().map(|&s| V3([0, 1, 2].map(|i| xyz[i].at(s)))).collect::<Vec<_>>();
    let falls = ss.iter().map(|&s| fall.at(s)).collect::<Vec<_>>();
    let flat = line.iter().map(level).collect::<Vec<_>>();
    let tangents = gradient(&flat).into_iter().map(V3::unit).collect::<Vec<_>>();
    let near = Cells::new(&flat, 0.25);
    let ripple = cfg.pick(0.13, 0.05);
    let fn_ = move |p: V3| {
        let i = near.nearest::<1>(v(p[0], p[1], 0.0))[0].0;
        let (q, t, s, dr) = (line[i], tangents[i], ss[i], falls[i]);
        let (dx, dy) = (p[0] - q[0], p[1] - q[1]);
        let (side, end) = (-dx * t[1] + dy * t[0], (dx * t[0] + dy * t[1]).abs());
        let w = ((q[2] - p[2]) / dr).clamp(0.0, 1.2);
        let wave = 0.42 * w.clamp(0.0, 1.0) * (9.0 * s + 1.6 * w + seed).sin();
        let half = 0.62 + 0.42 * (PI * w.clamp(0.0, 1.0).powf(0.8)).sin() * (0.35 + 0.65 * s);
        let half = half + ripple * (26.0 * s + 3.0 * w + seed).cos() * (3.0 * w).clamp(0.0, 1.0);
        let low = q[2] - dr - 0.22 * (17.0 * s + seed).sin();
        let hz = (side - wave).abs() - half + 0.5;
        let d = hz.max(0.0).hypot(end) + hz.min(0.0) - 0.5;
        smax(smax(d * 0.75, p[2] - q[2], 0.5), low - p[2], 0.5)
    };
    let (lo, hi) = pts.iter().fold((pts[0], pts[0]), |(a, b), &p| (a.min(p), b.max(p)));
    let deepest = drop.iter().copied().fold(0.0, f64::max);
    Func(fn_, v(lo[0] - 1.9, lo[1] - 1.9, lo[2] - deepest - 0.4), hi + V3::splat(1.9))
}

/// Bare head in the frame l (-y forward, the cranium about 1.6 mm in radius): hollow cheeks, wide eyes with a pupil, lips.
pub fn head_ops(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let mut ops = vec![
        add(l.ball(v(0.0, 0.3, 0.45), v(1.5, 1.8, 1.6)), 0.0),
        add(l.ball(v(0.0, -0.45, -0.55), v(1.2, 1.2, 1.5)), 0.4),
        add(l.sphere(v(0.0, -1.12, -1.78), 0.42), 0.5),
    ];
    for s in [-1.0, 1.0] {
        ops.push(add(l.ball(v(s * 0.78, -1.1, -0.45), v(0.4, 0.38, 0.3)), 0.3)); // cheekbone
        ops.push(sub(l.ball(v(s * 0.88, -1.28, -1.15), v(0.3, 0.3, 0.42)), 0.4)); // sunken cheek
        ops.push(sub(l.ball(v(s * 0.56, -1.72, 0.05), v(0.44, 0.42, 0.33)), 0.14));
    }
    ops.push(add(l.cone(v(0.0, -1.5, 0.25), v(0.0, -1.86, -0.52), 0.17, 0.23), 0.14));
    ops.push(add(l.ball(v(0.0, -1.7, -0.62), v(0.34, 0.24, 0.15)), 0.1));
    for s in [-1.0, 1.0] {
        ops.push(add(l.sphere(v(s * 0.56, -1.22, 0.03), 0.34), 0.0));
        ops.push(add(l.ell(v(s * 0.57, -1.4, 0.3), v(0.42, 0.24, 0.15), rot(0.0, s * 8.0, 0.0)), 0.06)); // upper lid
        ops.push(add(l.ball(v(s * 0.57, -1.32, -0.27), v(0.36, 0.2, 0.14)), 0.1));
        ops.push(sub(l.sphere(v(s * 0.54, -1.66, 0.02), cfg.pick(0.15, 0.17)), 0.02)); // pupil
        // brow, raised at the inner end
        ops.push(add(l.ell(v(s * 0.6, -1.5, 0.6), v(0.46, 0.2, 0.16), rot(0.0, -s * 12.0, 0.0)), 0.12));
    }
    ops.push(add(l.ball(v(0.0, -1.5, -1.03), v(0.42, 0.2, 0.12)), 0.08));
    ops.push(add(l.ball(v(0.0, -1.46, -1.36), v(0.36, 0.22, 0.14)), 0.08));
    ops.push(sub(l.ball(v(0.0, -1.72, -1.19), v(0.34, 0.3, cfg.pick(0.075, 0.09))), 0.04));
    ops
}

/// Hair parted in the middle and combed down round that head, open over the face.
pub fn hair_cap(cfg: &Cfg, l: &Local) -> impl Prim + 'static {
    let (cfg, c, r) = (*cfg, l.c, l.r);
    let fn_ = move |p: V3| {
        let V3([x, y, z]) = r.inv(p - c);
        let q = v(x / 1.92, (y - 0.42) / 2.1, (z - 0.42) / 1.95);
        let side = q[0].abs();
        let d = (q.len() + 1e-6 - 1.0) * 1.95;
        let th = (q[1] + 0.15 * side).atan2(q[2] + 0.75); // strands leave the parting and run down and back
        let d = d - cfg.pick(0.10, 0.08) * (cfg.pick(24.0, 15.0) * th + 1.2 * side).sin() * (side * 4.0).clamp(0.0, 1.0);
        let d = d + cfg.pick(0.17, 0.2) * (-(x / 0.16).powi(2)).exp() * ((z - 0.4) * 2.0).clamp(0.0, 1.0);
        // the face: hair opens from the parting in two swags down to the cheeks
        let open = 1.62 - 0.82 * x.abs().powf(1.25);
        let face = smax(z - open, y + 0.62 + 0.25 * (-z).clamp(0.0, 2.0), 0.25);
        smax(d * 0.8, -face * 0.7, 0.2)
    };
    Func(fn_, c - V3::splat(2.6), c + V3::splat(2.6))
}

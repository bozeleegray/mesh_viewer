//! What the gith (#1056, #1057; no Python original) have in common: the lean face, the ears, the shaved head with one braid, coils
//! of force or fire, bare feet. The face follows the heroes' `races/githyanki.rs`. `loose_parts` is for the tests of the models.
use crate::geom::{basis, linspace, rot, v, V3};
use crate::kits::folk::{curve, face, Local, Mouth};
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Sphere, Tube};
use crate::Cfg;

/// Gaunt face with high cheekbones, a small flat nose with slits, and pointed ears swept back; those of a githyanki are serrated.
pub fn head(cfg: &Cfg, l: &Local, mouth: Mouth, look: (f64, f64), serrated: bool) -> Vec<Op> {
    let mut o = face(cfg, l, mouth, look, (0.0, 0.32), 1.0);
    for s in [-1.0, 1.0] {
        o.push(add(l.ell_r([s * 1.05, -1.5, -0.5], [0.62, 0.42, 0.28], rot(0.0, s * 22.0, 0.0)), 0.15));
        // brow, drawn down over the nose
        o.push(add(l.tube(&[[s * 0.2, -2.0, 0.4], [s * 0.8, -1.98, 0.62], [s * 1.4, -1.5, 0.72]], &[0.2, 0.24, 0.16]), 0.1));
        if !cfg.fdm {
            o.push(sub(l.cone([s * 0.14, -2.52, -0.72], [s * 0.26, -2.4, -0.45], 0.08, 0.08), 0.03));
            // spots on the temple
            for (y, z, r) in [(-0.9, 1.35, 0.26), (-0.3, 1.0, 0.2), (0.35, 1.45, 0.24)] {
                let x = s * 1.85 * (1.0 - ((y - 0.1) / 2.05f64).powi(2) - ((z - 0.35) / 2.05f64).powi(2)).max(0.0).sqrt();
                o.push(add(l.sphere([x * 0.92, y, z], r), 0.08));
            }
        }
        let root = l.p(s * 1.7, 0.2, -0.1);
        let tip = l.p(s * 2.75, 1.7, 1.15);
        let m = basis(tip - root, l.dir(s * 0.8, -0.7, 0.0));
        o.push(add(Ellipsoid(root.lerp(tip, 0.4), v(0.62, cfg.pick(0.32, 0.45), 1.05) * l.s, m), 0.12));
        o.push(add(Cone(root.lerp(tip, 0.5), tip, cfg.r_feature(0.34), cfg.r_feature(0.25)), 0.1));
        if serrated {
            let back = l.dir(0.0, 0.6, -1.0);
            for t in [0.3, 0.55, 0.78] {
                let c = root.lerp(tip, t);
                o.push(add(Cone(c, c + back * (0.95 * l.s), cfg.r_feature(0.34), cfg.r_feature(0.24)), 0.06));
            }
        }
    }
    o
}

/// Points on a coil round the vertical through c: radius and height run through r and z, `turns` may be negative; a0: where it starts,
/// in degrees from +x.
pub fn coil(c: V3, r: [f64; 2], z: [f64; 2], turns: f64, a0: f64) -> Vec<V3> {
    let n = (10.0 * turns.abs()).ceil() as usize + 2;
    linspace(0.0, 1.0, n)
        .map(|t| {
            let (s, k) = (a0 + 360.0 * turns * t).to_radians().sin_cos();
            let q = r[0] + (r[1] - r[0]) * t;
            v(c[0] + q * k, c[1] + q * s, z[0] + (z[1] - z[0]) * t)
        })
        .collect()
}

/// n strands twisted round each other, along `coil`.
pub fn strands(cfg: &Cfg, c: V3, r: [f64; 2], z: [f64; 2], turns: f64, n: usize, thick: [f64; 2]) -> Vec<Op> {
    let t = [cfg.r_haft(thick[0]), cfg.r_haft(thick[1])];
    (0..n).map(|i| add(curve(&coil(c, r, z, turns, 360.0 * i as f64 / n as f64), &t), 0.15)).collect()
}

/// Bare foot: ankle a, the toes along f, the sole toward `down`.
pub fn bare_foot(cfg: &Cfg, a: V3, f: V3, down: V3, s: f64) -> Vec<Op> {
    let f = f.unit();
    let d = down.perp(f).unit();
    let m = basis(d, f);
    let side = m.0[0];
    let mut o = vec![add(Sphere(a + d * (0.2 * s), 0.85 * s), 0.3), add(Ellipsoid(a + f * (1.1 * s) + d * (0.55 * s), v(0.85, 1.75, 0.6) * s, m), 0.35)];
    for i in 0..cfg.choose(5, 3) {
        let u = -1.0 + 2.0 * i as f64 / (cfg.choose(5, 3) - 1) as f64;
        let p = a + f * ((2.55 - 0.3 * u * u) * s) + d * (0.65 * s) + side * (0.68 * u * s);
        o.push(add(Cone(p - f * (0.6 * s), p, cfg.r_feature(0.3 * s), cfg.r_feature(0.27 * s)), 0.08));
    }
    o
}

/// Loose tube with an even radius, not thinner than the printer allows.
pub fn cord(cfg: &Cfg, p: &[V3], r: f64) -> Tube {
    curve(p, &[cfg.r_haft(r)])
}

/// Added parts that hang together with the first one neither directly nor through others: the middle of the box of each. Points
/// inside each part are drawn at random; a part that only grazes the others can be missed and is reported too.
#[cfg(test)]
pub fn loose_parts(ops: &[Op]) -> Vec<(usize, V3)> {
    let parts: Vec<_> = ops.iter().filter(|o| !o.cut).map(|o| (&o.prim, o.prim.bbox())).collect();
    let mut rng = crate::rng::Rng::new(7);
    let mut group: Vec<usize> = (0..parts.len()).collect();
    for (i, (p, (lo, hi))) in parts.iter().enumerate() {
        let near: Vec<usize> = (0..parts.len()).filter(|&j| j != i && (0..3).all(|k| parts[j].1 .0[k] < hi[k] && parts[j].1 .1[k] > lo[k])).collect();
        for _ in 0..4000 {
            if near.iter().all(|&j| group[j] == group[i]) {
                break; // nothing left to find here
            }
            let q = V3(std::array::from_fn(|k| rng.uniform(lo[k], hi[k])));
            if p.at(q) > -0.03 {
                continue;
            }
            for &j in &near {
                if group[j] != group[i] && parts[j].0.at(q) < -0.03 {
                    let (a, b) = (group[i], group[j]);
                    group.iter_mut().filter(|g| **g == b).for_each(|g| *g = a);
                }
            }
        }
    }
    (0..parts.len()).filter(|&i| group[i] != group[0]).map(|i| (i, (parts[i].1 .0 + parts[i].1 .1) * 0.5)).collect()
}

/// Panics if a part of the figure hangs in the air or leaves the base with its middle.
#[cfg(test)]
pub fn assert_whole(diam: f64, ops: impl Fn(&Cfg) -> Vec<Op>) {
    for fdm in [false, true] {
        let ops = ops(&Cfg { fdm, ..Cfg::default() });
        let loose = loose_parts(&ops);
        assert!(loose.is_empty(), "fdm {fdm}, loose: {loose:.1?}");
        for (i, o) in ops.iter().enumerate().filter(|(_, o)| !o.cut) {
            let (lo, hi) = o.prim.bbox();
            let c = (lo + hi) * 0.5;
            assert!(c[0].hypot(c[1]) < 0.5 * diam - 0.4, "part {i} at {c:?} is outside the base");
        }
    }
}

/// Panics if something stands before one of these points, seen along `view` (from the figure toward the viewer), or if a point is
/// inside the figure. The blends are left out, so a point should lie about 0.5 mm over its surface.
#[cfg(test)]
pub fn assert_seen(ops: impl Fn(&Cfg) -> Vec<Op>, view: V3, points: &[(&str, V3)]) {
    let view = view.unit();
    let mut covered = Vec::new();
    for fdm in [false, true] {
        let o: Vec<(Op, V3, V3)> = ops(&Cfg { fdm, ..Cfg::default() }).into_iter().map(|a| { let (lo, hi) = a.prim.bbox(); (a, lo, hi) }).collect();
        let distance = |p: V3| {
            o.iter().fold(1e3, |d: f64, (a, lo, hi)| {
                let far = (*lo - p).max(p - *hi).max(V3::splat(0.0)).len();
                let near = if far > 1.5 { far } else { a.prim.at(p) };
                if a.cut { d.max(-near) } else { d.min(near) }
            })
        };
        for (name, q) in points {
            if let Some(t) = crate::geom::linspace(0.0, 45.0, 260).find(|t| distance(*q + view * *t) <= 0.0) {
                covered.push(format!("fdm {fdm}: {name}, {t:.1} mm before it"));
            }
        }
    }
    assert!(covered.is_empty(), "covered: {covered:#?}");
}

/// Panics if the highest added part does not end `top` mm over the base top h, give or take 0.6 mm.
#[cfg(test)]
pub fn assert_top(ops: impl Fn(&Cfg) -> Vec<Op>, h: f64, top: f64) {
    let hi = ops(&Cfg::default()).iter().filter(|o| !o.cut).map(|o| o.prim.bbox().1[2] - h).fold(0.0, f64::max);
    assert!((hi - top).abs() < 0.6, "the top is at {hi:.2}, not {top:.2}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_loose_parts() {
        let ball = |x: f64| add(Sphere(v(x, 0.0, 0.0), 1.0), 0.0);
        assert_eq!(loose_parts(&[ball(0.0), ball(1.5), ball(3.0)]).len(), 0);
        assert_eq!(loose_parts(&[ball(0.0), ball(1.5), ball(5.0)]).len(), 1);
    }

    #[test]
    fn coil_runs_from_end_to_end() {
        let p = coil(v(1.0, 0.0, 0.0), [2.0, 1.0], [0.0, 5.0], 0.5, 0.0);
        assert!((p[0] - v(3.0, 0.0, 0.0)).len() < 1e-9 && (p[p.len() - 1] - v(0.0, 0.0, 5.0)).len() < 1e-9);
    }
}

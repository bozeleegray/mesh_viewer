//! What the cultists (#1052; no Python original) have in common: a robe down to the floor, a cape that lies on the ground, a
//! breastplate, pauldrons, a pact blade, candles, a sign cut into the floor and unkempt hair.
use crate::geom::{linspace, rot, smoothstep, v, V3, UP};
use crate::kits::courtly::Sheet;
use crate::kits::folk::{curve, interp, lock, tongue, wide_sleeve_on, Gown, Local};
use crate::kits::plate;
use crate::kits::pose::Joints;
use crate::kits::prims::Blade;
use crate::kits::sculpt::disc;
use crate::sdf::{add, rod, sub, Cone, Ellipsoid, Op, Ring, Sphere};
use crate::Cfg;

/// Robe from the shoulders to the height `floor` (of the world). yaw: where its front looks, in degrees; hem: half width and
/// half depth there; n: number of folds. Heights in it count from the pelvis, in units of the figure.
pub fn robe(j: &Joints, floor: f64, yaw: f64, hem: [f64; 2], n: f64) -> Gown<impl Fn(f64, f64) -> f64 + Send + Sync + 'static> {
    let l = Local(j.pelvis, rot(0.0, 0.0, yaw), j.s);
    let z0 = (floor - j.pelvis[2]) / j.s;
    let (c, sh) = (l.local(j.chest), l.local(j.sh[-1.0].lerp(j.sh[1.0], 0.5)));
    let rows = vec![
        [z0, hem[0], hem[1], 0.0, 0.0],
        [0.55 * z0, 0.5 * (hem[0] + 3.5), 0.5 * (hem[1] + 2.8), 0.0, 0.0],
        [-0.8, 3.45, 2.75, 0.0, 0.1],
        [2.0, 3.05, 2.35, 0.4 * c[0], 0.4 * c[1]],
        [c[2] + 0.2, 3.5, 2.5, c[0], c[1]],
        [sh[2] + 0.1, 3.75, 2.1, sh[0], sh[1]],
        [sh[2] + 1.35, 2.1, 1.7, sh[0], sh[1]],
    ];
    let folds = move |a: f64, z: f64| 0.42 * ((1.8 - z) / (1.8 - z0)).clamp(0.0, 1.0) * (n * a + 0.8 * (2.0 * a).sin()).cos();
    Gown { rows, folds, frame: l }
}

/// Rolled edge along the hem of a `robe`, open over the feet.
pub fn hem<F: Fn(f64, f64) -> f64 + Send + Sync>(cfg: &Cfg, g: &Gown<F>) -> Op {
    let z = g.rows[0][0] + 0.45;
    let p: Vec<V3> = (0..=60).map(|i| g.on(6.0 * f64::from(i), z, 0.0).0).collect();
    add(curve(&p, &[cfg.pick(0.4, 0.52)]), 0.08)
}

/// Rope round the waist, knotted at the angle a, with two ends that hang down `drop`.
pub fn belt<F: Fn(f64, f64) -> f64 + Send + Sync>(cfg: &Cfg, g: &Gown<F>, a: f64, drop: f64) -> Vec<Op> {
    let mut o: Vec<Op> = [2.1, 1.4].iter().map(|&z| add(g.band(-180.0, 180.0, z, 0.12, cfg.pick(0.42, 0.52)), 0.08)).collect();
    o.push(add(Ellipsoid(g.on(a, 1.7, 0.45).0, V3::splat(0.85), crate::geom::M3::ID), 0.1));
    for (da, k) in [(-7.0, 1.0), (6.0, 0.72)] {
        let p = [g.on(a, 1.5, 0.45).0, g.on(a + 0.6 * da, 1.5 - 0.5 * k * drop, 0.4).0, g.on(a + da, 1.5 - k * drop, 0.35).0];
        o.push(add(curve(&p, &[cfg.pick(0.36, 0.5)]), 0.1));
        o.push(add(Sphere(p[2], cfg.pick(0.52, 0.62)), 0.08));
    }
    o
}

/// Wide sleeve over the arm of side s, with the bare wrist.
pub fn sleeve(cfg: &Cfg, j: &Joints, s: f64, cut: f64) -> Vec<Op> {
    wide_sleeve_on(cfg, [j.sh[s], j.elbow[s], j.wrist[s]], cut, j.hand[s], 2.0, cfg.pick(0.6, 0.85))
}

/// Cape round an upright axis at c (heights and the axis in the world): rows of (radius, height) from the shoulders over the back
/// down to the floor and along it. spread: half its angle at the shoulders and at the end, about the back.
pub fn cape(cfg: &Cfg, c: V3, rows: &[[f64; 2]], spread: [f64; 2], n: f64) -> Op {
    let line: Vec<V3> = rows.iter().map(|q| v(q[0], 0.0, q[1])).collect();
    let line = crate::kits::undead::spline(&line, 24);
    let m = line.len() - 1;
    let mut p = Vec::new();
    for (i, q) in line.iter().enumerate() {
        let t = i as f64 / m as f64;
        let w = spread[0] + (spread[1] - spread[0]) * smoothstep(0.0, 1.0, t);
        // the folds run out where the cloth lies on the floor
        let deep = 0.5 * smoothstep(0.0, 0.35, t) * (1.0 - 0.7 * smoothstep(0.7, 0.9, t));
        for u in linspace(-1.0, 1.0, 110) {
            let (s, k) = (180.0 + u * w).to_radians().sin_cos();
            let r = q[0] + deep * (n * u + 0.7 * (2.3 * u).sin()).cos();
            p.push(v(c[0] + r * s, c[1] - r * k, q[2]));
        }
    }
    add(Sheet::new(p, cfg.pick(0.95, 1.2)), 0.25)
}

/// Breastplate and backplate over the clothes, with a ridge down the front, a neck guard and a rolled lower edge. The frame of
/// what goes on it is returned too: the front is at about y = -3.
pub fn breastplate(cfg: &Cfg, j: &Joints) -> (Vec<Op>, Local) {
    let l = Local(j.chest, j.rc, j.s);
    let g = Gown {
        rows: vec![[-3.7, 3.35, 2.65, 0.0, 0.0], [-2.2, 3.4, 2.65, 0.0, 0.0], [0.6, 3.85, 2.95, 0.0, 0.0], [2.4, 3.45, 2.5, 0.0, 0.1], [3.3, 2.3, 1.9, 0.0, 0.15]],
        folds: |a: f64, _| 0.28 * (-(a / 0.13).powi(2)).exp(),
        frame: l,
    };
    let mut o = vec![
        add(g.band(-180.0, 180.0, -3.4, 0.05, cfg.pick(0.38, 0.52)), 0.06),
        add(g.band(-180.0, 180.0, 3.05, 0.05, cfg.pick(0.36, 0.5)), 0.06),
    ];
    // rivets above the lower edge
    if !cfg.fdm {
        for i in 0..12 {
            o.push(add(Sphere(g.on(15.0 + 30.0 * f64::from(i), -2.65, 0.0).0, 0.24), 0.04));
        }
    }
    o.insert(0, add(g, 0.1));
    (o, l)
}

/// Shoulder armor of n overlapping plates on side s.
pub fn pauldron(cfg: &Cfg, j: &Joints, s: f64, r: f64, n: f64) -> Op {
    let w = j.rc * v(0.62 * s, 0.0, 0.78);
    add(plate::dome(j.sh[s] - w * 0.2, w, v(0.0, -1.0, 0.0), v(r, r, 0.92 * r), cfg.choose(n, n - 1.0), 0.22, [0.5, 1.6], 0.1), 0.06)
}

/// Pact blade in the frame l: the guard at the origin, a wavy blade up along z in the plane x-z, the grip down from it. Returns
/// its parts and the middle of the grip.
pub fn pact_blade(cfg: &Cfg, l: &Local, len: f64, wave: f64) -> (Vec<Op>, V3) {
    let n = 26;
    let (mut p, mut w) = (Vec::new(), Vec::new());
    for i in 0..=n {
        let t = f64::from(i) / f64::from(n);
        p.push(l.p(wave * (4.0 * std::f64::consts::PI * t).sin() * (1.0 - 0.5 * t), 0.0, len * t));
        w.push(0.95 * (1.0 - 0.35 * t) * smoothstep(1.08, 0.8, t));
    }
    let mut o = vec![add(Blade::new(&p, &w, cfg.pick(0.72, 1.05), l.dir(0.0, 1.0, 0.0)), 0.04)];
    // guard like a pair of horns, grip, pommel
    let horns = [[-2.1, 0.0, 1.0], [-1.5, 0.0, 0.1], [0.0, 0.0, -0.15], [1.5, 0.0, 0.1], [2.1, 0.0, 1.0]];
    let e = cfg.pick(0.32, 0.5);
    o.push(add(l.tube(&horns, &[e, 0.48, 0.6, 0.48, e]), 0.06));
    o.push(add(l.cone([0.0, 0.0, 0.0], [0.0, 0.0, -2.9], cfg.r_haft(0.45), cfg.r_haft(0.45)), 0.05));
    o.push(add(l.sphere([0.0, 0.0, -3.1], 0.78), 0.06));
    (o, l.p(0.0, 0.0, -1.6))
}

/// Candle that burns, its foot at p in a puddle of its own wax.
pub fn candle(cfg: &Cfg, p: V3, h: f64, r: f64, seed: f64) -> Vec<Op> {
    let mut o = vec![
        add(disc(p - UP * 0.4, p + UP * h, r, 0.93 * r, 0.12), 0.1),
        add(Ellipsoid(p, v(1.7 * r, 1.6 * r, 0.42), crate::geom::M3::ID), 0.12),
        sub(Sphere(p + UP * (h + 0.35 * r), 0.72 * r), 0.1),
        add(rod(p + UP * (h - 0.6), p + UP * (h + 0.35), cfg.r_feature(0.34)), 0.05),
        tongue(cfg, p + UP * (h + 0.25), v(0.25 * seed.cos(), 0.25 * seed.sin(), 0.0), 2.3, cfg.pick(0.5, 0.6)),
    ];
    for i in 0..3 {
        let (s, c) = (seed + 2.1 * f64::from(i)).sin_cos();
        let q = p + v(s, c, 0.0) * (0.98 * r);
        let drop = h * (0.45 + 0.17 * f64::from(i));
        o.push(add(curve(&[q + UP * (h - 0.2), q + UP * (h - drop)], &[cfg.pick(0.24, 0.4), cfg.pick(0.34, 0.5)]), 0.12));
    }
    o
}

/// Ring with a star of n points, `skip` points from one to the next, cut into a floor whose top is at p. r: radius of the ring.
pub fn sigil(cfg: &Cfg, p: V3, r: f64, n: usize, skip: usize) -> Vec<Op> {
    let w = cfg.pick(0.3, 0.42);
    let at = |i: usize| {
        let (s, c) = (std::f64::consts::TAU * i as f64 / n as f64).sin_cos();
        p + v(s, -c, 0.0) * r
    };
    let mut o = vec![sub(Ring(p, UP, r, w), 0.05), sub(Ring(p, UP, 1.16 * r, w), 0.05)];
    o.extend((0..n).map(|i| sub(rod(at(i), at(i + skip), w), 0.05)));
    o
}

/// Unkempt hair on a head of `folk::face`: a cap from the hairline to the nape and locks that stand off all round. len: their length.
pub fn wild_hair(cfg: &Cfg, l: &Local, len: f64) -> Vec<Op> {
    let mut o = vec![add(l.ell([0.0, 0.5, 0.6], [1.95, 1.95, 1.95]), 0.1), add(l.ell([0.0, 1.0, -0.7], [1.6, 1.2, 1.5]), 0.3)];
    for (row, (z, k)) in [(1.9, 0.8), (0.9, 1.0), (-0.3, 1.1)].into_iter().enumerate() {
        let n = cfg.choose(9, 6);
        for i in 0..n {
            let a = (52.0 + 256.0 * (f64::from(i) + 0.25 * (row % 2) as f64) / f64::from(n - 1)).min(312.0);
            let (s, c) = a.to_radians().sin_cos();
            let r = interp(z, &[(-0.3, 1.5), (0.9, 1.7), (1.9, 1.15)]);
            let e = len * k * (1.0 + 0.25 * (2.7 * f64::from(i) + row as f64).sin());
            let root = [r * s, 0.45 - r * c, z];
            let mid = [(r + 0.55 * e) * s, 0.45 - (r + 0.55 * e) * c, z + 0.18 * e];
            let tip = [(r + e) * s, 0.45 - (r + e) * c, z - 0.15 * e];
            o.extend(lock(cfg, l, &[root, mid, tip], [c, s, 0.2], 0.42, 2, (0.42, 0.24), 0.1));
        }
    }
    o
}

/// Row of straps across the front of something in the frame l, from x = -w to w at the depth y.
pub fn straps(cfg: &Cfg, l: &Local, w: f64, y: f64, z: &[f64]) -> Vec<Op> {
    z.iter().map(|&z| add(l.tube(&[[-w, 0.35 * y, z], [-0.6 * w, 0.85 * y, z - 0.1], [0.0, y, z - 0.15], [0.6 * w, 0.85 * y, z - 0.1], [w, 0.35 * y, z]], &[cfg.pick(0.38, 0.5)]), 0.06)).collect()
}

/// Fire on the ground: n flames round a taller one at c, `h` high.
pub fn fire(cfg: &Cfg, c: V3, r: f64, h: f64, n: usize) -> Vec<Op> {
    let mut o = vec![tongue(cfg, c, v(0.3, 0.2, 0.0), h, 0.75)];
    for i in 0..n {
        let (s, k) = (std::f64::consts::TAU * i as f64 / n as f64 + 0.5).sin_cos();
        let d = v(s, k, 0.0);
        o.push(tongue(cfg, c + d * r, d * 0.45, h * (0.55 + 0.12 * (1.9 * i as f64).sin()), 0.55));
    }
    o.push(add(Cone(c - UP * 0.4, c + UP * 0.5, 0.9 * r, 0.6 * r), 0.3));
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::pose::{Pose, Sides};
    use crate::sdf::Prim;

    /// The robe holds the trunk and reaches the floor; the breastplate lies over it.
    #[test]
    fn cloth_covers_the_trunk() {
        let j = Pose { pelvis: v(0.0, 0.0, 17.6), ankle: Sides(v(-2.2, 0.0, 4.6), v(2.2, 0.0, 4.6)), hand: Sides(v(-6.0, -4.0, 16.0), v(6.0, -4.0, 16.0)), ..Pose::default() }.solve();
        let g = robe(&j, 3.3, 0.0, [5.0, 4.6], 7.0);
        for p in [j.pelvis, j.chest, j.sh[-1.0].lerp(j.sh[1.0], 0.5), j.ankle[-1.0], j.ankle[1.0]] {
            assert!(g.at(p) < -1.0, "{p:?} {}", g.at(p));
        }
        let (o, l) = breastplate(&Cfg::default(), &j);
        let front = l.p(0.0, -2.85, 0.6);
        assert!(g.at(front) > 0.0 && o[0].prim.at(front) < 0.0);
    }
}

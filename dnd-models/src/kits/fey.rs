//! Feywild Court (#1582): flower meadow, daisies, tall flowers, creepers and cracks on round walls, tea things. (Rust only)
//!
//! Round walls are surfaces of revolution (`Round`): what grows on one or is painted on it is placed by its angle (0 = front,
//! 90 = +X, as in `kits::underdark::polar`) and its height.
use crate::geom::{linspace, v, M3, UP, V3};
use crate::kits::forest::small_toadstool;
use crate::kits::jungle::{leaf, tube};
use crate::kits::underdark::{ball, lathe, polar, profile};
use crate::kits::village::{chain, cyl, diff, place, revolve, section, sphere, torus, union};
use crate::kits::village_terrain::moss_plate;
use crate::rng::Rng;
use crate::{Cfg, Manifold};
use std::f64::consts::PI;

/// Top of the ground plate.
pub const GROUND: f64 = crate::kits::village_terrain::MOSS;

/// Surface of revolution about the axis (x, y): radius over height, [[z, r], ...] from the bottom up.
pub struct Round {
    pub x: f64,
    pub y: f64,
    pub prof: Vec<[f64; 2]>,
}

impl Round {
    pub fn r(&self, z: f64) -> f64 {
        profile(&self.prof, z)
    }

    /// Point and outward normal at the angle `ang` and the height z.
    pub fn on(&self, ang: f64, z: f64) -> (V3, V3) {
        let r = self.r(z);
        let [x, y] = polar(self.x, self.y, r, ang);
        let slope = (self.r(z + 0.8) - self.r(z - 0.8)) / 1.6;
        let a = ang.to_radians();
        (v(x, y, z), v(a.sin(), -a.cos(), -slope).unit())
    }

    /// The solid inside the surface, `grow` wider, between two heights.
    pub fn solid(&self, cfg: &Cfg, grow: f64, z0: f64, z1: f64) -> Manifold {
        let mut p = vec![[0.0, z0], [self.r(z0) + grow, z0]];
        p.extend(self.prof.iter().filter(|q| z0 < q[0] && q[0] < z1).map(|q| [q[1] + grow, q[0]]));
        p.extend([[self.r(z1) + grow, z1], [0.0, z1]]);
        revolve(&section(&p), cfg.seg(96)).translate(self.x, self.y, 0.0)
    }

    /// Bead round the wall at height z, its middle on the surface.
    pub fn bead(&self, cfg: &Cfg, z: f64, r: f64) -> Manifold {
        torus(self.r(z), r, cfg.seg(16), cfg.seg(96)).translate(self.x, self.y, z)
    }

    /// Points about 1.2 mm apart on the surface along a line through [[angle, z], ...], with their normals.
    fn line(&self, pts: &[[f64; 2]]) -> Vec<(V3, V3)> {
        let mut out = vec![self.on(pts[0][0], pts[0][1])];
        for w in pts.windows(2) {
            let (a, b) = (w[0], w[1]);
            let n = ((self.on(b[0], b[1]).0 - self.on(a[0], a[1]).0).len() / 1.2).ceil().max(1.0) as usize;
            out.extend((1..=n).map(|i| i as f64 / n as f64).map(|t| self.on(a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t)));
        }
        out
    }

    /// Creeper along a line on the wall, with a leaf l long at every `every`-th point, left and right in turn.
    pub fn creeper(&self, cfg: &Cfg, pts: &[[f64; 2]], rng: &mut Rng, every: usize, l: f64) -> Manifold {
        let r = cfg.pick(0.6, 0.75);
        let line = self.line(pts);
        let c: Vec<V3> = line.iter().map(|&(p, n)| p + n * (0.2 * r)).collect();
        let mut out = vec![tube(cfg, &c, &vec![r; c.len()], 10)];
        for (i, k) in (1..c.len() - 1).step_by(every).enumerate() {
            let (n, t) = (line[k].1, (c[k + 1] - c[k - 1]).unit());
            let s = n.cross(t).unit() * if i % 2 == 0 { 1.0 } else { -1.0 };
            let g = l * rng.uniform(0.88, 1.12);
            out.push(leaf(cfg, line[k].0 + s * (0.36 * g), n, s + t * 0.5, g, 0.7 * g));
        }
        union(&out)
    }

    /// Cutter for a crack along a line on the wall, `w` wide in the middle and tapering to its last point; it goes about 0.6 mm
    /// into the wall.
    pub fn crack(&self, cfg: &Cfg, pts: &[[f64; 2]], w: f64) -> Manifold {
        let last = (pts.len() - 1) as f64;
        let rs: Vec<f64> = (0..pts.len()).map(|i| 0.5 * w * (1.0 - 0.45 * i as f64 / last)).map(|r| r.max(cfg.pick(0.35, 0.5))).collect();
        // the middle of the tool lies so far outside that every part of the crack is equally deep
        let c: Vec<V3> = pts.iter().zip(&rs).map(|(p, r)| (self.on(p[0], p[1]), r)).map(|((p, n), r)| p + n * (r - 0.6)).collect();
        chain(&c, &rs, cfg.seg(12))
    }

    /// Daisy of radius r painted in relief on the wall.
    pub fn daisy(&self, cfg: &Cfg, ang: f64, z: f64, r: f64, petals: usize) -> Manifold {
        let (p, n) = self.on(ang, z);
        daisy(cfg, p, n, r, petals, 1.0 / self.r(z))
    }
}

/// Open daisy on a surface at p with the outward normal n; `bend`: curvature of the surface in the horizontal direction (0: flat).
/// The petals overlap and are half sunk, so none has a free tip.
pub fn daisy(cfg: &Cfg, p: V3, n: V3, r: f64, petals: usize, bend: f64) -> Manifold {
    let n = n.unit();
    let u = if n[2].abs() < 0.95 { UP.cross(n).unit() } else { v(1.0, 0.0, 0.0) };
    let w = n.cross(u);
    let thick = cfg.pick(0.6, 0.75);
    let wide = (1.25 * PI * 0.62 * r / petals as f64).max(cfg.pick(0.45, 0.6));
    let petal = sphere(1.0, cfg.seg(16)).scale(0.42 * r, wide, thick);
    let mut out: Vec<Manifold> = (0..petals)
        .map(|k| {
            let (s, c) = (2.0 * PI * (k as f64 + 0.25) / petals as f64).sin_cos();
            let (d, x) = (u * c + w * s, 0.62 * r * c);
            place(&petal, M3([d, n.cross(d), n]), p + d * (0.62 * r) - n * (0.5 * bend * x * x))
        })
        .collect();
    let q = p + n * (0.5 * thick);
    out.push(ball(cfg, q[0], q[1], q[2], (0.32 * r).max(0.6), [1.0; 3], 16));
    union(&out)
}

/// Flower on a stem that stands at (x, y) on height z: h to the calyx, r the radius of the blossom, `lean` how far the head
/// stands off the foot. The calyx flares at 45 degrees and carries the petals; two leaves rise from the stem.
#[allow(clippy::too_many_arguments)]
pub fn flower(cfg: &Cfg, x: f64, y: f64, z: f64, h: f64, r: f64, lean: [f64; 2], rng: &mut Rng) -> Manifold {
    let rs = cfg.r_haft(0.9);
    let foot = v(x, y, z - 0.3);
    let at = |t: f64| foot + v(lean[0] * t * t, lean[1] * t * t, (h + 0.3) * t);
    let line: Vec<V3> = linspace(0.0, 1.0, 8).map(at).collect();
    let radii: Vec<f64> = linspace(1.35 * rs, rs, 8).collect();
    let top = line[7];
    let cup = 0.6 * r;
    let mut out = vec![
        chain(&line, &radii, cfg.seg(16)),
        sphere(2.2 * rs, cfg.seg(16)).scale(1.0, 1.0, 0.5).translate(x, y, z),
        lathe(cfg, &[[0.0, rs - cup], [rs, rs - cup], [cup, 0.0], [cup, 0.6], [0.0, 0.6]], top[0], top[1], top[2], 32),
        ball(cfg, top[0], top[1], top[2] + 0.7, 0.42 * r, [1.0, 1.0, 0.75], 24),
    ];
    // petals rise at 40 degrees
    let (n, a0, thick) = (7, rng.uniform(0.0, 2.0 * PI), cfg.pick(0.55, 0.7));
    let (st, ct) = 40f64.to_radians().sin_cos();
    let petal = sphere(1.0, cfg.seg(20)).scale(0.42 * r / ct, 1.25 * PI * 0.62 * r / n as f64, thick);
    for k in 0..n {
        let (s, c) = (a0 + 2.0 * PI * k as f64 / n as f64).sin_cos();
        let side = v(-s, c, 0.0);
        let d = v(c * ct, s * ct, st);
        out.push(place(&petal, M3([d, side, d.cross(side)]), top + v(c, s, 0.0) * (0.6 * r) + UP * (0.2 * r)));
    }
    let yaw = rng.uniform(0.0, 360.0);
    for (t, turn) in [(0.28, 0.0), (0.45, 170.0)] {
        out.push(crate::kits::village_organic::leaf(cfg, at(t), yaw + turn, 40.0, 0.24 * h.min(14.0)));
    }
    union(&out)
}

/// Meadow of nx x ny squares: moss, daisies in the grass and fairy rings of toadstools `rings` [(x, y, r)], all kept off the
/// discs `keep` [(x, y, r)].
pub fn meadow(cfg: &Cfg, nx: f64, ny: f64, rng: &mut Rng, keep: &[[f64; 3]], rings: &[[f64; 3]], daisies: usize) -> Manifold {
    let half = [nx, ny].map(|n| n * crate::kits::village::G / 2.0 - 0.2);
    let mut taken = keep.to_vec();
    taken.extend(rings.iter().map(|&[x, y, r]| [x, y, r + 1.6]));
    let mut out = Vec::new();
    for &[x, y, r] in rings {
        let n = (2.0 * PI * r / 3.0).round().max(5.0);
        let a0 = rng.uniform(0.0, 90.0);
        for k in 0..n as usize {
            let [px, py] = polar(x, y, r, a0 + 360.0 * k as f64 / n);
            out.push(small_toadstool(cfg, px, py, GROUND, rng.uniform(1.4, 2.6), rng.uniform(1.0, 1.35)));
        }
    }
    let mut left = daisies;
    for _ in 0..60 * daisies {
        if left == 0 {
            break;
        }
        let r = rng.uniform(1.4, 2.0);
        let [x, y] = half.map(|h| rng.uniform(-h + r + 0.8, h - r - 0.8));
        if taken.iter().all(|&[a, b, c]| (x - a).hypot(y - b) > c + r) {
            left -= 1;
            taken.push([x, y, r]);
            out.push(daisy(cfg, v(x, y, GROUND + 0.15), UP, r, 6, 0.0));
        }
    }
    out.push(moss_plate(cfg, half[0], half[1], rng, &taken, &[], 24.0 * nx * ny / 4.0, 10.0 * nx * ny / 4.0, [400.0, 300.0], 2.0, 1.8, [1.7, 0.85]));
    union(&out)
}

/// Cup on its saucer, full to just below the rim; r: radius of the rim, z: what the saucer stands on, `ang`: where its handle
/// points (degrees from +X).
pub fn teacup(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, ang: f64) -> Manifold {
    let (w, h) = (cfg.pick(0.6, 0.8), 1.35 * r);
    let cup = lathe(
        cfg,
        &[
            [0.0, -0.2],
            [0.9 * r, -0.2],
            [1.45 * r, 0.55 * r - 0.2],
            [1.45 * r, 0.55 * r + 0.3],
            [0.75 * r, 0.3 * r],
            [r, h],
            [r - w, h],
            [r - w - 0.1, h - 0.4],
            [0.0, h - 0.4],
        ],
        0.0,
        0.0,
        0.0,
        32,
    );
    let hr = cfg.pick(0.4, 0.5);
    let ear = torus(0.42 * r, hr, 10, 20).rotate(90.0, 0.0, 0.0).translate(0.95 * r + 0.25 * r, 0.0, 0.85 * r);
    union(&[cup, ear]).rotate(0.0, 0.0, ang).translate(x, y, z)
}

/// Teapot of radius r with its lid on, standing on z; the spout points toward `ang` (degrees from +X), the handle away from it.
pub fn teapot(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, ang: f64) -> Manifold {
    let q = |p: &[[f64; 2]]| p.iter().map(|a| a.map(|b| b * r)).collect::<Vec<[f64; 2]>>();
    let t = cfg.pick(0.45, 0.6);
    let body = lathe(
        cfg,
        &q(&[
            [0.0, -0.1],
            [0.65, -0.1],
            [0.7, 0.12],
            [0.93, 0.4],
            [1.0, 0.75],
            [0.9, 1.1],
            [0.66, 1.38],
            [0.74, 1.42],
            [0.74, 1.54],
            [0.4, 1.78],
            [0.16, 1.86],
            [0.16, 1.92],
            [0.0, 1.92],
        ]),
        0.0,
        0.0,
        0.0,
        32,
    );
    let on = |p: &[[f64; 2]]| p.iter().map(|&[a, b]| v(a * r, 0.0, b * r)).collect::<Vec<V3>>();
    union(&[
        body,
        ball(cfg, 0.0, 0.0, 2.02 * r, 0.24 * r, [1.0; 3], 16),
        chain(&on(&[[0.8, 0.5], [1.25, 0.85], [1.45, 1.35]]), &[1.6 * t, 1.2 * t, t], cfg.seg(12)),
        chain(&on(&[[-0.7, 1.2], [-1.3, 1.3], [-1.5, 0.95], [-1.3, 0.55], [-0.85, 0.4]]), &[t], cfg.seg(12)),
    ])
    .rotate(0.0, 0.0, ang)
    .translate(x, y, z)
}

/// Round biscuit lying on z, pricked with holes (not on FDM), with a scalloped rim.
pub fn biscuit(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64) -> Manifold {
    let n = (2.0 * PI * r / 1.7).round() as usize;
    let mut out = vec![lathe(cfg, &[[0.0, -0.3], [r - 0.3, -0.3], [r - 0.3, h], [0.0, h]], 0.0, 0.0, 0.0, 48)];
    out.extend((0..n).map(|k| polar(0.0, 0.0, r - 0.55, 360.0 * k as f64 / n as f64)).map(|[a, b]| {
        lathe(cfg, &[[0.0, -0.3], [0.95, -0.3], [0.95, h - 0.15], [0.0, h - 0.15]], a, b, 0.0, 16)
    }));
    let m = union(&out);
    let holes: Vec<Manifold> = if cfg.fdm {
        vec![]
    } else {
        let ring = (0..6).map(|k| polar(0.0, 0.0, 0.5 * r, 60.0 * k as f64)).chain([[0.0, 0.0]]);
        ring.map(|[a, b]| cyl(a, b, h - 0.4, 0.3, 1.0, 12)).collect()
    };
    diff(&m, &holes).translate(x, y, z)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::bounds;

    /// Each part is one closed body within the expected box, at both print targets.
    #[test]
    fn parts_are_one_body() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let rng = &mut Rng::new(1582);
            let wall = Round { x: 1.0, y: 2.0, prof: vec![[0.0, 10.0], [12.0, 14.0], [30.0, 11.0]] };
            let body = wall.solid(cfg, 0.0, 0.0, 30.0);
            let grown = union(&[
                body.clone(),
                wall.creeper(cfg, &[[-20.0, 4.0], [0.0, 14.0], [30.0, 24.0]], rng, 3, 2.6),
                wall.daisy(cfg, 180.0, 14.0, 4.0, 9),
                wall.bead(cfg, 26.0, 0.7),
            ]);
            let cracked = &body - &wall.crack(cfg, &[[90.0, 26.0], [100.0, 20.0], [92.0, 14.0]], 1.8);
            let parts = [
                ("grown", grown, [-14.6, -13.6, 0.0], [16.6, 17.6, 30.0]),
                ("cracked", cracked, [-13.1, -12.1, 0.0], [15.1, 16.1, 30.0]),
                ("flower", flower(cfg, 0.0, 0.0, GROUND, 20.0, 4.6, [1.0, -1.0], rng), [-5.5, -7.5, 0.0], [7.5, 5.5, 27.0]),
                ("meadow", meadow(cfg, 2.0, 2.0, rng, &[[0.0, 4.0, 20.0]], &[[-14.0, -19.0, 3.0]], 6), [-25.3, -25.3, 0.0], [25.3, 25.3, 7.5]),
                ("teacup", teacup(cfg, 0.0, 0.0, 0.0, 1.6, 0.0), [-2.5, -2.5, -0.3], [3.3, 2.5, 2.8]),
                ("teapot", teapot(cfg, 0.0, 0.0, 0.0, 2.2, 0.0), [-4.0, -2.3, -0.3], [4.0, 2.3, 5.2]),
                ("biscuit", biscuit(cfg, 0.0, 0.0, 0.0, 3.2, 0.9), [-3.8, -3.8, -0.3], [3.8, 3.8, 0.9]),
            ];
            for (name, m, low, high) in parts {
                m.status().unwrap();
                let bodies = m.decompose().iter().filter(|b| b.volume() > 0.01).count();
                assert_eq!(bodies, 1, "{name}, fdm {fdm}: loose parts");
                let b = bounds(&m);
                assert!((0..3).all(|i| b[i] > low[i] - 0.02 && b[i + 3] < high[i] + 0.02), "{name}, fdm {fdm}: {b:?}");
            }
            // what is cut or added is there, and the crack does not go through a wall 2.4 mm thick
            let groove = &body - &(&body - &wall.crack(cfg, &[[90.0, 26.0], [100.0, 20.0], [92.0, 14.0]], 1.8));
            assert!(groove.volume() > 3.0, "crack, fdm {fdm}");
            let inner = &groove ^ &wall.solid(cfg, -1.2, 0.0, 30.0);
            assert!(inner.is_empty() || inner.volume() < 1e-3, "deep crack, fdm {fdm}");
        }
    }
}

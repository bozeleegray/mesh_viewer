//! Sunken Reef Town (#1561), what ships leave behind: helm, bell, heap of coins, amphora, figurehead, broken planked hull. (Rust only)
use crate::geom::{linspace, v, V3};
use crate::kits::river::boat_body;
use crate::kits::underdark::{ball, lathe};
use crate::kits::village::{at, bx, chain, cylinder, diff, hull, sphere, torus, union};
use crate::rng::Rng;
use crate::{Cfg, Manifold};
use std::f64::consts::PI;

/// Ship's wheel in the plane y = 0 round the origin: rim of radius r, eight spokes with grips that end at 1.42 r.
pub fn helm(cfg: &Cfg, r: f64) -> Manifold {
    let t = cfg.pick(0.5, 0.65);
    let s = cfg.seg(14);
    let mut out = vec![
        torus(r, 1.35 * t, 12, cfg.seg(48)).rotate(90.0, 0.0, 0.0),
        cylinder(2.8 * t, 0.26 * r, 0.26 * r, cfg.seg(24)).translate(0.0, 0.0, -1.4 * t).rotate(90.0, 0.0, 0.0),
    ];
    for k in 0..8 {
        let (sn, c) = (PI * f64::from(k) / 4.0).sin_cos();
        let p = |q: f64| v(q * r * c, 0.0, q * r * sn);
        out.push(chain(&[p(0.1), p(1.12), p(1.28), p(1.42)], &[t, t, 1.3 * t, t], s));
    }
    union(&out)
}

/// Ship's bell of radius r at its mouth, standing on z = 0; about 2.3 r high with its ring.
pub fn bell(cfg: &Cfg, r: f64) -> Manifold {
    let q = |a: f64, b: f64| [a * r, b * r];
    let t = cfg.pick(0.4, 0.5);
    let body = [q(0.0, -0.1), q(1.0, -0.1), q(1.0, 0.12), q(0.8, 0.4), q(0.7, 1.0), q(0.6, 1.4), q(0.36, 1.68), q(0.0, 1.76)];
    union(&[
        lathe(cfg, &body, 0.0, 0.0, 0.0, 40),
        torus(0.72 * r, t, 10, cfg.seg(40)).translate(0.0, 0.0, 0.95 * r),
        torus(0.24 * r, t, 10, 20).rotate(90.0, 0.0, 0.0).translate(0.0, 0.0, 1.9 * r),
    ])
}

/// Heap of coins of radius r on z: a low mound with coins that lie on it at all angles.
pub fn coins(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, rng: &mut Rng) -> Manifold {
    let h = 0.5 * r;
    let c = cfg.pick(0.85, 1.0);
    let mut out = vec![lathe(cfg, &[[0.0, -0.4], [r, -0.4], [0.72 * r, 0.55 * h], [0.3 * r, 0.95 * h], [0.0, h]], 0.0, 0.0, 0.0, 28)];
    let n = (2.2 * (r / c).powi(2)) as usize;
    let coin = cylinder(cfg.pick(0.5, 0.7), c, c, cfg.seg(16));
    for i in 0..n {
        let q = 0.95 * ((i as f64 + 0.5) / n as f64).sqrt();
        let (s, co) = (2.39996 * i as f64).sin_cos();
        let up = h * (1.0 - q.powf(1.4)) - 0.15;
        let tilt = 38.0 * q + rng.uniform(-14.0, 14.0);
        // the coin leans with the slope
        out.push(coin.rotate(0.0, tilt, (2.39996 * i as f64).to_degrees()).translate(q * r * co, q * r * s, up));
    }
    union(&out).translate(x, y, z)
}

/// Amphora of radius r and height h with two handles; its foot is at the origin, sunk 0.4 mm.
pub fn amphora(cfg: &Cfg, r: f64, h: f64) -> Manifold {
    let t = cfg.pick(0.45, 0.6);
    let n = (0.36 * r).max(cfg.pick(0.6, 0.8));
    let body = [[0.0, -0.4], [0.42 * r, -0.4], [0.5 * r, 0.06 * h], [0.94 * r, 0.42 * h], [r, 0.54 * h], [0.8 * r, 0.7 * h], [n, 0.8 * h], [n, 0.93 * h], [n + 0.35, 0.96 * h], [n + 0.35, h], [0.0, h]];
    let mut out = vec![lathe(cfg, &body, 0.0, 0.0, 0.0, 32)];
    for k in [-1.0, 1.0] {
        let p = |x: f64, z: f64| v(k * x, 0.0, z * h);
        out.push(chain(&[p(0.6 * n, 0.9), p(0.85 * r, 0.88), p(0.95 * r, 0.76), p(0.75 * r, 0.64)], &[t], cfg.seg(12)));
    }
    union(&out)
}

/// Figurehead: a woman with streaming hair who leans out of a scroll. She looks to +X with her arms at her sides; the scroll is
/// at the origin, her crown 17 mm along X and 9 mm up.
pub fn figurehead(cfg: &Cfg) -> Manifold {
    let s = cfg.seg(24);
    let t = cfg.pick(0.5, 0.65);
    let o = |x: f64, y: f64, z: f64, r: f64, k: [f64; 3]| ball(cfg, x, y, z, r, k, 24);
    let mut out = vec![
        // skirt that ends in the scroll
        chain(&[v(-1.4, 0.0, 1.4), v(1.4, 0.0, 0.4), v(5.0, 0.0, 1.8), v(8.6, 0.0, 3.8)], &[1.5, 2.1, 2.5, 2.0], s),
        torus(1.5, 0.8, 12, s).rotate(90.0, 0.0, 0.0).translate(-1.6, 0.0, 2.6),
        // trunk, bosom, neck, head
        chain(&[v(8.4, 0.0, 3.8), v(12.0, 0.0, 5.8)], &[1.75, 2.0], s),
        hull(&[o(12.2, -1.7, 6.3, 1.15, [1.0; 3]), o(12.2, 1.7, 6.3, 1.15, [1.0; 3])]),
        o(13.0, -0.85, 5.1, 1.0, [1.0; 3]),
        o(13.0, 0.85, 5.1, 1.0, [1.0; 3]),
        chain(&[v(12.4, 0.0, 6.4), v(14.6, 0.0, 8.6)], &[0.95, 0.9], s),
        o(15.4, 0.0, 9.6, 1.65, [1.0, 0.86, 1.1]),
        // nose, chin, wreath
        o(17.0, 0.0, 9.4, 0.4, [1.0, 0.8, 1.3]),
        o(16.2, 0.0, 8.4, 0.7, [1.0; 3]),
        torus(1.5, t, 10, s).rotate(0.0, -28.0, 0.0).translate(15.1, 0.0, 10.4),
    ];
    for k in [-1.0, 1.0] {
        // arms held back
        out.push(chain(&[v(12.0, 2.3 * k, 6.2), v(8.8, 2.7 * k, 4.2), v(5.8, 2.3 * k, 3.4)], &[0.85, 0.75, 0.65], s));
        // folds of the skirt
        for (a, b) in [(1.0, 0.4), (2.0, 1.4)] {
            out.push(chain(&[v(7.6, a * 0.8 * k, 4.6 - 0.5 * a), v(4.6, a * 1.05 * k, 3.4 - 0.4 * b), v(1.4, a * 0.9 * k, 1.9 - 0.4 * b)], &[t], cfg.seg(12)));
        }
        // locks that stream back along the neck and the shoulders
        for (i, y) in [0.45, 1.15].into_iter().enumerate() {
            let e = i as f64;
            out.push(chain(&[v(14.8, y * k, 10.9 - 0.5 * e), v(13.2, (y + 0.4) * k, 9.6 - 0.8 * e), v(11.4, (y + 0.3) * k, 7.7 - 0.3 * e), v(9.4, (y + 0.7) * k, 5.9 - 0.3 * e)], &[0.95, 0.85, 0.75, t], cfg.seg(14)));
        }
    }
    union(&out)
}

/// Hull of a ship that lies on z0 with its bow to +X, middle at the origin: length l, beam b, gunwale at z1, planks `wall` thick.
pub struct Wreck {
    pub l: f64,
    pub b: f64,
    pub z0: f64,
    pub z1: f64,
    pub wall: f64,
}

impl Wreck {
    /// Half the beam at a height, amidships.
    pub fn half(&self, z: f64) -> f64 {
        0.5 * self.b * (0.8 + 0.2 * (z - self.z0) / (self.z1 - self.z0))
    }

    /// The room `off` inside the outline, from `off` above the bottom, open at the top.
    pub fn room(&self, off: f64) -> Manifold {
        boat_body(self.l, self.b, self.z0, self.z1, off)
    }

    /// Hull with seams between its strakes, `strake` high, and frames inside every `pitch` mm that reach `deep` into the room and
    /// end level at the height `beam`: a deck rests on them.
    pub fn solid(&self, cfg: &Cfg, strake: f64, pitch: f64, deep: f64, beam: f64) -> Manifold {
        let body = boat_body(self.l, self.b, self.z0, self.z1, 0.0);
        let g = cfg.pick(0.22, 0.34);
        let (hx, hy) = (self.l, self.b);
        let n = ((self.z1 - self.z0) / strake) as usize;
        let seams: Vec<Manifold> = (1..=n).map(|k| self.z0 + strake * k as f64).filter(|z| *z < self.z1 - 1.0).map(|z| bx(-hx, hx, -hy, hy, z - g, z + g)).collect();
        // the seams go 0.5 mm into the planks
        let core = hull(&[boat_body(self.l - 1.0, self.b - 1.0, self.z0, self.z1 + 0.01, 0.0)]);
        let shell = diff(&body, &[&union(&seams) - &core, self.room(self.wall)]);
        let half = 0.5 * self.l - 4.0;
        let m = (2.0 * half / pitch).round() as usize;
        let bars: Vec<Manifold> = linspace(-half, half, m + 1).map(|x| bx(x - 1.2, x + 1.2, -hy, hy, self.z0, beam)).collect();
        // the floor between them stays level
        let clear = boat_body(self.l, self.b, self.z0 - deep, self.z1, self.wall + deep);
        let frames = &(&union(&bars) ^ &boat_body(self.l - 1.0, self.b - 1.0, self.z0, self.z1, 0.0)) - &clear;
        union(&[shell, frames])
    }

    /// Plate that fits into the hull from above with `gap` round it, between two heights.
    pub fn deck(&self, gap: f64, z: f64, top: f64) -> Manifold {
        &self.room(self.wall + gap) ^ &bx(-self.l, self.l, -self.b, self.b, z, top)
    }
}

/// Cutters for the seams between deck planks along X, `w` wide, in a level top at z.
pub fn deck_seams(cfg: &Cfg, [x0, x1, y0, y1]: [f64; 4], z: f64, w: f64, rng: &mut Rng) -> Vec<Manifold> {
    let g = cfg.pick(0.2, 0.32);
    let n = ((y1 - y0) / w).round().max(1.0) as usize;
    let mut out = Vec::new();
    for i in 0..=n {
        let y = y0 + (y1 - y0) * i as f64 / n as f64;
        out.push(bx(x0, x1, y - g, y + g, z - 0.5, z + 1.0));
        if i < n {
            // butt joints
            for _ in 0..2 {
                let x = rng.uniform(x0 + 3.0, x1 - 3.0);
                out.push(bx(x - g, x + g, y, y + (y1 - y0) / n as f64, z - 0.5, z + 1.0));
            }
        }
    }
    out
}

/// Broken mast that stands on z = 0, h high, with splinters at its top and an iron band.
pub fn mast_stump(cfg: &Cfg, r: f64, h: f64) -> Manifold {
    let s = cfg.seg(28);
    let mut out = vec![cylinder(h + 0.4, r, 0.92 * r, s).translate(0.0, 0.0, -0.4), torus(r, cfg.pick(0.5, 0.65), 12, s).translate(0.0, 0.0, 0.45 * h), torus(r, cfg.pick(0.5, 0.65), 12, s).translate(0.0, 0.0, 0.8)];
    for k in 0..6 {
        let (sn, c) = (PI * f64::from(k) / 3.0).sin_cos();
        let l = [4.4, 2.2, 3.4, 1.6, 5.2, 2.8][k as usize];
        let p: V3 = v(0.55 * r * c, 0.55 * r * sn, h - 0.6);
        out.push(chain(&[p, p + v(0.1 * r * c, 0.1 * r * sn, 0.6 + l)], &[0.42 * r, cfg.pick(0.35, 0.5)], cfg.seg(10)));
    }
    out.push(at(&sphere(0.8 * r, s).scale(1.0, 1.0, 0.4), v(0.0, 0.0, h)));
    union(&out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::bounds;

    fn bodies(m: &Manifold) -> usize {
        m.decompose().iter().filter(|b| b.volume() > 0.01).count()
    }

    /// Each part is one closed body within the box its description gives.
    #[test]
    fn parts_are_one_body() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let rng = &mut Rng::new(1580);
            for (name, m, low, high) in [
                ("helm", helm(cfg, 4.0), [-6.4, -1.0, -6.4], [6.4, 1.0, 6.4]),
                ("bell", bell(cfg, 2.4), [-2.5, -2.5, -0.3], [2.5, 2.5, 5.8]),
                ("coins", coins(cfg, 0.0, 0.0, 0.0, 4.0, rng), [-5.0, -5.0, -1.1], [5.0, 5.0, 3.2]),
                ("amphora", amphora(cfg, 2.0, 8.0), [-2.6, -2.1, -0.5], [2.6, 2.1, 8.1]),
                ("figurehead", figurehead(cfg), [-4.0, -3.8, -1.8], [17.6, 3.8, 12.2]),
                ("mast", mast_stump(cfg, 2.4, 16.0), [-3.1, -3.1, -0.5], [3.1, 3.1, 22.0]),
            ] {
                m.status().unwrap();
                assert_eq!(bodies(&m), 1, "{name}, fdm {fdm}: loose parts");
                let b = bounds(&m);
                assert!((0..3).all(|i| b[i] > low[i] - 0.02 && b[i + 3] < high[i] + 0.02), "{name}, fdm {fdm}: {b:.2?}");
            }
        }
    }

    /// The hull is whole, and the deck goes in from above, rests on the frames and clears the planks.
    #[test]
    fn deck_fits_the_hull() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let w = Wreck { l: 60.0, b: 30.0, z0: 1.0, z1: 42.0, wall: 2.6 };
            let m = w.solid(cfg, 4.2, 9.0, 2.4, 34.0);
            assert_eq!(bodies(&m), 1, "fdm {fdm}");
            // clear of the bow, which narrows from x = 13.5
            let floor = bx(-14.0, 14.0, -7.0, 7.0, 3.7, 33.0);
            assert!((&m ^ &floor).is_empty(), "fdm {fdm}: the floor is not level");
            let deck = w.deck(0.4, 34.0, 36.4);
            assert!((&m ^ &deck).volume() < 1e-6, "fdm {fdm}: deck cuts the hull");
            assert!((&m ^ &deck.translate(0.0, 0.0, 6.0)).volume() < 1e-6, "fdm {fdm}: deck does not go in from above");
            assert!((&m ^ &deck.translate(0.0, 0.0, -0.2)).volume() > 1.0, "fdm {fdm}: deck rests on nothing");
        }
    }
}

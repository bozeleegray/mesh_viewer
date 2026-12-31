//! Feywild Court (#1582), sugar and gingerbread: piped icing, drips, gumdrops, peppermints, hearts, lollipops, candy canes, wafer tiles,
//! gingerbread people, whipped cream, and the tiers of a cake. (Rust only)
//!
//! What lies on a wall is placed by its point and outward normal (`Face`, as in `kits::reef_growth`), so the same parts serve flat
//! walls and cake tiers.
use crate::geom::{linspace, v, UP, V3};
use crate::kits::reef_growth::{bead, facing, on_squarish, squarish, Face};
use crate::kits::underdark::{ball, lathe};
use crate::kits::village::{at, bx, chain, cylinder, diff, hull, place, sphere, torus, union, warped_column};
use crate::rng::Rng;
use crate::{Cfg, Manifold};
use std::f64::consts::PI;

/// The wall y = 0 that looks to -Y, x along it.
pub fn flat(x: f64, z: f64) -> (V3, V3) {
    (v(x, 0.0, z), v(0.0, -1.0, 0.0))
}

/// Icing that runs down a wall from the height z: a bead through the places `us` with a drip `drip` long at most below each. The bead is
/// closed to a ring if `ring`.
pub fn drips(cfg: &Cfg, on: Face, us: &[f64], z: f64, drip: f64, ring: bool, rng: &mut Rng) -> Manifold {
    let r = cfg.pick(0.95, 1.1);
    let mut line: Vec<[f64; 2]> = us.iter().map(|&u| [u, z]).collect();
    if ring {
        line.push([us[0] + 360.0, z]);
    }
    let mut out = vec![bead(cfg, on, &line, 1.15 * r)];
    for (i, &u) in us.iter().enumerate() {
        // long and short drips in turn
        let l = drip * if i % 2 == 0 { rng.uniform(0.7, 1.0) } else { rng.uniform(0.3, 0.55) };
        out.push(bead(cfg, on, &[[u, z], [u, z - l]], r));
        let (p, n) = on(u, z - l);
        out.push(at(&sphere(1.2 * r, cfg.seg(14)), p + n * (0.1 * r)));
    }
    union(&out)
}

/// Gumdrop of radius r on a surface, 1.3 r high.
pub fn gumdrop(cfg: &Cfg, p: V3, n: V3, r: f64) -> Manifold {
    place(&lathe(cfg, &[[0.0, -0.3], [r, -0.3], [r, 0.25 * r], [0.85 * r, 0.8 * r], [0.5 * r, 1.2 * r], [0.0, 1.3 * r]], 0.0, 0.0, 0.0, 22), facing(n), p)
}

/// Peppermint of radius r lying on a surface: a disc with a raised rim and six arms that whirl round its middle.
pub fn peppermint(cfg: &Cfg, p: V3, n: V3, r: f64) -> Manifold {
    let t = cfg.pick(0.32, 0.45);
    let mut out = vec![cylinder(1.1, r, r, cfg.seg(40)).translate(0.0, 0.0, -0.4), torus(r - 0.8 * t, t, 10, cfg.seg(40)).translate(0.0, 0.0, 0.7)];
    for k in 0..6 {
        let line = linspace(0.0, 1.0, 7).map(|q| {
            let (s, c) = (PI * f64::from(k) / 3.0 + 1.1 * q).sin_cos();
            v(q * (r - t) * c, q * (r - t) * s, 0.7)
        });
        out.push(chain(&line.collect::<Vec<_>>(), &[t], cfg.seg(10)));
    }
    place(&union(&out), facing(n), p)
}

/// Heart of the half width r piped on a surface, filled, its point down.
pub fn heart(cfg: &Cfg, p: V3, n: V3, r: f64) -> Manifold {
    let c = cfg.pick(0.6, 0.8);
    let lobe = |k: f64| hull(&[ball(cfg, 0.48 * k * r, 0.35 * r, 0.0, 0.52 * r, [1.0, 1.0, c / (0.52 * r)], 24), ball(cfg, 0.0, -0.85 * r, 0.0, 0.16 * r + 0.2, [1.0, 1.0, 0.9 * c / (0.16 * r + 0.2)], 14)]);
    place(&union(&[lobe(-1.0), lobe(1.0)]), facing(n), p)
}

/// Lollipop that stands at p, its disc of radius r at the height h looking to -Y turned by `ang`: a spiral on both sides.
pub fn lollipop(cfg: &Cfg, p: V3, h: f64, r: f64, ang: f64) -> Manifold {
    let t = cfg.pick(0.38, 0.5);
    let half = cfg.pick(0.9, 1.0);
    let c = v(0.0, 0.0, h);
    let mut out = vec![
        chain(&[v(0.0, 0.0, -0.4), c], &[cfg.pick(0.8, 1.0)], cfg.seg(16)),
        ball(cfg, 0.0, 0.0, 0.0, 1.9, [1.0, 1.0, 0.5], 18),
        at(&cylinder(2.0 * half, r, r, cfg.seg(40)).translate(0.0, 0.0, -half).rotate(90.0, 0.0, 0.0), c),
        at(&torus(r - 0.1, half, 12, cfg.seg(40)).rotate(90.0, 0.0, 0.0), c),
    ];
    for side in [-1.0, 1.0] {
        let line = linspace(0.0, 1.0, 40).map(|q| {
            let (s, co) = (2.0 * PI * 2.2 * q).sin_cos();
            c + v(q * r * co, side * half, q * r * s)
        });
        out.push(chain(&line.collect::<Vec<_>>(), &[t], cfg.seg(10)));
    }
    at(&union(&out).rotate(0.0, 0.0, ang), p)
}

/// Stick of candy of radius r along the points, with two stripes wound round it, one turn every `pitch` mm.
pub fn striped(cfg: &Cfg, pts: &[V3], r: f64, pitch: f64) -> Manifold {
    let s = cfg.seg(20);
    let t = cfg.pick(0.3, 0.42);
    let mut out = vec![chain(pts, &[r], s)];
    // frames carried along the line, so that the stripes do not jump at a bend
    let mut side = { facing(pts[1] - pts[0]).0[0] };
    let mut lines = [Vec::new(), Vec::new()];
    let mut run = 0.0;
    for (i, w) in pts.windows(2).enumerate() {
        let l = (w[1] - w[0]).len();
        let d = (w[1] - w[0]) / l;
        side = side.perp(d).unit();
        let up = d.cross(side);
        let n = (l / (pitch / 12.0)).ceil().max(1.0) as usize;
        for j in usize::from(i > 0)..=n {
            let q = l * j as f64 / n as f64;
            let a = 2.0 * PI * (run + q) / pitch;
            for (k, line) in lines.iter_mut().enumerate() {
                let (sn, c) = (a + PI * k as f64).sin_cos();
                line.push(w[0] + d * q + (side * c + up * sn) * (r - 0.1 * t));
            }
        }
        run += l;
    }
    out.extend(lines.iter().map(|line| chain(line, &[t], cfg.seg(8))));
    union(&out)
}

/// Points of a candy cane that stands at p, h high; its hook opens toward `ang` (degrees from +X) and has the radius q.
pub fn cane_line(p: V3, h: f64, q: f64, ang: f64) -> Vec<V3> {
    let (s, c) = ang.to_radians().sin_cos();
    let d = v(c, s, 0.0);
    let mid = p + d * q + UP * (h - q);
    let mut out = vec![p - UP * 0.4];
    out.extend(linspace(180.0, -20.0, 9).map(|a: f64| mid + d * (q * a.to_radians().cos()) + UP * (q * a.to_radians().sin())));
    out
}

/// Wafer tile w wide and l long on the plane z = 0, its lower edge at y = 0: 1.2 mm thick there, thin at the top, with a grid pressed in.
pub fn wafer(cfg: &Cfg, w: f64, l: f64) -> Manifold {
    let g = cfg.pick(0.2, 0.32);
    let hw = 0.5 * w - 0.12;
    let body = hull(&[bx(-hw, hw, 0.0, 0.3, -0.5, 1.2), bx(-hw, hw, l - 0.01, l, -0.5, 0.25)]);
    let mut cuts: Vec<Manifold> = [-0.17, 0.17].map(|q| bx(q * w - g, q * w + g, 0.5, 0.72 * l, 0.75, 2.0)).into();
    cuts.push(bx(-hw - 1.0, hw + 1.0, 0.36 * l - g, 0.36 * l + g, 0.6, 2.0));
    diff(&body, &cuts)
}

/// Slope of a roof in wafer tiles: x from -half to half, y up the slope from 0 to `len`, its normal +Z. Every second row is set off
/// by half a tile, and the ends are cut straight.
pub fn wafers(cfg: &Cfg, half: f64, len: f64) -> Manifold {
    let rows = (len / 4.2).round().max(1.0) as usize;
    let l = len / rows as f64;
    let cols = (2.0 * half / 4.6).round().max(1.0) as usize;
    let w = 2.0 * half / cols as f64;
    let tile = wafer(cfg, w, l + 0.4);
    let mut out = vec![bx(-half, half, 0.0, len, -0.5, 0.15)];
    for i in 0..rows {
        let shift = if i % 2 == 0 { 0.5 } else { 0.0 };
        let extra = usize::from(i % 2 == 1);
        out.extend((0..cols + extra).map(|k| tile.translate(-half + w * (k as f64 + shift), l * i as f64, 0.0)));
    }
    &union(&out) ^ &bx(-half, half, 0.0, len, -1.0, 3.0)
}

/// Gingerbread person h tall in the plane y = 0, its feet at z = 0 and its face to -Y, `t` thick: icing at cuffs, eyes, a smile and
/// buttons. `arms`: how far its right and left hand are raised (-1 down, 1 up). Sunk into a wall it is a relief.
pub fn ginger(cfg: &Cfg, h: f64, t: f64, arms: [f64; 2]) -> Manifold {
    let k = h / 12.0;
    let s = cfg.seg(24);
    let puck = |x: f64, z: f64, r: f64| {
        // rounded edge
        let c = |r: f64, d: f64| cylinder(2.0 * d, r, r, s).translate(0.0, 0.0, -d).rotate(90.0, 0.0, 0.0).translate(x * k, 0.0, z * k);
        hull(&[c(r * k, 0.5 * t - 0.25), c(r * k - 0.25, 0.5 * t)])
    };
    let mut out = vec![puck(0.0, 9.6, 2.4), hull(&[puck(0.0, 6.6, 1.7), puck(0.0, 4.6, 1.95)])];
    let hands = [-1.0, 1.0].map(|q| [4.0 * q, 6.2 + 2.3 * arms[usize::from(q > 0.0)]]);
    for (q, hand) in [-1.0, 1.0].into_iter().zip(hands) {
        out.push(hull(&[puck(1.1 * q, 6.7, 1.15), puck(hand[0], hand[1], 1.1)]));
        out.push(hull(&[puck(0.85 * q, 4.2, 1.2), puck(1.7 * q, 1.2, 1.2)]));
    }
    let y = -0.5 * t;
    let dot = |x: f64, z: f64, r: f64| at(&sphere(r.max(cfg.pick(0.32, 0.45)), 14), v(x * k, y, z * k));
    let line = |a: &[[f64; 2]]| chain(&a.iter().map(|p| v(p[0] * k, y, p[1] * k)).collect::<Vec<_>>(), &[cfg.pick(0.26, 0.4)], 10);
    out.extend([dot(-0.85, 10.2, 0.34 * k), dot(0.85, 10.2, 0.34 * k), dot(0.0, 6.8, 0.4 * k), dot(0.0, 5.2, 0.4 * k)]);
    out.push(line(&[[-1.1, 9.1], [-0.5, 8.6], [0.5, 8.6], [1.1, 9.1]]));
    for q in [-1.0, 1.0] {
        out.push(line(&[[0.75 * q, 1.7], [1.5 * q, 2.1], [2.5 * q, 1.7]]));
    }
    union(&out)
}

/// Peak of whipped cream piped on z: radius r, height h, with eight ridges that wind upward to a tip. For a dollop with a narrow
/// foot and a bent tip see `fey_sweets::dollop`.
pub fn cream(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64) -> Manifold {
    let tip = cfg.pick(0.5, 0.7);
    let f = |a: f64, q: f64| {
        let t = q / h;
        let body = (r * (1.0 - t.max(0.0)).powf(0.8) * (1.0 + 0.1 * (3.0 * 2.0 * PI * t).cos())).max(tip);
        body * (1.0 + 0.13 * (8.0 * a - 300.0 * t).to_radians().cos())
    };
    let (step, nt) = if cfg.draft { (0.8, 40) } else { (0.3, 120) };
    let nz = (h / step).ceil() as usize + 2;
    let top = at(&sphere(1.15 * tip, 12), v(0.0, 0.0, h));
    union(&[warped_column(f, -0.4, h, nz, nt), top]).translate(x, y, z)
}

/// Tier of a cake: an upright wall whose plan is a rounded rectangle with the half sizes `half` round `mid`; n: how square it is.
/// Places on it are given by their angle (0 = front, 90 = +X).
pub struct Tier {
    pub mid: [f64; 2],
    pub half: [f64; 2],
    pub n: f64,
}

impl Tier {
    pub fn on(&self, ang: f64, z: f64) -> (V3, V3) {
        on_squarish(self.mid, self.half, self.n, ang, z)
    }

    /// The tier `grow` wider between two heights.
    pub fn solid(&self, cfg: &Cfg, grow: f64, z0: f64, z1: f64) -> Manifold {
        let half = self.half.map(|h| h + grow);
        let nt = if cfg.draft { 120 } else { 360 };
        warped_column(|a, _| squarish(half, self.n, a + 90.0), z0, z1, 2, nt).translate(self.mid[0], self.mid[1], 0.0)
    }

    /// Angles of an even number of places about `gap` mm apart round the wall, the first at the front.
    pub fn places(&self, gap: f64) -> Vec<f64> {
        let m = 720;
        let mut run = vec![0.0];
        for i in 0..m {
            let p = |i: usize| self.on(0.5 * i as f64, 0.0).0;
            run.push(run[i] + (p(i + 1) - p(i)).len());
        }
        let n = 2 * (run[m] / gap / 2.0).round().max(2.0) as usize;
        let degrees: Vec<f64> = (0..=m).map(|i| 0.5 * i as f64).collect();
        (0..n).map(|k| crate::geom::interp(run[m] * k as f64 / n as f64, &run, &degrees)).collect()
    }

    /// Bead of cream round the wall at the height z.
    pub fn bead(&self, cfg: &Cfg, z: f64, r: f64) -> Manifold {
        let mut line: Vec<[f64; 2]> = self.places(2.0).into_iter().map(|a| [a, z]).collect();
        line.push([360.0, z]);
        bead(cfg, &|a, z| self.on(a, z), &line, r)
    }

    /// Row of cream shells round the wall at the height z, r in radius.
    pub fn shells(&self, cfg: &Cfg, z: f64, r: f64) -> Manifold {
        let one = |a: f64| {
            let (p, _) = self.on(a, z);
            ball(cfg, p[0], p[1], z, r, [1.0, 1.0, 0.85], 16)
        };
        union(&self.places(1.55 * r).into_iter().map(one).collect::<Vec<_>>())
    }

    /// Icing that covers the edge at the height z and runs down.
    pub fn drips(&self, cfg: &Cfg, z: f64, drip: f64, gap: f64, rng: &mut Rng) -> Manifold {
        drips(cfg, &|a, z| self.on(a, z), &self.places(gap), z, drip, true, rng)
    }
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
            let rng = &mut Rng::new(1595);
            let o = V3::splat(0.0);
            let front = v(0.0, -1.0, 0.0);
            let tier = Tier { mid: [0.0, 0.0], half: [20.0, 12.0], n: 4.0 };
            let us: Vec<f64> = linspace(-10.0, 10.0, 9).collect();
            for (name, m, low, high) in [
                ("drips", drips(cfg, &flat, &us, 0.0, 6.0, false, rng), [-11.4, -1.6, -7.5], [11.4, 1.4, 1.4]),
                ("gumdrop", gumdrop(cfg, o, front, 1.5), [-1.5, -2.0, -1.5], [1.5, 0.4, 1.5]),
                ("peppermint", peppermint(cfg, o, front, 3.0), [-3.2, -1.3, -3.2], [3.2, 0.5, 3.2]),
                ("heart", heart(cfg, o, front, 2.5), [-2.6, -0.9, -3.0], [2.6, 0.9, 2.3]),
                ("lollipop", lollipop(cfg, o, 14.0, 4.0, 0.0), [-5.1, -2.0, -1.5], [5.1, 2.0, 19.1]),
                ("cane", striped(cfg, &cane_line(o, 14.0, 2.6, 0.0), 1.1, 5.0), [-1.6, -1.6, -2.0], [6.9, 1.6, 15.7]),
                ("wafers", wafers(cfg, 12.0, 20.0), [-12.0, 0.0, -0.51], [12.0, 20.0, 1.3]),
                ("ginger", ginger(cfg, 12.0, 2.4, [1.0, -0.6]), [-5.2, -1.7, -0.1], [5.2, 1.3, 12.1]),
                ("cream", cream(cfg, 0.0, 0.0, 0.0, 3.0, 6.0), [-3.9, -3.9, -0.5], [3.9, 3.9, 7.0]),
                ("tier", union(&[tier.solid(cfg, 0.0, 0.0, 12.0), tier.drips(cfg, 11.5, 5.0, 3.0, rng), tier.bead(cfg, 5.0, 0.8), tier.shells(cfg, 0.8, 1.2)]), [-21.6, -13.6, -0.5], [21.6, 13.6, 13.0]),
            ] {
                m.status().unwrap();
                assert_eq!(bodies(&m), 1, "{name}, fdm {fdm}: loose parts");
                let b = bounds(&m);
                assert!((0..3).all(|i| b[i] > low[i] - 0.02 && b[i + 3] < high[i] + 0.02), "{name}, fdm {fdm}: {b:.2?}");
            }
        }
    }
}

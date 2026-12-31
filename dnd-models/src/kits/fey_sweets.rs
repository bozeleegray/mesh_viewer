//! Feywild Court (#1582), sweets: icing, gumdrops, peppermints, lollipops, candy canes, whipped cream, gingerbread guards in the
//! making, copper kettles, baking molds. (Rust only)
use crate::geom::{linspace, v, M3, V3};
use crate::kits::candy::stout_ops;
use crate::kits::gingerbread::{arc, eye, strokes, trim, Cookie, P2};
use crate::kits::reef_growth::facing;
use crate::kits::underdark::{ball, lathe, profile, rock};
use crate::kits::village::{bx, chain, cyl_y, diff, hull, place, torus, union, warped_column};
use crate::sdf::add;
use crate::{Cfg, Manifold};
use std::f64::consts::PI;

/// Garland of icing on an upright face (the frame of `village::on_face`), from x0 to x1 in `n` sags `sag` deep below z.
pub fn swags(cfg: &Cfg, [x0, x1]: [f64; 2], z: f64, n: usize, sag: f64, r: f64) -> Manifold {
    let k = 8 * n;
    let line: Vec<V3> = (0..=k)
        .map(|i| i as f64 / k as f64)
        .map(|t| v(x0 + (x1 - x0) * t, -0.15 * r, z - sag * (PI * n as f64 * t).sin().abs()))
        .collect();
    chain(&line, &[r], cfg.seg(14))
}

/// Gumdrop of radius r on a surface at p with the outward normal n, 1.25 r high.
pub fn gum(cfg: &Cfg, p: V3, n: V3, r: f64) -> Manifold {
    let m = lathe(cfg, &[[0.0, -0.4], [r, -0.4], [r, 0.2 * r], [0.82 * r, 0.8 * r], [0.5 * r, 1.15 * r], [0.0, 1.25 * r]], 0.0, 0.0, 0.0, 24);
    place(&m, facing(n), p)
}

/// Round peppermint of radius r on a surface: a flat disc with six curved stripes in relief.
pub fn peppermint(cfg: &Cfg, p: V3, n: V3, r: f64) -> Manifold {
    let t = 0.9;
    let s = cfg.pick(0.32, 0.5);
    let mut m = vec![lathe(cfg, &[[0.0, -0.4], [r - 0.2, -0.4], [r, 0.2], [r - 0.35, t], [0.0, t]], 0.0, 0.0, 0.0, 40)];
    for k in 0..cfg.choose(6, 4) {
        let a0 = 2.0 * PI * f64::from(k) / f64::from(cfg.choose(6, 4));
        let line = linspace(0.0, 1.0, 5).map(|q| {
            let (sn, c) = (a0 + 0.9 * q).sin_cos();
            v(0.78 * r * q * c, 0.78 * r * q * sn, t)
        });
        m.push(chain(&line.collect::<Vec<_>>(), &[s], 10));
    }
    place(&union(&m), facing(n), p)
}

/// Lollipop in the plane y = 0 with its middle at the origin: a disc of radius r and thickness t with a spiral on both sides, on a
/// stick that reaches `stick` below the disc.
pub fn lollipop(cfg: &Cfg, r: f64, t: f64, stick: f64) -> Manifold {
    let q = cfg.pick(0.38, 0.55);
    let mut m = vec![cyl_y(0.0, 0.0, r, -0.5 * t, 0.5 * t, cfg.seg(48))];
    for side in [-1.0, 1.0] {
        let turns = if cfg.fdm { 1.6 } else { 2.2 };
        let line = linspace(0.0, 1.0, 40).map(|u| {
            let (s, c) = (2.0 * PI * turns * u).sin_cos();
            let e = (r - 0.6 * q) * u;
            v(side * e * c, side * 0.5 * t, e * s)
        });
        m.push(chain(&line.collect::<Vec<_>>(), &[q], 10));
    }
    let h = cfg.pick(0.75, 0.9);
    m.push(chain(&[v(0.0, 0.0, 0.4 - r), v(0.0, 0.0, -r - stick)], &[h], cfg.seg(14)));
    union(&m)
}

/// Upright candy cane without its crook: a rope of three strands of radius r from z0 to z1, with a knob on top.
pub fn cane_post(cfg: &Cfg, x: f64, y: f64, [z0, z1]: [f64; 2], r: f64) -> Manifold {
    let f = |a: f64, z: f64| r * (1.0 + 0.13 * (3.0 * a - 80.0 * z).to_radians().cos());
    let (step, nt) = if cfg.draft { (1.2, 24) } else { (0.5, 60) };
    let shaft = warped_column(f, z0, z1, ((z1 - z0) / step).ceil() as usize + 1, nt).translate(x, y, 0.0);
    union(&[shaft, ball(cfg, x, y, z1 + 0.4 * r, 1.35 * r, [1.0; 3], 24)])
}

/// Dollop of whipped cream on z = 0, of radius r and height h, piped in a spiral of six ridges with a bent tip.
pub fn cream(cfg: &Cfg, r: f64, h: f64) -> Manifold {
    let least = cfg.pick(0.5, 0.65);
    let prof = [[0.0, 0.84], [0.14, 1.0], [0.34, 0.9], [0.4, 0.84], [0.62, 0.62], [0.8, 0.38], [1.0, 0.16]].map(|[z, q]| [z * h, (q * r).max(least)]);
    let f = |a: f64, z: f64| {
        let q = profile(&prof, z);
        q * (1.0 + 0.12 * (6.0 * a - 300.0 * z / r).to_radians().cos()) - 0.06 * q
    };
    let (step, nt) = if cfg.draft { (0.9, 36) } else { (0.35, 120) };
    let body = warped_column(f, -0.3, h, (h / step).ceil() as usize + 2, nt);
    let tip = (0.13 * r).max(least);
    union(&[body, chain(&[v(0.0, 0.0, h - 0.3 * r), v(0.05 * r, 0.0, h + 0.08 * r), v(0.24 * r, 0.0, h + 0.2 * r)], &[tip, tip, least], cfg.seg(14))])
}

/// Gingerbread guard, 25 high, standing on z = 0 and looking to -Y. `stage` 0: the bare biscuit, its arms not yet joined on;
/// 1: with icing round its edge and buttons; 2: finished, with a face and a peppermint on its chest.
pub fn guard(cfg: &Cfg, stage: usize) -> Manifold {
    let head = (0.0, 20.6);
    let mut outline = strokes(((-4.6, 12.4), (-5.3, 9.4)), ((4.6, 12.4), (5.3, 9.4)), head);
    if stage == 0 {
        // the arms are the last four strokes
        outline.truncate(outline.len() - 4);
    }
    let ck = Cookie::new(v(0.0, 0.0, 0.0), M3::ID, outline, 0.0, &[], 1597 + stage as u64);
    let mut ops = vec![add(ck.clone(), 0.0)];
    if stage > 0 {
        let cuffs: &[(P2, P2)] = if stage > 1 { &[((-4.7, 2.0), (-1.7, 2.5)), ((1.7, 2.5), (4.7, 2.0))] } else { &[] };
        let buttons: &[P2] = if stage > 1 { &[(0.0, 9.4)] } else { &[(0.0, 14.6), (0.0, 11.9), (0.0, 9.2)] };
        ops.extend(trim(cfg, &ck, buttons, cuffs));
    }
    if stage > 1 {
        for sx in [-1.0, 1.0] {
            ops.extend(eye(&ck, sx * 1.45, head.1 + 0.3));
        }
        ops.push(add(ck.pipe(cfg, &arc((0.0, head.1 + 0.1), 2.4, 215.0, 325.0, 12), 0.34, -1.0), 0.04));
    }
    stout_ops(cfg, &mut ops);
    let m = rock(cfg, &ops, 0.15);
    if stage < 2 {
        return m;
    }
    &m + &peppermint(cfg, v(0.0, -1.4, 13.2), v(0.0, -1.0, 0.0), 2.0)
}

/// Copper kettle of radius r on z = 0, 1.5 r high: a rolled rim, two rings for handles, boiling syrup to just below the rim.
pub fn kettle(cfg: &Cfg, r: f64) -> Manifold {
    let prof = [
        [0.0, -0.2],
        [0.55 * r, -0.2],
        [0.92 * r, 0.4 * r],
        [r, 0.85 * r],
        [0.9 * r, 1.2 * r],
        [1.06 * r, 1.36 * r],
        [1.06 * r, 1.5 * r],
        [0.78 * r, 1.5 * r],
        [0.72 * r, 1.2 * r],
        [0.0, 1.2 * r],
    ];
    let mut m = vec![lathe(cfg, &prof, 0.0, 0.0, 0.0, 48)];
    for (x, y, q) in [(0.2, 0.1, 0.2), (-0.3, 0.2, 0.15), (0.0, -0.36, 0.17), (0.38, -0.24, 0.12)] {
        m.push(ball(cfg, x * r, y * r, 1.2 * r, (q * r).max(0.4), [1.0; 3], 16));
    }
    let t = cfg.pick(0.42, 0.55);
    for s in [-1.0, 1.0] {
        m.push(torus(0.3 * r, t, 10, cfg.seg(24)).rotate(90.0, 0.0, 0.0).translate(1.14 * s * r, 0.0, 0.92 * r));
    }
    union(&m)
}

/// Baking mold: a tile 4.4 wide and 5 high that stands on z = 0, its front at y = 0, with a hollow 0.7 deep in the shape of a
/// heart (0), a star (1), a gingerbread man (2) or a tree (3).
pub fn mold(cfg: &Cfg, kind: usize) -> Manifold {
    let disc = |x: f64, z: f64, r: f64| cyl_y(x, z, r, -1.0, 0.7, cfg.seg(20));
    let limb = |a: [f64; 2], b: [f64; 2], r: f64| hull(&[disc(a[0], a[1], r), disc(b[0], b[1], r)]);
    let c = 2.5;
    let shape = match kind % 4 {
        0 => union(&[-0.72, 0.72].map(|x| hull(&[disc(x, c + 0.6, 0.78), disc(0.0, c - 1.3, 0.2)]))),
        1 => union(&[0.0, 72.0, 144.0, 216.0, 288.0].map(|a: f64| {
            let (s, co) = a.to_radians().sin_cos();
            hull(&[disc(0.0, c, 0.6), disc(1.55 * s, c + 1.55 * co, 0.2)])
        })),
        2 => union(&[disc(0.0, c + 1.1, 0.68), limb([0.0, c + 0.4], [0.0, c - 0.3], 0.55), limb([-1.3, c + 0.2], [1.3, c + 0.2], 0.34), limb([0.0, c - 0.3], [-0.75, c - 1.5], 0.38), limb([0.0, c - 0.3], [0.75, c - 1.5], 0.38)]),
        _ => union(&[hull(&[disc(-1.2, c - 0.9, 0.2), disc(1.2, c - 0.9, 0.2), disc(0.0, c + 1.6, 0.2)]), limb([0.0, c - 0.9], [0.0, c - 1.5], 0.35)]),
    };
    diff(&bx(-2.2, 2.2, 0.0, 1.6, 0.0, 5.0), &[shape])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::bounds;

    /// Each part is one closed body within the box its description gives, at both print targets.
    #[test]
    fn parts_are_one_body() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let (o, front) = (v(0.0, 0.0, 0.0), v(0.0, -1.0, 0.0));
            let mut parts = vec![
                ("swags", swags(cfg, [-10.0, 10.0], 0.0, 4, 2.0, 0.8), [-10.8, -1.0, -2.9], [10.8, 0.8, 0.8]),
                ("gumdrop", gum(cfg, o, front, 1.6), [-1.6, -2.0, -1.6], [1.6, 0.4, 1.6]),
                ("peppermint", peppermint(cfg, o, front, 2.4), [-2.4, -1.4, -2.4], [2.4, 0.4, 2.4]),
                ("lollipop", lollipop(cfg, 3.0, 1.8, 6.0), [-3.1, -1.5, -10.0], [3.1, 1.5, 3.1]),
                ("cane", cane_post(cfg, 0.0, 0.0, [0.0, 20.0], 1.3), [-1.8, -1.8, 0.0], [1.8, 1.8, 22.4]),
                ("cream", cream(cfg, 4.0, 9.0), [-4.4, -4.4, -0.3], [4.4, 4.4, 10.5]),
                ("small cream", cream(cfg, 1.8, 3.4), [-2.0, -2.0, -0.3], [2.0, 2.0, 4.5]),
                ("kettle", kettle(cfg, 3.4), [-5.6, -3.7, -0.2], [5.6, 3.7, 5.1]),
            ];
            parts.extend((0..4).map(|k| ("mold", mold(cfg, k), [-2.2, 0.0, 0.0], [2.2, 1.6, 5.0])));
            parts.extend((0..3).map(|k| ("guard", guard(cfg, k), [-7.5, -3.2, -0.4], [7.5, 2.4, 25.6])));
            for (name, m, low, high) in parts {
                m.status().unwrap();
                let bodies = m.decompose().iter().filter(|b| b.volume() > 0.01).count();
                assert_eq!(bodies, 1, "{name}, fdm {fdm}: loose parts");
                let b = bounds(&m);
                assert!((0..3).all(|i| b[i] > low[i] - 0.02 && b[i + 3] < high[i] + 0.02), "{name}, fdm {fdm}: {b:?}");
            }
        }
    }
}

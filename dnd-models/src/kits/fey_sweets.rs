//! Feywild Court (#1582), confectionery: garlands of icing, dollops of cream, gingerbread guards in the making, copper kettles,
//! baking molds. Gumdrops, peppermints, lollipops, candy canes and the upright peak of cream are in `kits::fey_candy`. (Rust only)
use crate::geom::{v, M3, V3};
use crate::kits::candy::stout_ops;
use crate::kits::fey_candy::peppermint;
use crate::kits::gingerbread::{arc, eye, strokes, trim, Cookie, P2};
use crate::kits::underdark::{ball, lathe, profile, rock};
use crate::kits::village::{bx, chain, cyl_y, diff, hull, torus, union, warped_column};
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

/// Dollop of whipped cream on z = 0, of radius r and height h, piped in a spiral of six ridges with a narrow foot and a bent tip.
/// `fey_candy::cream` is an upright peak that is widest at its foot.
pub fn dollop(cfg: &Cfg, r: f64, h: f64) -> Manifold {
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

/// Gingerbread guard, 25 high and sculpted (`fey_candy::ginger` is a plain biscuit of any size), standing on z = 0 and looking to -Y. `stage` 0: the bare biscuit, its arms not yet joined on;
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
            let mut parts = vec![
                ("swags", swags(cfg, [-10.0, 10.0], 0.0, 4, 2.0, 0.8), [-10.8, -1.0, -2.9], [10.8, 0.8, 0.8]),
                ("dollop", dollop(cfg, 4.0, 9.0), [-4.4, -4.4, -0.3], [4.4, 4.4, 10.5]),
                ("small dollop", dollop(cfg, 1.8, 3.4), [-2.0, -2.0, -0.3], [2.0, 2.0, 4.5]),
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

//! Goblinoid War Camp (#189): parts of the shrine and the shaman's hut: captured banners and swords, a brazier made from a
//! skull, gourds, fetishes, a cauldron, and surfaces turned round an axis. Adds to `kits::war`. No Python original.
use crate::geom::{V3, linspace, v};
use crate::kits::infernal::{bone, flame, horned_skull};
use crate::kits::steppe_camp::rock;
use crate::kits::underdark::lathe;
use crate::kits::village::{at, bx, chain, cone, cyl, cyl_y, diff, from_triangles, hull, prism, relief_slab, sphere, torus, union};
use crate::kits::village_props::skull;
use crate::kits::war::{log, tie};
use crate::rng::Rng;
use crate::{Cfg, Manifold};
use std::f64::consts::PI;

/// Solid between surfaces turned round the Z axis: `f(angle, k)` gives (radius, height) of point k of the closed outline at
/// that angle (radians). The outline must not reach the axis.
pub fn turned(n: usize, points: usize, f: impl Fn(f64, usize) -> [f64; 2]) -> Manifold {
    let verts: Vec<V3> = (0..n)
        .flat_map(|i| (0..points).map(move |k| (2.0 * PI * i as f64 / n as f64, k)))
        .map(|(a, k)| {
            let [r, z] = f(a, k);
            v(r * a.cos(), r * a.sin(), z)
        })
        .collect();
    let id = |i: usize, k: usize| (i % n) * points + k % points;
    let tris: Vec<[usize; 3]> = (0..n)
        .flat_map(|i| (0..points).map(move |k| (i, k)))
        .flat_map(|(i, k)| {
            let [a, b, c, d] = [id(i, k), id(i + 1, k), id(i + 1, k + 1), id(i, k + 1)];
            [[a, b, c], [a, c, d]]
        })
        .collect();
    let m = from_triangles(&verts, &tris);
    if m.volume() < 0.0 { from_triangles(&verts, &tris.iter().map(|&[a, b, c]| [c, b, a]).collect::<Vec<_>>()) } else { m }
}

/// A face-local part set on a round wall of radius r about (x, y), `deg` from +X; `inside`: it faces the middle.
pub fn on_round(m: &Manifold, [x, y]: [f64; 2], r: f64, deg: f64, inside: bool) -> Manifold {
    let (s, c) = deg.to_radians().sin_cos();
    m.rotate(0.0, 0.0, if inside { deg - 90.0 } else { deg + 90.0 }).translate(x + r * c, y + r * s, 0.0)
}

/// Standard taken from an enemy, its pole h high with the foot at the origin, facing -Y: a torn cloth w wide and l long with
/// the arms of its former owner (0 chevron, 1 cross, 2 tower, 3 sun).
pub fn captured_banner(cfg: &Cfg, h: f64, w: f64, l: f64, arms: usize, rng: &mut Rng) -> Manifold {
    let (n, k, top) = (cfg.choose(24, 16), rng.uniform(0.0, 6.0), h - 2.4);
    let us: Vec<f64> = linspace(-w / 2.0, w / 2.0, n).collect();
    let zs: Vec<f64> = linspace(-l, 0.0, n + 6).collect();
    let front = |u: f64, z: f64| 0.55 + 0.2 * (0.4 - z / l) * (2.0 * PI * u / 3.2 + 0.1 * z + k).sin();
    let cloth = relief_slab(&us, &zs, cfg.pick(-0.55, -0.75), front).rotate(90.0, 0.0, 0.0);
    let mut cuts: Vec<Manifold> = [-0.34, 0.04, 0.33]
        .iter()
        .map(|f| {
            let (x, d) = (f * w, rng.uniform(1.8, 3.6));
            prism(&[[x - 0.9, -l - 0.1], [x + 0.9, -l - 0.1], [x - 0.1, -l + d]], -3.0, 3.0).rotate(0.0, 0.0, -90.0)
        })
        .collect();
    // burnt through by an arrow
    cuts.push(cyl_y(-0.28 * w, -0.78 * l, 0.75, -3.0, 3.0, 9));
    let lines: &[&[[f64; 2]]] = match arms {
        0 => &[&[[-0.9, -0.45], [0.0, 0.45], [0.9, -0.45]], &[[-0.7, 0.75], [-0.68, 0.75]], &[[0.68, 0.75], [0.7, 0.75]]],
        1 => &[&[[0.0, 1.0], [0.0, -1.0]], &[[-0.8, 0.35], [0.8, 0.35]]],
        2 => &[&[[-0.5, -0.9], [-0.5, 0.3], [-0.8, 0.4], [-0.8, 0.95]], &[[0.5, -0.9], [0.5, 0.3], [0.8, 0.4], [0.8, 0.95]], &[[-0.8, 0.45], [0.8, 0.45]], &[[0.0, 0.45], [0.0, 0.95]], &[[-0.5, -0.9], [0.5, -0.9]]],
        _ => &[&[[-0.35, 0.0], [0.0, 0.35], [0.35, 0.0], [0.0, -0.35], [-0.35, 0.0]], &[[0.0, 0.3], [0.0, 1.0]], &[[0.0, -0.3], [0.0, -1.0]], &[[-0.3, 0.0], [-1.0, 0.0]], &[[0.3, 0.0], [1.0, 0.0]]],
    };
    let (s, r) = (0.34 * w, cfg.pick(0.42, 0.6));
    let dot = |p: [f64; 2]| cyl_y(p[0] * s, p[1] * s - 0.42 * l, r, -1.1, 0.3, 10);
    let mut out = vec![diff(&cloth, &cuts)];
    out.extend(lines.iter().flat_map(|l| l.windows(2)).map(|p| hull(&[dot(p[0]), dot(p[1])])));
    out.push(log(cfg, v(-w / 2.0 - 1.0, 0.0, -0.3), v(w / 2.0 + 1.0, 0.0, 0.3), 0.8, rng));
    let mut m = vec![union(&out).translate(0.0, 0.0, top)];
    m.push(log(cfg, v(0.0, 1.1, 0.0), v(0.0, 1.1, h), 0.95, rng));
    m.push(sphere(1.25, cfg.seg(16)).translate(0.0, 1.1, h + 0.5));
    m.push(cone(0.0, 1.1, h + 1.2, 0.8, cfg.pick(0.35, 0.5), 2.4, 12));
    m.push(tie(cfg, v(0.0, 1.1, top - 1.4), v(0.0, 0.0, 1.0), 0.95));
    union(&m)
}

/// Knight's sword, l long, its point at the origin and the pommel up.
pub fn sword(cfg: &Cfg, l: f64) -> Manifold {
    let d = cfg.pick(0.42, 0.55);
    let edge = [[-0.3, 0.0], [0.3, 0.0], [0.9, 1.8], [0.95, l - 4.0], [-0.95, l - 4.0], [-0.9, 1.8]];
    union(&[
        prism(&edge, -d, d).rotate(0.0, 0.0, 90.0),
        bx(-2.3, 2.3, -0.6, 0.6, l - 4.4, l - 3.3),
        cyl(0.0, 0.0, l - 3.6, cfg.pick(0.55, 0.65), 2.9, 12),
        sphere(0.95, 14).translate(0.0, 0.0, l - 0.7),
    ])
}

/// Fire in the open skull of a giant on three long bones; feet 3.2 mm from the origin, about 21 mm high.
pub fn skull_brazier(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let s = 3.0;
    let head = horned_skull(cfg, 0.0, 0.0, 8.0, s, 0.0, true);
    let bowl = cyl(0.0, 0.15 * s, 12.6, 1.9, 9.0, cfg.seg(28));
    let mut out = vec![diff(&head, &[bowl]), cone(0.0, 0.0, 6.9, 1.4, 2.3, 1.6, cfg.seg(24))];
    for k in 0..3 {
        let (s, c) = (2.0 * PI * k as f64 / 3.0 + 0.52).sin_cos();
        out.push(bone(cfg, v(3.2 * c, 3.2 * s, 0.4), v(0.9 * c, 0.9 * s, 7.4), 0.75));
        out.push(rock(cfg, 3.3 * c, 3.3 * s, 0.2, 1.2, rng, 0.8, 0.1));
    }
    out.push(tie(cfg, v(0.0, 0.0, 6.3), v(0.0, 0.0, 1.0), 1.7));
    out.push(flame(cfg, 0.0, 0.15 * s, 12.4, 6.6, 1.75, rng, 5));
    union(&out)
}

/// Bottle gourd with a stopper, about 1.9 s wide and 3.6 s high, standing on the origin.
pub fn gourd(cfg: &Cfg, s: f64) -> Manifold {
    let n = cfg.seg(20);
    union(&[
        sphere(0.95 * s, n).translate(0.0, 0.0, 0.8 * s),
        cone(0.0, 0.0, 1.3 * s, 0.7 * s, 0.4 * s, 0.7 * s, n),
        sphere(0.58 * s, n).translate(0.0, 0.0, 2.2 * s),
        cone(0.0, 0.0, 2.5 * s, 0.45 * s, 0.36 * s, 0.8 * s, n),
        cyl(0.0, 0.0, 3.2 * s, (0.46 * s).max(cfg.pick(0.4, 0.5)), 0.4 * s, n),
    ])
}

/// Face-local charm on a peg at z = 0, 10 mm long: a hoop strung with sinew, and a small skull between two feathers.
pub fn fetish(cfg: &Cfg) -> Manifold {
    let (r, y) = (cfg.pick(0.4, 0.55), -0.15);
    let p = |x: f64, z: f64| v(x, y, z);
    let line = |a: V3, b: V3| chain(&[a, b], &[r], 10);
    let mut out = vec![
        chain(&[v(0.0, 1.5, -0.2), v(0.0, -1.3, 0.3)], &[0.7], 12),
        torus(2.3, cfg.pick(0.5, 0.6), 10, cfg.seg(32)).rotate(90.0, 0.0, 0.0).translate(0.0, y, -2.7),
        line(p(0.0, 0.0), p(0.0, -7.0)),
        line(p(-2.0, -1.6), p(2.0, -3.8)),
        line(p(-2.0, -3.8), p(2.0, -1.6)),
        skull(cfg, 0.0, -0.9, -7.2, 2.6, 0.0),
    ];
    for q in [-1.0, 1.0] {
        out.push(line(p(q * 1.6, -4.3), p(q * 2.0, -6.2)));
        out.push(sphere(1.0, 14).scale(0.75, cfg.pick(0.5, 0.6), 2.1).translate(q * 2.1, y, -7.8));
    }
    union(&out)
}

/// Iron cauldron on three stones over a fire, about 9 mm wide and 9 mm high, with a brew that boils and a bone for a ladle.
pub fn cauldron(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut out = Vec::new();
    for k in 0..3 {
        let a = 2.0 * PI * k as f64 / 3.0 + 0.5;
        out.push(rock(cfg, 2.3 * a.cos(), 2.3 * a.sin(), 1.1, 1.5, rng, 0.95, 0.1));
        let (s, c) = (a + PI / 3.0).sin_cos();
        out.push(log(cfg, v(3.4 * c, 3.4 * s, 0.5), v(-0.6 * c, -0.6 * s, 1.2), 0.8, rng));
        out.push(flame(cfg, 2.4 * c, 2.4 * s, 0.7, 3.2, 0.9, rng, 3));
    }
    let z = 1.8;
    // the brew stands 0.8 mm under the rim
    let side = [
        [0.0, 0.0], [1.5, 0.0], [2.7, 1.0], [3.1, 2.4], [3.0, 3.8], [2.7, 4.4], [3.2, 5.0], [3.2, 5.7], [2.15, 5.7], [2.15, 4.9], [0.0, 4.9],
    ];
    out.push(lathe(cfg, &side, 0.0, 0.0, z, 48));
    for (x, y, r) in [(-1.1, 0.5, 0.65), (0.7, 1.1, 0.7), (1.2, -0.5, 0.55), (-0.3, -1.1, 0.6), (0.1, 0.1, 0.5)] {
        out.push(sphere(r, 14).translate(x, y, z + 4.8));
    }
    for q in [-1.0, 1.0] {
        let ring = [v(q * 2.9, -0.9, z + 4.0), v(q * 3.9, -0.7, z + 3.5), v(q * 3.9, 0.7, z + 3.5), v(q * 2.9, 0.9, z + 4.0)];
        out.push(chain(&ring, &[cfg.pick(0.42, 0.55)], 10));
    }
    out.push(bone(cfg, v(-0.4, 0.6, z + 4.6), v(-2.6, 2.0, z + 10.4), 0.6));
    union(&out)
}

/// Round shield or other flat thing propped against a short stake behind it: `m` is face-local with its middle at the origin.
pub fn propped(cfg: &Cfg, m: &Manifold, z: f64, rng: &mut Rng) -> Manifold {
    union(&[at(m, v(0.0, 0.0, z)), log(cfg, v(0.0, 1.7, -0.6), v(0.0, 1.7, z + 1.6), 0.9, rng)])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::war::round_shield;

    /// Each small part is one closed body, at both print targets.
    #[test]
    fn parts_are_one_body() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let rng = &mut Rng::new(204);
            let parts = [
                ("banner 0", captured_banner(cfg, 32.0, 7.0, 15.0, 0, rng)),
                ("banner 1", captured_banner(cfg, 34.0, 7.0, 15.0, 1, rng)),
                ("banner 2", captured_banner(cfg, 34.0, 7.0, 15.0, 2, rng)),
                ("banner 3", captured_banner(cfg, 34.0, 7.0, 15.0, 3, rng)),
                ("sword", sword(cfg, 15.0)),
                ("skull_brazier", skull_brazier(cfg, rng)),
                ("gourd", gourd(cfg, 1.2)),
                ("small gourd", gourd(cfg, 0.9)),
                ("fetish", fetish(cfg)),
                ("cauldron", cauldron(cfg, rng)),
                ("propped shield", propped(cfg, &round_shield(cfg, 3.2), 3.0, rng)),
            ];
            for (name, m) in parts {
                m.status().unwrap();
                let bodies: Vec<f64> = m.decompose().iter().map(Manifold::volume).filter(|x| *x > 0.01).collect();
                assert_eq!(bodies.len(), 1, "{name}, fdm {fdm}: {bodies:?}");
            }
        }
    }

    /// A square turned round the axis has the volume of its area times the way of its middle, whichever way it runs.
    #[test]
    fn turned_closes() {
        let square = [[4.0, 0.0], [6.0, 0.0], [6.0, 2.0], [4.0, 2.0]];
        for back in [false, true] {
            let m = turned(200, 4, |_, k| square[if back { 3 - k } else { k }]);
            m.status().unwrap();
            assert!((m.volume() - 4.0 * 2.0 * PI * 5.0).abs() < 0.2, "{}", m.volume());
        }
    }
}

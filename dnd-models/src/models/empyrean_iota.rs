//! Empyrean Iota (#1054), Medium, 25 mm base: a god's thought comes to earth. An eye in a ring of glyphs, with rays and two small wings, has risen
//! from the incense on an altar and unrolls its message, word for word, over the only one present: the temple cat, asleep.
use crate::geom::{basis, rot, v, M3, UP, V3};
use crate::kits::common::Blade;
use crate::kits::folk::{at, curve, sleeping_cat, Local};
use crate::kits::gith;
use crate::kits::legends::floor;
use crate::kits::sculpt;
use crate::noise::Noise3;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
/// Top of the altar.
const ALTAR: f64 = 6.4;
/// Middle of the eye, its radius, radius of the ring with the glyphs.
const EYE: V3 = at(0.2, 1.6, 21.4);
const R: f64 = 2.7;
const RING: f64 = 5.3;
const BOWL: V3 = at(4.2, 1.6, ALTAR);

/// Glyphs as strokes on a field two units wide and three high; none is a letter of a real script.
const GLYPHS: [&[[f64; 4]]; 6] = [
    &[[-0.8, 0.0, 0.8, 0.0], [0.0, 0.0, 0.0, 2.6], [0.0, 2.6, 0.8, 1.7]],
    &[[-0.8, 0.0, 0.0, 2.6], [0.0, 2.6, 0.8, 0.0], [-0.5, 1.1, 0.5, 1.1]],
    &[[-0.7, 0.0, -0.7, 2.4], [-0.7, 2.4, 0.7, 1.3], [0.7, 1.3, -0.7, 0.5]],
    &[[0.0, 0.0, 0.0, 2.6], [-0.8, 1.9, 0.0, 1.0], [0.8, 1.9, 0.0, 1.0]],
    &[[-0.8, 2.3, 0.8, 2.3], [0.8, 2.3, -0.6, 0.0], [-0.6, 0.0, 0.8, 0.3]],
    &[[-0.7, 0.0, 0.7, 1.2], [0.7, 1.2, -0.7, 2.4], [-0.7, 0.0, -0.7, 2.4]],
];

/// Tiles, two steps and the altar with a cloth.
fn temple(cfg: &Cfg) -> Vec<Op> {
    let n = Noise3::new(0.8, 3101);
    let tiles = move |x: f64, y: f64| {
        let d = |a: f64| ((a / 4.2).rem_euclid(1.0) - 0.5).abs();
        let gap = (0.5 - d(x + y).max(d(x - y))) * 4.2;
        0.1 + 0.3 * (gap / 0.35).min(1.0) + 0.05 * n.at(v(x, y, 0.0))
    };
    let bx = |c: V3, e: V3| add(Cuboid(c, e, 0.2, M3::ID), 0.05);
    let mut o = vec![
        floor(DIAM, tiles),
        bx(at(0.0, 0.8, 0.5), v(7.6, 5.6, 0.7)),
        bx(at(0.0, 0.8, 1.4), v(6.7, 4.6, 0.6)),
        bx(at(0.0, 0.8, 3.6), v(5.4, 3.4, 2.4)),
        bx(at(0.0, 0.8, ALTAR - 0.55), v(6.3, 4.1, 0.55)),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(sculpt::disc(at(5.3 * s, -2.5, 1.8), at(5.3 * s, -2.5, 5.6), 0.72, 0.6, 0.1), 0.05));
        for z in [2.1, 5.2] {
            o.push(add(Ring(at(5.3 * s, -2.5, z), UP, 0.66, cfg.pick(0.27, 0.4)), 0.05));
        }
    }
    // cloth down the front, with a fringe and the same eye
    o.push(add(Cuboid(at(0.0, -3.0, 4.3), v(2.6, 0.5, 2.1), 0.2, M3::ID), 0.05));
    o.push(add(Cuboid(at(0.0, 0.6, ALTAR), v(2.6, 4.1, 0.2), 0.12, M3::ID), 0.05));
    for i in 0..cfg.choose(9, 6) {
        let x = -2.3 + 4.6 * i as f64 / (cfg.choose(9, 6) - 1) as f64;
        o.push(add(Cone(at(x, -3.3, 2.4), at(x, -3.4, 1.8), cfg.pick(0.26, 0.42), cfg.pick(0.3, 0.45)), 0.05));
    }
    o.push(add(Ellipsoid(at(0.0, -3.45, 4.6), v(1.5, 0.35, 0.75), M3::ID), 0.06));
    o.push(sub(Ring(at(0.0, -3.8, 4.6), v(0.0, 1.0, 0.0), 0.42, 0.13), 0.03));
    o
}

/// Bowl of incense and the smoke that turns into the messenger.
fn smoke(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![
        add(sculpt::disc(BOWL - UP * 0.3, BOWL + UP * 0.4, 1.0, 0.7, 0.1), 0.05),
        add(sculpt::disc(BOWL + UP * 0.2, BOWL + UP * 1.7, 0.75, 1.65, 0.15), 0.1),
        add(Ring(BOWL + UP * 1.65, UP, 1.5, cfg.pick(0.27, 0.4)), 0.05),
    ];
    let line = [BOWL + UP * 0.8, BOWL + v(0.7, 0.6, 4.0), BOWL + v(-0.8, 1.7, 7.2), BOWL + v(-2.6, 1.4, 10.0), EYE + v(0.4, 0.6, -1.6)];
    o.push(add(curve(&line, &[1.25, 0.95, 0.85, 0.95, 1.5]), 0.25));
    // a second wisp winds round the first and ends in a curl
    let n = 28;
    let path = crate::kits::folk::spline(&line, 8);
    let wisp: Vec<V3> = (0..=n)
        .map(|i| {
            let t = i as f64 / n as f64;
            let c = path[(t * 0.82 * (path.len() - 1) as f64) as usize];
            let (s, k) = (std::f64::consts::TAU * 1.8 * t).sin_cos();
            c + v(k, s, 0.0) * (1.05 + 0.2 * t)
        })
        .collect();
    o.push(add(gith::cord(cfg, &wisp, 0.5), 0.15));
    let e = wisp[n];
    let d = (e - path[(0.82 * (path.len() - 1) as f64) as usize]).unit();
    o.push(add(curve(&[e, e + d * 1.3 + UP * 0.3, e + d * 1.9 + UP * 1.4, e + d * 1.1 + UP * 1.9], &[0.5, 0.46, cfg.pick(0.36, 0.48)]), 0.1));
    o
}

/// The eye with its lids, the rays, the ring with the glyphs, the wings.
fn iota(cfg: &Cfg) -> Vec<Op> {
    // it looks down at the cat
    let l = Local(EYE, rot(20.0, 0.0, -8.0), 1.0);
    let f = Local(EYE, rot(4.0, 0.0, 0.0), 1.0);
    let mut o = vec![add(l.sphere([0.0, 0.0, 0.0], R), 0.1)];
    o.push(add(l.ell([0.0, -2.3, 0.0], [1.35, 0.75, 1.35]), 0.05));
    o.push(sub(l.ell([0.0, -3.1, 0.0], [0.42, 0.5, 0.85]), 0.05));
    if !cfg.fdm {
        for i in 0..14 {
            let (s, k) = f64::to_radians(360.0 * f64::from(i) / 14.0).sin_cos();
            o.push(sub(l.cone([0.6 * s, -3.02, 0.9 * k], [1.15 * s, -2.75, 1.15 * k], 0.08, 0.08), 0.02));
        }
    }
    // lids: two borders that meet at the corners
    for (s, h) in [(1.0, 1.55), (-1.0, 1.35)] {
        let lid: Vec<[f64; 3]> = (0..=12)
            .map(|i| {
                let x = -2.35 + 4.7 * f64::from(i) / 12.0;
                let z = s * h * (1.0 - (x / 2.35).powi(2));
                [x, -(R * R - x * x - z * z).max(0.0).sqrt() - 0.1, z]
            })
            .collect();
        o.push(add(l.tube(&lid, &[0.42, 0.55, 0.42]), 0.1));
    }
    // rays carry the ring
    let polar = |a: f64, d: f64| { let (s, k) = a.to_radians().sin_cos(); [d * s, 0.3, d * k] };
    let ring: Vec<[f64; 3]> = (0..=48).map(|i| polar(7.5 * f64::from(i), RING)).collect();
    o.push(add(f.tube(&ring, &[cfg.r_haft(0.5)]), 0.06));
    for i in 0..12 {
        let a = 30.0 * f64::from(i) + 15.0;
        o.push(add(f.cone(polar(a, 1.8), polar(a, RING), 0.85, cfg.r_haft(0.42)), 0.08));
    }
    for (i, g) in GLYPHS.iter().cycle().take(cfg.choose(12, 8)).enumerate() {
        let a = 360.0 * i as f64 / cfg.choose(12, 8) as f64;
        let w = Local(f.at(V3(polar(a, RING))), f.r * rot(0.0, a, 0.0), cfg.pick(0.8, 0.95));
        for q in *g {
            let r = cfg.pick(0.27, 0.45) / w.s;
            o.push(add(w.cone([q[0], 0.0, q[1]], [q[2], 0.0, q[3]], r, r), 0.03));
        }
    }
    // wings: three feathers above, three below on either side, behind the ring
    for s in [-1.0, 1.0] {
        for (i, (a, len)) in [(38.0, 7.6), (58.0, 8.2), (77.0, 8.0), (95.0, 7.0), (112.0, 5.8)].into_iter().enumerate() {
            let (x, z) = f64::to_radians(a).sin_cos();
            let d = v(s * x, 0.42, z).unit();
            let root = EYE + v(s * 0.9, 1.6, 0.0);
            let m = basis(d, v(0.0, -1.0, 0.0));
            let c = root + d * (0.5 * len) + v(0.0, 0.16 * i as f64, 0.0);
            o.push(add(Ellipsoid(c, v(1.05, cfg.pick(0.36, 0.5), 0.56 * len), m), 0.08));
            if !cfg.fdm {
                o.push(sub(Cone(c - d * (0.1 * len) + m.0[1] * 0.4, c + d * (0.45 * len) + m.0[1] * 0.36, 0.12, 0.08), 0.03));
            }
        }
        o.push(add(Ellipsoid(EYE + v(s * 2.0, 1.7, 0.4), v(2.0, 1.1, 1.6), M3::ID), 0.3));
    }
    o
}

/// The message: a strip from under the eye to the cat, written on, rolled up at its lower end.
fn message(cfg: &Cfg) -> Vec<Op> {
    let y = EYE[1] - 1.0;
    let q = |x: f64, z: f64| v(x, y, z);
    let end = at(-1.5, 0.0, ALTAR + 3.0)[2];
    let t = cfg.pick(0.65, 1.0);
    let mut o = vec![add(Blade::new(&[q(-1.2, EYE[2] - 1.0), q(-1.9, EYE[2] - 5.5), q(-1.1, end + 3.0), q(-1.5, end)], &[1.5; 4], t, v(0.0, 1.0, 0.0)), 0.05)];
    o.push(add(Cone(q(-3.2, end - 0.2), q(0.2, end - 0.2), 0.72, 0.72), 0.06));
    for x in [-3.6, 0.6] {
        o.push(add(Sphere(q(x, end - 0.2), 0.5), 0.1));
    }
    if !cfg.fdm {
        for i in 0..9 {
            let z = end + 1.2 + 0.85 * f64::from(i);
            let w = 1.0 - 0.35 * (1.7 * f64::from(i)).sin().abs();
            let x = -1.45 - 0.35 * (0.62 * (z - end)).sin();
            o.push(sub(Cone(v(x - w, y - 0.5 * t, z), v(x + w, y - 0.5 * t, z), 0.13, 0.13), 0.02));
        }
    }
    o
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let mut ops = temple(cfg);
    ops.extend(sleeping_cat(cfg, &Local(at(-1.9, 0.0, ALTAR), rot(0.0, 0.0, 6.0), 1.0)));
    ops.extend(smoke(cfg));
    ops.extend(iota(cfg));
    ops.extend(message(cfg));
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let top = EYE[2] + RING + 2.3 - at(0.0, 0.0, 0.0)[2];
    figure(sculpt::finish(cfg, DIAM, 0.1, 0.0, &parts(cfg))?, &[("top", top)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_piece() {
        gith::assert_whole(DIAM, parts);
    }
}

//! Cupcake Mimic, Medium, 25 mm base: the only cupcake on the plate that nobody baked. The paper case has split into a
//! ring of fangs, a long tongue unrolls across the frosting toward the next guest, two sticky arms drag it forward, and
//! the cherry on top has opened to show an eye.
//!
//! Built from the confectionery kit (`candy.py`, #481): a pleated paper case, a piped swirl of frosting tilted back as
//! the upper jaw, sprinkles, a wafer stick.
//!
//! Base: piped frosting with sprinkles. Original design. Stand-in stat block: Mimic.
//!
//! Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
use crate::bases::base_dims;
use crate::geom::{interp, linspace, rot, v, M3, UP, V3};
use crate::kits::candy::{self, TwistTube};
use crate::kits::common::{gradient, tube_chunks};
use crate::kits::limbs::limb;
use crate::kits::undead::{even, spline};
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Ellipsoid, Func, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 4815;
    let dd = DIAM;
    let (_, h, r_top) = base_dims(dd);
    let rf = |r| cfg.r_feature(r);
    let g = h + 0.4;
    let thick = |r: f64| candy::stout(cfg, r); // rods, claws and beads on FDM
    let rod = |a: V3, b: V3, ra: f64, rb: f64| Cone(a, b, thick(ra), thick(rb));
    let (cy, zr) = (1.6, 7.0); // axis and rim height of the case
    let case = move |p: V3| {
        let (q, a) = ((p[0] * p[0] + (p[1] - cy).powi(2)).sqrt(), (p[1] - cy).atan2(p[0]));
        let z = p[2] - g;
        let r = 5.6 + 1.9 * (z / zr).clamp(0.0, 1.1) + 0.3 * (26.0 * a).sin();
        let rim = zr + 0.35 * (26.0 * a).sin() + 0.3 * (3.0 * a).sin();
        let d = smax(0.85 * (q - r), z - rim, 0.25);
        smax(d, -(q - r + 1.2).max(3.4 - z), 0.3).max(-z - 0.6)
    };
    // gullet
    let mut ops = vec![
        add(Func(case, v(-8.4, cy - 8.4, g - 0.6), v(8.4, cy + 8.4, g + zr + 0.8)), 0.0),
        add(Ellipsoid(v(0.0, cy, g + 3.6), v(5.9, 5.9, 2.0), M3::ID), 0.3),
    ];
    // upper jaw: a swirl of frosting, hinged at the back
    let rj = rot(-24.0, 0.0, 0.0);
    let hinge = v(0.0, cy + 6.2, g + zr + 0.2);
    let p = |x: f64, y: f64, z: f64| hinge + rj * v(x, y - 6.2, z);
    ops.push(add(Ellipsoid(p(0.0, 0.0, 1.4), v(7.4, 7.4, 1.9), rj), 0.2));
    ops.push(sub(Ellipsoid(p(0.0, -0.6, -0.5), v(6.0, 6.2, 1.2), rj), 0.3));
    let t = linspace(0.0, 1.0, 150).collect::<Vec<_>>();
    let ang = t.iter().map(|q| 2.0 * PI * 3.6 * q).collect::<Vec<_>>();
    let rad = t.iter().map(|q: &f64| 6.0 * (1.0 - q).powf(0.85)).collect::<Vec<_>>();
    let sw = rad
        .iter()
        .zip(ang.iter().copied())
        .zip(t.iter().copied())
        .map(|((r, a), u)| p(r * a.cos(), r * a.sin(), 2.1 + 7.4 * u))
        .collect::<Vec<_>>();
    ops.extend(
        tube_chunks(&sw, &t.iter().map(|&q| interp(q, &[0.0, 0.6, 1.0], &[1.75, 1.6, 0.9])).collect::<Vec<_>>(), 14, true)
            .into_iter()
            .map(|tb| add(tb, 0.1))
            .collect::<Vec<_>>(),
    );
    ops.push(add(rod(p(0.0, 0.0, 1.5), p(0.0, 0.0, 8.0), 5.2, 1.0), 0.3));
    let mut rng = Rng::new(SEED);
    // sprinkles on the frosting
    for _ in 0..26 {
        let i = rng.integers(4, 120) as usize;
        let o = (sw[i] - p(0.0, 0.0, 2.1 + 7.4 * t[i] - 1.4)).unit();
        let q = sw[i] + o * interp(t[i], &[0.0, 0.6, 1.0], &[1.75, 1.6, 0.9]);
        let d = o.cross(rng.normal3(0.0, 1.0)).unit() * 0.55;
        ops.push(add(rod(q - d, q + d, rf(0.33), rf(0.33)), 0.04));
    }
    // cherry eye with its stem
    let ch = p(0.0, -0.5, 10.6);
    let look = v(0.1, -1.0, 0.12).unit();
    ops.extend([
        add(Sphere(ch, 2.05), 0.15),
        add(Ring(ch + look * 1.35, look.unit(), 1.4, cfg.fdm_min(0.34, 0.522)), 0.1),
        add(Sphere(ch + look * 0.75, 1.5), 0.04),
        sub(Ellipsoid(ch + look * 2.3, v(0.24, 0.5, 0.95), M3::ID), 0.05),
        add(even(&spline(&[ch + UP * 1.7, ch + v(0.4, 0.6, 3.6), ch + v(1.7, 1.2, 5.2)], 5), thick(rf(0.46))), 0.12),
    ]);
    // fangs in both jaws
    for a in linspace(-172.0, -8.0, 13).map(f64::to_radians) {
        let l = 1.7; // the Python file meant 2.5 for two of them, but its test never held (#1964)
        let (x, y) = (7.0 * a.cos(), 7.0 * a.sin());
        ops.push(add(rod(v(x, cy + y, g + zr - 0.4), v(x * 0.93, cy + y * 0.97, g + zr + l * 0.9), 0.66, cfg.tip(0.14)), 0.08));
    }
    for a in linspace(-165.0, -15.0, 12).map(f64::to_radians) {
        let l = if (a.to_degrees() + 90.0).abs() > 18.0 && (a.to_degrees() + 90.0).abs() < 36.0 { 3.0 } else { 1.9 };
        let (x, y) = (6.7 * a.cos(), 6.7 * a.sin());
        ops.push(add(rod(p(x, y, 0.4), p(x * 0.95, y * 0.98, -l), 0.7, cfg.tip(0.14)), 0.1));
    }
    // tongue over the rim and across the base
    let tg = spline(
        &[
            v(0.6, 2.0, g + 5.2),
            v(0.3, -2.6, g + 7.0),
            v(0.0, -5.9, g + 7.9),
            v(-0.3, -8.2, g + 5.6),
            v(-0.8, -8.6, g + 2.6),
            v(-2.6, -8.9, g + 1.0),
            v(-5.4, -7.6, g + 0.9),
            v(-7.0, -5.6, g + 1.6),
            v(-8.4, -5.4, g + 2.9),
        ],
        7,
    );
    let r = linspace(1.7, 0.75, tg.len()).collect::<Vec<_>>();
    ops.extend(tube_chunks(&tg, &r, 14, true).into_iter().map(|tb| add(tb, 0.1)).collect::<Vec<_>>());
    let side = gradient(&tg);
    // widen it into a strap
    for sg in [-1.0, 1.0] {
        let strap: Vec<V3> =
            (0..tg.len()).map(|i| tg[i] + side[i].cross(v(0.25, -1.0, 0.45)).unit() * (0.75 * r[i]) * sg).collect();
        ops.extend(
            tube_chunks(&strap, &r.iter().map(|q| 0.78 * q).collect::<Vec<_>>(), 14, true)
                .into_iter()
                .map(|tb| add(tb, 0.25))
                .collect::<Vec<_>>(),
        );
    }
    // sticky arms
    for (sx, el, hd) in
        [(1.0, v(9.6, -1.8, g + 6.6), v(8.0, -6.0, g + 1.1)), (-1.0, v(-9.8, 0.6, g + 6.0), v(-9.4, -1.6, g + 1.0))]
    {
        let hd = hd;
        ops.push(add(limb(&[v(sx * 6.0, 1.0, g + 5.0), el, hd + UP * 1.2, hd], &[1.5, 0.95, 0.85, 1.1], 9), 0.5));
        for a in [-0.9, -0.3, 0.3, 0.9] {
            let d = v(a + 0.1 * sx, -1.0, 0.0).unit();
            ops.push(add(
                Tube::new(&[hd, hd + d * 1.1 + UP * 0.35, hd + d * 1.9 - UP * 0.35], &[0.6, 0.48, 0.42].map(thick), false),
                0.15,
            ));
        }
    }
    // wafer stick in the frosting
    let (w0, wd) = (p(3.0, 2.2, 5.0), (rj * v(0.5, 0.25, 1.0)).unit());
    ops.push(add(TwistTube::new(&[w0, w0 + wd * 3.2, w0 + wd * 6.4], 0.95, 2, 0.14, 1.8), 0.05));
    ops.push(sub(Cone(w0 + wd * cfg.pick(5.6, 7.0), w0 + wd * 7.5, 0.42, 0.42), 0.03)); // its wall is too thin for FDM
    let f = candy::figure_field(cfg, &ops, h, 0.116);
    let ground = [candy::frosting(h, r_top, SEED, 0.5, 1.0)]
        .into_iter()
        .chain(candy::sprinkles(cfg, h, r_top, 16, SEED, &[(0.0, cy, 7.2), (-3.0, -8.6, 2.4), (-7.0, -5.8, 2.2)], 0.5))
        .collect::<Vec<_>>();
    Ok(candy::assemble(cfg, dd, SEED, vec![f], &ground, 0.109)?.into())
}

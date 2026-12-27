//! Parts of the Spined Devil that other fiends share (`spined_devil.py`): horns, claws, limbs, flames, broken stone.
use crate::Cfg;
use crate::geom::{M3, UP, V3, interp, linspace, v};
use crate::kits::undead::spline;
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Func, Prim, Sphere, Tube};
use std::f64::consts::PI;

/// The FDM field grows by this much (mm).
pub const GROW: f64 = 0.12;

/// Radius at a point; the FDM build adds `GROW` to it.
pub fn tip(cfg: &Cfg, r: f64) -> f64 {
    cfg.pick(r, 0.52 - GROW)
}

/// Radii from r0 to r1, thinning late: r0 + (r1 - r0) t^p.
pub fn taper(r0: f64, r1: f64, n: usize, p: f64) -> Vec<f64> {
    linspace(0.0, 1.0, n).map(|t| r0 + (r1 - r0) * t.powf(p)).collect()
}

/// Smooth taper through pts to a point of radius r1 (0.5 on FDM); n points per span.
pub fn horn(cfg: &Cfg, f: &mut Field, pts: &[V3], r0: f64, r1: f64, k: f64, p: f64, n: usize) {
    let q = spline(pts, n);
    f.add(Tube::new(&q, &taper(r0, tip(cfg, r1), q.len(), p), false), k);
}

/// Round limb from a to b; `prof` holds (t, radius).
pub fn limb(f: &mut Field, a: V3, b: V3, prof: &[(f64, f64)], k: f64) {
    let (t, r): (Vec<f64>, Vec<f64>) = prof.iter().copied().unzip();
    let at: Vec<f64> = linspace(0.0, 1.0, 12).collect();
    let pts: Vec<V3> = at.iter().map(|&x| a + (b - a) * x).collect();
    f.add(Tube::new(&pts, &at.iter().map(|&x| interp(x, &t, &r)).collect::<Vec<_>>(), false), k);
}

/// Open hand: three spread, hooked fingers `ln` long along d and a thumb, curling toward `palm`.
pub fn claw(cfg: &Cfg, f: &mut Field, wr: V3, d: V3, palm: V3, ln: f64) {
    let d = d.unit();
    let n = (palm - d * palm.dot(d)).unit();
    let s = d.cross(n);
    f.add(Ellipsoid(wr + d * 0.85, v(1.15, 0.7, 1.2), M3([s, n, d])), 0.35);
    for (sp, off, l) in [(-0.55, -0.75, 0.92), (0.0, 0.0, 1.05), (0.55, 0.75, 0.92)] {
        let b = wr + d * 1.5 + s * off;
        let e = (d + s * sp).unit();
        let k1 = b + e * ln * 0.42 - n * 0.2;
        let k2 = k1 + (e + n * 0.45).unit() * ln * 0.3 * l;
        f.add(Cone(b, k1, 0.55, 0.5), 0.15);
        f.add(Sphere(k1 - n * 0.05, 0.56), 0.08);
        horn(cfg, f, &[k1, k2, k2 + (e * 0.6 + n).unit() * ln * 0.36 * l], 0.52, 0.26, 0.06, 1.8, 6);
    }
    // the thumb points to the figure's middle
    let b = wr + d * 0.6 - s * 0.95;
    let k1 = b + (n * 0.6 + d * 0.2 - s).unit() * ln * 0.34;
    f.add(Cone(b, k1, 0.55, 0.5), 0.15);
    f.add(Sphere(k1, 0.53), 0.08);
    let end = k1 + (n + d).unit() * ln * 0.5;
    horn(cfg, f, &[k1, k1 + (n + d * 0.5 - s * 0.3).unit() * ln * 0.25, end], 0.5, 0.26, 0.06, 1.8, 6);
}

/// Lick of fire at c: a teardrop drawn out into a swaying point, with two smaller tongues wrapped round it. `turn` (radians)
/// is the direction in which it sways.
pub fn flame(cfg: &Cfg, f: &mut Field, c: V3, h: f64, r: f64, turn: f64) {
    let a = v(turn.cos(), turn.sin(), 0.0);
    let q = spline(
        &[
            c - UP * r * 0.5,
            c + UP * h * 0.22,
            c + UP * h * 0.5 + a * r * 0.35,
            c + UP * h * 0.78 - a * r * 0.25,
            c + UP * h + a * r * 0.3,
        ],
        6,
    );
    let rs = [r * 0.6, r, r * 0.72, r * 0.45, tip(cfg, 0.24)];
    let rs: Vec<f64> = linspace(0.0, 1.0, q.len()).map(|t| interp(t, &[0.0, 0.28, 0.55, 0.8, 1.0], &rs)).collect();
    f.add(Tube::new(&q, &rs, false), 0.1);
    for (g, l) in [(1.0, 0.62), (-1.0, 0.5)] {
        let b = v(-a[1], a[0], 0.0) * g;
        let pts = [c + b * r * 0.4, c + b * r * 1.05 + UP * h * 0.25, c + b * r + a * 0.2 + UP * h * l];
        horn(cfg, f, &pts, r * 0.6, 0.27, 0.15, 1.8, 6);
    }
}

/// Broken slab of rock round (c.x, c.y) from z0 to z1: an irregular polygon in plan, undercut slightly, with a tilted top.
pub fn slab<'a>(
    c: (f64, f64),
    r: f64,
    z0: f64,
    z1: f64,
    tilt: (f64, f64),
    seed: u64,
    stone: &'a (dyn Fn(V3) -> f64 + Send + Sync),
) -> impl Prim + 'a {
    let mut rng = Rng::new(seed);
    let m = 9;
    let an = rng.uniforms(-0.28, 0.28, m);
    let rr = rng.uniforms(0.86, 1.04, m);
    let sl = rng.uniforms(-0.08, 0.2, m);
    let sides: Vec<[f64; 4]> = (0..m)
        .map(|i| {
            let a = 2.0 * PI * (i as f64 + an[i]) / m as f64;
            [a.cos(), a.sin(), r * rr[i], sl[i]]
        })
        .collect();
    let shape = move |p: V3| {
        let (dx, dy) = (p[0] - c.0, p[1] - c.1);
        let d = sides.iter().map(|[x, y, q, k]| dx * x + dy * y - q + k * (p[2] - z0)).fold(f64::NEG_INFINITY, f64::max);
        let t = p[2] - z1 - tilt.0 * dx - tilt.1 * dy;
        (d * 0.97).max(t).max(z0 - p[2]) + stone(p)
    };
    Func(shape, v(c.0 - r * 1.2, c.1 - r * 1.2, z0 - 0.3), v(c.0 + r * 1.2, c.1 + r * 1.2, z1 + 1.0))
}

/// Trim to the base: nothing below its middle, nothing past its edge r_b, and near its top nothing past r_top - inset.
/// Then the hollows are filled.
pub fn trim(f: &mut Field, h: f64, r_b: f64, r_top: f64, inset: f64) {
    f.map(|p, d| {
        let rad = p[0].hypot(p[1]);
        let d = d.max(h - 0.6 - p[2]);
        let d = if p[2] < h + 0.4 { d.max(rad - (r_top - inset)) } else { d };
        d.max(rad - (r_b - 0.05))
    });
    f.fill_voids();
}

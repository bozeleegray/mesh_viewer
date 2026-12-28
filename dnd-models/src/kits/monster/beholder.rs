//! Body, eyes and eyestalks of the eye tyrants (`detailed/beholder.py`).
use crate::Cfg;
use crate::geom::{M3, V3, linspace, v};
use crate::kits::common::arclen;
use crate::kits::fiend::cubic;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Func, Prim, Ring, Sphere};
use std::f64::consts::PI;

/// Semi-axes of the body: x side, y front to back, z up.
pub const RADII: V3 = v(11.4, 11.0, 10.4);

/// Direction in the body's own axes: az from the front (-Y) toward its left (+X), el up from the equator (radians).
pub fn dir(az: f64, el: f64) -> V3 {
    v(az.sin() * el.cos(), -az.cos() * el.cos(), el.sin())
}

/// Point of the body along a direction, and the outward normal there.
pub fn surf(u: V3) -> (V3, V3) {
    let u = u.unit();
    let p = u / u.zip(RADII, |a, b| a / b).len();
    (p, p.zip(RADII, |a, b| a / (b * b)).unit())
}

struct Plate {
    seed: V3,
    /// Direction to its proud edge.
    tilt: V3,
}

/// The body with n overlapping chitin plates displaced into its surface: seams sunk between the cells of a spherical
/// Voronoi, each plate domed and tilted, fading into wrinkled flesh in cones round the eye and the mouth.
/// bare: (direction, angle that is all flesh, angle where the plates begin).
pub fn chitin_body(c: V3, r: M3, n: usize, seed: u64, bare: &[(V3, f64, f64)]) -> impl Prim + 'static {
    let mut rng = Rng::new(seed);
    // the edge toward the back and bottom stands proud: scales lie back off the face
    let back = v(0.0, 1.0, -0.5);
    let plates = (0..n).map(|i| {
        let i = i as f64 + 0.5;
        let phi = (1.0 - 2.0 * i / n as f64).acos();
        let th = PI * (1.0 + 5.0_f64.sqrt()) * i;
        let seed = (v(th.cos() * phi.sin(), th.sin() * phi.sin(), phi.cos()) + rng.normal3(0.0, 0.09)).unit();
        let t = back - seed * seed.dot(back);
        Plate { seed, tilt: t / (t.len() + 1e-9) }
    });
    let plates = plates.collect::<Vec<_>>();
    let cell = (4.0 * PI / n as f64).sqrt();
    let bare = bare.iter().map(|&(d, a0, a1)| (d.unit(), a0.cos(), a1.cos())).collect::<Vec<_>>();
    let (na, nb) = (Noise3::new(0.55, seed + 1), Noise3::new(1.6, seed + 2));
    let body = Ellipsoid(c, RADII, r);
    let shape = move |p: V3| {
        let d = body.at(p);
        if d.abs() >= 1.3 {
            return d;
        }
        let q = r.inv(p - c).zip(RADII, |a, b| a / b).unit();
        let (mut near, mut next, mut on) = (f64::INFINITY, f64::INFINITY, &plates[0]);
        for plate in &plates {
            let dist = (q - plate.seed).len();
            if dist < near {
                (near, next, on) = (dist, near, plate);
            } else if dist < next {
                next = dist;
            }
        }
        let seam = 0.34 * (1.0 - (next - near) / 0.05).clamp(0.0, 1.0).powf(1.5);
        let dome = -0.14 * (1.0 - (near / (0.62 * cell)).powi(2)).clamp(0.0, 1.0);
        let tilt = -0.11 * ((q - on.seed).dot(on.tilt) / (0.5 * cell)).clamp(-1.0, 1.0);
        let w = bare.iter().map(|&(u, inner, outer)| ((inner - q.dot(u)) / (inner - outer)).clamp(0.0, 1.0)).fold(1.0, f64::min);
        let flesh = 0.07 * na.at(p) + 0.1 * nb.at(p).abs() - 0.04;
        d + (w * (seam + dome + tilt) + (1.0 - w) * flesh) * ((1.3 - d.abs()) / 0.4).clamp(0.0, 1.0)
    };
    let e = V3::splat(RADII[0].max(RADII[1]).max(RADII[2]) + 0.8);
    Func(shape, c - e, c + e)
}

/// Lids and gaze of an `eye`.
#[derive(Clone, Copy)]
pub struct Look {
    /// Axis of the opening between the lids, and which way is up.
    pub axis: V3,
    pub up: V3,
    /// How far the upper and the lower lid are open, in radii of the eyeball.
    pub lids: (f64, f64),
    /// Radius of the rolled rims of the lids.
    pub rim: Option<f64>,
    /// Where the eye looks, if not along the axis.
    pub gaze: Option<V3>,
    pub pupil: bool,
}

/// Eyelid: a shell of radius rl round the eyeball at c, kept only beyond the almond opening (upper lid: sgn 1, above
/// open * (1 - (x / w)^2); lower lid: sgn -1, below its mirror).
fn lid(c: V3, rl: f64, m: M3, sgn: f64, open: f64, w: f64) -> impl Prim {
    let shape = move |p: V3| {
        let q = m.inv(p - c);
        ((p - c).len() - rl).max(open * (1.0 - (q[0] / w).powi(2)).clamp(0.0, 1.0) - sgn * q[1])
    };
    Func(shape, c - V3::splat(rl), c + V3::splat(rl))
}

/// Eyeball of radius re between rolled lids, with a raised iris, a sunk limbus ring, radial striations and a round pupil.
pub fn eye(cfg: &Cfg, f: &mut Field, c: V3, re: f64, rng: &mut Rng, l: Look) {
    let mut look = l.axis.unit();
    let mut up = (l.up - look * l.up.dot(look)).unit();
    let mut side = up.cross(look);
    f.add(Sphere(c, re), 0.1);
    let rim = l.rim.unwrap_or_else(|| cfg.r_feature((0.16 * re).max(0.38)));
    for (sgn, open) in [(1.0, l.lids.0), (-1.0, l.lids.1)] {
        let skin = if re > 3.0 { 0.65 } else { cfg.pick(0.15, 0.35) };
        f.add(lid(c, re + skin, M3([side, up, look]), sgn, open * re, re * 0.97), 0.12);
        // rolled rim, an almond arc from corner to corner
        let arc = linspace(-1.0, 1.0, 11).map(|s| {
            let y = sgn * open * (1.0 - s * s).powf(0.8);
            let x = 0.96 * s * (1.0 - y * y).max(0.0).sqrt();
            let z = (1.0 - x * x - y * y).max(0.0).sqrt();
            c + (side * x + up * y + look * z) * (re * 1.08)
        });
        for w in arc.collect::<Vec<_>>().windows(2) {
            f.add(Cone(w[0], w[1], rim, rim), 0.12);
        }
    }
    for sx in [-1.0, 1.0] {
        f.add(Sphere(c + side * (sx * re * 0.98) + look * (re * 0.12), rim * 1.25), 0.2); // fleshy corners
    }
    if let Some(gaze) = l.gaze {
        look = gaze.unit();
        up = (up - look * up.dot(look)).unit();
        side = up.cross(look);
    }
    let ri = re * 0.5;
    let ic = c + look * (re * 0.985);
    f.add(Ellipsoid(ic, v(ri, ri, (re * 0.05).max(0.16)), M3([side, up, look])), 0.05);
    f.sub(Ring(c + look * (re * (ri / re).min(0.95).asin().cos()), look, ri, (re * 0.03).max(0.09)), 0.03);
    if re > 2.5 {
        for j in 0..16 {
            let a = 2.0 * PI * j as f64 / 16.0 + rng.uniform(-0.08, 0.08);
            let d = side * a.cos() + up * a.sin();
            f.sub(Cone(ic + d * (ri * 0.42) + look * 0.16, ic + d * (ri * 0.92) + look * 0.1, 0.1, 0.07), 0.02);
        }
    }
    if l.pupil {
        f.sub(Sphere(c + look * (re * 1.08), re * 0.24), 0.06);
    }
}

/// A ribbed eyestalk of a length, tapering from r0 to r1, rising from `root` (on the body, normal n0) and bending toward
/// `out`. Returns its tip and the direction there.
pub fn stalk(cfg: &Cfg, f: &mut Field, root: V3, n0: V3, out: V3, length: f64, rng: &mut Rng, (r0, r1): (f64, f64)) -> (V3, V3) {
    let side = (n0.cross(out) + V3::splat(1e-6)).unit();
    let wig = rng.uniform(0.18, 0.32) * (if rng.unit() < 0.5 { 1.0 } else { -1.0 }) * length;
    let ctrl = [
        root - n0 * 0.6,
        root + n0 * (length * 0.42),
        root + n0 * (length * 0.5) + out * (length * 0.32) + side * wig,
        root + n0 * (length * 0.38) + out * (length * 0.78) - side * (wig * 0.5),
    ];
    let n = ((length / 0.32) as usize).max(12);
    let ts = linspace(0.0, 1.0, n + 1).collect::<Vec<_>>();
    let pts = ts.iter().map(|&t| cubic(&ctrl, t)).collect::<Vec<_>>();
    let along = arclen(&pts);
    // annular ribs
    let r = |i: usize| cfg.r_feature((r0 + (r1 - r0) * ts[i].powf(0.8)) * (1.0 + 0.09 * (2.0 * PI * along[i] / 0.85).cos()));
    for i in 0..n {
        f.add(Cone(pts[i], pts[i + 1], r(i), r(i + 1)), if i < 2 { 0.9 } else { 0.12 });
    }
    f.add(Ring(root + n0 * 0.15, n0, r0 * 1.15, 0.5), 0.5); // fleshy collar where it leaves the body
    f.add(Ring(root + n0 * 0.75, n0, r0 * 0.95, 0.32), 0.3);
    (pts[n], (ctrl[3] - ctrl[2]).unit())
}

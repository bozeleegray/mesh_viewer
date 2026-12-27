//! Giant Seahorse (#1093), Large beast, 50 mm base, HP 16 (SRD 5.2): a bull seahorse reared up over a sunken temple,
//! its tail wound round a broken fluted column. It is hatching its young: one looks out of the brood pouch, one has
//! hooked its tail round the father's snout, one rides a sea fan and one a blade of kelp.
//! Body: eleven bony trunk rings on seven ridges, thirty-six tail rings on four, a spine where they cross; crowned
//! head with eye turrets, striped gill covers and tube snout; rayed fins. Base: rippled sand, the column, a fallen
//! capital, a drum, an amphora, brain coral, sponges, a starfish and a scallop.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, modulo, rot, v, M3, UP, V3};
use crate::kits::sculpt::*;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Cuboid, Displace, Ellipsoid, Func, Op, Prim, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::{PI, TAU};
use std::sync::Arc;

const DIAM: f64 = 50.0;
const ID: M3 = M3::ID;
const SIDES: [f64; 2] = [-1.0, 1.0];
/// Foot of the column, over the base top.
const COLUMN: V3 = v(3.4, 5.4, 0.0);
const TRUNK_RINGS: f64 = 11.0;
const TAIL_RINGS: f64 = 36.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, r_top) = base_dims(DIAM);
    let mut o = vec![sand(h, r_top)];
    column(cfg, h, &mut o);
    ruins(cfg, h, &mut o);
    reef(cfg, h, &mut o);
    seahorse(cfg, h, &mut o);
    Ok(finish(cfg, DIAM, 0.155, cfg.pick(0.06, 0.11), &o)?.into())
}

// ---------------------------------------------------------------- body
/// The body as a chain of cross-sections with raised rings and ridges.
#[derive(Clone)]
struct Body {
    p: Vec<V3>,
    r: Vec<f64>,
    flat: Vec<f64>,  // half width over half depth
    tail: Vec<f64>,  // 0 on the trunk, 1 on the tail
    side: Vec<V3>,   // its left
    front: Vec<V3>,  // toward the belly
    phase: Vec<f64>, // rings from the nape
    relief: f64,
}

/// Radius of a cross-section with corners at the given angles, 1 at the corners and flat between them.
fn polygon(a: f64, corners: &[f64]) -> f64 {
    let n = corners.len();
    let i = (0..n).find(|&i| a < corners[i]).unwrap_or(0);
    let hi = corners[i] + if a < corners[i] { 0.0 } else { 360.0 };
    let lo = if i == 0 { corners[n - 1] - if a < corners[0] { 360.0 } else { 0.0 } } else { corners[i - 1] };
    let (half, mid) = ((hi - lo) / 2.0, (hi + lo) / 2.0);
    half.to_radians().cos() / (a - mid).to_radians().cos()
}

const TRUNK: [f64; 7] = [-152.0, -106.0, -54.0, 0.0, 54.0, 106.0, 152.0];
const TAIL: [f64; 4] = [-135.0, -45.0, 45.0, 135.0];

impl Body {
    /// keys: center, half depth, half width over half depth, tail share. `side`: its left at the first key.
    fn new(keys: &[(V3, f64, f64, f64)], n: usize, side: V3, relief: f64) -> Body {
        let p = spline(&keys.iter().map(|k| k.0).collect::<Vec<_>>(), n);
        let q = spline(&keys.iter().map(|k| v(k.1, k.2, k.3)).collect::<Vec<_>>(), n);
        let m = p.len();
        let (mut sides, mut fronts, mut phase) = (Vec::new(), Vec::new(), vec![0.0]);
        let mut s = side;
        for i in 0..m {
            let t = (p[(i + 1).min(m - 1)] - p[i.saturating_sub(1)]).unit();
            s = (s - t * s.dot(t)).unit();
            sides.push(s);
            fronts.push(s.cross(t)); // down the body x its left = belly side, see seahorse()
            if i > 0 {
                phase.push(phase[i - 1] + (p[i] - p[i - 1]).len() / (0.38 * q[i][0] + 1.1));
            }
        }
        // whole numbers of rings on the trunk and on the tail
        let k = (0..m).find(|&i| q[i][2] > 0.5).unwrap_or(m - 1);
        let (a, b) = (phase[k], phase[m - 1] - phase[k]);
        for x in &mut phase {
            *x = if *x <= a { *x / a * TRUNK_RINGS } else { TRUNK_RINGS + (*x - a) / b * TAIL_RINGS };
        }
        let get = |c: usize| q.iter().map(|x| x[c]).collect::<Vec<_>>();
        Body { r: get(0), flat: get(1), tail: get(2).iter().map(|x| x.clamp(0.0, 1.0)).collect(), p, side: sides, front: fronts, phase, relief }
    }
    /// Direction down the chain at a point.
    fn down(&self, i: usize) -> V3 {
        self.front[i].cross(self.side[i])
    }
    /// Radius toward an angle from the belly (degrees), at a place on the chain.
    fn radius(&self, i: usize, t: f64, a: f64) -> f64 {
        let g = |x: &[f64]| lerp(x[i], x[i + 1], t);
        let (r, tail) = (g(&self.r), g(&self.tail));
        let corner = lerp(polygon(a, &TRUNK), polygon(a, &TAIL), step(0.3, 0.8, tail));
        let ring = modulo(g(&self.phase) + 0.5, 1.0) - 0.5;
        let near = |c: &[f64]| c.iter().map(|x| (modulo(a - x + 180.0, 360.0) - 180.0).abs()).fold(f64::INFINITY, f64::min);
        let ridge = lerp(bump(near(&TRUNK), 15.0), bump(near(&TAIL), 22.0), step(0.3, 0.8, tail));
        let k = self.relief * lerp(0.07 * r + 0.12, 0.05 * r + 0.13, tail);
        r * lerp(1.0, corner, 0.72) + k * (1.5 * (PI * ring).cos().powi(2) + 0.75 * ridge - 0.55)
    }
    /// Point on the skin and the direction outward, at a ring number and an angle from the belly.
    fn at(&self, phase: f64, a: f64) -> (V3, V3, f64) {
        let i = (0..self.p.len() - 1).find(|&i| self.phase[i + 1] >= phase).unwrap_or(self.p.len() - 2);
        let t = ((phase - self.phase[i]) / (self.phase[i + 1] - self.phase[i])).clamp(0.0, 1.0);
        let (sn, cs) = a.to_radians().sin_cos();
        let mix = |x: &[V3]| x[i] * (1.0 - t) + x[i + 1] * t;
        let d = mix(&self.front) * cs + mix(&self.side) * (sn * lerp(self.flat[i], self.flat[i + 1], t));
        let r = self.radius(i, t, a);
        (mix(&self.p) + d * r, d.unit(), lerp(self.r[i], self.r[i + 1], t))
    }
}

/// The body with pitted plates between its rings.
struct Skin(Body, Noise3);

impl Prim for Skin {
    fn bbox(&self) -> (V3, V3) {
        let b = &self.0;
        let e = |i: usize| V3::splat(b.r[i] * 1.12 + 0.3);
        (0..b.p.len()).map(|i| (b.p[i] - e(i), b.p[i] + e(i))).reduce(|a, b| (a.0.min(b.0), a.1.max(b.1))).expect("points")
    }
    fn at(&self, p: V3) -> f64 {
        let b = &self.0;
        let (mut best, mut at) = (f64::INFINITY, (0, 0.0));
        for i in 0..b.p.len() - 1 {
            let (d, q) = (b.p[i + 1] - b.p[i], p - b.p[i]);
            let t = (q.dot(d) / d.dot(d)).clamp(0.0, 1.0);
            let e = (q - d * t).len() - lerp(b.r[i], b.r[i + 1], t);
            if e < best {
                (best, at) = (e, (i, t));
            }
        }
        if best > 3.0 {
            return best - 0.6;
        }
        // slide to the cross-section whose plane holds p: the planes turn evenly along the chain, so rings run through bends
        let (mut i, mut t) = at;
        for _ in 0..6 {
            let (f0, f1) = ((p - b.p[i]).dot(b.down(i)), (p - b.p[i + 1]).dot(b.down(i + 1)));
            if f0 < 0.0 && i > 0 && (p - b.p[i - 1]).dot(b.down(i - 1)) < -f0 * 8.0 {
                i -= 1;
            } else if f1 > 0.0 && i + 2 < b.p.len() {
                i += 1;
            } else {
                t = if f0 - f1 > 1e-9 { (f0 / (f0 - f1)).clamp(0.0, 1.0) } else { t };
                break;
            }
        }
        let c = b.p[i] * (1.0 - t) + b.p[i + 1] * t;
        let q = p - c;
        let mix = |x: &[V3]| x[i] * (1.0 - t) + x[i + 1] * t;
        let flat = lerp(b.flat[i], b.flat[i + 1], t);
        let (x, y) = (q.dot(mix(&b.side)) / flat, q.dot(mix(&b.front)));
        let l = x.hypot(y);
        let r = b.radius(i, t, x.atan2(y).to_degrees());
        // past the ends of the chain the rest of q counts too
        let along = (q.dot(q) - q.dot(mix(&b.side)).powi(2) - y * y).max(0.0).sqrt();
        let pits = 0.075 * b.relief * self.1.at(p) * step(1.4, 2.6, b.r[i]);
        (l.hypot(along) - r - pits) * lerp(0.72, 0.85, flat)
    }
}

/// Membrane fin on bony rays. Frame: x across, y outward, z along its foot of half length b.
fn fin(l: Place, b: f64, len: f64, rays: f64, half: f64, fan: f64, wave: f64) -> impl Prim {
    let e = b * (1.0 + fan) + 0.6;
    let c = l.p(0.0, len / 2.0, 0.0);
    let ext = l.r.extent(v(half + wave + 0.6, len / 2.0 + 1.6, e));
    let f = move |p: V3| {
        let q = l.local(p);
        let y = q[1].max(0.0) / len;
        let u = q[2] / (b * (1.0 + fan * y));
        let ray = (u * rays * PI).cos();
        let top = len * (1.0 - u * u).max(0.0).powf(0.42) * (1.0 + 0.05 * ray);
        let x = q[0] - wave * (2.4 * u + 2.0 * y).sin() * y;
        let t = half * lerp(1.12, 0.9, y) + 0.13 * ray;
        smax(x.abs() - t, ((q[1] - top) * 0.7).max(-q[1] - 1.1).max((u.abs() - 1.0) * b * 0.8), 0.16) * 0.85
    };
    Func(f, c - ext, c + ext)
}

fn seahorse(cfg: &Cfg, h: f64, o: &mut Vec<Op>) {
    let fwd = v(-0.46, -0.89, 0.0).unit(); // it looks past the viewer's left shoulder
    let left = UP.cross(fwd);
    let foot = COLUMN + UP * h;
    let at = |u: f64, s: f64, z: f64| foot + fwd * u + left * s + UP * z;
    let coil = |deg: f64, r: f64, z: f64| at(r * deg.to_radians().cos(), r * deg.to_radians().sin(), z);
    let t = 0.0;
    let mut keys = vec![
        (at(6.3, 0.0, 44.2), 2.5, 0.8, t), (at(4.2, 0.0, 41.0), 2.75, 0.8, t), (at(3.2, 0.0, 36.8), 3.4, 0.76, t),
        (at(4.5, 0.0, 31.8), 5.1, 0.78, t), (at(6.8, 0.0, 26.6), 6.1, 0.78, t), (at(7.7, 0.0, 21.6), 5.3, 0.78, t),
        (at(7.0, 0.3, 17.2), 3.6, 0.84, 0.35),
    ];
    for (deg, r, z, thick) in [
        (14.0, 6.45, 13.4, 2.75), (66.0, 6.15, 10.9, 2.45), (125.0, 5.95, 9.0, 2.2), (190.0, 5.75, 7.4, 2.0), (255.0, 5.6, 6.0, 1.82),
        (320.0, 5.45, 4.8, 1.65), (385.0, 5.35, 3.8, 1.5), (450.0, 5.3, 2.95, 1.38), (515.0, 5.35, 2.2, 1.27), (580.0, 5.7, 1.6, 1.17),
    ] {
        keys.push((coil(deg, r, z), thick, 0.98, 1.0));
    }
    // the end lifts off the sand and curls in on itself
    let e = coil(626.0, 6.4, 1.5);
    for (f, s, z, r) in [(0.0, 0.0, 0.0, 1.1), (3.2, -1.6, 0.4, 1.05), (6.1, -2.6, 2.4, 1.0), (6.4, -2.6, 5.0, 0.93), (4.5, -2.2, 6.2, 0.86), (3.1, -1.9, 4.9, 0.8), (3.9, -1.9, 3.7, 0.74)] {
        keys.push((e + fwd * f + left * s + UP * z, cfg.pick(r, r.max(0.85)), 1.0, 1.0));
    }
    // `side` x (down the body) has to point to the belly: down x forward = its right, so its right goes in
    let body = Body::new(&keys, 12, -left, cfg.pick(1.0, 0.8));
    o.push(add(Skin(body.clone(), Noise3::new(0.75, 1096)), 0.0));

    // spines where rings and ridges cross, every third one longer
    let mut i = 1.0;
    while i < TRUNK_RINGS + TAIL_RINGS - 5.0 {
        let trunk = i < TRUNK_RINGS + 0.5;
        for &a in if trunk { &TRUNK[..] } else { &TAIL[..] } {
            let (p, d, r) = body.at(i, a);
            let long = i as usize % 3 == 1;
            let k = (0.11 * r + 0.32) * if long { 1.7 } else { 0.95 } * if a.abs() > 100.0 { 1.25 } else { 1.0 };
            let up = if trunk { UP * 0.25 } else { v(0.0, 0.0, 0.0) };
            let w = 0.12 * r + 0.24;
            if !cfg.fdm || long || trunk {
                o.push(add(Cone(p - d * 0.35, p + (d + up).unit() * k, cfg.pick(w, w.max(0.6)), cfg.pick(0.26, 0.45)), 0.12));
            }
        }
        i += 1.0;
    }

    // dorsal fin over the last trunk rings, a low anal fin under the pouch
    let (p, d, _) = body.at(9.1, 180.0);
    let (q, _, _) = body.at(7.3, 180.0);
    let along = (q - p).unit();
    let l = Place::new(p + along * 2.0 - d * 0.5, basis(along, d), 1.0);
    o.push(add(fin(l, 3.5, 7.0, 8.0, cfg.pick(0.42, 0.55), 0.45, 0.7), 0.35));

    pouch(cfg, &body, o);
    head(cfg, Place::new(at(8.0, 0.0, 46.6), basis(UP, -(fwd + left * 0.12).unit()) * rot(17.0, 0.0, 0.0), 1.0), o);
}

/// Brood pouch at the root of the tail, its mouth stretched by the young one looking out.
fn pouch(cfg: &Cfg, b: &Body, o: &mut Vec<Op>) {
    let (p, d, _) = b.at(TRUNK_RINGS + 0.7, 0.0);
    let down = (b.at(TRUNK_RINGS + 2.2, 0.0).0 - b.at(TRUNK_RINGS - 0.8, 0.0).0).unit();
    let l = Place::new(p - d * 0.3, basis(-down, d), 1.0); // y outward, z up along the belly
    let nz = Arc::new(Noise3::new(1.2, 1093));
    let wrinkle = move |q: V3| {
        let k = l.local(q);
        0.05 * (3.4 * k[2] + 1.2 * nz.at(q)).sin() * step(-0.5, 1.0, k[1]) + 0.07 * nz.at(q * 0.9)
    };
    o.push(add(Displace(l.ell([0.0, 0.5, -0.3], [2.9, 2.6, 4.9], ID), wrinkle, 0.15), 0.7));
    let m = Place::new(l.p(0.0, 2.35, 2.9), l.r * rot(38.0, 0.0, 0.0), 1.0); // z: out of the mouth
    let lip: Vec<V3> = linspace(0.0, TAU, 25).map(|a| m.p(1.55 * a.sin(), 1.35 * a.cos(), 0.35 + 0.18 * (2.0 * a).cos())).collect();
    o.push(add(Tube::new(&lip, &[0.5; 25], false), 0.35));
    o.push(sub(Ellipsoid(m.p(0.0, 0.0, 0.9), v(1.25, 1.05, 1.1), m.r), 0.12));
    // head and shoulders of the young one, one fin over the lip
    let f = Place::new(m.p(0.0, 0.1, 2.3), basis(UP, -d) * rot(4.0, 0.0, 24.0), 1.12);
    o.push(add(Cone(m.p(0.0, 0.0, -0.6), f.p(0.0, 0.5, -0.4), 0.85, 0.7), 0.1));
    fry_head(cfg, &f, o);
}

fn head(cfg: &Cfg, l: Place, o: &mut Vec<Op>) {
    let fine = !cfg.fdm;
    // skull, cheeks, tube snout with a small upturned mouth
    o.push(add(l.ell([0.0, 0.0, 0.3], [2.45, 3.5, 2.95], ID), 0.9));
    o.push(add(l.cone([0.0, 1.0, -0.6], [0.0, 2.6, -2.2], 2.6, 2.3), 0.9));
    o.push(add(l.cone([0.0, -2.0, 0.0], [0.0, -4.6, -0.85], 2.0, 1.45), 0.7));
    o.push(add(l.vine(&[[0.0, -3.8, -0.8], [0.0, -6.4, -1.25], [0.0, -8.8, -1.45], [0.0, -10.2, -1.4]], &[1.5, 1.18, 1.12, 1.4]), 0.35));
    o.push(add(l.ell([0.0, -10.5, -1.75], [1.15, 1.0, 1.05], ID), 0.3));
    o.push(sub(l.vine(&[[-1.3, -10.4, -1.05], [-0.75, -11.3, -1.35], [0.0, -11.6, -1.45], [0.75, -11.3, -1.35], [1.3, -10.4, -1.05]], &[0.16, 0.24, 0.28, 0.24, 0.16]), 0.08));
    if fine {
        for y in [-5.6, -6.7, -7.8, -8.9] {
            let r = 1.18 + 0.02 * (y + 7.0f64).abs();
            o.push(add(Ring(l.p(0.0, y, -1.12 + 0.05 * (y + 6.0)), l.dir(0.0, 1.0, 0.15), r, 0.13), 0.12)); // rings of the snout
        }
    }
    for s in SIDES {
        // gill cover with ribs fanning from the eye, the slit behind it
        o.push(add(l.ell([s * 1.35, 1.3, -1.3], [1.45, 2.5, 2.25], rot(12.0, 0.0, s * 8.0)), 0.45));
        if fine {
            for a in linspace(-62.0, 58.0, 7) {
                let (sn, cs) = f64::to_radians(a).sin_cos();
                let q = |k: f64, x: f64| [s * x, 0.0 + k * cs, -0.75 + k * sn * 0.9];
                o.push(sub(l.vine(&[q(0.7, 2.75), q(1.9, 2.85), q(3.1, 2.35)], &[0.1, 0.2, 0.12]), 0.12));
            }
        }
        let g = [[s * 2.0, 3.0, 0.7], [s * 2.35, 3.75, -0.7], [s * 2.0, 3.5, -2.3], [s * 1.2, 2.6, -3.5]];
        o.push(sub(l.vine(&g, &[0.16, 0.34, 0.34, 0.16]), 0.15));
        // eye turret: rings of skin, eyeball, slit pupil
        let e = l.p(s * 1.95, -1.35, 0.75);
        let d = l.dir(s, -0.42, 0.18);
        let m = basis(d, l.dir(0.0, 0.0, 1.0));
        o.push(add(Disc(e - d * 1.6, e + d * 0.35, 2.0, 1.4, 0.4), 0.5));
        o.push(add(Ring(e + d * 0.45, d, 1.1, cfg.pick(0.34, 0.42)), 0.15));
        if fine {
            o.push(add(Ring(e, d, 1.52, 0.2), 0.12));
        }
        o.push(add(Sphere(e + d * 0.02, 1.05), 0.03));
        o.push(sub(Ellipsoid(e + d * 1.0, v(0.6, cfg.pick(0.24, 0.3), 0.32), m), 0.04));
        // spines: over the eye, on the cheek, at the temple
        o.push(add(l.cone([s * 1.7, -0.9, 1.7], [s * 2.5, -0.6, 3.5], 0.62, cfg.pick(0.26, 0.45)), 0.2));
        o.push(add(l.cone([s * 1.7, 0.2, -2.7], [s * 2.35, 0.1, -4.4], 0.6, cfg.pick(0.26, 0.45)), 0.2));
        o.push(add(l.cone([s * 1.9, 1.6, 1.3], [s * 3.1, 2.4, 2.0], 0.55, cfg.pick(0.26, 0.45)), 0.2));
        // small fin behind the gill
        let q = Place::new(l.p(s * 2.2, 3.3, -1.0), M3([l.dir(0.95, -s * 0.3, 0.0), l.dir(s * 0.45, 1.0, -0.1), l.dir(0.0, 0.0, 1.0)]), 1.0);
        let y = (q.r.0[1] - q.r.0[2] * q.r.0[1].dot(q.r.0[2])).unit();
        let q = Place { r: M3([y.cross(q.r.0[2]), y, q.r.0[2]]), ..q };
        o.push(add(fin(q, 1.5, 3.4, 5.0, cfg.pick(0.36, 0.5), 0.4, 0.2), 0.2));
    }
    o.push(add(l.cone([0.0, -3.0, 1.3], [0.0, -3.9, 2.5], 0.6, cfg.pick(0.28, 0.45)), 0.25)); // nose spine

    // coronet: a waisted stalk opening into five points
    let c = Place::new(l.p(0.0, 0.9, 2.6), l.r * rot(-14.0, 0.0, 0.0), 1.0);
    o.push(add(c.cone([0.0, 0.0, -0.3], [0.0, 0.0, 1.9], 1.55, 1.05), 0.5));
    o.push(add(c.disc([0.0, 0.0, 1.5], [0.0, 0.0, 2.8], 1.15, 1.6, 0.3), 0.3));
    for i in 0..5 {
        let a = TAU * i as f64 / 5.0 + PI / 2.0;
        let q = |r: f64, z: f64| [r * a.cos(), r * a.sin(), z];
        o.push(add(c.vine(&[q(1.0, 2.0), q(1.75, 3.1), q(2.35, 4.7)], &[0.62, 0.55, cfg.pick(0.28, 0.46)]), 0.15));
        o.push(add(c.cone(q(1.35, 1.0), q(2.15, 1.35), 0.4, cfg.pick(0.24, 0.45)), 0.12));
    }
    o.push(sub(c.ell([0.0, 0.0, 3.2], [1.0, 1.0, 0.75], ID), 0.2));
    // skin fronds down the nape
    let r0 = cfg.pick(0.42, 0.52);
    let r1 = cfg.pick(0.32, 0.47);
    for (y, z, k, s) in [(2.9, 2.6, 1.0, 0.25), (4.0, 0.7, 0.9, -0.3), (4.4, -1.5, 0.8, 0.25)] {
        let p = |a: f64, b: f64, x: f64| [s * x, y + a * k, z + b * k];
        o.push(add(l.vine(&[p(-0.8, -0.8, 0.0), p(0.8, 0.8, 1.0), p(2.3, 1.1, 2.4), p(3.3, 2.1, 2.0)], &[0.6, r0, r0, r1]), 0.2));
        o.push(add(l.vine(&[p(0.9, 0.85, 1.1), p(1.4, 2.0, 0.2), p(1.4, 2.9, -0.6)], &[r0, r0, r1]), 0.08));
        o.push(add(l.vine(&[p(2.0, 1.1, 2.1), p(2.9, 0.5, 3.6), p(3.7, 0.4, 4.0)], &[r0, r0, r1]), 0.08));
    }

    // a young one with its tail hooked round the snout
    let e = [0.0, -7.7, -1.3];
    let ring: Vec<V3> = linspace(-0.6, TAU + 0.4, 26)
        .map(|a| l.p(e[0] + 1.62 * a.sin(), e[1] + 0.16 * a - 0.5, e[2] + 1.62 * a.cos()))
        .collect();
    let q = |x: f64, y: f64, z: f64| l.p(e[0] + x, e[1] + y, e[2] + z);
    let mut path: Vec<V3> = ring.into_iter().rev().collect();
    path.extend([q(-1.2, -0.9, 2.3), q(-0.6, -1.35, 3.4), q(0.2, -1.1, 4.7), q(0.25, -0.5, 5.9)]);
    path.reverse();
    let f = Place::new(q(0.2, -0.75, 7.0), l.r * rot(-6.0, 0.0, -38.0), 1.1);
    fry(cfg, &path, &f, o);
}

// ---------------------------------------------------------------- the young
fn fry_head(cfg: &Cfg, l: &Place, o: &mut Vec<Op>) {
    o.push(add(l.ell([0.0, 0.0, 0.0], [0.78, 1.0, 0.85], ID), 0.2));
    o.push(add(l.cone([0.0, -0.6, -0.15], [0.0, -2.05, -0.45], 0.55, 0.42), 0.15));
    o.push(add(l.ball([0.0, -2.15, -0.45], 0.47), 0.08));
    for s in SIDES {
        o.push(add(l.ball([s * 0.6, -0.42, 0.22], 0.42), 0.04));
        if !cfg.fdm {
            o.push(sub(l.ball([s * 0.98, -0.55, 0.25], 0.17), 0.03));
        }
    }
    for (x, y, z) in [(0.0, 0.25, 1.75), (-0.5, 0.5, 1.5), (0.5, 0.5, 1.5)] {
        o.push(add(l.cone([x * 0.4, 0.25, 0.6], [x, y, z], 0.42, cfg.pick(0.26, 0.42)), 0.08));
    }
}

/// Small seahorse along a path from the neck to the tip of the tail, the head at its own place.
fn fry(cfg: &Cfg, path: &[V3], head: &Place, o: &mut Vec<Op>) {
    let p = spline(path, 5);
    let n = p.len();
    let mut s = 0.0;
    let r: Vec<f64> = (0..n)
        .map(|i| {
            if i > 0 {
                s += (p[i] - p[i - 1]).len();
            }
            let base = lerp(0.62, 1.05, step(0.0, 2.0, s)) - 0.52 * step(2.3, 5.2, s) - 0.1 * step(7.0, 14.0, s);
            base.max(cfg.pick(0.44, 0.52)) + cfg.pick(0.04, 0.0) * (s * TAU / 0.85).cos()
        })
        .collect();
    o.push(add(Cone(head.p(0.0, 0.35, -0.2), p[0], 0.7, 0.72), 0.15));
    o.push(add(Tube::new(&p, &r, false), 0.08));
    fry_head(cfg, head, o);
    // small back fin, a few spines down the back
    let back = head.dir(0.0, 1.0, 0.0);
    let near = |d: f64| (0..n).find(|&i| (p[i] - p[0]).len() > d).unwrap_or(n - 1);
    let i = near(2.7);
    let m = basis((p[i - 1] - p[i + 1]).unit(), back);
    o.push(add(Ellipsoid(p[i] + m.0[1] * 1.15, v(cfg.pick(0.32, 0.46), 0.85, 0.85), m), 0.1));
    if !cfg.fdm {
        for d in [0.45, 1.15] {
            let i = near(d);
            o.push(add(Cone(p[i] + back * 0.4, p[i] + back * (r[i] + 0.4), 0.32, 0.2), 0.08));
        }
    }
}

// ---------------------------------------------------------------- base
fn sand(h: f64, r_top: f64) -> Op {
    let (n1, n2, n3) = (Noise2::new(7.0, 93), Noise2::new(2.2, 94), Noise2::new(0.7, 95));
    ground(h, r_top, 2.4, move |x, y| {
        let w = 2.1 * n1.at(x, y) + 0.7 * n2.at(x, y);
        let ripple = 0.5 + 0.5 * (1.75 * (0.35 * x + y) + w).sin();
        let drift = 0.9 * bump((x - COLUMN[0]).hypot(y - COLUMN[1]), 13.0);
        0.35 + 0.42 * ripple.powf(1.5) + 0.25 * n1.at(x + 30.0, y) + 0.04 * n3.at(x, y) + drift
    })
}

/// Fluted shaft on its molded foot, broken off, with a second drum joint and chips out of the arrises.
fn column(cfg: &Cfg, h: f64, o: &mut Vec<Op>) {
    let l = Place::new(COLUMN + UP * h, rot(-3.0, 2.0, 0.0), 1.0);
    o.push(add(l.cuboid([0.0, 0.0, 0.2], [5.1, 5.1, 1.0], 0.25, rot(0.0, 0.0, 21.0)), 0.0));
    let (nz, n2) = (Noise3::new(2.2, 931), Noise2::new(3.4, 932));
    let flutes = cfg.pick(16.0, 12.0);
    let f = move |p: V3| {
        let q = l.local(p);
        let (r, a) = (q[0].hypot(q[1]), q[0].atan2(q[1]));
        let flute = (flutes * a / 2.0).sin().abs(); // 0 on the sharp arris
        let worn = 0.35 * step(0.1, 0.8, nz.at(q));
        let joint = 0.3 * bump(q[2] - 7.4, 0.35);
        let radius = 3.75 - 0.02 * q[2] - 0.5 * flute.powf(0.7) - joint - worn * (1.0 - flute);
        let top = 13.3 + 0.22 * q[0] - 0.16 * q[1] + 0.9 * n2.at(q[0], q[1]) + 0.4 * n2.at(q[0] * 3.1 + 9.0, q[1] * 3.1);
        smax((r - radius) * 0.85, ((q[2] - top) * 0.8).max(-q[2]), 0.12)
    };
    o.push(add(Func(f, l.c - v(5.2, 5.2, 0.8), l.c + v(5.2, 5.2, 16.5)), 0.05));
    o.push(add(l.disc([0.0, 0.0, 1.0], [0.0, 0.0, 1.9], 4.7, 4.5, 0.4), 0.05));
}

/// What fell off it: a drum, the capital with its scrolls; a jar.
fn ruins(cfg: &Cfg, h: f64, o: &mut Vec<Op>) {
    // drum on its side
    let l = Place::new(v(-8.4, 14.2, h + 2.7), rot(90.0, 0.0, 62.0), 1.0);
    let nz = Noise3::new(2.0, 933);
    let f = move |p: V3| {
        let q = l.local(p);
        let (r, a) = (q[0].hypot(q[1]), q[0].atan2(q[1]));
        let radius = 3.6 - 0.45 * (16.0 * a / 2.0).sin().abs().powf(0.7) - 0.3 * step(0.2, 0.8, nz.at(q));
        let dowel = 0.75 - q[0].abs().max(q[1].abs());
        let end = q[2].abs() - 3.4;
        smax((r - radius) * 0.85, end.max(dowel.min(q[2].abs() - 2.6)), 0.12)
    };
    o.push(add(Func(f, l.c - V3::splat(5.4), l.c + V3::splat(5.4)), 0.1));

    // Ionic capital, upside up and half sunk
    let c = Place::new(v(13.6, -6.6, h + 2.3), rot(-34.0, -9.0, -24.0), 1.0);
    o.push(add(c.cuboid([0.0, 0.0, 2.1], [4.1, 3.0, 0.5], 0.12, ID), 0.0));
    o.push(add(c.cuboid([0.0, 0.0, 1.0], [3.4, 2.4, 0.8], 0.2, ID), 0.1));
    o.push(add(c.disc([0.0, 0.0, -2.2], [0.0, 0.0, 0.7], 2.4, 2.6, 0.2), 0.1));
    o.push(sub(c.cuboid([0.0, 0.0, 2.6], [0.8, 0.8, 0.7], 0.05, ID), 0.05)); // dowel hole
    o.push(sub(c.cuboid([3.9, 2.9, 2.4], [1.3, 0.9, 1.2], 0.1, rot(20.0, 0.0, 40.0)), 0.1)); // broken corner
    for i in 0..cfg.pick(9.0, 7.0) as usize {
        let x = -2.0 + 4.0 * i as f64 / (cfg.pick(9.0, 7.0) - 1.0);
        o.push(add(c.ell([x, -2.45, 0.55], [cfg.pick(0.3, 0.42), 0.45, 0.6], ID), 0.05)); // egg molding
    }
    for sx in SIDES {
        o.push(add(c.disc([sx * 3.3, -2.35, -0.1], [sx * 3.3, 2.35, -0.1], 1.75, 1.75, 0.2), 0.1));
        for sy in SIDES {
            let scroll: Vec<V3> = linspace(0.0, 1.0, 40)
                .map(|t| {
                    let (a, r) = (-PI / 2.0 + t * 2.1 * TAU, lerp(1.62, 0.3, t));
                    c.p(sx * (3.3 - r * a.cos()), sy * 2.42, -0.1 - r * a.sin())
                })
                .collect();
            let end = if cfg.fdm { 24 } else { 40 };
            o.push(add(Tube::new(&scroll[..end], &vec![cfg.pick(0.27, 0.36); end], false), 0.06));
            o.push(add(c.ball([sx * 3.3, sy * 2.4, -0.1], 0.42), 0.05));
        }
    }

    // amphora, half buried, sand running out of the mouth
    let a = Place::new(v(-13.2, -9.6, h + 2.2), rot(0.0, 74.0, 32.0), 1.0); // z: toward the mouth
    let prof = Profile(vec![
        [-5.6, 0.55, 0.55, 0.0, 0.0], [-4.4, 1.3, 1.3, 0.0, 0.0], [-2.0, 2.55, 2.55, 0.0, 0.0], [0.8, 3.0, 3.0, 0.0, 0.0],
        [2.8, 2.3, 2.3, 0.0, 0.0], [3.9, 1.25, 1.25, 0.0, 0.0], [5.4, 1.1, 1.1, 0.0, 0.0], [5.6, 1.5, 1.5, 0.0, 0.0], [6.1, 1.6, 1.6, 0.0, 0.0],
    ]);
    let fine = !cfg.fdm;
    let f = move |p: V3| {
        let q = a.local(p);
        let (_, r, rc) = prof.polar(q[0], q[1], q[2]);
        let t = q[0].atan2(q[1]);
        let band = if fine {
            0.14 * bump(q[2] - 2.0, 0.3) + 0.14 * bump(q[2] + 0.4, 0.3)
                - 0.17 * bump(q[2] - 0.8 - 0.42 * (2.0 * ((t * 7.0 / PI).rem_euclid(1.0) - 0.5).abs() - 0.5) * 2.0, 0.26)
        } else {
            0.2 * bump(q[2] - 0.8, 0.8)
        };
        let mouth = 0.75 - r + 0.25 * (q[2] - 5.2).min(0.0);
        smax((r - rc - band) * 0.8, (q[2] - 6.2).max(-q[2] - 5.6).max(if q[2] > 4.4 { mouth.min(q[2] - 4.6) } else { -9.0 }), 0.15)
    };
    o.push(add(Func(f, a.c - V3::splat(6.6), a.c + V3::splat(6.6)), 0.05));
    for s in SIDES {
        let r = cfg.pick(0.48, 0.55);
        o.push(add(a.vine(&[[0.0, s * 1.0, 5.1], [0.0, s * 2.5, 5.0], [0.0, s * 2.95, 3.7], [0.0, s * 2.4, 2.4]], &[r]), 0.12));
    }
}

fn reef(cfg: &Cfg, h: f64, o: &mut Vec<Op>) {
    let mut rng = Rng::new(1094);
    // sea fan: one flat, forking lattice, grown from a rock
    let l = Place::new(v(-14.6, 3.2, h), rot(0.0, 0.0, 24.0), 1.0);
    o.push(add(Displace(l.ell([0.0, 0.2, 0.7], [3.4, 2.5, 1.9], ID), relief(&Arc::new(Noise3::new(1.3, 940)), 0.3, V3::splat(1.0)), 0.35), 0.2));
    let mut tips = vec![([0.0, 0.0, 1.5], 0.0f64, 1.05f64, 0)];
    let mut top = l.p(0.0, 0.0, 12.0);
    while let Some((p, a, r, n)) = tips.pop() {
        let len = [3.0, 2.7, 2.5, 2.2, 1.9][n] * rng.uniform(0.88, 1.12);
        let q = [p[0] + len * a.sin(), 0.35 * (0.5 * p[0] + p[2] * 0.4).sin(), p[2] + len * a.cos()];
        let r1 = (r * 0.8).max(cfg.pick(0.42, 0.52));
        o.push(add(l.cone(p, q, r, r1), 0.12));
        if q[2] > l.local(top)[2] && q[0].abs() < 3.0 {
            top = l.p(q[0], q[1], q[2]);
        }
        if n < 4 {
            let w = [0.72, 0.46, 0.38, 0.34][n];
            for s in SIDES {
                tips.push((q, a + s * w * rng.uniform(0.8, 1.2), r1, n + 1));
            }
            if n < 1 {
                tips.push((q, a * 0.4, r1, n + 1));
            }
        }
    }
    // a young one on its highest twig
    let e = top;
    let q = |x: f64, y: f64, z: f64| e + l.r * v(x, y, z);
    let mut path: Vec<V3> = linspace(0.0, 1.75, 14).map(|t| q(0.75 * (t * TAU).cos(), 0.75 * (t * TAU).sin(), -2.1 + 1.0 * t)).collect();
    path.extend([q(-0.2, -1.2, 0.5), q(-0.1, -1.6, 1.7), q(0.1, -1.1, 3.0), q(0.2, -0.4, 4.1)]);
    path.reverse();
    fry(cfg, &path, &Place::new(q(0.25, -0.6, 5.2), rot(0.0, 0.0, 42.0), 1.1), o);

    // brain coral
    let b = Place::new(v(-4.6, -16.2, h + 0.4), ID, 1.0);
    let (nz, amp) = (Noise3::new(1.35, 941), cfg.pick(0.42, 0.34));
    let maze = move |p: V3| {
        let q = (p + V3::splat(0.5 * nz.at(p * 0.45))) * 2.35;
        let g = q[0].sin() * q[1].cos() + q[1].sin() * q[2].cos() + q[2].sin() * q[0].cos();
        amp * (1.0 - 1.9 * g.abs()).max(-0.4)
    };
    o.push(add(Displace(b.ell([0.0, 0.0, 0.7], [4.0, 3.3, 3.0], rot(0.0, 0.0, 20.0)), maze, 0.45), 0.1));
    // tube sponges
    for (x, y, len, r, dx, dy) in [(17.2, 4.6, 7.6, 1.45, 0.12, 0.1), (19.2, 1.8, 5.2, 1.25, 0.25, -0.12), (15.6, 7.6, 5.6, 1.3, -0.1, 0.2), (19.0, 6.4, 3.8, 1.1, 0.25, 0.15)] {
        let a = v(x, y, h + 0.2);
        let d = v(dx, dy, 1.0).unit();
        let e = a + d * len;
        o.push(add(vine(&[a, a + d * (len * 0.4) + v(0.25, 0.1, 0.0), e], &[r * 1.15, r * 0.85, r]), 0.25));
        o.push(add(Disc(e - d * 0.6, e + d * 0.75, r, r * 1.06, 0.25), 0.1));
        let bore = cfg.pick(1.0, 0.55);
        o.push(sub(Cone(e - d * 1.2, e + d * 1.6, r * 0.42 * bore, r * 0.68 * bore), 0.12));
        if !cfg.fdm {
            for i in 0..9 {
                let (t, w) = (0.2 + 0.075 * i as f64, 2.4 * i as f64);
                let m = basis(d, v(0.0, 1.0, 0.0));
                o.push(sub(Sphere(a + d * (len * t) + (m.0[0] * w.cos() + m.0[1] * w.sin()) * (r * 0.98), 0.3), 0.1));
            }
        }
    }
    // kelp, a young one hanging on to the tallest blade
    let blade = |x: f64, y: f64, tall: f64, turn: f64, o: &mut Vec<Op>| -> Vec<V3> {
        let w = |k: f64, z: f64| v(x + 1.5 * k * turn.cos(), y + 1.5 * k * turn.sin(), h + 0.2 + z);
        let stem = [w(0.0, 0.0), w(0.6, tall * 0.25), w(-0.35, tall * 0.5), w(0.55, tall * 0.76), w(0.1, tall)];
        o.push(add(vine(&stem, &[0.75, 0.62, 0.58, 0.55, 0.5]), 0.15));
        let p = spline(&stem, 8);
        for (i, k) in (3..p.len() - 1).step_by(4).enumerate() {
            let s = if i % 2 == 0 { 1.0 } else { -1.0 };
            let side = v(-(turn).sin(), turn.cos(), 0.0) * s;
            let d = (side + UP * 0.75).unit();
            let m = basis(d, v(turn.cos(), turn.sin(), 0.0)); // b: across the leaf
            let c = p[k] + d * 1.9;
            o.push(add(Ellipsoid(c, v(0.85, cfg.pick(0.42, 0.55), 2.2), m), 0.1));
            o.push(add(Sphere(p[k] + d * 0.35, 0.68), 0.08)); // float
            if !cfg.fdm {
                for q in SIDES {
                    o.push(sub(Cone(c - d * 1.2 + m.0[1] * (q * 0.5), c + d * 1.3 + m.0[1] * (q * 0.44), 0.26, 0.2), 0.06)); // midrib
                }
            }
        }
        p
    };
    let p = blade(11.4, 16.6, 21.0, 0.5, o);
    blade(6.8, 19.6, 14.0, 2.2, o);
    blade(15.6, 13.6, 11.0, -0.6, o);
    let e = p[p.len() - 1] - UP * 1.2;
    let q = |x: f64, y: f64, z: f64| e + v(x, y, z);
    let mut path: Vec<V3> = linspace(0.0, 1.5, 12).map(|t| q(0.85 * (t * TAU).cos(), 0.85 * (t * TAU).sin(), -1.4 + 1.1 * t)).collect();
    path.extend([q(-1.5, -0.8, 0.9), q(-2.2, -1.2, 2.2), q(-1.9, -1.2, 3.6), q(-1.2, -0.9, 4.7)]);
    path.reverse();
    fry(cfg, &path, &Place::new(q(-1.0, -1.2, 5.8), rot(0.0, 0.0, -28.0), 1.1), o);

    helmet(cfg, Place::new(v(-2.6, -9.0, h + 2.3), rot(-22.0, 17.0, -16.0), 1.0), o);
    // starfish, scallop, pebbles
    let s = Place::new(v(5.6, -15.8, h + 1.1), rot(-6.0, 5.0, 12.0), 1.0);
    o.push(add(s.ell([0.0, 0.0, 0.05], [1.25, 1.25, 0.75], ID), 0.2));
    for i in 0..5 {
        let a = TAU * i as f64 / 5.0 + 0.3;
        let q = |r: f64, z: f64, t: f64| [r * (a + t).cos(), r * (a + t).sin(), z];
        o.push(add(s.vine(&[q(0.5, 0.1, 0.0), q(2.0, 0.0, 0.1), q(3.5, -0.2, 0.3)], &[0.95, 0.75, 0.5]), 0.3));
        if !cfg.fdm {
            for k in 0..6 {
                let r = 0.5 + 0.52 * k as f64;
                o.push(add(s.ball(q(r, 1.0 - 0.135 * k as f64, 0.03 * k as f64), 0.23), 0.04));
            }
        }
    }
    let c = Place::new(v(14.6, -15.6, h + 0.6), rot(16.0, 0.0, -28.0), 1.0);
    let ribs = cfg.pick(9.0, 7.0);
    let shell = move |p: V3| {
        let q = c.local(p);
        let (x, y) = (q[0], q[1] + 1.9);
        let (a, r) = (x.atan2(y), x.hypot(y));
        let rib = (a * ribs * 2.0).cos();
        let edge = 3.9 - 0.9 * a * a + 0.14 * rib;
        let dome = 1.5 * (1.0 - (r / 4.1 - 0.35).powi(2) * 1.6).max(0.0) * (1.0 - 0.45 * a * a) + 0.15 * rib * step(0.5, 1.8, r);
        smax((q[2] - dome) * 0.75, ((r - edge) * 0.8).max((a.abs() - 1.05) * r * 0.8).max(-q[2] - 1.2), 0.15)
    };
    o.push(add(Func(shell, c.c - V3::splat(4.6), c.c + V3::splat(4.6)), 0.05));
    o.push(add(c.cuboid([0.0, -1.75, 0.25], [1.25, 0.5, 0.4], 0.15, ID), 0.1));
    let mut rng = Rng::new(1095);
    for _ in 0..16 {
        let (a, r) = (rng.uniform(0.0, TAU), rng.uniform(15.0, 22.0));
        let s = rng.uniform(0.6, 1.15);
        let m = rot(rng.uniform(-20.0, 20.0), rng.uniform(-20.0, 20.0), rng.uniform(0.0, 180.0));
        o.push(add(Ellipsoid(v(r * a.cos(), r * a.sin(), h + 0.6), v(s, s * 0.75, s * 0.6), m), 0.1));
    }
    o.push(add(Cuboid(v(20.4, -4.6, h + 0.9), v(1.2, 0.9, 0.8), 0.12, rot(14.0, 22.0, 40.0)), 0.05)); // splinter of marble
    o.push(add(Cuboid(v(-17.6, -2.2, h + 0.8), v(1.2, 0.9, 0.8), 0.12, rot(-14.0, 12.0, 70.0)), 0.05));
}

/// Bronze helmet with cheek pieces and a crest, left by some diver.
fn helmet(cfg: &Cfg, l: Place, o: &mut Vec<Op>) {
    o.push(add(l.ell([0.0, 0.1, 0.3], [2.45, 2.95, 2.75], ID), 0.05));
    o.push(add(l.cone([0.0, 0.2, 0.0], [0.0, 0.5, -2.4], 2.35, 2.25), 0.3));
    o.push(add(l.ell([0.0, 1.9, -2.5], [2.3, 1.7, cfg.pick(0.55, 0.75)], rot(-18.0, 0.0, 0.0)), 0.25)); // neck guard
    for s in SIDES {
        o.push(add(l.cuboid([s * 1.35, -1.75, -1.75], [0.85, 0.85, 1.75], 0.4, rot(-8.0, 0.0, s * 28.0)), 0.3)); // cheek piece
        o.push(sub(l.ell([s * 1.02, -2.75, 0.0], [0.72, 1.1, 0.48], rot(0.0, s * 14.0, 0.0)), 0.08)); // eye
        o.push(add(l.vine(&[[s * 0.35, -2.95, 0.75], [s * 1.15, -2.7, 0.85], [s * 1.95, -1.95, 0.45]], &[cfg.pick(0.24, 0.34)]), 0.1)); // brow
    }
    o.push(sub(l.cuboid([0.0, -2.6, -2.0], [0.42, 1.4, 1.6], 0.15, ID), 0.1));
    o.push(add(l.cone([0.0, -2.85, 0.7], [0.0, -3.1, -1.1], 0.38, 0.45), 0.1)); // nose guard
    let ribs = !cfg.fdm;
    let crest = move |p: V3| {
        let q = l.local(p);
        let (y, z) = (q[1] - 0.1, q[2] - 0.3);
        let (a, r) = (y.atan2(z), y.hypot(z));
        let hair = if ribs { 0.1 * (26.0 * a).sin() } else { 0.0 };
        let top = 4.35 - 0.35 * (a - 0.2).abs() + hair;
        smax(q[0].abs() - 0.56 + hair * 0.5, ((r - top) * 0.8).max(2.4 - r).max((a - 0.35).abs() * r - 1.45 * r), 0.15)
    };
    o.push(add(Func(crest, l.c - V3::splat(5.0), l.c + V3::splat(5.0)), 0.1));
}

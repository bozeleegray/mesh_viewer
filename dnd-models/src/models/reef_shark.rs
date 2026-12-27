//! Reef Shark, Medium, 25 mm base: it banks over a coral head in a tight turn, jaws clamped on a pirate's peg leg. A
//! remora rides on its flank. Below, a small octopus has moved in under the pirate's tricorn and keeps his money.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{basis, interp, linspace, rot, smoothstep, v, M3, UP, V3};
use crate::kits::limbs::FlatCone;
use crate::kits::undead::{even, flat, spline, taper};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, rod, smax, smin, sub, Cone, Displace, Ellipsoid, Field, Func, Op, Prim, Ring, Sphere, Tube};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::{PI, TAU};
use std::sync::Arc;

const DIAM: f64 = 25.0;
const SEED: u64 = 2001;
/// Backbone from the snout to the root of the tail fin, over the base.
const SPINE: [(f64, f64, f64); 7] =
    [(-2.9, -10.0, 15.2), (-1.4, -7.3, 13.8), (0.5, -3.6, 12.2), (1.8, 0.4, 11.5), (1.7, 4.2, 12.0), (0.0, 7.2, 13.4), (-2.8, 8.5, 15.4)];
/// Its girth, and the size of its head.
const GIRTH: f64 = 1.16;
/// Degrees it leans into the turn.
const BANK: f64 = 24.0;

// ---------------------------------------------------------------- the shark

/// Half width, height above and depth below the backbone at u (0 snout, 1 tail).
fn section(u: f64) -> V3 {
    const U: [f64; 13] = [0.0, 0.03, 0.07, 0.12, 0.2, 0.3, 0.42, 0.55, 0.7, 0.82, 0.9, 0.96, 1.0];
    const W: [f64; 13] = [0.8, 1.26, 1.65, 1.97, 2.25, 2.45, 2.4, 2.05, 1.4, 0.95, 0.78, 0.68, 0.6];
    const A: [f64; 13] = [0.5, 0.78, 1.08, 1.45, 1.95, 2.35, 2.45, 2.1, 1.45, 1.0, 0.8, 0.75, 0.75];
    const B: [f64; 13] = [0.42, 0.6, 0.87, 1.25, 1.75, 2.1, 2.15, 1.85, 1.35, 0.92, 0.75, 0.72, 0.7];
    v(interp(u, &U, &W), interp(u, &U, &A), interp(u, &U, &B)) * GIRTH
}

struct Body {
    pts: Vec<V3>,
    u: Vec<f64>,
    fr: Vec<M3>,
}

impl Body {
    fn new(h: f64) -> Body {
        let pts = spline(&SPINE.map(|(x, y, z)| v(x, y, h + z)), 12);
        let mut u = vec![0.0];
        pts.windows(2).for_each(|w| u.push(u[u.len() - 1] + (w[1] - w[0]).len()));
        let len = u[u.len() - 1];
        u.iter_mut().for_each(|a| *a /= len);
        let fr = crate::geom::tangents(&pts)
            .into_iter()
            .zip(&u)
            .map(|(t, &u)| {
                let x = t.cross(UP).unit();
                let (s, c) = (BANK * (0.45 + 0.55 * smoothstep(0.0, 0.35, u))).to_radians().sin_cos();
                let z = x.cross(t);
                M3([x * c + z * s, t, z * c - x * s])
            })
            .collect();
        Body { pts, u, fr }
    }
    /// Place along the body and the offset from it in the frame there (left, toward the tail, up the back).
    fn locate(&self, p: V3) -> (f64, V3) {
        let mut best = (f64::INFINITY, 0, 0.0);
        for (i, w) in self.pts.windows(2).enumerate() {
            let (d, q) = (w[1] - w[0], p - w[0]);
            let t = (q.dot(d) / d.dot(d)).clamp(0.0, 1.0);
            let e = q - d * t;
            let l = e.dot(e);
            if l < best.0 {
                best = (l, i, t);
            }
        }
        let (_, i, t) = best;
        let q = p - self.pts[i].lerp(self.pts[i + 1], t);
        (self.u[i] + (self.u[i + 1] - self.u[i]) * t, self.fr[i].inv(q).lerp(self.fr[i + 1].inv(q), t))
    }
    fn at(&self, p: V3) -> f64 {
        let (u, q) = self.locate(p);
        let s = section(u);
        let r = v(s[0], 0.5, if q[2] > 0.0 { s[1] } else { s[2] });
        // along the body only the round ends count
        let q = if u > 0.0 && u < 1.0 { v(q[0], 0.0, q[2]) } else { q };
        let k = q.zip(r, |a, b| a / b);
        let l = k.len();
        l * (l - 1.0) / (k.zip(r, |a, b| a / b).len() + 1e-9) * 0.92
    }
    /// Point and frame at u.
    fn frame(&self, u: f64) -> (V3, M3) {
        let i = self.u.partition_point(|&a| a < u).min(self.u.len() - 1);
        (self.pts[i], self.fr[i])
    }
    /// Point of the skin at u, a degrees up from the side `s`, with the way out.
    fn skin(&self, u: f64, s: f64, a: f64) -> (V3, V3) {
        let (c, m) = self.frame(u);
        let r = section(u);
        let (sa, ca) = a.to_radians().sin_cos();
        let up = if sa > 0.0 { r[1] } else { r[2] };
        (c + m.0[0] * (s * r[0] * ca) + m.0[2] * (up * sa), (m.0[0] * (s * ca / r[0]) + m.0[2] * (sa / up)).unit())
    }
}

/// Airfoil plate. The outline runs over (toward the tail, along the fin) from o; `bend`: how far the tip leans along
/// the normal. Half thickness t.0 at the rim and t.1 inside.
fn fin(o: V3, ec: V3, es: V3, outline: &[(f64, f64)], t: (f64, f64), bend: f64) -> impl Prim {
    let ec = ec.unit();
    let es = es.perp(ec);
    let n = ec.cross(es);
    let pts = spline(&outline.iter().map(|&(c, s)| v(c, s, 0.0)).collect::<Vec<_>>(), 5);
    let top = pts.iter().fold(0.0f64, |a, p| a.max(p[1].abs()));
    let (c0, c1) = pts.iter().fold((1e9f64, -1e9f64), |a, p| (a.0.min(p[0]), a.1.max(p[0])));
    let world: Vec<V3> = pts.iter().map(|p| o + ec * p[0] + es * p[1]).collect();
    let e = V3::splat(t.1 + bend.abs() + 0.4);
    let (lo, hi) = (world.iter().fold(world[0], |a, &b| a.min(b)) - e, world.iter().fold(world[0], |a, &b| a.max(b)) + e);
    let at = move |p: V3| {
        let q = p - o;
        let (c, s) = (q.dot(ec), q.dot(es));
        let w = q.dot(n) - bend * (s / top).clamp(-1.0, 1.0).powi(2);
        let (mut d2, mut inside) = (f64::INFINITY, false);
        for i in 0..pts.len() {
            let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
            let (ex, ey, x, y) = (b[0] - a[0], b[1] - a[1], c - a[0], s - a[1]);
            let k = ((x * ex + y * ey) / (ex * ex + ey * ey + 1e-12)).clamp(0.0, 1.0);
            d2 = d2.min((x - ex * k).powi(2) + (y - ey * k).powi(2));
            if (a[1] > s) != (b[1] > s) && c < ex * (s - a[1]) / ey + a[0] {
                inside = !inside;
            }
        }
        let d = if inside { -d2.sqrt() } else { d2.sqrt() };
        let k = (-d / 1.3).clamp(0.0, 1.0);
        let thick = t.0 + (t.1 - t.0) * (1.0 - (1.0 - k).powi(2)) * (1.0 - 0.6 * (c - c0) / (c1 - c0));
        let (x, y) = (d + t.0, w.abs() - thick + t.0);
        (x.max(y).min(0.0) + x.max(0.0).hypot(y.max(0.0)) - t.0) * 0.85
    };
    Func(at, lo, hi)
}

fn fins(o: &mut Vec<Op>, b: &Body, cfg: &Cfg) {
    let t = (cfg.pick(0.36, 0.62), cfg.pick(0.62, 0.85));
    let thin = (t.0, cfg.pick(0.46, 0.7));
    let on_back = |u: f64, side: f64| {
        let (c, m) = b.frame(u);
        (c + m.0[2] * (side * section(u)[if side > 0.0 { 1 } else { 2 }]), m)
    };
    let (c, m) = on_back(0.41, 1.0);
    let dorsal = [(-2.3, -0.9), (-1.5, 0.5), (-0.5, 2.1), (0.7, 3.5), (1.9, 4.3), (2.7, 4.0), (2.05, 3.0), (1.5, 1.7), (1.8, 0.6), (2.6, 0.1), (1.7, -0.9)];
    o.push(add(fin(c, m.0[1], m.0[2], &dorsal, t, -0.35), 0.45));
    o.push(sub(Sphere(c + m.0[1] * 1.95 + m.0[2] * 2.5 - m.0[0] * 0.15, 0.55), 0.08)); // an old bite
    let small = [(-0.9, -0.5), (-0.4, 0.5), (0.3, 1.25), (1.2, 1.2), (1.0, 0.7), (1.5, 0.15), (0.8, -0.5)];
    for (u, side) in [(0.76, 1.0), (0.79, -1.0)] {
        let (c, m) = on_back(u, side);
        o.push(add(fin(c, m.0[1], m.0[2] * side, &small, thin, 0.0), 0.25));
    }
    for s in [-1.0, 1.0] {
        // pectorals: long and curved like a sickle, one down over the reef, the other out
        let (c, m) = b.frame(0.31);
        let r = section(0.31);
        let root = c + m.0[0] * (s * r[0] * 0.8) - m.0[2] * (r[2] * 0.5);
        let pect = [(-1.4, -0.8), (-1.0, 1.2), (0.1, 3.4), (1.6, 5.2), (3.0, 5.9), (3.6, 5.5), (2.7, 4.0), (1.7, 2.2), (1.6, 0.8), (1.7, -0.8)];
        o.push(add(fin(root, m.0[1], m.0[0] * s - m.0[2] * 0.42 + m.0[1] * 0.12, &pect, t, 0.5 * s), 0.5));
        let (c, m) = b.frame(0.62);
        let r = section(0.62);
        let pelvic = [(-0.9, -0.5), (-0.5, 0.8), (0.4, 1.8), (1.5, 1.8), (1.3, 1.0), (1.2, -0.5)];
        o.push(add(fin(c + m.0[0] * (s * r[0] * 0.55) - m.0[2] * (r[2] * 0.7), m.0[1], m.0[0] * s - m.0[2] * 0.8, &pelvic, thin, 0.0), 0.25));
        // keel at the root of the tail
        let keel: Vec<V3> = [0.84, 0.91, 0.98].map(|u| b.skin(u, s, 0.0).0).to_vec();
        o.push(add(even(&keel, 0.26), 0.25));
    }
    // tail fin: the long upper lobe with its notch, the short lower one
    let (c, m) = b.frame(1.0);
    let tail = [
        (-1.6, 0.4), (-0.5, 1.2), (0.7, 2.7), (2.0, 4.7), (3.3, 6.5), (4.3, 7.0), (4.7, 6.2), (4.1, 5.6), (4.5, 4.8), (3.7, 3.4), (2.9, 1.8), (2.3, 0.4),
        (2.4, -0.9), (2.7, -2.6), (2.5, -3.4), (1.7, -3.1), (0.4, -1.7), (-1.6, -0.4),
    ];
    // swept on by the stroke: the fin turns farther than the body
    o.push(add(fin(c, m.0[1] - m.0[0] * 0.25, m.0[2], &tail, (t.0, cfg.pick(0.55, 0.78)), 0.45), 0.4));
}

/// Jaws, teeth, eyes, nostrils, and the peg leg between the teeth. Returns the soft and the sharp parts.
fn head(b: &Body, cfg: &Cfg) -> (Vec<Op>, Vec<Op>) {
    let (mut o, mut late) = (Vec::new(), Vec::new());
    let tip = b.pts[0];
    let (_, m0) = b.frame(0.1);
    let y = (b.frame(0.19).0 - tip).unit();
    let m = basis(m0.0[2].perp(y), y);
    let m = M3([m.0[0], y, m.0[0].cross(y)]);
    let p = |x: f64, y: f64, z: f64| tip + m * (v(x, y, z) * GIRTH);
    let hinge = v(0.0, 4.5, -1.15);
    let drop = rot(37.0, 0.0, 0.0);
    // a point of the lower jaw, given as if the mouth were shut
    let low = |q: V3| tip + m * ((hinge + drop * (q - hinge)) * GIRTH);
    let (mw, ml, my) = (1.5, 2.2, 4.0);
    let arch = |a: f64, k: f64, z: f64| v(mw * k * a.sin(), my - ml * k * a.cos(), z);
    let sweep = || linspace(-1.45, 1.45, 15);
    // lower jaw: floor and throat, then the hollow
    o.push(add(Ellipsoid(low(v(0.0, 3.6, -1.5)), v(1.65, 2.15, cfg.pick(0.78, 0.95)), m * drop), 0.35));
    o.push(add(Cone(low(v(0.0, 4.3, -1.6)), p(0.0, 7.2, -1.3), 1.15, 1.2), 0.6));
    o.push(sub(Ellipsoid(p(0.0, 3.4, -1.75), v(1.36, 2.1, cfg.pick(0.82, 0.55)), m * rot(19.0, 0.0, 0.0)), 0.12));
    let gum = cfg.pick(0.36, 0.48);
    o.push(add(even(&sweep().map(|a| p(arch(a, 1.0, 0.0)[0], arch(a, 1.0, 0.0)[1], -1.0)).collect::<Vec<_>>(), gum), 0.22));
    o.push(add(even(&sweep().map(|a| low(arch(a, 0.96, -1.42))).collect::<Vec<_>>(), gum * 1.25), 0.2));
    // corner of the mouth
    for s in [-1.0, 1.0] {
        o.push(add(Tube::new(&[p(s * 1.5, 3.7, -1.0), p(s * 1.62, 4.7, -1.2), low(v(s * 1.45, 3.8, -1.35))], &[0.4, 0.45, 0.4], true), 0.25));
    }
    let n = cfg.choose(9, 6);
    for (i, a) in linspace(-1.25, 1.25, n).enumerate() {
        let len = (0.62 + 0.2 * a.cos()) * if i % 2 == 0 { 1.0 } else { 0.88 };
        let (r0, r1) = (cfg.pick(0.36, 0.52), cfg.pick(0.17, 0.44));
        let q = arch(a, 1.0, -1.2);
        late.push(add(Cone(tip + m * (q * GIRTH), tip + m * (arch(a, 0.86, -1.2 - len) * GIRTH), r0, r1), 0.05));
        let q = arch(a + 0.1, 0.94, -1.15);
        late.push(add(Cone(low(q), low(arch(a + 0.1, 0.82, -1.15 + len * 0.9)), r0, r1), 0.05));
    }
    late.push(add(Ellipsoid(low(v(0.0, 3.9, -1.15)), v(0.8, 1.3, cfg.pick(0.4, 0.6)), m * drop), 0.15)); // tongue
    for s in [-1.0, 1.0] {
        let u = 0.105;
        let (q, out) = b.skin(u, s, 14.0);
        let look = (out - m.0[1] * 0.25).unit();
        o.push(add(Sphere(q - look * 0.24, 0.8), 0.3)); // orbit
        o.push(sub(Sphere(q + look * 0.62, 0.6), 0.1));
        late.push(add(Sphere(q + look * 0.06, 0.55), 0.0));
        let slit = |z: f64| q + look * 0.64 + m.0[2] * z;
        late.push(sub(rod(slit(0.22), slit(-0.22), cfg.pick(0.13, 0.15)), 0.0));
        // nostril with its flap
        let (q, out) = b.skin(0.045, s, -38.0);
        o.push(sub(Ellipsoid(q, v(0.17, 0.36, 0.3), basis(out, m.0[1] + m.0[0] * (0.7 * s))), 0.06));
    }
    // the peg leg: cup with straps and a buckle, turned shank, iron ferrule
    let d = (-m.0[0] + m.0[2] * 0.12 - m.0[1] * 0.1).unit();
    let c = p(0.1, 2.0, -2.15);
    let at = |t: f64| c + d * t;
    let r = cfg.pick(0.5, 0.58);
    let line = [(-5.0, 0.42), (-4.6, 0.5), (-3.0, 0.52), (0.0, r), (1.7, 0.62), (2.4, 0.78), (3.3, 1.12), (5.1, 1.32)];
    late.push(add(Tube::new(&line.map(|a| at(a.0)), &line.map(|a| a.1), true), 0.04));
    for (t, a, w) in [(-3.9, 0.52, 0.2), (-3.1, 0.5, 0.2), (1.5, 0.62, 0.26), (2.05, 0.68, 0.24)] {
        late.push(add(Ring(at(t), d, a, w), 0.05));
    }
    late.push(add(Cone(at(-5.1), at(-3.9), 0.6, 0.62), 0.05));
    late.push(sub(Sphere(at(6.35), cfg.pick(1.2, 0.95)), 0.08)); // the hollow for the stump
    late.push(add(Ring(at(5.55), d, 1.0, cfg.pick(0.4, 0.5)), 0.08));
    late.push(add(Ring(at(4.1), d, 1.16, cfg.pick(0.26, 0.32)), 0.04));
    // a strap, torn off, trailing back in the water
    let e = at(4.6) - m.0[2] * 1.05;
    let strap = spline(&[e + m.0[2] * 0.5, e - m.0[2] * 0.5 + y * 0.6, e - m.0[2] * 0.7 + y * 2.0, e - m.0[2] * 0.1 + y * 3.2, e - m.0[2] * 0.5 + y * 4.3], 5);
    for w in strap.windows(2) {
        late.push(add(FlatCone::new(w[0], w[1], 0.72, 0.72, cfg.pick(0.74, 1.1), d).rounded(0.15), 0.05));
    }
    let q = strap[13];
    late.push(add(Ring(q, (strap[14] - strap[12]).unit().cross(d).unit(), 0.52, cfg.pick(0.24, 0.32)), 0.03));
    (o, late)
}

/// Fish of length `len`, nose along f, back along `up`.
fn little_fish(o: &mut Vec<Op>, c: V3, f: V3, up: V3, len: f64, fat: f64, cfg: &Cfg) {
    let m = basis(f, up);
    let p = |x: f64, z: f64, y: f64| c + m * v(x, z, y);
    let t = cfg.pick(0.7, 1.15);
    let r = (fat * 0.75).max(t * 0.55);
    o.push(add(Ellipsoid(c, v(r, fat, len * 0.4), m), 0.08));
    let back = p(0.0, 0.0, -len * 0.33);
    for s in [-1.0, 1.0] {
        o.push(add(FlatCone::new(back, p(0.0, s * fat * 0.85, -len * 0.58), 0.3, 0.34, t, m.0[1]).rounded(0.2), 0.12));
        o.push(add(Sphere(p(s * r * 0.72, fat * 0.2, len * 0.24), cfg.pick(0.2, 0.26)), 0.03));
        o.push(add(FlatCone::new(p(s * r * 0.7, -0.1, 0.05), p(s * (r + 0.55), -0.35, -0.55), 0.24, 0.3, t * 0.9, m.0[1]).rounded(0.2), 0.08));
    }
    o.push(add(FlatCone::new(p(0.0, fat * 0.7, len * 0.12), p(0.0, fat * 1.35, -len * 0.16), 0.5, 0.32, t, m.0[2]).rounded(0.2), 0.12));
}

fn remora(o: &mut Vec<Op>, b: &Body, cfg: &Cfg) {
    let (u, s, a) = (0.53, 1.0, -28.0);
    let (q, out) = b.skin(u, s, a);
    let (_, m) = b.frame(u);
    let (f, side) = (-m.0[1], out.cross(m.0[1]).unit());
    let along = |t: f64, k: f64| {
        let (q, n) = b.skin(u - t / 25.0, s, a);
        q + n * k
    };
    let end = cfg.pick(0.38, 0.56);
    let line = [along(2.0, 0.42), along(1.0, 0.58), along(-0.6, 0.62), along(-2.2, 0.72), along(-3.3, 1.0)];
    o.push(add(Tube::new(&spline(&line, 5), &linspace(0.0, 1.0, 21).map(|t| interp(t, &[0.0, 0.2, 0.5, 1.0], &[0.42, 0.62, 0.62, end])).collect::<Vec<_>>(), true), 0.08));
    // sucking disc, wider than the head
    o.push(add(Ellipsoid(q + f * 1.0 + out * 0.1, v(0.78, 0.36, 1.25), basis(f, out)), 0.06));
    let t = cfg.pick(0.7, 1.15);
    let e = line[4];
    for w in [-1.0, 1.0] {
        o.push(add(FlatCone::new(e, e - f * 0.95 + side * (0.75 * w) + out * 0.1, end, end, t, side).rounded(0.2), 0.1));
        o.push(add(Sphere(along(1.45, 0.62) + side * (0.42 * w), cfg.pick(0.2, 0.26)), 0.03));
        o.push(add(FlatCone::new(along(0.5, 0.5) + side * (0.5 * w), along(-0.4, 0.45) + side * (1.15 * w), end, 0.9 * end, t, f).rounded(0.2), 0.08));
    }
}

// ---------------------------------------------------------------- the reef

/// Height of the sand over the base.
fn sand(x: f64, y: f64) -> f64 {
    let a = 0.8 * x + 0.6 * y + 0.7 * (0.55 * x - 0.4 * y).sin();
    0.32 + 0.16 * (2.6 * a).sin() + 0.12 * (0.7 * x + 1.1).sin() * (0.6 * y).cos()
}

/// Cauliflower branches that fork twice.
fn staghorn(o: &mut Vec<Op>, foot: V3, dir: V3, len: f64, r: f64, depth: u32, g: &mut Rng, cfg: &Cfg) {
    let tip = foot + dir * len;
    let r1 = (r * 0.82).max(cfg.pick(0.36, 0.52));
    o.push(add(Cone(foot, tip, r, r1), 0.12));
    if !cfg.fdm {
        // cups of the polyps
        let m = basis(dir, v(0.3, 0.2, 1.0));
        for i in 0..(len / 0.42) as usize {
            let a = 2.4 * i as f64;
            o.push(add(Sphere(foot + dir * (0.42 * (i as f64 + 0.6)) + (m.0[0] * a.cos() + m.0[1] * a.sin()) * (r * 0.92), 0.17), 0.06));
        }
    }
    if depth == 0 {
        o.push(add(Sphere(tip, r1 * 1.12), 0.06));
        return;
    }
    let side = basis(dir, UP + g.normal3(0.0, 0.4));
    let turn = g.uniform(0.0, TAU);
    for k in 0..2 {
        let a = turn + PI * f64::from(k) + g.uniform(-0.4, 0.4);
        let d = (dir + (side.0[0] * a.cos() + side.0[1] * a.sin()) * 0.62 + UP * 0.3).unit();
        staghorn(o, tip, d, len * g.uniform(0.72, 0.95), r1, depth - 1, g, cfg);
    }
}

/// Sea fan in the plane of `side` and up: a web with raised veins that fork.
fn sea_fan(o: &mut Vec<Op>, foot: V3, side: V3, size: f64, cfg: &Cfg) {
    let n = side.cross(UP);
    let c = foot + UP * (size * 1.12);
    let half = cfg.pick(0.42, 0.68);
    let deep = cfg.pick(0.16, 0.09);
    let web = move |p: V3| {
        let q = p - c;
        let (x, z, w) = (q.dot(side), q[2], q.dot(n) - 0.25 * (q.dot(side) * 0.8).sin());
        let a = z.atan2(x);
        let rim = x.hypot(z) - size * (0.95 + 0.05 * (9.0 * a).sin() + 0.04 * (4.0 * a + 1.0).sin());
        let y = z + size * 1.12;
        // holes between the veins, in rows across the fan
        let (r, t) = (x.hypot(y), x.atan2(y));
        let row = (r / 0.95).floor();
        let k = (row + 1.0).max(2.0) * 2.0;
        let cell = (t * k + 0.5 * row).rem_euclid(1.0) - 0.5;
        let relief = deep * smoothstep(0.28, 0.42, cell.abs()).max(smoothstep(0.3, 0.44, ((r / 0.95) - row - 0.5).abs()));
        smax((w.abs() - half - relief + 0.05) * 0.8, rim * 0.8, 0.2)
    };
    let e = V3::splat(size * 1.15);
    o.push(add(Func(web, c - e, c + e), 0.08));
    let at = |x: f64, z: f64| foot + side * x + UP * z + n * (0.25 * (x * 0.8).sin());
    o.push(add(Cone(foot - UP * 0.5, at(0.0, size * 0.5), 0.75, 0.55), 0.3));
    for a in [-0.85, -0.5, -0.18, 0.15, 0.5, 0.82f64] {
        let l = size * (1.95 - 0.75 * a * a);
        let vein = spline(&[at(0.0, size * 0.2), at(l * 0.42 * (a * 0.7).sin(), l * 0.45), at(l * 0.93 * (a * 0.85).sin(), l * 0.93 * (a * 0.85).cos())], 6);
        o.push(add(taper(&vein, 0.5, cfg.pick(0.36, 0.58)), 0.12));
    }
}

fn reef(o: &mut Vec<Op>, h: f64, cfg: &Cfg) {
    let j = |x: f64, y: f64, z: f64| v(x, y, h + z);
    let mut g = Rng::new(SEED);
    let (n, fine) = (Arc::new(Noise3::new(1.7, SEED + 1)), Arc::new(Noise3::new(0.6, SEED + 2)));
    // dead coral rock, undercut, full of holes
    for (c, r) in [((1.6, 1.2, 0.8), (4.9, 4.4, 1.7)), ((1.2, 1.0, 2.8), (3.3, 3.1, 1.6)), ((2.0, 0.9, 4.7), (3.7, 3.2, 1.3)), ((-1.6, 3.6, 1.6), (2.7, 2.7, 1.9))] {
        let (n, f) = (n.clone(), fine.clone());
        let rough = move |p: V3| 0.3 * n.at(p) + 0.09 * f.at(p) + 0.3 * smoothstep(0.5, 0.95, -n.at(p * 1.3));
        o.push(add(Displace(Ellipsoid(j(c.0, c.1, c.2), v(r.0, r.1, r.2), M3::ID), rough, 0.7), 0.4));
    }
    // brain coral, which carries the shark
    let c = j(1.8, 0.9, 6.3);
    let maze = Noise3::new(1.75, SEED + 3);
    let (deep, wind) = (cfg.pick(0.17, 0.2), cfg.pick(9.0, 6.0));
    let brain = move |p: V3| {
        let q = (p - c).unit() * 3.4 + c;
        deep * (wind * maze.at(q)).sin()
    };
    o.push(add(Displace(Ellipsoid(c, v(3.55, 3.35, 3.6), M3::ID), brain, 0.3), 0.15));
    // table coral on a ledge
    let c = j(6.6, 2.4, 4.9);
    o.push(add(Tube::new(&[j(3.6, 1.8, 2.4), j(5.4, 2.2, 3.6), c - UP * 0.35], &[1.1, 0.8, 0.6], true), 0.4));
    let f = fine.clone();
    let half = cfg.pick(0.4, 0.68);
    let plate = move |p: V3| {
        let q = p - c;
        let (r, a) = (q[0].hypot(q[1]), q[1].atan2(q[0]));
        let edge = r - 3.3 - 0.22 * (5.0 * a).sin() - 0.14 * (11.0 * a + 1.0).sin();
        let ribs = 0.1 * (17.0 * a).sin() * smoothstep(1.0, 2.6, r) * if q[2] < 0.1 * r { 1.0 } else { 0.0 };
        smax(((q[2] - 0.05 * r * r).abs() - half - ribs + 0.12 * f.at(p)) * 0.8, edge * 0.8, 0.25)
    };
    o.push(add(Func(plate, c - v(4.0, 4.0, 0.8), c + v(4.0, 4.0, 1.4)), 0.15));
    // staghorn at the back on the left
    for (a, l) in [(0.4, 1.75), (1.9, 1.6), (3.3, 1.5)] {
        staghorn(o, j(4.4, 7.4, 0.2), (flat(a) * 0.5 + UP).unit(), l, 0.6, 2, &mut g, cfg);
    }
    sea_fan(o, j(-3.6, 7.6, 0.6), v(0.92, -0.39, 0.0).unit(), 4.5, cfg);
    // tube sponges
    for (x, y, z, r, dx, dy) in [(5.8, -3.6, 5.0, 1.05, 0.3, -0.4), (7.4, -2.4, 3.6, 0.95, 0.9, -0.1), (4.6, -5.0, 3.0, 0.9, -0.2, -0.7), (6.7, -5.0, 2.0, 0.82, 0.5, -0.6)] {
        let (a, b) = (j(x, y, 0.0), j(x + dx, y + dy, z));
        let up = (b - a).unit();
        let k = basis(up, v(0.0, 1.0, 0.0));
        let folds = move |p: V3| {
            let q = k.inv(p - a);
            0.05 * (9.0 * q[1].atan2(q[0]) + 0.6 * q[2]).cos() + 0.05 * (3.0 * q[2]).sin()
        };
        let tube = Tube::new(&[a, a.lerp(b, 0.5), b], &[r * 0.8, r * 0.95, r], true);
        let (lo, hi) = tube.bbox();
        o.push(add(Func(move |p| smax(tube.at(p) + folds(p), (p - b).dot(up) - 0.35 * r, 0.2), lo - V3::splat(0.2), hi + V3::splat(0.2)), 0.25));
        o.push(sub(Cone(b - up * (r * 0.15), b + up * (r * 1.2), r * cfg.pick(0.32, 0.12), r * cfg.pick(0.38, 0.22)), 0.12));
    }
    // anemone with its clownfish
    let c = j(1.3, -8.0, 0.4);
    o.push(add(Ellipsoid(c + UP * 0.2, v(1.75, 1.55, 0.85), M3::ID), 0.3));
    for i in 0..cfg.choose(26, 11) {
        let k = ((i as f64 + 0.5) / cfg.choose(26.0, 11.0)).sqrt();
        let e = flat(2.4 * i as f64);
        let a = c + e * (1.35 * k) + UP * (0.95 - 0.55 * k * k);
        if e[0] * k > -0.1 && e[1] * k < -0.25 && k < 0.75 {
            continue; // the nest
        }
        let d = e * (0.25 + 0.75 * k) + UP + g.normal3(0.0, 0.15);
        let r = cfg.pick(0.31, 0.57);
        o.push(add(Tube::new(&[a - UP * 0.4, a + d * 0.5, a + d * 0.8 + UP * 0.35], &[r, r, r * 1.15], true), 0.05));
    }
    little_fish(o, c + v(0.45, -0.55, 1.55), v(0.75, -0.62, 0.22), UP, 2.6, 0.7, cfg);
    // starfish on the rock at the right
    let (c, n) = (j(-2.5, -1.8, 1.7), v(-0.5, -0.72, 0.5).unit());
    let m = basis(n, UP);
    o.push(add(Cone(c - n * 1.5, c - n * 0.1, 1.5, 0.9), 0.4));
    for i in 0..5 {
        let a = TAU * f64::from(i) / 5.0 + 0.3;
        let d = m.0[0] * a.cos() + m.0[1] * a.sin();
        o.push(add(taper(&[c + n * 0.15, c + d * 0.9 + n * 0.12, c + d * 1.75 - n * 0.15], 0.55, cfg.pick(0.38, 0.56)), 0.12));
    }
    // his cutlass, driven into the sand
    let (a, b) = (j(-8.4, 1.0, -0.2), j(-6.7, 2.3, 7.2));
    let d = (b - a).unit();
    let w = v(0.8, -0.6, 0.0).perp(d);
    let t = cfg.pick(0.72, 1.15);
    let blade = spline(&[a - w * 0.5, a.lerp(b, 0.35) + w * 0.1, a.lerp(b, 0.7) + w * 0.12, b], 5);
    for q in blade.windows(2) {
        o.push(add(FlatCone::new(q[0], q[1], 0.62, 0.62, t, w).rounded(0.12), 0.04));
    }
    o.push(add(Ellipsoid(b, v(1.05, 0.85, cfg.pick(0.45, 0.62)), basis(d, w)), 0.06));
    o.push(add(rod(b, b + d * 2.1, cfg.pick(0.42, 0.55)), 0.05));
    o.push(add(Sphere(b + d * 2.3, 0.6), 0.05));
    o.push(add(even(&spline(&[b + w * 0.9, b + w * 1.35 + d * 1.0, b + w * 0.9 + d * 2.0, b + d * 2.3], 5), cfg.pick(0.36, 0.58)), 0.06));
}

/// The octopus under the tricorn, its arms round the coins.
fn octopus(o: &mut Vec<Op>, h: f64, cfg: &Cfg) {
    let c = v(-5.3, -5.4, h);
    let face = v(-0.35, -0.94, 0.0).unit();
    let left = UP.cross(face);
    let at = |x: f64, y: f64, z: f64| c + left * x + face * y + UP * z;
    o.push(add(Ellipsoid(at(0.0, -0.2, 2.0), v(1.45, 1.4, 1.8), M3::ID), 0.1));
    o.push(add(Ellipsoid(at(0.0, 0.0, 0.7), v(1.7, 1.6, 0.8), M3::ID), 0.3));
    for s in [-1.0, 1.0] {
        let q = at(0.78 * s, 0.95, 2.1);
        o.push(add(Sphere(q, 0.72), 0.12));
        let look = (face + left * (0.3 * s) + UP * 0.25).unit();
        o.push(sub(rod(q + look * 0.74 - left * 0.28, q + look * 0.74 + left * 0.28, 0.17), 0.02));
    }
    o.push(add(Cone(at(0.0, 1.2, 0.8), at(0.15, 1.75, 0.7), 0.42, 0.36), 0.12)); // siphon
    let arms: [[(f64, f64, f64); 4]; 6] = [
        [(1.0, 0.8, 0.5), (2.2, 1.7, 0.55), (2.5, 2.9, 0.6), (1.5, 3.1, 0.65)],
        [(-1.0, 0.8, 0.5), (-1.9, 1.9, 0.55), (-1.3, 3.0, 0.6), (-0.6, 2.4, 0.7)],
        [(1.3, 0.0, 0.5), (3.0, 0.3, 0.55), (4.1, 1.1, 0.6), (4.6, 0.2, 0.8)],
        [(-1.3, 0.0, 0.5), (-2.8, 0.2, 0.6), (-3.2, -1.0, 0.65), (-2.5, -1.7, 0.7)],
        [(1.0, -0.9, 0.5), (2.6, -1.3, 0.6), (3.2, -0.6, 1.4), (3.5, -0.9, 2.6)],
        [(-0.8, -1.1, 0.5), (-1.6, -2.4, 0.6), (-0.8, -3.3, 0.7), (0.1, -2.9, 0.8)],
    ];
    for a in arms {
        let line = spline(&a.map(|(x, y, z)| at(x, y, z)), 6);
        o.push(add(taper(&line, 0.62, cfg.pick(0.34, 0.56)), 0.1));
        if !cfg.fdm {
            for q in line.iter().skip(5).step_by(2) {
                o.push(add(Sphere(*q + UP * 0.12 + (*q - at(0.0, 0.0, 0.6)).unit().cross(UP) * 0.38, 0.2), 0.03));
            }
        }
    }
    // coins, with a raised rim
    let half = cfg.pick(0.36, 0.52);
    for (x, y, z, rx, ry) in [(0.3, 2.3, 0.45, 8.0, 0.0), (0.75, 2.6, 0.8, -12.0, 10.0), (-2.2, 2.2, 0.5, 5.0, 12.0), (3.7, 2.3, 0.45, 0.0, -10.0), (0.0, 2.55, 1.05, 22.0, -8.0)] {
        let (q, m) = (at(x, y, z), rot(rx, ry, 0.0));
        let coin = move |p: V3| {
            let e = m.inv(p - q);
            let r = e[0].hypot(e[1]);
            smax(r - 0.78, e[2].abs() - half + 0.07 * smoothstep(0.58, 0.48, r), 0.06)
        };
        o.push(add(Func(coin, q - V3::splat(1.0), q + V3::splat(1.0)), 0.03));
    }
    const HIGH: f64 = 1.5;
    // the hat: brim turned up on three sides, a point to the front
    let m = M3([left, -face, UP]) * rot(-9.0, 7.0, 0.0);
    let q = at(0.0, -0.35, 3.45);
    let half = cfg.pick(0.4, 0.8);
    let brim = move |p: V3| {
        let e = m.inv(p - q);
        let (r, a) = (e[0].hypot(e[1]), e[1].atan2(e[0]));
        let k = (3.0 * (a + PI / 2.0)).cos(); // 1 at the points
        let ease = smoothstep(0.9, 2.8, r);
        let fold = ease * (0.5 - 0.5 * k);
        // as thick on the slope as on the flat
        let t = ((r - 0.9) / 1.9).clamp(0.0, 1.0);
        let (rise, turn) = (HIGH / 1.9 * 6.0 * t * (1.0 - t) * (0.5 - 0.5 * k), HIGH * 1.5 * (1.0 - k * k).max(0.0).sqrt() * ease / r.max(1.0));
        let (off, steep) = (e[2] - HIGH * fold - 0.06 * r, 1.0 + rise * rise + turn * turn);
        // the edge is square to the brim
        smax(off.abs() / steep.sqrt() - half, (r + rise * off / steep - 2.42 - 0.95 * k.max(-0.1)) * 0.8, 0.2)
    };
    o.push(add(Func(brim, q - v(3.9, 3.9, 1.6), q + v(3.9, 3.9, 2.9)), 0.04));
    let top = q + m * UP * 0.75;
    o.push(add(Ellipsoid(top, v(1.5, 1.45, 1.5), m), 0.12));
    o.push(sub(Ellipsoid(top + m * UP * 1.65, v(0.4, 1.1, 0.4), m), 0.3));
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, r_top) = base_dims(DIAM);
    let e = v(r_top, r_top, 0.0);
    let floor = move |p: V3| {
        let fall = smoothstep(r_top - 0.1, r_top - 1.0, p[0].hypot(p[1]));
        (p[2] - h - sand(p[0], p[1]) * fall) * 0.9
    };
    let mut set = vec![add(Func(floor, UP * (h - 0.7) - e, UP * (h + 0.9) + e), 0.0)];
    reef(&mut set, h, cfg);
    octopus(&mut set, h, cfg);

    let b = Arc::new(Body::new(h));
    let (lo, hi) = b.pts.iter().fold((b.pts[0], b.pts[0]), |a, &p| (a.0.min(p), a.1.max(p)));
    let c = b.clone();
    let mut skin = vec![add(Func(move |p| c.at(p), lo - V3::splat(3.2), hi + V3::splat(3.2)), 0.0)];
    let (soft, sharp) = head(&b, cfg);
    skin.extend(soft);
    fins(&mut skin, &b, cfg);

    let (lo, hi) = (v(-15.0, -14.5, h - 1.2), v(12.5, 14.5, h + 25.5));
    let vox = cfg.vox(0.108);
    let mut f = Field::new(lo, hi, vox);
    f.apply_ops(&set);
    f.map(|p, d| if p[2] < h + 1.6 { smax(d, p[0].hypot(p[1]) - (r_top - 0.1), 0.0) } else { d });
    let mut s = Field::new(lo, hi, vox);
    s.apply_ops(&skin);
    // gill slits, the border of the dark back, its rough skin, three old scars
    let (grain, wave) = (Noise3::new(cfg.pick(0.3, 0.5), SEED + 7), Noise3::new(2.2, SEED + 8));
    let c = b.clone();
    s.ripple(0.5, move |p| {
        let (u, q) = c.locate(p);
        let r = section(u);
        let side = q[2] / if q[2] > 0.0 { r[1] } else { r[2] };
        let on = smoothstep(1.35, 1.15, (q[0] / r[0]).hypot(side));
        let mut d = 0.0;
        let g = (u - 0.187 - 0.012 * side * side) / 0.0245;
        if (0.0..5.0).contains(&g) {
            let k = smoothstep(0.72, 0.5, (side + 0.02).abs()) * smoothstep(0.55, 0.75, q[0].abs() / r[0]);
            d += cfg.pick(0.19, 0.13) * k * (smoothstep(0.5, 0.78, g.fract()) * smoothstep(1.0, 0.9, g.fract()) - 0.25 * smoothstep(0.0, 0.4, g.fract()) * smoothstep(0.7, 0.5, g.fract()));
        }
        let line = side + 0.12 - 0.16 * wave.at(p) - 0.25 * smoothstep(0.5, 0.75, u);
        let dark = smoothstep(-0.07, 0.07, line);
        d -= dark * (cfg.pick(0.07, 0.09) + cfg.pick(0.025, 0.02) * grain.at(p)) * smoothstep(0.02, 0.06, u) * smoothstep(0.96, 0.85, u);
        if q[0] < 0.0 {
            for i in 0..3 {
                let along = (u - 0.52) * 25.0 + 0.9 * side - 0.62 * f64::from(i);
                d += 0.17 * smoothstep(0.24, 0.05, along.abs()) * smoothstep(0.62, 0.35, (side - 0.12 * f64::from(i)).abs());
            }
        }
        d * on
    });
    s.apply_ops(&sharp);
    let mut rider = Vec::new();
    remora(&mut rider, &b, cfg);
    s.apply_ops(&rider);
    f.d.iter_mut().zip(&s.d).for_each(|(a, b)| *a = smin(f64::from(*a), f64::from(*b), 0.1) as f32);
    f.floor(h - 0.6);
    f.fill_voids();
    let crown = b.pts[0][2] + 0.4 - h;
    let mut parts = bevel_base(DIAM, cfg).union(&f.to_solid()?).decompose();
    if parts.len() > 1 {
        parts.sort_by(|a, b| b.volume().total_cmp(&a.volume()));
        parts.retain(|p| p.volume() > 0.3);
    }
    Ok(Built { pieces: vec![("", Manifold::batch_union(&parts))], info: vec![("height", crown)] })
}

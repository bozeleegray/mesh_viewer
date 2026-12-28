//! Nuckelavee, Large, 50 mm base: the skinless sea-demon of Orkney folklore, horse and rider grown into one body. It
//! comes up out of the breakers in a rage because someone is burning kelp on its beach, and reaches for the fire.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, Pair, UP, V3, basis, interp, linspace, rot, smoothstep, v};
use crate::kits::edt::close_open;
use crate::kits::limbs::{FlatCone, limb};
use crate::kits::undead::spline;
use crate::mesh::largest;
use crate::noise::Noise2;
use crate::rng::Rng;
use crate::sdf::{Ellipsoid, Field, Func, Op, Prim, Ring, Sphere, Tube, add, smax};
use crate::{Built, Cfg, Result, figure};
use manifold_csg::Manifold;
use std::f64::consts::PI;

/// Level of the beach above the base top.
const LIFT: f64 = 1.0;
/// Depth of the grooves between the fibers of a muscle, and their pitch.
const FIBERS: [f64; 2] = [0.17, 0.85];

/// A muscle: an elliptical bundle along a spline. w: half widths along it; flat: thickness / width; nrm: the outward
/// direction (its thin axis). The fibers are grooves at a constant angle, so they converge on the tendons.
fn muscle(cfg: &Cfg, pts: &[V3], w: &[f64], flat: f64, nrm: V3, [amp, pitch]: [f64; 2], n: usize) -> impl Prim + 'static {
    let q = spline(pts, n);
    let knots: Vec<f64> = linspace(0.0, 1.0, w.len()).collect();
    let w: Vec<f64> = linspace(0.0, 1.0, q.len()).map(|u| interp(u, &knots, w)).collect();
    let amp = cfg.pick(amp, amp * 1.15);
    let widest = w.iter().copied().fold(0.0, f64::max);
    let count = (4.6 * widest * (0.5 + 0.5 * flat) * 1.3 / cfg.pick(pitch, pitch * 1.45)).round_ties_even().max(4.0);
    let (lo, hi) = q.iter().fold((q[0], q[0]), |(a, b), p| (a.min(*p), b.max(*p)));
    let r = V3::splat(widest + 0.1);
    let runs: Vec<_> = q
        .windows(2)
        .zip(w.windows(2))
        .map(|(q, w)| {
            let ab = q[1] - q[0];
            let l2 = ab.dot(ab) + 1e-9;
            let t = ab / l2.sqrt();
            let nn = (nrm - t * nrm.dot(t)).unit();
            (q[0], ab, l2, nn, t.cross(nn), w[0], w[1] - w[0])
        })
        .collect();
    let at = move |p: V3| {
        let (mut best, mut u, mut z, mut w) = (1e9, 0.0, 0.0, 0.0);
        for &(a, ab, l2, nn, side, wa, dw) in &runs {
            let t = ((p - a).dot(ab) / l2).clamp(0.0, 1.0);
            let o = p - a - ab * t;
            if o.dot(o) < best {
                (best, u, z, w) = (o.dot(o), o.dot(side), o.dot(nn), wa + dw * t);
            }
        }
        let e2 = (best - z * z).max(1e-10); // in-plane distance, end caps included
        let k0 = (e2 / w.powi(2) + (z / (flat * w)).powi(2)).sqrt();
        let k1 = (e2 / w.powi(4) + (z / (flat * w).powi(2)).powi(2)).sqrt() + 1e-9;
        let mut d = k0 * (k0 - 1.0) / k1;
        if amp > 0.0 {
            let ph = (z / flat).atan2(u);
            d += amp * w.clamp(0.0, 1.0) * (0.5 - 0.5 * (count * ph).cos()).powf(1.5);
        }
        d * 0.9
    };
    Func(at, lo - r, hi + r)
}

/// A flat triangle of thickness 2 r (a fin membrane between two spines).
fn tri(a: V3, b: V3, c: V3, r: f64) -> impl Prim + 'static {
    let n = (b - a).cross(c - a).unit();
    let at = move |p: V3| {
        let (mut inside, mut edge) = (true, 1e9_f64);
        for (p0, p1) in [(a, b), (b, c), (c, a)] {
            let (e, o) = (p1 - p0, p - p0);
            let q = o - e * (o.dot(e) / e.dot(e)).clamp(0.0, 1.0);
            edge = edge.min(q.dot(q));
            inside &= o.dot(n.cross(e)) >= 0.0;
        }
        (if inside { (p - a).dot(n).abs() } else { edge.sqrt() }) - r
    };
    Func(at, a.min(b).min(c) - V3::splat(r), a.max(b).max(c) + V3::splat(r))
}

/// Close the hairline crevices between overlapping muscles, fill sealed pockets and trim slivers thinner than the
/// print target can hold.
fn tidy(cfg: &Cfg, f: &mut Field) {
    close_open(f, cfg.pick(0.22, 0.3), cfg.pick(0.22, 0.34));
}

fn grad(f: &Field, p: V3) -> V3 {
    let [x, y, z] = [0, 1, 2].map(|i| f.sample(p + M3::ID.0[i] * 0.3) - f.sample(p - M3::ID.0[i] * 0.3));
    let g = v(x, y, z);
    if g.len() > 1e-6 { g / g.len() } else { UP }
}

fn project(f: &Field, mut p: V3, off: f64) -> Option<V3> {
    for _ in 0..6 {
        let d = f.sample(p);
        if d > 5.0 {
            return None;
        }
        p = p - grad(f, p) * (d - off).clamp(-0.8, 0.8);
    }
    Some(p)
}

/// A vein along pts, laid on the surface, wandering a little.
fn vein(cfg: &Cfg, f: &mut Field, pts: &[V3], r: f64, wob: f64, rng: &mut Rng) {
    let r = cfg.pick(r, r + 0.16);
    let line = spline(pts, 6);
    let mut out: Vec<V3> = Vec::new();
    for (i, p) in line.iter().enumerate() {
        let moved = i > 0 && i < line.len() - 1 && i % 2 == 1;
        let j = if moved { V3(std::array::from_fn(|_| rng.uniform(-wob, wob))) } else { V3::default() };
        let near = |q: &V3| out.last().map_or(true, |l| (*q - *l).len() < 2.5);
        if let Some(q) = project(f, *p + j, 0.04).filter(near) {
            out.push(q);
        }
    }
    if out.len() > 2 {
        f.add(Tube::new(&out, &linspace(r, r * 0.75, out.len()).collect::<Vec<_>>(), false), 0.1);
    }
}

/// Path of a wet strap thrown from p along `out` that falls and lies on whatever is below it.
fn drape(f: &Field, p: V3, out: V3, n: usize, g: f64) -> Vec<V3> {
    let (r, step) = (0.3, 0.75);
    let (mut p, mut vv) = (p, out.unit() * step);
    let mut pp = vec![p];
    for _ in 0..n {
        vv = vv + v(0.0, 0.0, -g);
        vv = vv / vv.len() * step;
        p = p + vv;
        for _ in 0..4 {
            let d = f.sample(p);
            if d >= r {
                break;
            }
            let gr = grad(f, p);
            p = p + gr * (r - d + 0.02).min(0.6);
            vv = vv - gr * vv.dot(gr).min(0.0);
        }
        pp.push(p);
    }
    pp
}

/// Kelp blade along a path: narrow at the holdfast, ruffled, blunt-tipped.
fn strap(cfg: &Cfg, pp: &[V3], w: f64, rng: &mut Rng, flat: f64) -> impl Prim + 'static {
    let n = pp.len();
    let ph = rng.uniform(0.0, 6.0);
    let mut ws = (0..n)
        .map(|i| w * (0.7 + 0.3 * (PI * (i as f64 / n as f64 * 1.3).min(1.0)).sin()) * (1.0 + 0.16 * (1.9 * i as f64 + ph).sin()))
        .collect::<Vec<_>>();
    ws[n - 1] = (ws[n - 1] * 0.7).max(cfg.r_feature(0.4));
    let d = pp[pp.len() - 1] - pp[0];
    let side = d.cross(v(0.0, 0.0, 1.0));
    let nn = if side.len() > 0.4 * d.len() { side.cross(d) } else { v(d[0], d[1], 0.05) };
    muscle(cfg, pp, &ws, cfg.pick(flat, flat + 0.25), nn, [0.1, 0.9], 2)
}

fn spines_fin(roots: &[V3], tips: &[V3], r: f64) -> Vec<Op> {
    let spine = |(&a, &b): (&V3, &V3)| add(limb(&[a, (a + b) / 2.0, b], &[r * 1.35, r * 1.2, r], 3), 0.08);
    let mut out: Vec<Op> = roots.iter().zip(tips).map(spine).collect();
    for i in 0..roots.len() - 1 {
        let (a, b, c, d) = (roots[i], roots[i + 1], tips[i], tips[i + 1]);
        let m = (c + d) / 2.0 * 0.72 + (a + b) / 2.0 * 0.28; // scalloped edge
        out.extend([tri(a, b, m, r * 0.8), tri(a, c, m, r * 0.8), tri(b, d, m, r * 0.8)].map(|t| add(t, 0.08)));
    }
    out
}

/// The beach, the swash and the breaker behind the figure.
#[derive(Clone)]
struct Shore {
    r: f64,
    noise: [Noise2; 3],
}

impl Shore {
    fn new(r_top: f64, seed: u64) -> Shore {
        Shore { r: r_top - 0.25, noise: [Noise2::new(5.5, seed), Noise2::new(1.7, seed + 1), Noise2::new(0.7, seed + 2)] }
    }
    /// y of the water line.
    fn edge(&self, x: f64) -> f64 {
        7.0 + 2.2 * (0.24 * x + 0.6).sin() + (0.62 * x).sin()
    }
    /// Height at (x, y) above the base top.
    fn at(&self, x: f64, y: f64) -> f64 {
        let [n1, n2, n3] = [0, 1, 2].map(|i| self.noise[i].at(x, y));
        let land = LIFT - 0.1 + 0.28 * n1 + 0.1 * n2 + 0.05 * n3;
        let s = y - self.edge(x) + 0.5 * n2; // > 0: in the water
        let sea = LIFT - 0.1
            + 0.5 * (-((s - 0.35) / 0.42).powi(2)).exp()
            + 0.14 * (2.4 * s + n1).sin()
            + 0.3 * (-((s - 3.1 - 0.7 * (0.7 * x).sin()) / 0.4).powi(2)).exp();
        let h = if s > -0.3 { sea.max(land - 0.5 * s.clamp(0.0, 1.0)) } else { land };
        // the breaker: a steep concave face toward the beach, a long back
        let q = y - (18.2 - 0.012 * x * x + 0.5 * (0.5 * x).sin());
        let tall = (5.6 + (0.42 * x + 1.0).sin()) * smoothstep(21.5, 9.0, x.abs());
        let w = if q < 0.0 { (-(q.abs() / 1.9).powf(1.35)).exp() } else { (-(q / 4.2).powi(2)).exp() };
        let streak = if q < 0.3 { 0.2 * (2.6 * x + 1.5 * n1).sin() * w } else { 0.0 };
        (h + tall * w + streak * (tall / 3.0).clamp(0.0, 1.0)) * smoothstep(self.r + 0.3, self.r - 2.0, x.hypot(y)).powf(0.6)
    }
}

fn scene(cfg: &Cfg, hh: f64, r_top: f64, land: &Shore, seed: u64) -> Result<Manifold> {
    let mut rng = Rng::new(seed);
    let mut g = Field::new(v(-r_top, -r_top, hh - 0.6), v(r_top, r_top, hh + 12.0), cfg.vox(0.17));
    let shore = land.clone();
    g.add(
        Func(move |p: V3| (p[2] - hh - shore.at(p[0], p[1])) * 0.75, v(-r_top, -r_top, hh - 0.6), v(r_top, r_top, hh + 9.0)),
        0.0,
    );
    let pp = |x: f64, y: f64, z: f64| v(x, y, hh + land.at(x, y) + z);
    let (kx, ky) = (11.4, -13.8);
    // shingle: rounded, flattened stones packed over the beach, larger toward the front
    let mut placed: Vec<[f64; 3]> = Vec::new();
    for _ in 0..6000 {
        let (a, rr) = (rng.uniform(0.0, 2.0 * PI), r_top * rng.uniform(0.0, 0.93).sqrt());
        let (x, y) = (rr * a.cos(), rr * a.sin());
        let s = [0.62, 0.85, 1.15, 1.6][rng.weighted(&[0.2, 0.36, 0.3, 0.14])];
        if y > land.edge(x) - 0.6 || ((x - kx).powi(2) + (y - ky).powi(2)) < 5.0_f64.powi(2) || rr + s > r_top - 0.5 {
            continue;
        }
        if placed.iter().any(|&[u, vv, t]| ((x - u).powi(2) + (y - vv).powi(2)) < (0.8 * (s + t)).powi(2)) {
            continue;
        }
        placed.push([x, y, s]);
        g.add(
            Ellipsoid(
                pp(x, y, 0.16 * s),
                v(rng.uniform(0.95, 1.2), rng.uniform(0.75, 0.95), rng.uniform(0.45, 0.6)) * s,
                rot(rng.uniform(-14.0, 14.0), rng.uniform(-14.0, 14.0), rng.uniform(0.0, 180.0)),
            ),
            0.08,
        );
    }
    // breaker: lip thrown forward in tongues, foam clots along it and down the face
    let shift = rng.uniforms(-0.5, 0.5, 19);
    for (x, dx) in linspace(-15.5, 15.5, 19).zip(shift) {
        let x = x + dx;
        let yc = 18.2 - 0.012 * x * x + 0.5 * (0.5 * x).sin();
        let aa = land.at(x, yc);
        if aa < 2.0 {
            continue;
        }
        let c = v(x, yc - 0.2, hh + aa - 0.35);
        let ln = rng.uniform(0.7, 1.9) * (aa / 5.0).min(1.0);
        g.add(
            limb(
                &[
                    c + v(0.0, 0.7, -0.2),
                    c + v(0.0, -0.5 * ln, 0.55),
                    c + v(rng.uniform(-0.4, 0.4), -1.15 * ln, 0.15),
                    c + v(rng.uniform(-0.5, 0.5), -1.45 * ln, -0.5),
                ],
                &[1.25, 1.1, 0.9, cfg.r_feature(0.5)],
                4,
            ),
            0.6,
        );
        for _ in 0..9 {
            let q = rng.uniform(-1.5 * ln, 1.6);
            g.add(
                Sphere(
                    c + v(rng.uniform(-0.9, 0.9), q, 0.75 - 0.25 * q.abs() + rng.uniform(-0.35, 0.3)),
                    rng.uniform(0.35, 0.72),
                ),
                0.12,
            );
        }
    }
    for _ in 0..90 {
        // clots of foam on the swash lines
        let x = rng.uniform(-20.0, 20.0);
        let y = land.edge(x) + rng.choice(&[0.4, 3.2 + 0.7 * (0.7 * x).sin()]) + rng.normal(0.0, 0.35);
        if (x * x + y * y) < (r_top - 1.6).powi(2) {
            g.add(Sphere(pp(x, y, 0.0), rng.uniform(0.35, 0.65)), 0.15);
        }
    }
    // wrack: kelp left along the tide line and among the stones
    for (x, y, a, n) in [(-17.6, 3.4, 0.4, 6), (16.8, 1.2, 2.6, 6), (-19.0, -7.2, 1.7, 4), (3.2, -20.2, 0.2, 4)] {
        let o = pp(x, y, 0.4);
        g.add(Ellipsoid(o, v(1.1, 1.0, 0.7), M3::ID), 0.3);
        for j in 0..n {
            let (q, ll) = (a + (j as f64 - f64::from(n) / 2.0) * 0.75, rng.uniform(3.0, 5.2));
            let mut pts = Vec::new();
            for t in linspace(0.0, 1.0, 7) {
                let qq = q + 0.6 * (3.0 * t + j as f64).sin();
                let (u, vv) = (x + ll * t * qq.cos(), y + ll * t * qq.sin());
                let m = u.hypot(vv) / (r_top - 1.4);
                let (u, vv) = if m > 1.0 { (u / m, vv / m) } else { (u, vv) };
                pts.push(pp(u, vv, 0.45));
            }
            g.add(strap(cfg, &pts, 0.72, &mut rng, 0.5), 0.1);
            g.add(Sphere(pts[4] + v(0.0, 0.0, 0.3), 0.5), 0.12); // air bladder
        }
    }
    // the kelp kiln: a ring of stones, tangled stalks and tongues of flame
    for j in 0..10 {
        let a = 2.0 * PI * j as f64 / 10.0 + 0.1;
        let (x, y) = (kx + 3.7 * a.cos(), ky + 3.7 * a.sin());
        g.add(
            Ellipsoid(
                pp(x, y, 0.55),
                v(1.0 * rng.uniform(0.9, 1.1), 1.25, 1.05 * rng.uniform(0.8, 1.15)),
                rot(rng.uniform(-8.0, 8.0), rng.uniform(-8.0, 8.0), a.to_degrees()),
            ),
            0.1,
        );
    }
    let c = pp(kx, ky, 0.0);
    g.add(Ellipsoid(c, v(3.2, 3.2, 1.3), M3::ID), 0.3);
    for _ in 0..11 {
        let (a, b) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(2.2, 3.0));
        let (d, o) = (v(a.cos(), a.sin(), 0.0), rng.uniforms(-1.1, 1.1, 2));
        g.add(
            limb(
                &[c + v(o[0], o[1], 0.75) - d * b, c + v(o[0], o[1], 1.55), c + v(o[0], o[1], 0.75) + d * b],
                &[0.42, 0.5, 0.4],
                4,
            ),
            0.08,
        );
    }
    for [x, y, h, b] in
        [[0.0, 0.1, 5.6, 0.7], [-1.5, 0.8, 4.2, -0.7], [1.5, 0.5, 4.6, 0.8], [0.4, -1.5, 4.0, -0.7], [-1.1, -1.1, 3.2, 0.6]]
    {
        let o = c + v(x, y, 0.9);
        g.add(
            limb(
                &[o, o + v(b, 0.1, 0.34 * h), o + v(-0.5 * b, 0.2, 0.7 * h), o + v(0.45 * b, 0.3, h)],
                &[1.0, 1.05, 0.7, cfg.r_feature(0.32)],
                6,
            ),
            0.2,
        );
    }
    // the burner's rake, dropped
    let (a, b) = (pp(-10.6, -19.0, 0.75), pp(4.6, -17.4, 0.75));
    let z = a[2].max(b[2]);
    let (a, b) = (v(a[0], a[1], z), v(b[0], b[1], z));
    let (d, sd) = ((b - a).unit(), v(0.0, 0.0, 1.0).cross(b - a).unit());
    let rh = cfg.r_haft(0.5);
    g.add(limb(&[a, (a + b) / 2.0, b], &[rh, rh, rh * 1.1], 2), 0.06);
    g.add(limb(&[a - sd * 2.5, a + sd * 2.5], &[0.62, 0.62], 2), 0.08);
    for j in 0..5 {
        let o = a + sd * (-2.2 + 1.1 * j as f64);
        g.add(
            limb(&[o, o - d * 0.9 - v(0.0, 0.0, 0.1), o - d * 1.5 - v(0.0, 0.0, 0.8)], &[0.4, 0.4, cfg.r_feature(0.3)], 3),
            0.05,
        );
    }
    g.floor(hh - 0.5);
    g.within(r_top - 0.25);
    tidy(cfg, &mut g);
    g.to_solid()
}

fn teeth(cfg: &Cfg, f: &mut Field, pts: &[V3], dirs: &[V3], ln: &[f64], r: f64) {
    for ((p, d), ll) in pts.iter().copied().zip(dirs.iter().copied()).zip(ln.iter().copied()) {
        f.add(limb(&[p - d * 0.35, p + d * ll], &[r, cfg.pick(r * 0.72, (r * 0.85).max(0.5))], 2), 0.04);
    }
}

/// Flayed horse head, jaws wide, one eye. Local frame: -y forward, z up.
fn horse_head(cfg: &Cfg, f: &mut Field, c: V3, mm: M3, s: f64, rng: &mut Rng) {
    let pp = |x: f64, y: f64, z: f64| c + mm * v(x, y, z) * s;
    let ee = |q: V3, r: V3, rr: Option<M3>| Ellipsoid(pp(q[0], q[1], q[2]), r * s, rr.map_or(mm, |rr| mm * rr));
    let diam = |x: f64, y: f64, z: f64| mm * v(x, y, z);
    let g = 0.62_f64;
    let (hy, hz) = (-0.05, -0.45);
    let jaw = |x: f64, y: f64, z: f64| {
        pp(x, hy + g.cos() * (y - hy) - g.sin() * (z - hz), hz + g.sin() * (y - hy) + g.cos() * (z - hz))
    };
    let jr = mm * rot(g.to_degrees(), 0.0, 0.0);
    let ops = vec![
        add(ee(v(0.0, 0.05, 0.1), v(0.82, 0.95, 0.82), None), 0.6),
        add(limb(&[pp(0.0, -0.3, 0.3), pp(0.0, -1.4, 0.2), pp(0.0, -2.5, -0.02)], &[0.72 * s, 0.55 * s, 0.42 * s], 4), 0.6),
        add(ee(v(0.0, -2.62, -0.06), v(0.5, 0.45, 0.4), None), 0.4),
        add(
            limb(&[jaw(0.0, 0.0, -0.55), jaw(0.0, -1.1, -0.72), jaw(0.0, -2.25, -0.66)], &[0.58 * s, 0.44 * s, 0.36 * s], 4),
            0.5,
        ),
        add(Ellipsoid(jaw(0.0, -2.35, -0.62), v(0.44, 0.36, 0.3) * s, jr), 0.3),
    ];
    f.apply_ops(&ops);
    f.sub(Ellipsoid(pp(0.0, -1.75, -0.62), v(0.34, 1.35, 0.36) * s, mm * rot(14.0, 0.0, 0.0)), 0.3); // palate
    f.sub(Ellipsoid(jaw(0.0, -1.45, -0.25), v(0.3, 1.0, 0.24) * s, jr), 0.25);
    // tongue
    f.add(
        limb(
            &[
                jaw(0.0, -0.5, -0.45),
                jaw(0.0, -1.4, -0.3),
                jaw(0.05, -2.1, -0.18),
                jaw(0.24, -2.7, -0.34),
                jaw(0.34, -2.9, -0.75),
            ],
            &[0.28 * s, 0.27 * s, 0.24 * s, 0.2 * s, 0.14 * s],
            5,
        ),
        0.15,
    );
    for sx in [-1.0, 1.0] {
        let nn = diam(sx, 0.0, 0.0);
        for (pts, w, fl) in [
            ([v(0.62, -0.95, 0.16), v(0.8, -0.45, -0.3), v(0.72, 0.1, -0.95)], v(0.3, 0.52, 0.3), 0.5),
            ([v(0.6, -0.95, 0.0), v(0.72, -0.6, -0.5), v(0.58, -0.45, -1.1)], v(0.22, 0.32, 0.2), 0.6),
            ([v(0.5, 0.1, 0.75), v(0.8, 0.05, 0.4), v(0.8, -0.05, -0.15)], v(0.3, 0.45, 0.25), 0.5),
            ([v(0.5, -0.95, 0.3), v(0.5, -1.7, 0.12), v(0.42, -2.45, 0.1)], v(0.16, 0.24, 0.14), 0.7),
            ([v(0.62, -0.9, -0.05), v(0.54, -1.6, -0.14), v(0.46, -2.2, -0.2)], v(0.14, 0.19, 0.12), 0.8),
        ] {
            // masseter temporal lip lifter
            f.add(
                muscle(
                    cfg,
                    &pts.iter().copied().map(|V3([a, b, z])| pp(sx * a, b, z)).collect::<Vec<_>>(),
                    &w.0.into_iter().map(|q| q * s).collect::<Vec<_>>(),
                    fl,
                    nn,
                    [0.14, 0.7],
                    5,
                ),
                0.14,
            );
        }
        // cheekbone
        f.add(
            limb(
                &[pp(sx * 0.6, -1.25, 0.12), pp(sx * 0.86, -0.6, 0.18), pp(sx * 0.82, 0.0, 0.2)],
                &[0.1 * s, 0.13 * s, 0.1 * s],
                4,
            ),
            0.12,
        );
        f.add(
            muscle(
                cfg,
                &[pp(sx * 0.2, -1.05, 0.68), pp(sx * 0.22, -1.8, 0.5), pp(sx * 0.24, -2.6, 0.3)],
                &[0.16 * s, 0.2 * s, 0.12 * s],
                0.5,
                diam(sx * 0.3, 0.0, 1.0),
                [0.14, 0.7],
                5,
            ),
            0.14,
        );
        f.sub(ee(v(sx * 0.4, -2.85, 0.14), v(0.2, 0.26, 0.18), Some(rot(25.0, 0.0, sx * 25.0))), 0.12); // nostril
        f.add(
            Tube::new(
                &linspace(-1.3 + (if sx < 0.0 { PI } else { 0.0 }), 1.6 + (if sx < 0.0 { PI } else { 0.0 }), 6)
                    .map(|q| pp(sx * 0.3, -2.8, 0.12) + diam(0.16 * q.cos(), 0.0, 0.18 * q.sin()) * s)
                    .collect::<Vec<_>>(),
                &vec![0.08 * s; 6],
                false,
            ),
            0.12,
        );
        let t = cfg.pick(0.8, 1.15); // ears, laid back and ragged
        let (b0, tip) = (pp(sx * 0.56, 0.3, 0.66), pp(sx * 1.02, 1.22, 0.78));
        let op = diam(sx * 0.6, -0.4, 0.7);
        f.add(FlatCone::new(b0 + (tip - b0) * 0.25, tip, 0.33 * s, 0.13 * s, t, op.cross(tip - b0)).rounded(0.25), 0.2);
        f.sub(limb(&[b0 + op * 0.5 + (tip - b0) * 0.25, b0 + op * 0.45 + (tip - b0) * 0.75], &[0.36, 0.2], 2), 0.12);
        teeth(
            cfg,
            f,
            &[-1.0, -1.32, -1.64].into_iter().map(|y| pp(sx * 0.4, y, -0.32)).collect::<Vec<_>>(),
            &vec![diam(0.0, 0.0, -1.0); 3],
            &vec![0.85; 3],
            0.42,
        );
        teeth(
            cfg,
            f,
            &[-1.1, -1.42, -1.74].into_iter().map(|y| jaw(sx * 0.34, y, -0.42)).collect::<Vec<_>>(),
            &vec![jr * v(0.0, 0.0, 1.0); 3],
            &vec![0.85; 3],
            0.42,
        );
    }
    for a in linspace(-1.15, 1.15, 5) {
        // incisors, long and bared
        teeth(
            cfg,
            f,
            &[pp(0.31 * a.sin(), -2.58 - 0.31 * a.cos(), -0.24)],
            &[diam(0.1 * a.sin(), -0.25, -1.0).unit()],
            &[1.4],
            0.42,
        );
        teeth(
            cfg,
            f,
            &[jaw(0.32 * a.sin(), -2.3 - 0.32 * a.cos(), -0.45)],
            &[(jr * v(0.1 * a.sin(), -0.25, 1.0)).unit()],
            &[1.2],
            0.4,
        );
    }
    // the eye: a huge ball in a raised socket in the middle of the forehead
    let ax = diam(0.0, -0.72, 0.7).unit();
    let o = pp(0.0, -0.52, 0.66);
    f.add(Sphere(o - ax * 0.1 * s, 0.6 * s), 0.4);
    f.sub(Sphere(o + ax * 0.52 * s, 0.47 * s), 0.12);
    f.add(Sphere(o + ax * 0.2 * s, 0.45 * s), 0.04);
    f.add(Ring(o + ax * 0.36 * s, ax.unit(), 0.5 * s, 0.13 * s), 0.12);
    f.sub(Ring(o + ax * 0.6 * s, ax.unit(), 0.24 * s, 0.045 * s), 0.08); // iris
    f.sub(Sphere(o + ax * 0.69 * s, 0.13 * s), 0.06);
    let bb = basis(ax, mm.0[0]);
    for a in [0.5_f64, 1.4, 2.5, 3.6, 5.7] {
        let e = bb.0[0] * a.cos() + bb.0[1] * a.sin();
        vein(
            cfg,
            f,
            &[o + e * 0.62 * s + ax * 0.2 * s, o + e * 0.95 * s - ax * 0.05 * s, o + e * 1.25 * s - ax * 0.4 * s],
            0.26,
            0.2,
            rng,
        );
    }
}

/// Oversized flayed human head, wide snout of a mouth hanging open. Local frame: -y forward, z up.
fn rider_head(cfg: &Cfg, f: &mut Field, c: V3, mm: M3, s: f64, rng: &mut Rng) -> V3 {
    let pp = |x: f64, y: f64, z: f64| c + mm * v(x, y, z) * s;
    let ee = |q: V3, r: V3, rr: Option<M3>| Ellipsoid(pp(q[0], q[1], q[2]), r * s, rr.map_or(mm, |rr| mm * rr));
    let diam = |x: f64, y: f64, z: f64| mm * v(x, y, z);
    let g = 0.5_f64;
    let (hy, hz) = (-0.1, -0.35);
    let jaw = |x: f64, y: f64, z: f64| {
        pp(x, hy + g.cos() * (y - hy) - g.sin() * (z - hz), hz + g.sin() * (y - hy) + g.cos() * (z - hz))
    };
    let jr = mm * rot(g.to_degrees(), 0.0, 0.0);
    // projecting upper jaw cheeks
    f.apply_ops(&vec![
        add(ee(v(0.0, 0.15, 0.3), v(0.98, 1.12, 0.92), None), 0.6),
        add(ee(v(0.0, -0.45, -0.1), v(0.78, 0.6, 0.62), None), 0.6),
        add(ee(v(0.0, -0.85, -0.36), v(0.64, 0.5, 0.3), None), 0.5),
        add(ee(v(0.0, 0.2, -0.45), v(0.5, 0.6, 0.45), None), 0.5),
        add(ee(v(0.0, -0.2, -0.5), v(0.74, 0.5, 0.5), None), 0.5),
        add(
            limb(
                &[
                    jaw(-0.62, 0.0, -0.4),
                    jaw(-0.56, -0.5, -0.78),
                    jaw(-0.3, -1.05, -0.82),
                    jaw(0.3, -1.05, -0.82),
                    jaw(0.56, -0.5, -0.78),
                    jaw(0.62, 0.0, -0.4),
                ],
                &[0.25 * s, 0.25 * s, 0.23 * s, 0.23 * s, 0.25 * s, 0.25 * s],
                5,
            ),
            0.9,
        ),
        add(Ellipsoid(jaw(0.0, -0.6, -0.92), v(0.6, 0.62, 0.17) * s, jr), 0.4),
    ]);
    f.sub(ee(v(0.0, -0.95, -0.74), v(0.5, 0.62, 0.22), None), 0.2);
    f.sub(Ellipsoid(jaw(0.0, -0.7, -0.56), v(0.46, 0.5, 0.22) * s, jr), 0.2);
    f.add(
        limb(
            &[
                jaw(0.0, -0.2, -0.75),
                jaw(0.03, -0.75, -0.62),
                jaw(0.14, -1.2, -0.56),
                jaw(0.24, -1.42, -0.85),
                jaw(0.27, -1.45, -1.25),
            ],
            &[0.27 * s, 0.26 * s, 0.22 * s, 0.18 * s, 0.13 * s],
            5,
        ),
        0.12,
    );
    for sx in [-1.0, 1.0] {
        // brow
        f.add(
            limb(
                &[pp(sx * 0.1, -1.0, 0.4), pp(sx * 0.42, -0.94, 0.47), pp(sx * 0.76, -0.66, 0.38), pp(sx * 0.84, -0.45, 0.1)],
                &[0.1 * s, 0.13 * s, 0.11 * s, 0.08 * s],
                4,
            ),
            0.9,
        );
        // cheekbone
        f.add(
            limb(
                &[pp(sx * 0.35, -1.0, -0.18), pp(sx * 0.7, -0.78, -0.14), pp(sx * 0.92, -0.3, 0.0), pp(sx * 0.92, 0.1, 0.06)],
                &[0.13 * s, 0.15 * s, 0.11 * s, 0.08 * s],
                4,
            ),
            0.7,
        );
        let nn = diam(sx, -0.2, 0.0);
        for j in 0..3 {
            // temporal fan
            let a = -0.45 + 0.55 * j as f64;
            f.add(
                muscle(
                    cfg,
                    &[
                        pp(sx * 0.68, a * 1.0 - 0.02, 0.98 - 0.25 * (a - 0.1).abs()),
                        pp(sx * 0.96, a * 0.6 - 0.12, 0.52),
                        pp(sx * 0.92, -0.3, 0.05),
                    ],
                    &[0.2 * s, 0.24 * s, 0.12 * s],
                    0.45,
                    nn,
                    [0.14, 0.65],
                    5,
                ),
                0.12,
            );
        }
        f.add(
            muscle(
                cfg,
                &[pp(sx * 0.88, -0.5, -0.08), pp(sx * 0.92, -0.35, -0.5), jaw(sx * 0.68, -0.25, -0.72)],
                &[0.2 * s, 0.33 * s, 0.22 * s],
                0.6,
                nn,
                [0.14, 0.65],
                5,
            ),
            0.12,
        );
        for [y0, y1] in [[-0.75, -0.72], [-0.55, -0.5]] {
            // cheek strands across the corner of the gape
            f.add(
                muscle(
                    cfg,
                    &[pp(sx * 0.66, y0, -0.25), pp(sx * 0.66, y0 + 0.02, -0.6), jaw(sx * 0.58, y1, -0.72)],
                    &[0.13 * s, 0.12 * s, 0.13 * s],
                    0.7,
                    nn,
                    [0.1, 0.6],
                    5,
                ),
                0.12,
            );
        }
        for q in [v(0.6, -0.98, -0.12), v(0.34, -1.14, -0.1)] {
            // lip lifters down to the teeth
            f.add(
                muscle(
                    cfg,
                    &[pp(sx * q[0], q[1] + 0.05, q[2]), pp(sx * (q[0] - 0.03), q[1] - 0.12, -0.4)],
                    &[0.12 * s, 0.1 * s],
                    0.7,
                    diam(sx * 0.4, -1.0, 0.0),
                    [0.1, 0.6],
                    5,
                ),
                0.1,
            );
        }
        f.sub(ee(v(sx * 0.4, -1.0, 0.15), v(0.27, 0.36, 0.23), Some(rot(0.0, sx * 12.0, sx * 14.0))), 0.12); // socket
        let eo = pp(sx * 0.4, -0.86, 0.14);
        f.add(Sphere(eo, 0.2 * s), 0.04); // lidless eye
        f.sub(Sphere(eo + diam(sx * 0.05, -0.2, -0.03) * s, 0.065 * s), 0.04);
        // nose hole
        f.sub(limb(&[pp(sx * 0.09, -1.2, 0.08), pp(sx * 0.14, -1.28, -0.16)], &[0.06 * s, 0.09 * s], 2), 0.06);
        f.sub(ee(v(sx * 1.0, 0.18, 0.0), v(0.12, 0.1, 0.12), None), 0.1); // ear hole
        f.add(Ring(pp(sx * 0.97, 0.18, 0.0), nn.unit(), 0.15 * s, 0.06 * s), 0.1);
    }
    let n = 9;
    for i in 0..n {
        // wide rows of teeth
        let a = (i as f64 / (n as f64 - 1.0) - 0.5) * 2.5;
        teeth(
            cfg,
            f,
            &[pp(0.56 * a.sin(), -0.78 - 0.44 * a.cos(), -0.5)],
            &[diam(0.08 * a.sin(), -0.1, -1.0).unit()],
            &[0.75 + (if [2, 6].contains(&i) { 0.35 } else { 0.0 })],
            0.36,
        );
        teeth(
            cfg,
            f,
            &[jaw(0.54 * a.sin(), -0.72 - 0.42 * a.cos(), -0.7)],
            &[(jr * v(0.05 * a.sin(), -0.1, 1.0)).unit()],
            &[0.65 + (if [1, 7].contains(&i) { 0.35 } else { 0.0 })],
            0.35,
        );
    }
    for sx in [-1.0, 1.0] {
        vein(
            cfg,
            f,
            &[pp(sx * 0.5, -0.8, 0.75), pp(sx * 0.55, -0.4, 1.05), pp(sx * 0.35, 0.1, 1.25), pp(sx * 0.5, 0.7, 1.05)],
            0.21,
            0.12,
            rng,
        );
        vein(cfg, f, &[pp(sx * 0.4, -0.2, 1.15), pp(sx * 0.1, 0.1, 1.25), pp(-sx * 0.05, 0.6, 1.2)], 0.2, 0.12, rng);
        for a in [0.25, 0.6] {
            // muscles of the nape, spreading over the back of the skull
            f.add(
                muscle(
                    cfg,
                    &[pp(sx * a * 1.1, 1.0, 0.62), pp(sx * a * 1.1, 1.1, 0.15), pp(sx * a * 0.8, 0.85, -0.35)],
                    &[0.12 * s, 0.2 * s, 0.15 * s],
                    0.5,
                    diam(0.0, 1.0, 0.0),
                    [0.14, 0.65],
                    5,
                ),
                0.14,
            );
        }
    }
    pp(0.0, 0.15, 1.22)
}

/// Clawed hand: wrist W, fingers along d, `back` the back of the hand; curls: bend per joint for the 4 fingers.
fn hand(cfg: &Cfg, f: &mut Field, ww: V3, d: V3, back: V3, ll: f64, sx: f64, spread: f64, curls: [f64; 4]) {
    let d = d.unit();
    let back = (back - d * back.dot(d)).unit();
    let side = d.cross(back) * sx;
    let r0 = cfg.pick(0.6, 0.68);
    let palm = ww + d * 0.34 * ll;
    f.add(Ellipsoid(palm, v(0.24 * ll, 0.36 * ll, 0.15 * ll), M3([d.cross(back).unit(), d, back])), 0.5);
    for j in 0..5 {
        let (u, p, ln, cu) = if j == 4 {
            // thumb
            ((d * 0.55 - side * 0.85).unit(), ww + d * 0.18 * ll - side * 0.16 * ll, 0.27 * ll, curls[0] * 0.7)
        } else {
            let a = (j as f64 - 1.5) * spread;
            let p = ww + d * 0.5 * ll + side * 0.12 * ll * (j as f64 - 1.5);
            f.add(limb(&[ww + d * 0.12 * ll + back * 0.12 * ll, p + back * 0.12 * ll], &[0.36, 0.42], 2), 0.12); // tendon
            ((d * a.cos() + side * a.sin()).unit(), p, ll * [0.34, 0.38, 0.36, 0.29][j], curls[j])
        };
        let (mut pts, b) = (vec![p], back - u * back.dot(u));
        for i in 0..3 {
            let q = cu * (i as f64 + 0.35);
            pts.push(pts[pts.len() - 1] + (u * q.cos() - b * q.sin()) * ln * [1.0, 0.8, 0.6][i]);
        }
        for i in 0..3 {
            f.add(limb(&[pts[i], pts[i + 1]], &[r0 * (1.0 - 0.06 * i as f64), r0 * (0.9 - 0.06 * i as f64)], 2), 0.08);
            f.add(Sphere(pts[i] + b * 0.1, r0 * 1.24), 0.12);
        }
        let q = cu * 3.1;
        let t = u * q.cos() - b * q.sin();
        let t2 = u * (q + 0.5).cos() - b * (q + 0.5).sin();
        f.add(
            limb(
                &[pts[pts.len() - 1] - t * 0.3, pts[pts.len() - 1] + t, pts[pts.len() - 1] + t + t2],
                &[r0 * 0.92, r0 * 0.78, cfg.pick(0.24, 0.5)],
                4,
            ),
            0.06,
        );
    }
}

/// Hoof with a flat sole at c, axis `ax` up into the pastern.
fn hoof(c: V3, ax: V3, fwd: V3) -> impl Prim + 'static {
    let (r, hgt) = (1.5, 1.7);
    let mm = basis(ax, fwd);
    let fn_ = move |p: V3| {
        let [a, b, w] = mm.inv(p - c).0;
        let q = (a * a + (b * 0.92 + 0.12 * w).powi(2)).sqrt();
        let ring = 0.07 * (2.0 * PI * w / 0.62).cos();
        smax(q - (r - 0.24 * w) - ring, (-w).max(w - hgt), 0.18) * 0.9
    };
    Func(fn_, c - V3::splat(2.9), c + V3::splat(2.9))
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 2207;
    let diam = 50.0;
    let (_, hh, r_top) = base_dims(50.0);
    let mut rng = Rng::new(seed);
    let land = Shore::new(r_top, seed);
    let aa = |x: f64, y: f64, z: f64| v(x, y, hh + LIFT + z);
    let mut f = Field::new(v(-18.5, -22.5, hh + 0.2), v(18.5, 22.0, hh + 44.5), cfg.vox(0.16));
    let mut ops = Vec::new();
    // horse: bony core
    let trunk = [aa(0.0, -6.4, 15.4), aa(0.0, -2.0, 15.0), aa(0.0, 3.4, 15.4), aa(0.0, 8.0, 17.0), aa(0.0, 12.4, 17.2)];
    let tw = [4.0, 5.1, 4.7, 3.4, 3.2];
    ops.push(add(muscle(cfg, &trunk, &tw, 0.72, v(1.0, 0.0, 0.0), [0.0, 0.85], 5), 0.0));
    ops.push(add(
        muscle(
            cfg,
            &[aa(0.0, -5.0, 17.4), aa(0.0, -9.0, 20.4), aa(0.0, -12.6, 23.2)],
            &[4.0, 2.7, 2.1],
            0.58,
            v(1.0, 0.0, 0.0),
            [0.0, 0.85],
            5,
        ),
        1.2,
    ));
    for sx in [-1.0, 1.0] {
        let xx = |x: f64, y: f64, z: f64| aa(sx * x, y, z);
        let out = v(sx, 0.0, 0.0);
        for j in 0..8 {
            // ribs
            let y = -3.2 + 1.32 * j as f64;
            let cz = interp(y, &[-6.4, -2.0, 3.4, 8.0], &[15.4, 15.0, 15.4, 17.0]);
            let w = interp(y, &[-6.4, -2.0, 3.4, 8.0], &tw[..4]) + 0.14;
            let pts = linspace(78.0, -52.0 + 5.0 * j as f64, 9)
                .map(f64::to_radians)
                .map(|q| xx(0.72 * w * q.cos(), y + 1.1 * (1.0 - q.sin()) * 0.7, cz + w * q.sin()))
                .collect::<Vec<_>>();
            ops.push(add(Tube::new(&pts, &vec![0.5; 9], false), 0.22));
        }
        // neck
        ops.push(add(
            muscle(
                cfg,
                &[xx(1.4, -12.2, 23.6), xx(2.4, -8.6, 21.3), xx(2.7, -4.0, 19.4)],
                &[0.7, 1.45, 1.1],
                0.55,
                out,
                FIBERS,
                5,
            ),
            0.16,
        ));
        ops.push(add(
            muscle(cfg, &[xx(1.6, -12.0, 21.8), xx(2.4, -9.6, 18.4), xx(3.2, -8.0, 13.8)], &[0.7, 1.2, 1.1], 0.7, out, FIBERS, 5),
            0.16,
        ));
        ops.push(add(
            muscle(
                cfg,
                &[xx(1.9, -10.8, 21.6), xx(2.7, -7.6, 18.6), xx(3.3, -5.2, 16.0)],
                &[0.6, 1.15, 0.8],
                0.55,
                out,
                FIBERS,
                5,
            ),
            0.16,
        ));
        ops.push(add(
            muscle(
                cfg,
                &[xx(0.8, -11.6, 20.9), xx(1.4, -10.4, 17.6), xx(1.1, -9.0, 13.8)],
                &[0.6, 0.85, 0.7],
                0.8,
                v(sx * 0.6, -1.0, 0.0),
                FIBERS,
                5,
            ),
            0.16,
        ));
        // shoulder blade and breast
        ops.push(add(
            muscle(
                cfg,
                &[xx(2.6, -3.6, 20.6), xx(3.7, -6.0, 17.4), xx(3.7, -8.2, 13.6)],
                &[0.7, 1.35, 1.0],
                0.65,
                out,
                FIBERS,
                5,
            ),
            0.16,
        ));
        ops.push(add(
            muscle(cfg, &[xx(2.9, -1.8, 20.2), xx(4.0, -4.0, 17.0), xx(4.1, -6.8, 13.6)], &[0.8, 1.45, 0.9], 0.6, out, FIBERS, 5),
            0.16,
        ));
        ops.push(add(
            muscle(cfg, &[xx(3.1, -0.2, 18.8), xx(4.2, -1.9, 15.4), xx(4.0, -4.6, 11.8)], &[0.9, 1.9, 0.9], 0.62, out, FIBERS, 5),
            0.16,
        ));
        ops.push(add(
            muscle(
                cfg,
                &[xx(1.0, -9.6, 14.6), xx(2.1, -9.2, 12.6), xx(3.0, -7.0, 10.8)],
                &[1.1, 1.5, 0.8],
                0.75,
                v(sx * 0.5, -1.0, 0.0),
                FIBERS,
                5,
            ),
            0.16,
        ));
        // latissimus
        ops.push(add(
            muscle(cfg, &[xx(2.0, 4.6, 19.6), xx(3.6, 1.6, 17.6), xx(4.1, -1.6, 14.4)], &[0.9, 1.5, 0.8], 0.3, out, FIBERS, 5),
            0.16,
        ));
        for j in 0..4 {
            // serratus: fingers between the ribs
            ops.push(add(
                muscle(
                    cfg,
                    &[xx(3.6, -1.4 + 1.3 * j as f64, 11.4 + 0.2 * j as f64), xx(3.9, -2.4 + 1.3 * j as f64, 13.2)],
                    &[0.55, 0.45],
                    0.6,
                    out,
                    FIBERS,
                    5,
                ),
                0.12,
            ));
        }
        ops.push(add(
            muscle(
                cfg,
                &[xx(1.0, -6.5, 10.6), xx(1.4, 0.0, 10.0), xx(1.2, 5.5, 12.2), xx(1.0, 10.0, 14.4)],
                &[0.8, 1.2, 1.1, 0.7],
                0.6,
                v(sx * 0.3, 0.0, -1.0),
                FIBERS,
                5,
            ),
            0.16,
        ));
        ops.push(add(
            muscle(cfg, &[xx(3.3, 3.6, 12.6), xx(3.2, 6.2, 14.6), xx(3.0, 8.8, 17.0)], &[0.8, 1.4, 0.8], 0.4, out, FIBERS, 5),
            0.16,
        ));
        // back and croup
        ops.push(add(
            muscle(
                cfg,
                &[xx(1.3, 1.0, 20.0), xx(1.5, 5.0, 20.3), xx(1.4, 9.0, 20.4)],
                &[0.8, 1.0, 0.9],
                0.6,
                v(sx * 0.4, 0.0, 1.0),
                FIBERS,
                5,
            ),
            0.16,
        ));
        ops.push(add(limb(&[xx(1.6, 8.2, 20.6), xx(3.7, 7.4, 19.8)], &[0.8, 0.95], 3), 0.5)); // hip bone
    }
    for q in linspace(0.0, 1.0, 9) {
        // spine behind the rider
        ops.push(add(
            Ellipsoid(
                aa(0.0, 3.4 + 10.6 * q, 20.7 + 0.5 * (PI * q).sin() - 1.6 * q.powi(3)),
                v(0.55, 0.62, 0.95),
                rot(-20.0, 0.0, 0.0),
            ),
            0.2,
        ));
    }
    // windpipe
    ops.push(add(
        Tube::new(
            &(0..9)
                .map(|i| aa(0.0, -11.6 + 0.35 * i as f64, 20.6 - 0.95 * i as f64) + v(0.0, -0.75 + 0.05 * i as f64, 0.0))
                .collect::<Vec<_>>(),
            &vec![0.95; 9],
            false,
        ),
        0.3,
    ));
    for i in 0..8 {
        ops.push(add(Ring(aa(0.0, -12.2 + 0.38 * i as f64, 20.2 - 0.95 * i as f64), v(0.0, 0.35, -1.0).unit(), 0.82, 0.3), 0.1));
    }
    // legs
    let (mut fins, mut hooves) = (Vec::new(), Vec::new());
    let fore = Pair([
        (aa(-3.7, -5.6, 11.4), aa(-4.0, -9.2, 6.8), aa(-4.2, -10.6, 2.7), aa(-4.2, -11.9, 0.0)),
        (aa(3.8, -6.0, 11.4), aa(4.3, -11.0, 9.8), aa(4.4, -9.8, 5.4), aa(4.4, -8.3, 3.9)),
    ]);
    let hind = Pair([
        [aa(-3.0, 9.6, 17.2), aa(-4.2, 4.6, 11.6), aa(-4.0, 9.4, 7.0), aa(-4.2, 7.6, 2.6), aa(-4.2, 6.3, 0.0)],
        [aa(3.0, 9.8, 17.2), aa(4.4, 6.8, 11.2), aa(4.2, 14.0, 7.6), aa(4.4, 14.8, 2.8), aa(4.4, 13.7, 0.0)],
    ]);
    for sx in [-1.0, 1.0] {
        let out = v(sx, 0.0, 0.0);
        let (el, kn, ft, hf) = fore[sx];
        let fw = (kn - el).cross(v(0.0, -1.0, 0.3)).cross(kn - el).unit();
        let m = (el + kn) / 2.0;
        ops.push(add(limb(&[aa(sx * 3.4, -7.4, 13.4), el, kn], &[1.5, 1.1, 0.95], 3), 0.5));
        ops.push(add(
            muscle(
                cfg,
                &[el + fw * 0.8 + v(0.0, 0.0, 0.8), m + fw * 0.75 + out * 0.2, kn + fw * 0.45],
                &[0.9, 1.05, 0.42],
                0.75,
                out,
                FIBERS,
                5,
            ),
            0.16,
        ));
        ops.push(add(
            muscle(cfg, &[el + out * 0.6, m + out * 0.75 - fw * 0.1, kn + out * 0.55], &[0.8, 0.85, 0.38], 0.75, out, FIBERS, 5),
            0.16,
        ));
        ops.push(add(
            muscle(
                cfg,
                &[el - fw * 0.7 + v(0.0, 0.0, 0.5), m - fw * 0.75, kn - fw * 0.6],
                &[1.0, 1.05, 0.42],
                0.75,
                out,
                FIBERS,
                5,
            ),
            0.16,
        ));
        ops.push(add(
            muscle(cfg, &[el - out * 0.5, m - out * 0.7, kn - out * 0.5], &[0.8, 0.8, 0.38], 0.75, out, FIBERS, 5),
            0.16,
        ));
        ops.push(add(Ellipsoid(kn, v(1.15, 1.1, 1.3), basis(ft - kn, fw)), 0.3));
        let mut lower = vec![[kn, ft, hf, fw]];
        let [hp, st, hk, ft2, hf2] = hind[sx];
        // thigh
        let m = (hp + st) / 2.0;
        ops.push(add(limb(&[hp, m, st], &[2.2, 2.0, 1.3], 4), 0.6));
        ops.push(add(
            muscle(
                cfg,
                &[aa(sx * 1.9, 6.4, 20.4), aa(sx * 3.4, 9.6, 19.4), hp + out * 1.2 + v(0.0, 1.2, -1.0)],
                &[0.9, 1.9, 1.2],
                0.55,
                v(sx, 0.0, 0.7),
                FIBERS,
                5,
            ),
            0.16,
        ));
        ops.push(add(
            muscle(
                cfg,
                &[aa(sx * 3.5, 7.4, 19.4), m + out * 1.4 + v(0.0, -1.6, 0.6), st + v(0.0, -0.7, 0.5)],
                &[0.7, 1.4, 0.8],
                0.65,
                out,
                FIBERS,
                5,
            ),
            0.16,
        ));
        ops.push(add(
            muscle(
                cfg,
                &[aa(sx * 2.4, 12.2, 19.2), hp + out * 1.6 + v(0.0, 1.0, -3.0), st + out * 0.8 + v(0.0, 0.8, -0.4)],
                &[1.0, 1.9, 0.8],
                0.6,
                out,
                FIBERS,
                5,
            ),
            0.16,
        ));
        ops.push(add(
            muscle(
                cfg,
                &[aa(sx * 2.0, 13.6, 18.6), hp + out * 1.0 + v(0.0, 3.2, -4.0), (st + hk) / 2.0 + v(0.0, 0.9, 0.6)],
                &[0.9, 1.45, 0.7],
                0.7,
                out,
                FIBERS,
                5,
            ),
            0.16,
        ));
        ops.push(add(
            muscle(
                cfg,
                &[aa(sx * 1.2, 13.4, 18.0), hp - out * 1.0 + v(0.0, 2.4, -4.0), st - out * 0.7 + v(0.0, 0.8, -0.3)],
                &[0.9, 1.5, 0.8],
                0.7,
                -out,
                FIBERS,
                5,
            ),
            0.16,
        ));
        ops.push(add(Sphere(st + v(0.0, -0.3, 0.0), 1.05), 0.3));
        // gaskin
        let mut bk = (hk - st).cross(v(0.0, 1.0, -0.2)).cross(hk - st).unit();
        if bk[2] > 0.0 {
            bk = if bk[1] > 0.0 { bk } else { -bk };
        }
        let m = (st + hk) / 2.0;
        let point = hk + v(0.0, 0.9, 0.7);
        ops.push(add(limb(&[st, m, hk], &[1.2, 0.95, 0.85], 3), 0.3));
        ops.push(add(
            muscle(
                cfg,
                &[st + v(0.0, 0.9, 0.3), st + (hk - st) * 0.35 + bk * 1.0, point],
                &[0.9, 1.35, 0.42],
                0.75,
                out,
                FIBERS,
                5,
            ),
            0.16,
        ));
        ops.push(add(
            muscle(
                cfg,
                &[st + out * 0.7, st + (hk - st) * 0.4 + out * 0.8, hk + out * 0.6],
                &[0.7, 0.9, 0.36],
                0.7,
                out,
                FIBERS,
                5,
            ),
            0.16,
        ));
        ops.push(add(
            muscle(
                cfg,
                &[st + v(0.0, -0.4, -0.5), st + (hk - st) * 0.4 - bk * 0.8, hk - bk * 0.5],
                &[0.8, 0.95, 0.38],
                0.75,
                out,
                FIBERS,
                5,
            ),
            0.16,
        ));
        ops.push(add(limb(&[point, hk], &[0.75, 1.05], 2), 0.3));
        lower.push([hk, ft2, hf2, v(0.0, -1.0, 0.0).unit()]);
        for (i, [a, b, c, fd]) in lower.iter().copied().enumerate() {
            let ax = (b - a).unit();
            let fd = (fd - ax * fd.dot(ax)).unit();
            ops.push(add(limb(&[a, (a + b) / 2.0, b], &[0.92, 0.78, 0.88], 3), 0.2));
            // tendons
            ops.push(add(limb(&[a - fd * 0.8, (a + b) / 2.0 - fd * 0.95, b - fd * 0.75], &[0.48, 0.46, 0.55], 3), 0.08));
            ops.push(add(limb(&[a + out * 0.55, (a + b) / 2.0 + out * 0.6, b + out * 0.5], &[0.34, 0.34, 0.36], 3), 0.08));
            ops.push(add(Ellipsoid(b, v(1.05, 1.1, 1.0), M3::ID), 0.25));
            let raised = i == 0 && sx == 1.0;
            let (up, sole, fh) = if raised {
                let up = (b - c).unit();
                (up, c - up * 0.5, v(0.0, -1.0, -0.9).unit())
            } else {
                let e = b - c;
                (v(e[0], e[1] * 0.75, e[2]).unit(), c - v(0.0, 0.0, 0.35), v(0.0, -1.0, 0.0))
            };
            let top = sole + up * 1.6;
            ops.push(add(limb(&[b, top], &[0.85, 1.05], 3), 0.25));
            hooves.push(hoof(sole, up, fh));
            // fins on the back of the shank
            let (mut roots, mut tips) = (Vec::new(), Vec::new());
            for j in 0..4 {
                let q = 0.05 + 0.27 * j as f64;
                let p = a + (b - a) * q - fd * 0.7;
                let e = (-fd * 0.9 + out * 0.6 - ax * (0.75 - 0.42 * j as f64)).unit();
                roots.push(p);
                tips.push(p + e * [2.4, 3.1, 2.9, 2.0][j]);
            }
            fins.push((roots, tips));
        }
    }
    // rider: core, then strands running down into the horse
    let body = [aa(0.0, -0.8, 19.0), aa(0.0, -1.0, 23.6), aa(0.0, -2.6, 28.6), aa(0.2, -3.8, 32.0)];
    ops.push(add(muscle(cfg, &body, &[3.6, 2.7, 3.7, 2.3], 0.68, v(0.0, 1.0, 0.0), [0.0, 0.85], 5), 1.0));
    let sh = Pair([aa(-5.5, -3.6, 31.0), aa(5.5, -3.8, 31.4)]);
    let elb = Pair([aa(-12.6, -1.4, 21.0), aa(14.6, -2.6, 23.6)]);
    let wr = Pair([aa(-14.6, -10.0, 5.4), aa(12.2, -12.6, 14.4)]);
    for sx in [-1.0, 1.0] {
        let xx = |x: f64, y: f64, z: f64| aa(sx * x, y, z);
        let out = v(sx, 0.0, 0.0);
        for (j, [y0, y1, x1, z1]) in [
            [-2.4, -6.8, 2.5, 19.2],
            [-1.8, -4.6, 3.3, 17.8],
            [-0.8, -1.8, 3.7, 17.0],
            [0.2, 1.4, 3.6, 17.2],
            [0.9, 4.2, 2.8, 18.8],
        ]
        .into_iter()
        .enumerate()
        {
            ops.push(add(
                muscle(
                    cfg,
                    &[
                        xx(2.0 + (if [1, 2, 3].contains(&j) { 0.3 } else { 0.0 }), y0, 25.4),
                        xx(2.7, (y0 + y1) / 2.0, 21.6),
                        xx(x1, y1, z1),
                    ],
                    &[0.55, 0.95, 0.45],
                    0.7,
                    v(sx, 0.0, 0.3),
                    FIBERS,
                    5,
                ),
                0.14,
            ));
        }
        for j in 0..4 {
            // belly blocks
            ops.push(add(
                Ellipsoid(
                    xx(0.85, -3.0 - 0.27 * j as f64 + (if j == 0 { 0.5 } else { 0.0 }), 21.8 + 1.65 * j as f64),
                    v(0.86, 0.6, 0.84),
                    rot(14.0, 0.0, 0.0),
                ),
                0.12,
            ));
        }
        for j in 0..5 {
            // ribs of the rider
            let z = 25.0 + 1.15 * j as f64;
            let wd = interp(z, &[23.6, 28.6, 32.0], &[2.7, 3.7, 2.3]) + 0.1;
            let yc = interp(z, &[23.6, 28.6, 32.0], &[-1.0, -2.6, -3.8]);
            ops.push(add(
                Tube::new(
                    &linspace(-70.0, 62.0, 9)
                        .map(f64::to_radians)
                        .map(|q| xx(wd * q.cos(), yc - 0.68 * wd * q.sin(), z - 0.55 * q.sin()))
                        .collect::<Vec<_>>(),
                    &vec![0.42; 9],
                    false,
                ),
                0.15,
            ));
        }
        // breast
        ops.push(add(
            muscle(
                cfg,
                &[xx(0.4, -5.1, 28.2), xx(2.6, -5.8, 29.0), xx(5.0, -4.6, 30.4)],
                &[1.1, 1.65, 0.7],
                0.55,
                v(sx * 0.3, -1.0, 0.0),
                FIBERS,
                5,
            ),
            0.16,
        ));
        ops.push(add(
            muscle(
                cfg,
                &[xx(0.4, -5.4, 30.4), xx(2.6, -5.8, 30.9), xx(5.0, -4.6, 31.4)],
                &[0.8, 1.05, 0.6],
                0.6,
                v(sx * 0.3, -1.0, 0.3),
                FIBERS,
                5,
            ),
            0.16,
        ));
        // collar bone
        ops.push(add(limb(&[xx(0.5, -5.6, 31.9), xx(3.0, -5.2, 32.5), sh[sx] + v(0.0, 0.0, 1.2)], &[0.42, 0.46, 0.5], 3), 0.15));
        ops.push(add(
            muscle(
                cfg,
                &[xx(0.9, 1.0, 22.6), xx(2.7, 0.3, 26.4), xx(4.8, -2.4, 29.8)],
                &[0.8, 1.5, 0.7],
                0.5,
                v(sx * 0.5, 1.0, 0.0),
                FIBERS,
                5,
            ),
            0.16,
        ));
        ops.push(add(
            muscle(
                cfg,
                &[xx(0.7, -0.9, 27.0), xx(2.0, -1.0, 29.4), sh[sx] + v(0.0, 1.2, 0.9)],
                &[0.6, 1.3, 0.7],
                0.55,
                v(0.0, 1.0, 0.3),
                FIBERS,
                5,
            ),
            0.16,
        ));
        ops.push(add(
            muscle(
                cfg,
                &[xx(0.8, -4.0, 34.0), xx(2.4, -3.3, 32.9), sh[sx] + v(0.0, 0.3, 1.3)],
                &[0.7, 1.05, 0.6],
                0.7,
                v(0.0, 0.5, 1.0),
                FIBERS,
                5,
            ),
            0.16,
        ));
        // arms
        let (ss, ee, ww) = (sh[sx], elb[sx], wr[sx]);
        let (u, vv) = ((ee - ss).unit(), (ww - ee).unit());
        let pole = u.cross(vv).cross(u).unit(); // toward the inside of the elbow
        let lat = u.cross(pole).unit() * (if u.cross(pole).dot(out) > 0.0 { 1.0 } else { -1.0 });
        ops.push(add(limb(&[ss, ee], &[1.2, 0.95], 3), 0.4));
        ops.push(add(Sphere(ss, 1.7), 0.5));
        for o in [pole * 1.0, lat * 1.0 + v(0.0, 0.0, 0.5), -pole * 1.0] {
            // deltoid
            ops.push(add(
                muscle(
                    cfg,
                    &[ss + v(0.0, 0.0, 1.2) + o * 0.5, ss + u * 1.6 + o * 1.35, ss + u * 5.0 + lat * 0.5 + o * 0.25],
                    &[0.8, 1.2, 0.45],
                    0.65,
                    o,
                    FIBERS,
                    5,
                ),
                0.16,
            ));
        }
        ops.push(add(
            muscle(
                cfg,
                &[ss + u * 1.6 + pole * 0.6, ss + u * 6.2 + pole * 1.1, ee + pole * 0.7],
                &[0.6, 1.3, 0.42],
                0.8,
                pole,
                FIBERS,
                5,
            ),
            0.16,
        ));
        ops.push(add(
            muscle(
                cfg,
                &[ss + u * 1.6 - pole * 0.6, ss + u * 5.4 - pole * 1.0 + lat * 0.3, ee - pole * 0.75],
                &[0.7, 1.35, 0.48],
                0.8,
                -pole,
                FIBERS,
                5,
            ),
            0.16,
        ));
        ops.push(add(
            muscle(
                cfg,
                &[ss + u * 5.0 + lat * 0.6, ss + u * 8.0 + lat * 0.8, ee + vv * 1.4 + lat * 0.7],
                &[0.4, 0.75, 0.5],
                0.8,
                lat,
                FIBERS,
                5,
            ),
            0.16,
        ));
        ops.push(add(Sphere(ee - pole * 0.35, 1.05), 0.25));
        let ll = (ww - ee).len();
        let inn = vv.cross(lat).unit();
        ops.push(add(limb(&[ee, ee + vv * ll * 0.5, ww], &[0.95, 0.85, 0.78], 3), 0.3));
        for (o, w, r) in [(lat, 1.15, 0.3), (inn, 1.0, 0.36), (-inn, 1.05, 0.32), (-lat, 0.95, 0.38)] {
            ops.push(add(
                muscle(
                    cfg,
                    &[ee + o * 0.55 - vv * 0.3, ee + vv * ll * r + o * 0.85, ee + vv * ll * 0.68 + o * 0.62, ww + o * 0.4],
                    &[0.6, w, 0.46, 0.34],
                    0.75,
                    o,
                    FIBERS,
                    5,
                ),
                0.16,
            ));
        }
        ops.push(add(Ellipsoid(ww, v(0.95, 0.95, 0.9), M3::ID), 0.3));
    }
    for q in linspace(0.0, 1.0, 9) {
        // spine of the rider
        let c = V3(std::array::from_fn(|i| interp(q, &[0.0, 0.33, 0.72, 1.0], &body.map(|p| p[i]))));
        let w = interp(q, &[0.0, 0.33, 0.72, 1.0], &[3.6, 2.7, 3.7, 2.3]) * 0.68;
        ops.push(add(Ellipsoid(c + v(0.0, w + 0.05, 0.0), v(0.5, 0.75, 0.6), rot(-15.0, 0.0, 0.0)), 0.15));
    }
    // neck of the rider: thin, strained over by the weight of the head
    let (hc, hm) = (aa(3.3, -7.2, 36.6), rot(10.0, 26.0, 16.0));
    let s = 3.75;
    let nk = [aa(0.2, -3.8, 31.6), aa(0.8, -4.3, 34.0), hc + hm * v(0.0, 0.35, -0.4) * s];
    ops.push(add(limb(&nk, &[1.6, 1.25, 1.3], 4), 0.6));
    for sx in [-1.0, 1.0] {
        ops.push(add(
            muscle(
                cfg,
                &[aa(sx * 0.6, -5.6, 31.9), nk[1] + v(sx * 1.15, -0.9, 0.1), hc + hm * v(sx * 0.72, 0.3, -0.25) * s],
                &[0.45, 0.62, 0.5],
                0.85,
                v(sx, -0.6, 0.0),
                FIBERS,
                5,
            ),
            0.1,
        ));
        ops.push(add(
            muscle(
                cfg,
                &[aa(sx * 1.4, -2.6, 32.6), nk[1] + v(sx * 0.9, 0.9, 0.2), hc + hm * v(sx * 0.4, 0.85, -0.2) * s],
                &[0.6, 0.75, 0.6],
                0.8,
                v(sx, 0.8, 0.0),
                FIBERS,
                5,
            ),
            0.1,
        ));
    }
    f.apply_ops(&ops);
    let fr = cfg.pick(0.36, 0.56);
    for h in hooves {
        f.add(h, 0.1);
    }
    // heads
    let (hs, hcc, hhm) = (2.75, aa(0.5, -13.4, 23.4), rot(16.0, 4.0, 14.0));
    horse_head(cfg, &mut f, hcc, hhm, hs, &mut rng);
    let crown = rider_head(cfg, &mut f, hc, hm, s, &mut rng);
    for (roots, tips) in &fins {
        spines_fin(roots, tips, fr).iter().for_each(|p| f.apply_ops(std::slice::from_ref(p)));
    }
    // hands
    hand(cfg, &mut f, wr[-1.0], v(0.12, -0.75, -0.72), v(-0.2, -0.7, 0.75), 5.4, -1.0, 0.3, [0.32, 0.28, 0.28, 0.32]);
    hand(cfg, &mut f, wr[1.0], v(-0.05, -0.62, -0.72), v(0.25, -0.75, 0.6), 5.6, 1.0, 0.36, [0.28, 0.24, 0.26, 0.32]);
    // veins
    for sx in [-1.0, 1.0] {
        let xx = |x: f64, y: f64, z: f64| aa(sx * x, y, z);
        let (ss, ee, ww) = (sh[sx], elb[sx], wr[sx]);
        let o = v(sx * 0.8, -0.6, 0.3);
        let vvv = [
            vec![xx(3.9, -7.6, 15.0), xx(4.6, -4.4, 14.6), xx(4.8, -2.0, 13.0), xx(4.0, 1.6, 12.0), xx(3.6, 5.0, 13.2)],
            vec![xx(4.6, -3.4, 15.4), xx(4.4, -1.6, 17.6), xx(3.6, 0.8, 18.8)],
            vec![xx(4.2, 7.8, 18.0), xx(5.0, 9.4, 15.6), xx(5.0, 8.6, 12.8), xx(4.8, 8.4, 10.2)],
            vec![xx(5.0, 9.4, 15.6), xx(4.6, 11.8, 14.8), xx(3.6, 13.6, 14.0)],
            vec![xx(2.4, -12.0, 21.0), xx(3.0, -9.8, 18.2), xx(3.2, -8.8, 15.4)],
            vec![
                ss + o * 1.8,
                (ss * 2.0 + ee) / 3.0 + o * 1.6,
                (ss + ee * 2.0) / 3.0 + o * 1.4,
                ee + o * 1.2,
                (ee * 3.0 + ww) / 4.0 + o * 1.4,
                (ee + ww) / 2.0 + o * 1.0,
                (ee + ww * 3.0) / 4.0 + o,
            ],
            vec![(ee * 3.0 + ww) / 4.0 + o * 1.4, (ee + ww) / 2.0 + v(sx, 0.6, 0.0), (ee + ww * 3.0) / 4.0 + v(sx, 0.3, 0.0)],
            vec![xx(3.0, -6.4, 31.0), xx(2.4, -6.6, 28.8), xx(1.8, -5.4, 26.4), xx(2.0, -4.2, 23.6)],
        ];
        for p in vvv.iter() {
            vein(cfg, &mut f, p, 0.3, 0.3, &mut rng);
        }
    }
    // kelp: mane, a strand over the rider, and the tail
    let mut kelp = Vec::new();
    for q in linspace(0.04, 0.96, 10) {
        let c = aa(0.0, -12.0 + 8.2 * q, 25.2 - 3.6 * q);
        for sx in [-1.0, 1.0] {
            let Some(c2) = f.surface_point(c - v(0.0, 0.0, 3.0), v(sx * 0.12, 0.0, 1.0), 6.0) else { continue };
            if c2[2] > c[2] + 1.6 {
                continue;
            }
            kelp.push((
                drape(&f, c2, v(sx * 1.0, 0.25 + rng.uniform(-0.3, 0.3), 0.0), rng.integers(6, 11) as usize, 0.42),
                rng.uniform(0.9, 1.2),
            ));
        }
    }
    for (p, d, n) in [
        (aa(-2.6, -2.8, 33.6), v(-0.6, -0.7, 0.1), 12),
        (aa(-3.6, -2.4, 33.2), v(-0.5, 0.9, 0.1), 15),
        (aa(-1.8, -2.4, 33.8), v(-0.1, 1.0, 0.1), 14),
        (aa(3.4, -2.2, 33.2), v(0.3, 1.0, 0.1), 12),
    ] {
        let q = project(&f, p, 0.2);
        if let Some(q) = q {
            kelp.push((drape(&f, q, d, n, 0.36), 1.1));
        }
    }
    for (p, d, n) in [(aa(0.8, 6.4, 21.4), v(1.0, 0.2, 0.1), 11), (aa(-0.8, 8.4, 21.4), v(-1.0, 0.1, 0.1), 13)] {
        kelp.push((drape(&f, p, d, n, 0.36), 1.15));
    }
    for (pp, w) in &kelp {
        f.add(strap(cfg, pp, *w, &mut rng, 0.42), 0.08);
        if rng.unit() < 0.6 {
            f.add(Ellipsoid(pp[pp.len() / 2] + grad(&f, pp[pp.len() / 2]) * 0.25, v(0.5, 0.5, 0.6), M3::ID), 0.12);
        }
    }
    let dock = aa(0.0, 13.6, 18.8);
    f.add(limb(&[aa(0.0, 12.6, 18.8), dock + v(0.0, 0.9, 0.0)], &[1.4, 1.0], 3), 0.5);
    for j in 0..8 {
        let a = (j as f64 - 3.5) / 3.5;
        let tz = land.at(4.2 * a, 18.6);
        let pts = [
            dock + v(0.35 * a, 0.4, 0.2),
            dock + v(1.2 * a, 2.4 + 0.3 * (3.0 * j as f64).cos(), -1.6),
            dock + v(2.4 * a + 0.5 * (2.0 * j as f64).sin(), 3.8 + 0.6 * (2.0 * j as f64).cos(), -6.6),
            v(4.4 * a, 18.4 + 0.5 * (j as f64).sin(), hh + tz.max(2.0) - 0.4),
        ];
        f.add(muscle(cfg, &pts, &[0.6, 0.85, 0.95, 0.75], cfg.pick(0.55, 0.75), v(0.5 * a, 1.0, 0.0), [0.12, 0.8], 5), 0.12);
    }
    if cfg.fdm {
        f.map(|_, d| d - 0.05);
    }
    tidy(cfg, &mut f);
    let head_top = crown[2] - hh;
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    let m = base.union(&scene(cfg, hh, r_top, &land, seed)?).union(&f.to_solid()?);
    let m = largest(m);
    figure(m, &[("head_top", head_top)])
}

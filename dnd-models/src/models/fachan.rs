//! Fachan, Medium, 25 mm base: the one-eyed, one-handed, one-legged giant of Scottish Highland and Irish folklore (also
//! fachen, fathach). J. F. Campbell (Popular Tales of the West Highlands) gives it one hand out of the middle of its breast,
//! one leg out of its haunch, one eye in the front of its face and a tuft that would sooner break a mountain than bend;
//! Douglas Hyde (Beside the Fire) adds an iron flail with venomous apples on its chains, a girdle of deerskin and a mantle
//! of hard, twisted feathers.
use crate::bases::{base_dims, bevel_base};
use crate::geom::interp;
use crate::geom::{M3, UP, V3, frame, linspace, rot, v};
use crate::kits::common::grain;
use crate::kits::common::{Sites, arclen, gradient};
use crate::kits::human::Pchip;
use crate::kits::limbs::limb;
use crate::kits::undead::spline;
use crate::mesh::largest;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::Cone;
use crate::sdf::{Displace, Ellipsoid, Field, Func, Local, Sphere, smax};
use crate::sdf::{FAR, Prim, bounds};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::{Arc, LazyLock};

const ROCK: [f64; 2] = [0.2, 0.0];
const BODY: [V3; 6] =
    [v(0.0, 0.8, 8.6), v(0.0, 0.55, 10.4), v(0.0, 0.5, 12.4), v(0.0, 0.45, 14.4), v(0.0, -0.2, 16.0), v(0.0, -1.0, 17.2)];
const HAND: V3 = v(4.9, -5.2, 17.0);
static HD: LazyLock<V3> = LazyLock::new(|| v(0.3, 0.42, 0.85).unit());
/// Feather from root along d, its face toward `out`: quill, slanted barbs, a rounded point; curl lifts the tip.
fn feather(cfg: &Cfg, root: V3, d: V3, out: V3, ll: f64, ww: f64, t: f64, curl: f64, tip: f64) -> impl Prim + 'static {
    let cfg = *cfg;
    let (root, d) = (root, d.unit());
    let out = (out - d * out.dot(d)).unit();
    let sd = d.cross(out);
    let (nb, ab) = (cfg.pick(0.42, 0.7), cfg.pick(0.05, 0.05));
    let fn_ = move |p: V3| {
        let o = vec![p[0] - root[0], p[1] - root[1], p[2] - root[2]];
        let [x, y, z] = [sd, d, out].map(|w| (0..3).map(|k| o[k] * w[k]).sum::<f64>());
        let q = (y / ll).clamp(0.0, 1.0);
        let z = z - curl * ll * q * q;
        let ax = x.abs();
        let w = ww
            * (0.55 + 0.45 * (PI * (q * 1.25).clamp(0.0, 1.0) * 0.5).sin())
            * (1.0 - ((q - 0.5) / 0.5).clamp(0.0, 1.0).powi(2) * tip).clamp(0.0, 1.0).sqrt();
        let rib = cfg.pick(0.17, 0.15) * (-(x / cfg.pick(0.15, 0.22)).powi(2)).exp();
        let barb = ab * (2.0 * PI * (y - 1.1 * ax) / nb).sin() * (ax / 0.2 - 0.6).clamp(0.0, 1.0);
        let th = t * (1.0 - 0.25 * (ax / ww).powi(2)) + (if z > 0.0 { rib + barb } else { 0.0 });
        smax(smax(z.abs() - th, ax - w, 0.12), (y - ll / 2.0).abs() - ll / 2.0, 0.35) * 0.75
    };
    let e = V3(std::array::from_fn(|k| sd[k].abs() * ww + d[k].abs() * ll / 2.0 + out[k].abs() * (t + 0.3 + curl.abs() * ll)));
    let c = root + d * ll / 2.0;
    Func(fn_, c - e, c + e)
}

/// Chain link: a wire of radius r round a stadium of half length hl along d and half width hw along side.
fn link(c: V3, d: V3, side: V3, hl: f64, hw: f64, r: f64) -> impl Prim {
    let (c, d) = (c, d.unit());
    let side = (side - d * side.dot(d)).unit();
    let nn = d.cross(side);
    let fn_ = move |p: V3| {
        let o = vec![p[0] - c[0], p[1] - c[1], p[2] - c[2]];
        let [x, y, z] = [side, d, nn].map(|w| (0..3).map(|k| o[k] * w[k]).sum::<f64>());
        let q = x.hypot((y.abs() - (hl - hw)).max(0.0)) - hw;
        q.hypot(z) - r
    };
    let e = V3::splat(hl + r);
    Func(fn_, c - e, c + e)
}

fn ring(c: V3, ax: V3, rr: f64, r: f64) -> impl Prim {
    let (_, _, w) = frame(ax, UP);
    let fn_ = move |p: V3| {
        let o = vec![p[0] - c[0], p[1] - c[1], p[2] - c[2]];
        let h = (0..3).map(|k| o[k] * w[k]).sum::<f64>();
        let q = (o.iter().copied().map(|k| k * k).sum::<f64>() - h * h).max(0.0).sqrt();
        (q - rr).hypot(h) - r
    };
    Func(fn_, c - V3::splat(rr) - V3::splat(r), c + V3::splat(rr) + V3::splat(r))
}

type Relief = Box<dyn Fn(f64, f64) -> f64 + Send + Sync>;

/// Elliptic tube along a curve with relief(a, s): a = angle round the tube (0 toward `front`), s = arc length.
struct Skin {
    /// Point, tangent, front, side; half width across `front`, half depth along it, arc length.
    line: Vec<([V3; 4], [f64; 3])>,
    sites: Sites,
    relief: Relief,
    amp: f64,
    widest: f64,
}

impl Skin {
    fn new(pts: &[V3], rx: &[f64], ry: &[f64], front: V3, relief: Relief, amp: f64) -> Skin {
        let c = spline(pts, 24);
        let l = arclen(&c);
        let end = l[l.len() - 1];
        let n = ((end / 0.03) as usize).max(60);
        let axis: Vec<Vec<f64>> = (0..3).map(|k| c.iter().map(|c| c[k]).collect()).collect();
        let s: Vec<f64> = linspace(0.0, end, n).collect();
        let q: Vec<V3> = s.iter().map(|&s| V3(std::array::from_fn(|k| interp(s, &l, &axis[k])))).collect();
        let radii = |r: &[f64]| Pchip::new(linspace(0.0, 1.0, r.len()).collect(), r.to_vec());
        let (rx, ry) = (radii(rx), radii(ry));
        let station = |((q, t), s): ((&V3, V3), &f64)| {
            let t = t.unit();
            let f = (front - t * t.dot(front)).unit();
            ([*q, t, f, t.cross(f)], [rx.at(s / end), ry.at(s / end), *s])
        };
        let line: Vec<_> = q.iter().zip(gradient(&q)).zip(&s).map(station).collect();
        let widest = line.iter().fold(0.0, |m: f64, (_, r)| m.max(r[0]).max(r[1]));
        Skin { line, sites: Sites::new(q, 0.2), relief, amp, widest }
    }
}

impl Prim for Skin {
    fn bbox(&self) -> (V3, V3) {
        bounds(self.line.iter().map(|(l, r)| {
            let r = V3::splat(r[0].max(r[1]) + self.amp);
            (l[0] - r, l[0] + r)
        }))
    }
    fn at(&self, p: V3) -> f64 {
        let reach = self.widest + 1.6;
        let [(i, dist)] = self.sites.nearest::<1>(p, reach);
        if dist >= reach {
            return f64::from(FAR);
        }
        let ([q, _, front, side], [rx, ry, s]) = self.line[i];
        let a = (p - q).dot(side).atan2((p - q).dot(front));
        let r = 1.0 / ((a.sin() / rx).powi(2) + (a.cos() / ry).powi(2)).sqrt();
        (dist - r - (self.relief)(a, s)) * 0.85
    }
}

/// Relief of coarse hair lying along a limb: broken strands round it (m) that waver along it.
fn hair(m: f64, amp: f64, wave: f64, ph: f64) -> Relief {
    Box::new(move |a: f64, s: f64| {
        let g = (0.5 * m * (a + 0.12 * (wave * s + 2.0 * a + ph).sin()) + 1.2 * (s / 1.1 + 0.3 * (3.0 * a).sin()).floor()).cos();
        amp * ((g * g + 0.05).sqrt() - 0.62)
    })
}

fn ground(cfg: &Cfg, seed: u64) -> impl Prim + 'static {
    let cfg = *cfg;
    let (n1, n2, n3) = (Noise2::new(2.6, seed), Noise2::new(0.9, seed + 1), Noise2::new(0.42, seed + 2));
    let fn_ = move |p: V3| {
        let rr = p[0].hypot(p[1]);
        let h = 0.45 + 0.35 * n1.at(p[0], p[1]) + 0.16 * n2.at(p[0], p[1]) + cfg.pick(0.09, 0.05) * n3.at(p[0], p[1]);
        let fade = ((11.5 - rr) / 1.2).clamp(0.0, 1.0);
        (p[2] - ((h + 0.25) * fade * fade * (3.0 - 2.0 * fade) - 0.25)) * 0.6
    };
    Func(fn_, v(-11.6, -11.6, -0.7), v(11.6, 11.6, 1.6))
}

/// Faceted boulder with a nearly flat top at height `top`, bedding ledges and one split of depth `split`.
fn crag(cfg: &Cfg, c: [f64; 2], r: f64, top: f64, seed: u64, n: usize, split: f64) -> impl Prim + 'static {
    let cfg = *cfg;
    let (nz, nf) = (Arc::new(Noise3::new(1.8, seed)), Noise3::new(0.6, seed + 1));
    let mut rng = Rng::new(seed);
    let mut pp = Vec::new();
    for i in 0..n {
        let a = 2.0 * PI * i as f64 / n as f64 + rng.uniform(-0.25, 0.25);
        pp.push((v(a.cos(), a.sin(), rng.uniform(0.15, 0.75)).unit(), r * rng.uniform(0.86, 1.08)));
    }
    let sa = rng.uniform(0.0, PI);
    let fn_ = move |p: V3| {
        let (x, y) = (p[0] - c[0], p[1] - c[1]);
        let mut d = p[2] - top - 0.05 * x + 0.04 * y;
        for (m, q) in pp.iter().copied() {
            d = smax(d, x * m[0] + y * m[1] + (p[2] - 0.4 * top) * m[2] - q, 0.12);
        }
        let led = 0.2 * (2.1 * (p[2] + 0.18 * x + 0.1 * y) + 0.5 * nz.at(p)).sin().abs().powi(8);
        let u = x * sa.cos() + y * sa.sin() + 0.35 * nz.at(p) - 0.55 * r;
        (d + 0.22 * nz.at(p) + cfg.pick(0.1, 0.05) * nf.at(p) + led * cfg.pick(1.0, 0.7) + split * (-(u / 0.22).powi(2)).exp())
            * 0.7
    };
    Func(fn_, v(c[0] - r * 1.4, c[1] - r * 1.4, -0.7), v(c[0] + r * 1.4, c[1] + r * 1.4, top + 0.7))
}

/// Clump of heather: a leafy cushion and leaning sprigs, each a spike of bells.
fn heather(cfg: &Cfg, f: &mut Field, c: &[f64], n: usize, h: f64, rng: &mut Rng) {
    let c = v(c[0], c[1], 0.3);
    let nz = Arc::new(Noise3::new(0.45, (rng.integers(0, 1000000) as usize).try_into().unwrap()));
    f.add(Displace(Ellipsoid(c, v(1.2, 1.1, 0.75), M3::ID), grain([(0.2, &nz)]), 0.25), 0.2);
    for j in 0..n {
        let a = 2.0 * PI * (j as f64 + rng.uniform(-0.2, 0.2)) / n as f64;
        let o = v(a.cos(), a.sin(), 0.0) * (if j % 3 == 0 { 0.25 } else { 1.0 });
        let ll = h * rng.uniform(0.8, 1.15);
        let p = vec![c + o * 0.55, c + o * 0.85 + v(0.0, 0.0, ll * 0.55), c + o * 1.35 + v(0.0, 0.0, ll)];
        let r = cfg.pick(0.35, 0.54);
        f.add(limb(&p, &[r * 1.1, r, r * 0.95], 5), 0.08);
        let qq = spline(&p, 8);
        for (i, t) in linspace(0.42, 0.98, cfg.choose(8, 4)).enumerate() {
            // bells in a spiral
            let q = qq[(t * (qq.len() as f64 - 1.0)) as usize];
            let b = 2.4 * i as f64;
            f.add(
                Ellipsoid(
                    q + v(b.cos(), b.sin(), -0.1) * cfg.pick(0.27, 0.36),
                    v(cfg.pick(0.27, 0.4), cfg.pick(0.27, 0.4), cfg.pick(0.33, 0.45)),
                    M3::ID,
                ),
                0.04,
            );
        }
    }
}

/// Cloven Highland targe: a leather-faced round shield with a boss and studs, a wedge split out of it.
fn targe(cfg: &Cfg, f: &mut Field, c: V3, nrm: V3) {
    let (u, vv, w) = frame(nrm, UP);
    let (r0, t) = (2.75, cfg.pick(0.36, 0.55));
    let fn_ = move |p: V3| {
        let o = vec![p[0] - c[0], p[1] - c[1], p[2] - c[2]];
        let [x, y, z] = [u, vv, w].map(|q| (0..3).map(|k| o[k] * q[k]).sum::<f64>());
        let (r, a) = (x.hypot(y), y.atan2(x));
        let z = z + 0.035 * r * r;
        let mut rel = 0.16 * (-((r - 2.5) / 0.17).powi(2)).exp() + 0.12 * (-((r - 1.35) / 0.13).powi(2)).exp();
        for (r1, m) in [(1.93, cfg.pick(12.0, 8.0))] {
            // ring of studs
            let da = (a * m / (2.0 * PI) - (a * m / (2.0 * PI)).round_ties_even()) * 2.0 * PI / m;
            rel = rel + 0.24 * (1.0 - ((r - r1).powi(2) + (r1 * da).powi(2)) / cfg.pick(0.05, 0.09)).clamp(0.0, 1.0).sqrt();
        }
        let rel = rel + 0.62 * (1.0 - (r / 0.72).powi(2)).clamp(0.0, 1.0).sqrt();
        let d = smax(z.abs() - t - (if z > 0.0 { rel } else { 0.0 }), r - r0, 0.12);
        let y2 = y - 0.35 + 0.16 * (4.5 * x).sin();
        let cut = y2.abs() - 0.3 * (x - 0.35).clamp(0.0, 3.0); // the cut, opening to the rim
        smax(d, -cut, 0.05) * 0.75
    };
    f.add(Func(fn_, c - V3::splat(3.2), c + V3::splat(3.2)), 0.05);
}

/// Snapped claymore driven into the turf at g, hilt up: sloping quillons with quatrefoils, grip, wheel pommel.
fn claymore(cfg: &Cfg, f: &mut Field, g: V3, d: V3, up: V3) {
    let (g, d) = (g, d.unit());
    let side = d.cross(up).unit();
    let fl = side.cross(d);
    let bb = M3([side, fl, d]);
    let ll = 4.6;
    let blade = move |p: V3| {
        let V3([x, y, z]) = bb.inv(p - g);
        let (w, t) = (cfg.pick(0.68, 0.85), cfg.pick(0.5, 0.72));
        let s = x.abs() * t / w + y.abs() - t;
        let s = s.max(x.abs() - w * 0.86) + 0.13 * (-(x / 0.16).powi(2)).exp();
        smax(s * 0.85, (z - ll / 2.0 + 0.6).abs() - ll / 2.0 - 0.6, 0.03)
    };
    let e = ll + 1.0;
    f.add(Func(blade, g - v(e, e, 1.5), g + V3::splat(e)), 0.03);
    let q = g + d * ll;
    let r = cfg.pick(0.36, 0.52);
    for s in [-1.0, 1.0] {
        let t = q + side * s * 1.95 - d * 0.75;
        f.add(limb(&[q, q + side * s * 1.0 - d * 0.3, t], &[r * 1.25, r * 1.1, r], 4), 0.05);
        for a in 0..3 {
            let b = (-90.0 + 90.0 * a as f64).to_radians();
            f.add(Sphere(t + (side * s * b.cos() + d * b.sin()) * 0.36, cfg.pick(0.34, 0.45)), 0.04);
        }
    }
    f.add(limb(&[q, q + d * 1.0, q + d * 2.1], &[r * 1.25, r * 1.4, r * 1.15], 4), 0.05);
    for i in 0..cfg.choose(5, 3) {
        f.add(ring(q + d * (0.45 + i as f64 * cfg.pick(0.33, 0.55)), d + side * 0.25, r * 1.27, 0.14), 0.04);
    }
    f.add(Ellipsoid(q + d * 2.55, v(0.72, cfg.pick(0.42, 0.55), 0.72), bb), 0.05);
    f.add(Ellipsoid(q + d * 2.55, v(0.3, cfg.pick(0.58, 0.7), 0.3), bb), 0.03);
}

fn leg(cfg: &Cfg, f: &mut Field, _rng: &mut Rng) {
    let (hip, kn, an) = (v(0.0, 0.7, 9.6), v(0.35, -2.0, 6.7), v(0.1, 1.0, 4.1));
    f.add(limb(&[hip, hip * 0.5 + kn * 0.5 + v(0.0, -0.3, 0.3), kn], &[2.1, 1.75, 1.3], 8), 0.3);
    let hair = hair(cfg.pick(26.0, 14.0), cfg.pick(0.13, 0.06), 1.5, 0.0);
    f.add(
        Skin::new(
            &[kn + v(0.0, 0.1, 0.3), kn * 0.65 + an * 0.35 + v(0.0, 0.35, 0.0), kn * 0.3 + an * 0.7 + v(0.0, 0.25, 0.0), an],
            &[1.3, 1.42, 1.08, 0.88],
            &[1.25, 1.45, 1.08, 0.95],
            v(0.0, -1.0, 0.0),
            hair,
            0.2,
        ),
        0.25,
    );
    f.add(Ellipsoid(kn + v(0.0, -0.35, 0.1), v(1.05, 0.75, 1.0), rot(30.0, 0.0, 0.0)), 0.2); // kneecap
    f.add(limb(&[kn + v(0.0, -0.6, -0.75), kn + v(0.0, 0.05, -1.7)], &[0.5, 0.42], 3), 0.2); // shin tendon
    for s in [-1.0, 1.0] {
        // calf bellies, hamstrings, ankle bones
        f.add(Ellipsoid(kn * 0.62 + an * 0.38 + v(s * 0.62, 0.75, 0.1), v(0.72, 0.72, 1.35), rot(-50.0, 0.0, 0.0)), 0.22);
        f.add(Sphere(an + v(s * 0.8, 0.0, -0.05), 0.42), 0.18);
    }
    f.add(
        limb(&[kn * 0.35 + an * 0.65 + v(0.0, 1.1, 0.35), an + v(0.0, 0.85, 0.1), an + v(0.0, 1.0, -0.8)], &[0.5, 0.38, 0.55], 5),
        0.15,
    );
    // foot: heel, high arch, broad ball, five gripping toes with nails
    let z0 = 2.75;
    f.add(Ellipsoid(v(0.1, 1.45, z0 + 0.45), v(0.95, 1.0, 0.8), M3::ID), 0.3);
    f.add(limb(&[an + v(0.0, -0.1, -0.2), v(0.12, -0.6, z0 + 1.0), v(0.2, -2.0, z0 + 0.62)], &[0.95, 0.95, 0.72], 6), 0.4);
    f.add(Ellipsoid(v(0.2, -2.0, z0 + 0.4), v(1.65, 1.1, 0.62), M3::ID), 0.4);
    f.add(Ellipsoid(v(0.15, -0.2, z0 + 0.25), v(0.95, 1.7, 0.5), M3::ID), 0.3);
    let toes: [[f64; 4]; 5] = [
        [-1.5, 28.0, 1.25, 0.56],
        [-0.62, 13.0, 1.35, 0.48],
        [0.2, 0.0, 1.3, 0.46],
        [0.98, -14.0, 1.15, 0.44],
        [1.62, -30.0, 0.95, 0.42],
    ];
    for [x, a, ll, r] in toes.iter().copied() {
        let a = a.to_radians();
        let r = r.max(cfg.pick(0.0, 0.56));
        let d = v(-a.sin(), -a.cos(), 0.0);
        let p = v(0.2 + x * 0.88, -2.65 + 0.12 * x.abs().powi(2) * 0.6, z0 + 0.5);
        let (k1, k2) = (p + d * ll * 0.55 + v(0.0, 0.0, 0.28), p + d * ll + v(0.0, 0.0, -0.16));
        f.add(limb(&[p - d * 0.4, k1, k2], &[r, r * 1.05, r * 0.95], 5), 0.12);
        f.add(Sphere(k1 + v(0.0, 0.0, 0.12), r * 0.85), 0.12);
        let nl = k2 + d * 0.3 + v(0.0, 0.0, 0.18);
        f.add(
            limb(&[nl - d * 0.2, nl + d * 0.3, nl + d * 0.62 - v(0.0, 0.0, 0.35)], &[r * 0.66, r * 0.72, cfg.pick(0.3, 0.54)], 4),
            cfg.pick(0.03, 0.15),
        );
        // tendons
        f.add(limb(&[v(0.15 + 0.35 * x, -0.7, z0 + 1.42 - 0.1 * x.abs()), p + v(0.0, 0.35, 0.42)], &[0.2, 0.22], 3), 0.15);
    }
    // veins on the shin and the instep
    for pp in [
        vec![v(0.95, -1.3, 6.6), v(1.25, -0.5, 6.0), v(1.02, 0.1, 5.3), v(0.95, 0.3, 4.6), v(0.75, -0.5, 4.2)],
        vec![v(-0.8, -1.8, 6.9), v(-1.2, -0.9, 6.2), v(-1.0, -0.2, 5.5), v(-0.95, 0.4, 4.9)],
    ] {
        f.add(limb(&pp, &[0.16, 0.2, 0.17, 0.15], 6), 0.1);
    }
}

fn trunk(cfg: &Cfg, f: &mut Field) {
    let relief = cfg.pick(0.05, 0.03);
    f.add(
        Skin::new(
            &BODY,
            &[2.6, 3.05, 3.1, 3.1, 2.2, 1.5],
            &[2.3, 2.65, 2.6, 2.5, 2.0, 1.5],
            v(0.0, -1.0, 0.0),
            Box::new(move |a: f64, s: f64| relief * (3.1 * s + 1.4 * (4.0 * a).sin()).sin() * (2.0 - s / 3.0).clamp(0.0, 1.0)),
            0.1,
        ),
        0.3,
    );
    f.add(Ellipsoid(v(0.0, -1.1, 10.7), v(2.3, 1.6, 1.6), M3::ID), 0.5); // belly
    f.sub(Ellipsoid(v(0.0, -2.85, 10.45), v(0.26, 0.5, 0.2), M3::ID), 0.12); // navel
    for (z, w) in [(11.55_f64, 1.5), (9.85, 1.7)] {
        // belly creases
        let pp = vec![
            v(-w, -1.7, z + 0.15),
            v(-w * 0.5, -2.5, z - 0.1),
            v(0.0, -2.75, z - 0.18),
            v(w * 0.5, -2.5, z - 0.1),
            v(w, -1.7, z + 0.15),
        ];
        f.sub(limb(&pp, &[0.1, 0.2, 0.22, 0.2, 0.1], 5), 0.15);
    }
    for s in [-1.0, 1.0] {
        // ribs running back from the breast
        for i in 0..3 {
            let z = 14.3 - 0.85 * i as f64;
            f.add(
                limb(&[v(s * 1.3, -2.1, z), v(s * 2.2, -1.5, z - 0.15), v(s * 2.95, -0.4, z + 0.1)], &[0.3, 0.3, 0.22], 5),
                0.2,
            );
        }
    }
}

/// Deerskin girdle: hanging folds with the hair on, a torn hem that is higher in front over the knee.
fn girdle(cfg: &Cfg, f: &mut Field, _rng: &mut Rng, seed: u64) {
    let (nz, _) = (Noise2::new(1.3, seed + 20), Noise3::new(0.45, seed + 21));
    let fn_ = move |p: V3| {
        let (_x, y) = (p[0], p[1] - 0.6);
        let a = p[0].atan2(-y); // 0 in front
        let r = p[0].hypot(y);
        let z = ((9.9 - p[2]) / 3.6).clamp(0.0, 1.2);
        let fold = ((4.5 * a + 0.5 * (2.0 * a).sin() + 0.4).sin().powi(2) + 0.06).sqrt();
        let rr = 2.85 + 0.75 * z + 0.95 * z * (-(a / 0.75).powi(2)).exp() - 0.55 * z * fold + 0.15 * nz.at(4.0 * a, p[2]);
        let fur = cfg.pick(0.09, 0.07)
            * (cfg.pick(34.0, 18.0) * a + 2.0 * (1.9 * p[2] + 3.0 * a).sin()).sin()
            * (1.5 * z).clamp(0.2, 1.0);
        let hem = 7.35
            + 0.55 * (-(a / 0.5).powi(2)).exp()
            + cfg.pick(0.42, 0.25) * (7.0 * a + 1.0).sin()
            + cfg.pick(0.28, 0.0) * (13.0 * a).sin();
        smax(smax(r - rr - fur, hem - p[2], 0.2), p[2] - 10.1, 0.3) * 0.65
    };
    f.add(Func(fn_, v(-4.6, -4.6, 5.8), v(4.6, 5.2, 10.2)), 0.1);
    let th = linspace(0.0, 2.0 * PI, 49).collect::<Vec<_>>();
    for ph in [0.0, PI] {
        // twisted thong
        let pp = th
            .iter()
            .copied()
            .map(|t| {
                v(
                    (3.02 + 0.2 * (9.0 * t + ph).cos()) * t.sin(),
                    0.45 - (3.05 + 0.2 * (9.0 * t + ph).cos()) * t.cos(),
                    9.75 + 0.22 * (9.0 * t + ph).sin(),
                )
            })
            .collect::<Vec<_>>();
        f.add(limb(&pp, &vec![cfg.pick(0.3, 0.4); 2], 3), 0.03);
    }
    for (x, s, dz) in [(-1.75, -1.0, 0.0), (-2.6, -1.0, 0.7), (2.35, 1.0, 0.3)] {
        // deer shanks hanging from it
        let y = 0.45 - (3.35_f64.powi(2) - x * x).max(0.1).sqrt() - 0.25;
        let r = cfg.pick(0.36, 0.52);
        let p = vec![v(x, y, 9.8), v(x + 0.1 * s, y - 0.3, 8.6 + dz), v(x + 0.15 * s, y - 0.1, 7.5 + dz)];
        f.add(limb(&p, &[r * 1.35, r, r * 1.05], 5), cfg.pick(0.08, 0.3));
        f.add(Sphere(p[1], r * 1.25), 0.12);
        for t in [-1.0, 1.0] {
            // cloven hoof
            f.add(limb(&[p[2] + v(t * 0.17, 0.0, 0.0), p[2] + v(t * 0.24, -0.25, -0.75)], &[r * 0.95, r * 0.72], 3), 0.03);
        }
    }
}

/// Cloak solid behind the trunk, then rows of overlapping feathers laid on it from the hem up.
fn mantle(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let pp =
        vec![v(0.0, 1.75, 8.3), v(0.0, 1.6, 9.4), v(0.0, 1.35, 11.0), v(0.0, 1.15, 13.0), v(0.0, 0.85, 14.8), v(0.0, 0.25, 15.9)];
    f.add(
        Skin::new(
            &pp,
            &[3.45, 3.55, 3.75, 3.85, 3.4, 2.1],
            &[2.35, 2.45, 2.7, 2.75, 2.4, 1.6],
            v(0.0, -1.0, 0.0),
            Box::new(|_, _| 0.0),
            0.3,
        ),
        0.12,
    );
    let mut todo = Vec::new();
    let rows = cfg.choose(8, 6);
    for (i, z) in linspace(9.5, 16.0, rows).enumerate() {
        let q = i as f64 / (rows as f64 - 1.0);
        let cy = interp(
            z,
            &pp.iter().copied().map(|p| p[2]).collect::<Vec<_>>(),
            &pp.iter().copied().map(|p| p[1]).collect::<Vec<_>>(),
        );
        let am = (108.0 + 34.0 * q).to_radians();
        let n = (cfg.pick(11.0, 7.0) - cfg.pick(2.0, 0.0) * q.powi(3)).round_ties_even() as usize;
        for j in 0..n + i % 2 {
            let a = am * (2.0 * (j as f64 + 0.5) / (n as f64 + (i % 2) as f64) - 1.0) + rng.uniform(-0.04, 0.04);
            let o = v(a.sin(), a.cos(), 0.0);
            let Some(s) = f.surface_point(v(0.0, cy, z), o + v(0.0, 0.0, 0.12 * q), 7.0) else { continue };
            let ll = (3.3 - 0.7 * q) * rng.uniform(0.85, 1.2);
            let ww = (1.12 - 0.12 * q) * rng.uniform(0.92, 1.08) * cfg.pick(1.0, 1.35);
            let tilt = 0.08 + 0.5 * (q - 0.55).max(0.0);
            let tw = rng.uniform(-0.24, 0.24);
            let d = (v(0.0, 0.0, -1.0) + o * tilt + v(a.cos(), -a.sin(), 0.0) * tw).unit();
            todo.push((
                s - o * 0.12 + v(0.0, 0.0, 0.3),
                d,
                o + v(a.cos(), -a.sin(), 0.0) * rng.uniform(-0.25, 0.25),
                ll,
                ww,
                0.12 + (if i == 0 { 0.05 } else { 0.0 }),
            ));
        }
    }
    let m = cfg.choose(13, 8); // the ruff, spread over the shoulders round the neck
    for j in 0..m {
        let a = 150.0_f64.to_radians() * (2.0 * (j as f64 + 0.5) / m as f64 - 1.0);
        let o = v(a.sin(), a.cos(), 0.0);
        if let Some(s) = f.surface_point(v(0.0, 0.1, 16.9), o, 6.0) {
            let d = (o * 0.9 + v(0.0, 0.0, -0.3 - 0.35 * (j % 2) as f64)).unit();
            todo.push((s - d * 0.7, d, v(0.0, 0.0, 1.0) + o * 0.3, 2.9 * rng.uniform(0.9, 1.1), cfg.pick(1.05, 1.35), 0.1));
        }
    }
    for (s, d, o, ll, ww, c) in todo.iter().copied() {
        f.add(feather(cfg, s, d, o, ll, ww, cfg.pick(0.39, 0.67), c, 0.93), cfg.pick(0.03, 0.08));
    }
}

fn arm(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let (sh, el) = (v(0.15, -2.1, 13.0), v(3.9, -5.7, 12.3));
    // muscles of the breast gather into the root of the arm
    f.add(Ellipsoid(sh + v(0.1, -0.1, 0.0), v(1.75, 1.15, 1.6), M3::ID), 0.45);
    for a in [150.0_f64, 115.0, 200.0, 240.0, 300.0, 40.0] {
        let o = v(a.to_radians().cos(), 0.0, a.to_radians().sin());
        f.add(
            limb(
                &[sh + o * 2.35 + v(0.0, 0.75, 0.0), sh + o * 1.2 + v(0.0, -0.35, 0.0), sh + v(0.5, -0.9, 0.0)],
                &[0.35, 0.52, 0.55],
                5,
            ),
            0.16,
        );
    }
    f.add(limb(&[sh, sh * 0.5 + el * 0.5 + v(0.0, 0.0, -0.05), el], &[1.45, 1.12, 0.95], 8), 0.3);
    let m = sh * 0.45 + el * 0.55;
    let (_, _, w) = frame(el - sh, UP);
    let up = (v(0.0, 0.0, 1.0) - w * w[2]).unit();
    let bb = M3([up.cross(w), up, w]);
    f.add(Ellipsoid(m + up * 0.55, v(0.85, 0.8, 1.55), bb), 0.15); // biceps
    f.add(Ellipsoid(m - up * 0.5, v(0.8, 0.7, 1.5), bb), 0.15); // triceps
    f.add(Ellipsoid(el - v(0.0, 0.25, 0.4), v(0.62, 0.65, 0.6), M3::ID), 0.2); // elbow
    let fa = HAND - el;
    f.add(
        Skin::new(
            &[el, el + fa * 0.3 + v(0.15, -0.2, 0.0), el + fa * 0.65, HAND - fa.unit() * 0.5],
            &[0.95, 1.2, 0.85, 0.68],
            &[0.9, 1.05, 0.75, 0.62],
            v(0.0, -1.0, 0.0),
            hair(cfg.pick(22.0, 12.0), cfg.pick(0.13, 0.1), 1.6, 0.7),
            0.2,
        ),
        0.2,
    );
    for _ in 0..cfg.choose(9, 5) {
        // shaggy locks off the forearm
        let t = rng.uniform(0.02, 0.6);
        let a = rng.uniform((-60.0_f64).to_radians(), 120.0_f64.to_radians());
        let o = v(a.cos() * 0.9, a.sin() * 0.9, 0.0);
        let p = el + fa * t + o * 0.85;
        f.add(
            limb(&[p, p + o * 0.4 - v(0.0, 0.0, 0.35), p + o * 0.5 - v(0.0, 0.0, 1.0)], &[0.42, 0.4, cfg.pick(0.3, 0.5)], 4),
            0.1,
        );
    }
    // vein
    f.add(
        limb(
            &[
                sh + v(1.1, -1.7, 0.95),
                m + up * 1.25,
                el + v(-0.35, -0.5, 0.75),
                el + fa * 0.25 + v(-0.3, -1.1, 0.0),
                el + fa * 0.55 + v(0.1, -0.85, 0.0),
                HAND - fa * 0.18 + v(0.0, -0.6, 0.0),
            ],
            &[0.16, 0.2, 0.19, 0.17, 0.16],
            7,
        ),
        0.08,
    );
    // fist: the palm behind the haft (toward the body), four fingers over the front, thumb across them
    let (h, d) = (HAND, *HD);
    let ot = (v(0.45, -0.85, 0.1) - d * v(0.45, -0.85, 0.1).dot(d)).unit(); // knuckle side
    let sd = d.cross(ot);
    f.add(Ellipsoid(h - sd * 0.75 + ot * 0.1, v(0.72, 1.0, 1.3), M3([sd, ot, d])), 0.2);
    f.add(limb(&[HAND - fa.unit() * 1.1, h - sd * 0.75], &[0.7, 0.8], 3), 0.25);
    let fr = cfg.pick(0.37, 0.48);
    for i in 0..4 {
        let c = h + d * (1.02 - 0.68 * i as f64);
        let pp = vec![
            c - sd * 0.85 + ot * 0.35,
            c - sd * 0.7 + ot * 1.0,
            c + sd * 0.45 + ot * 0.9,
            c + sd * 0.88 + ot * 0.2,
            c + sd * 0.6 - ot * 0.4,
        ];
        f.add(limb(&pp, &[fr * 1.08, fr * 1.12, fr, fr, fr * 0.92], 5), 0.05);
        f.add(Sphere(pp[1], fr * 1.18), 0.06);
    }
    f.add(
        limb(
            &[h - sd * 0.8 - ot * 0.3 + d * 0.5, h - ot * 0.95 + d * 0.95, h + sd * 0.75 - ot * 0.65 + d * 0.85],
            &[0.5, 0.44, 0.4],
            5,
        ),
        0.08,
    );
}

/// Iron apple: dimpled at the stem, with studs round it.
fn apple(cfg: &Cfg, f: &mut Field, c: V3, stem: V3, _rng: &mut Rng) {
    let (u, vv, w) = frame(stem, UP);
    let r = cfg.pick(1.12, 1.4);
    let fn_ = move |p: V3| {
        let o = vec![p[0] - c[0], p[1] - c[1], p[2] - c[2]];
        let [x, y, z] = [u, vv, w].map(|q| (0..3).map(|k| o[k] * q[k]).sum::<f64>());
        let (h, a) = (x.hypot(y), y.atan2(x));
        let rr = r * (1.0 + 0.05 * (5.0 * a).cos() * (-z).clamp(0.0, 1.0));
        ((h * h + (z * 1.06).powi(2)).sqrt() - rr + 0.32 * (-(h / 0.42).powi(2)).exp()) * 0.8
    };
    f.add(Func(fn_, c - V3::splat(r) - V3::splat(0.25), c + V3::splat(r) + V3::splat(0.25)), 0.02);
    let n = cfg.choose(6, 5);
    for (ring, z) in [(0.0, 0.3), (1.0, -0.55)] {
        for j in 0..n - ring as usize {
            let a = 2.0 * PI * (j as f64 + 0.5 * ring) / (n as f64 - ring) + 0.3;
            let o = (u * a.cos() + vv * a.sin() + w * z).unit();
            f.add(Cone(c + o * (r - 0.25), c + o * (r + cfg.pick(0.42, 0.28)), cfg.pick(0.45, 0.6), cfg.pick(0.3, 0.54)), 0.03);
        }
    }
}

fn flail(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let (a, b) = (HAND - *HD * 2.0, HAND + *HD * 5.2);
    let r = cfg.pick(0.5, 0.58);
    f.add(limb(&[a, HAND, b], &[r, r, r * 1.15], 4), 0.04);
    f.add(Sphere(a, r * 1.4), 0.05);
    for t in [0.35, 3.0, 3.5, 4.4] {
        // iron bands (the first at the butt)
        let p = if t < 1.0 { a + *HD * 0.45 } else { HAND + *HD * t };
        f.add(ring(p, *HD, r * 1.05, cfg.pick(0.2, 0.25)), 0.03);
    }
    f.add(limb(&[b - *HD * 0.3, b + *HD * 0.35], &[r * 1.65, r * 1.65], 3), 0.05); // the head cap that the chains hang from
    let tt = b + *HD * 0.4;
    let (hw, wire) = (cfg.pick(0.52, 0.6), cfg.pick(0.32, 0.54));
    let hl = cfg.pick(0.86, 0.95);
    let ends = vec![
        [v(9.3, 0.6, 20.2), v(8.7, -1.7, 22.7)],
        [v(7.9, 5.2, 18.6), v(8.0, 1.6, 22.2)],
        [v(4.0, 6.8, 20.2), v(5.6, 2.2, 23.2)],
        [v(0.2, 3.6, 22.6), v(3.6, 0.2, 24.0)],
    ];
    for [e, mid] in [&ends[..cfg.choose(4, 2)], &ends[cfg.choose(4, 3)..]].concat() {
        // one chain fewer in FDM
        let cc = spline(&[tt, mid, e], 40);
        let s = arclen(&cc);
        let at = |q: f64| V3(std::array::from_fn(|k| interp(q, &s, &cc.iter().map(|c| c[k]).collect::<Vec<_>>())));
        let end = s[s.len() - 1] - cfg.pick(1.1, 1.35);
        let n = ((end / (2.0 * (hl - wire * 0.85))).round_ties_even() as usize).max(3);
        for j in 0..n {
            let q = 0.25 + (end - 0.05) * (j as f64 + 0.35) / n as f64;
            let p = at(q);
            let p2 = at(q + 0.2);
            let (u, vv, w) = frame(p2 - p, UP);
            f.add(link(p, w, if j % 2 == 1 { u + vv } else { u - vv }, end / n as f64 * 0.5 + wire * 0.75, hw, wire), 0.02);
        }
        apple(cfg, f, e, cc[cc.len() - 12] - cc[cc.len() - 1], rng);
        f.add(limb(&[e, e + (cc[cc.len() - 12] - cc[cc.len() - 1]).unit() * 1.15], &vec![cfg.pick(0.42, 0.55); 2], 3), 0.05);
    }
}

fn head(cfg: &Cfg, f: &mut Field, ll: &Local, rng: &mut Rng) {
    let s0 = ll.s;
    let lm = |pp: &[V3], r: &[f64], n: usize| {
        limb(&pp.iter().map(|q| ll.p(*q)).collect::<Vec<_>>(), &r.iter().map(|q| q * s0).collect::<Vec<_>>(), n)
    };
    f.add(ll.ell(v(0.0, 0.25, 0.4), v(1.72, 1.95, 1.75), M3::ID), 0.5);
    f.add(ll.ell(v(0.0, -0.75, -1.1), v(1.55, 1.35, 1.0), M3::ID), 0.45); // jaw
    f.add(ll.ell(v(0.0, -1.75, -1.72), v(0.75, 0.55, 0.5), M3::ID), 0.3); // chin
    for s in [-1.0, 1.0] {
        f.add(ll.ell(v(s * 1.25, -0.95, -0.6), v(0.5, 0.55, 0.36), M3::ID), 0.45); // cheekbones
    }
    // the eye: socket, ball, iris, pupil, heavy lids
    let lip = cfg.pick(0.0, 0.12); // extra radius of lids and lips
    let e = v(0.0, -1.2, 0.42);
    f.sub(ll.ell(e + v(0.0, -0.45, 0.0), v(1.3, 0.75, 1.0), M3::ID), 0.2);
    f.add(ll.ell(e, v(1.05, 1.02, 1.0), M3::ID), 0.02);
    f.add(ring(ll.p(e + v(0.0, -0.86, -0.05)), ll.r * v(0.0, 1.0, 0.05), 0.47 * s0, 0.13 * s0), 0.03);
    f.sub(ll.ell(e + v(0.0, -1.08, -0.05), V3::splat(cfg.pick(0.26, 0.3)), M3::ID), 0.02);
    f.add(
        lm(
            &[v(-1.32, -1.2, 0.4), v(-0.75, -1.85, 1.06), v(0.0, -2.1, 1.12), v(0.75, -1.85, 1.06), v(1.32, -1.2, 0.4)],
            &[0.2 + lip, 0.28 + lip, 0.3 + lip, 0.28 + lip, 0.2 + lip],
            6,
        ),
        0.04,
    );
    f.add(
        lm(
            &[v(-1.32, -1.2, 0.38), v(-0.7, -1.85, -0.22), v(0.0, -2.05, -0.38), v(0.7, -1.85, -0.22), v(1.32, -1.2, 0.38)],
            &[0.2, 0.22, 0.24, 0.22, 0.2],
            6,
        ),
        0.05,
    );
    // bag under it
    f.sub(lm(&[v(-1.0, -1.5, -0.3), v(-0.55, -1.95, -0.66), v(0.0, -2.2, -0.72)], &[0.06, 0.12, 0.06], 6), 0.08);
    f.sub(lm(&[v(1.0, -1.5, -0.3), v(0.55, -1.95, -0.66), v(0.0, -2.2, -0.72)], &[0.06, 0.12, 0.06], 6), 0.08);
    // one brow right across, knotted down in the middle, of bristling locks
    f.add(
        lm(
            &[v(-1.7, -0.75, 1.0), v(-1.05, -1.45, 1.7), v(0.0, -1.85, 1.42), v(1.05, -1.45, 1.7), v(1.7, -0.75, 1.0)],
            &[0.3, 0.4, 0.44, 0.4, 0.3],
            6,
        ),
        0.12,
    );
    for j in 0..cfg.choose(9, 5) {
        let t = 2.0 * j as f64 / (cfg.pick(9.0, 5.0) - 1.0) - 1.0;
        let p = v(1.4 * t, -1.95 + 0.85 * t * t, 1.6 + 0.3 * t.abs() - 0.42 * t.powi(4));
        let d = v(0.95 * t.signum() * t.abs().powf(0.4), -0.12 + 0.3 * t.abs(), 0.16 + 0.22 * (j % 2) as f64);
        f.add(
            lm(
                &[p, p + d * 0.45, p + d * 0.85 + v(0.0, 0.0, 0.18)],
                &[cfg.pick(0.3, 0.42), cfg.pick(0.28, 0.42), cfg.pick(0.25, 0.42)],
                4,
            ),
            0.05,
        );
    }
    for i in 0..2 {
        // furrows of the forehead
        let z = 2.2 + 0.3 * i as f64;
        f.sub(
            lm(
                &[
                    v(-1.0, -1.25 + 0.3 * i as f64, z + 0.05),
                    v(0.0, -1.68 + 0.33 * i as f64, z - 0.12),
                    v(1.0, -1.25 + 0.3 * i as f64, z + 0.05),
                ],
                &[0.06, 0.13, 0.06],
                6,
            ),
            0.08,
        );
    }
    // broken nose
    f.add(lm(&[v(0.0, -2.05, -0.22), v(0.16, -2.55, -0.5), v(-0.04, -2.75, -0.82)], &[0.34, 0.42, 0.46], 6), 0.12);
    for s in [-1.0, 1.0] {
        f.add(ll.ell(v(s * 0.46 - 0.02, -2.4, -0.86), v(0.36, 0.42, 0.3), M3::ID), 0.08);
        f.sub(
            ll.ell(v(s * 0.3 - 0.02, -2.72, -1.06), v(cfg.pick(0.16, 0.12), cfg.pick(0.24, 0.14), cfg.pick(0.17, 0.12)), M3::ID),
            0.04,
        );
        // sneer folds
        f.sub(lm(&[v(s * 0.72, -2.15, -0.72), v(s * 1.12, -1.95, -1.1), v(s * 1.42, -1.35, -1.62)], &[0.06, 0.15, 0.06], 6), 0.1);
    }
    // snarl: a wide crooked mouth, gums, separate teeth, tusks up from the lower jaw
    f.sub(ll.ell(v(0.0, -1.95, -1.52), v(1.15, 0.85, 0.56), rot(0.0, 4.0, 0.0)), 0.08);
    f.add(
        lm(
            &[v(-1.25, -1.45, -1.5), v(-0.7, -2.05, -0.98), v(0.0, -2.24, -1.02), v(0.7, -2.05, -1.06), v(1.25, -1.45, -1.6)],
            &[0.18 + lip, 0.2 + lip, 0.2 + lip, 0.2 + lip, 0.18 + lip],
            6,
        ),
        0.05,
    );
    f.add(
        lm(
            &[v(-1.25, -1.45, -1.5), v(-0.65, -2.0, -2.06), v(0.0, -2.15, -2.12), v(0.65, -2.0, -2.08), v(1.25, -1.45, -1.6)],
            &[0.18 + lip, 0.22 + lip, 0.24 + lip, 0.22 + lip, 0.18 + lip],
            6,
        ),
        0.05,
    );
    if cfg.fdm {
        // one row of teeth as a solid band with grooves: single teeth would be under 1 mm
        f.add(lm(&[v(-0.8, -1.7, -1.35), v(0.0, -2.0, -1.38), v(0.8, -1.7, -1.35)], &[0.42, 0.44, 0.42], 6), 0.05);
        for x in [-0.42, 0.0, 0.42] {
            f.sub(lm(&[v(x, -2.55, -0.9), v(x, -2.55, -1.9)], &[0.17, 0.17], 2), 0.05);
        }
    }
    let n = cfg.choose(5, 0);
    for j in 0..n {
        let t = 2.0 * (j as f64 + 0.5) / n as f64 - 1.0;
        let (x, y) = (0.86 * t, -2.1 + 0.52 * t * t);
        let r = 0.23 * rng.uniform(0.97, 1.12);
        f.add(lm(&[v(x, y, -1.0), v(x, y, -1.36 - rng.uniform(0.0, 0.14))], &[r, r * 0.85], 2), 0.02);
        if ![0, n - 1].contains(&j) {
            f.add(lm(&[v(x * 0.9, y + 0.05, -2.08), v(x * 0.9, y + 0.03, -1.78)], &[r, r * 0.8], 2), 0.02);
        }
    }
    for (s, h) in [(-1.0, 0.78), (1.0, 0.62)] {
        f.add(
            lm(
                &[v(s * 0.74, -1.98, -2.0), v(s * 0.86, -2.22, -1.4), v(s * 0.84, -2.22, -1.85 + h * 1.35)],
                &[0.3, 0.27, cfg.pick(0.25, 0.42)],
                5,
            ),
            0.03,
        );
    }
    for s in [-1.0, 1.0] {
        // tattered pointed ears
        let (up, o) = (ll.r * v(0.0, 0.35, 1.0), ll.r * v(s * 1.0, 0.5, 0.35));
        let c0 = ll.p(v(s * 1.5, 0.15, -0.05));
        f.add(limb(&[c0, c0 + o * 0.9 * s0, c0 + (o * 2.0 + up * 0.35) * s0], &[0.62, 0.68, cfg.pick(0.36, 0.56)], 6), 0.12);
        f.sub(
            limb(
                &[c0 + (o * 0.35 + ll.r * v(0.0, -0.62, 0.0)) * s0, c0 + (o * 1.35 + up * 0.15 + ll.r * v(0.0, -0.6, 0.0)) * s0],
                &[cfg.pick(0.32, 0.22), cfg.pick(0.16, 0.08)],
                5,
            ),
            0.1,
        );
    }
    // wisps under the jaw
    for j in 0..cfg.choose(7, 5) {
        let t = 2.0 * j as f64 / (cfg.pick(7.0, 5.0) - 1.0) - 1.0;
        let p = v(1.15 * t, -1.85 + 0.9 * t * t, -1.95 + 0.25 * t * t);
        f.add(
            lm(
                &[p, p + v(0.12 * t, -0.2, -0.6), p + v(0.25 * t, -0.05, -1.15 - 0.4 * (1.0 - t.abs()))],
                &[cfg.pick(0.32, 0.45), cfg.pick(0.3, 0.45), cfg.pick(0.26, 0.43)],
                5,
            ),
            cfg.pick(0.08, 0.12),
        );
    }
    // the nape: rolls of skin and lank wisps down to the ruff
    for z in [0.55, -0.1] {
        f.sub(
            lm(
                &[v(-1.5, 1.2, z + 0.15), v(-0.7, 1.95, z), v(0.0, 2.15, z - 0.05), v(0.7, 1.95, z), v(1.5, 1.2, z + 0.15)],
                &[0.08, 0.17, 0.19, 0.17, 0.08],
                6,
            ),
            0.12,
        );
    }
    let m = cfg.choose(8, 5);
    for j in 0..m {
        let t = 2.0 * j as f64 / (m as f64 - 1.0) - 1.0;
        let a = 1.35 * t;
        let o = v(a.sin(), a.cos(), 0.0);
        let w = 0.25 * (3.1 * j as f64).sin();
        let c = v(0.0, 0.3, 0.0);
        f.add(
            lm(
                &[
                    c + o * 1.35 + v(0.0, 0.0, 1.45),
                    c + o * (2.1 + 0.12 * (j % 2) as f64) + v(0.0, 0.0, 0.6),
                    c + o * 2.4 + v(w, 0.0, -0.4),
                    c + o * 2.75 + v(w * 0.4, 0.0, -1.2 + 0.3 * (j % 2) as f64),
                ],
                &[0.36, 0.38, cfg.pick(0.34, 0.44), cfg.pick(0.26, 0.43)],
                6,
            ),
            0.08,
        );
    }
    // the tuft: a crest of hard quills from the brow to the nape
    f.add(ll.ell(v(0.0, 0.35, 1.85), v(0.75, 1.25, 0.45), M3::ID), 0.2);
    let nn = cfg.choose(6, 4);
    for i in 0..nn {
        let q = i as f64 / (nn as f64 - 1.0);
        for &s in if i % 2 == 1 { &[-1.0, 1.0][..] } else { &[0.0] } {
            let r = v(s * 0.42, -0.65 + 2.1 * q, 1.95 - 0.35 * (2.0 * q - 0.8).powi(2));
            let d = v(s * 0.3, -0.42 + 1.1 * q, 1.0).unit();
            let ln = (2.7 + 0.8 * (PI * (q + 0.25).min(1.0)).sin()) * (if s == 0.0 { 1.0 } else { 0.84 });
            f.add(
                feather(
                    cfg,
                    ll.p(r - d * 0.2),
                    ll.r * d,
                    ll.r * v(s * 1.0 + 0.35, -0.6, 0.2),
                    ln * s0,
                    cfg.pick(0.66, 0.85) * s0,
                    cfg.pick(0.42, 0.6),
                    0.0,
                    0.985,
                ),
                0.05,
            );
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 4407;
    let (_, hh, r_top) = base_dims(25.0);
    let mut f = Field::new(v(-r_top, -r_top, -0.7), v(r_top, r_top, 25.8), cfg.vox(0.085));
    let mut rng = Rng::new(seed);
    f.add(ground(cfg, seed), 0.0);
    f.add(crag(cfg, ROCK, 4.6, 2.75, seed + 3, 10, 0.5), 0.15);
    f.add(crag(cfg, [-6.6, 3.6], 2.2, 1.9, seed + 6, 7, 0.0), cfg.pick(0.15, 0.6));
    f.add(crag(cfg, [2.4, 6.6], 1.8, 1.3, seed + 9, 7, 0.0), 0.1);
    f.add(Ellipsoid(v(-5.7, -5.7, 0.6), v(2.0, 1.9, 1.0), M3::ID), 0.3); // turf under the targe
    targe(cfg, &mut f, v(-5.6, -6.0, 1.75), v(-0.25, -0.62, 0.8));
    claymore(cfg, &mut f, v(6.3, 5.4, 0.3), v(0.1, 0.05, 1.0), v(0.6, -1.0, 0.0));
    for (c, n, h) in
        [([6.6, -5.4], 7, 2.3), ([-8.4, -0.4], 6, 1.9), ([-3.4, 8.2], 7, 2.3), ([8.7, 0.6], 6, 1.8), ([1.6, -8.4], 5, 1.5)]
    {
        heather(cfg, &mut f, &c, n, h, &mut rng);
    }
    leg(cfg, &mut f, &mut rng);
    trunk(cfg, &mut f);
    girdle(cfg, &mut f, &mut rng, seed);
    mantle(cfg, &mut f, &mut rng);
    arm(cfg, &mut f, &mut rng);
    flail(cfg, &mut f, &mut rng);
    let ll = Local { c: v(-0.35, -2.5, 17.3), r: rot(-9.0, -5.0, -8.0), s: 1.26 };
    f.add(limb(&[v(0.0, -0.3, 15.3), ll.p(v(0.0, 0.6, -0.4))], &[2.0, 1.75], 4), 0.4); // bull neck
    head(cfg, &mut f, &ll, &mut rng);
    let head_top = ll.p(v(0.0, 0.25, 2.15))[2];
    // keep it on the plate, then seat it
    f.map(|p, d| d.max(p[0].hypot(p[1]) - (r_top - 0.15)));
    f.floor(-0.6);
    f.fill_voids();
    f.map(|_, d| if d.abs() < 1e-4 { 1e-4 } else { d });
    let m = largest(f.to_solid()?).simplify(0.005);
    figure(bevel_base(25.0, cfg).union(&m.translate(0.0, 0.0, hh)), &[("head_top", head_top)])
}

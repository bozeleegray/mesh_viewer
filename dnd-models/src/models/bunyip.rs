//! Bunyip, Large, 50 mm base: the booming water-monster of Australian billabong folklore. It hauls its bulk out of
//! the pool at night, over the camp of a swagman who boiled his billy too close to the water.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{basis, linspace, modulo, rot, v, M3, V3};
use crate::kits::limbs::{limb, FlatCone};
use crate::kits::monster::nemean_lion;
use crate::kits::monster::num::{largest, smoothstep};
use crate::kits::monster::pelt::{fur_pass, Pelt};
use crate::noise::Noise2;
use crate::rng::Rng;
use crate::sdf::{add, smax, Ellipsoid, Field, Func, Prim, Ring, Sphere, Tube};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;
use std::sync::Arc;

const DIAM: f64 = 50.0;
const WATER: f64 = 1.25;

/// The billabong as height fields above the base top: ground(x, y), water(x, y) and top, their maximum.
struct Land {
    r: f64,
    n1: Arc<Noise2>,
    n2: Arc<Noise2>,
    n3: Arc<Noise2>,
}

impl Land {
    pub fn new(r_top: f64, seed: u64) -> Land {
        let r = r_top - 0.25;
        let n1 = Arc::new(Noise2::new(5.0, seed));
        let n2 = Arc::new(Noise2::new(1.5, seed + 1));
        let n3 = Arc::new(Noise2::new(0.6, seed + 2));
        Land { r, n1, n2, n3 }
    }
    pub fn ground(&self, x: f64, y: f64) -> f64 {
        let r = (x * x + y * y).sqrt();
        let p = (((x - 0.5) / 17.0).powi(2) + ((y - 7.6) / 12.0).powi(2)).sqrt() + 0.09 * self.n1.at(x, y);
        let front = smoothstep(5.0, -11.0, y);
        let h = 0.2 + 1.5 * smoothstep(0.86, 1.08, p) + 1.9 * front * smoothstep(1.0, 1.4, p);
        let land = smoothstep(0.9, 1.1, p);
        let mut h = h + land * (0.3 * self.n1.at(x + 9.0, y) + 0.17 * self.n2.at(x, y) + 0.06 * self.n3.at(x, y));
        for (px, py, a) in [(8.6, -18.9, 0.5), (12.6, -17.8, 0.15), (4.6, -17.6, 0.1)] {
            // bootprints of a man leaving in a hurry
            let (u, vv) = (f64::cos(a) * (x - px) + f64::sin(a) * (y - py), -f64::sin(a) * (x - px) + f64::cos(a) * (y - py));
            let sole = ((((u - 0.45) / 1.25).powi(2) + (vv / 0.72).powi(2)).sqrt() - 1.0).max(-9.0);
            let heel = (((u + 1.35) / 0.62).powi(2) + (vv / 0.62).powi(2)).sqrt() - 1.0;
            let e = sole.min(heel);
            h = h - 0.5 * smoothstep(0.12, -0.12, e) + 0.16 * (-((e - 0.3) / 0.16).powi(2)).exp();
        }
        h * smoothstep(self.r + 0.3, self.r - 2.4, r).powf(0.6)
    }
    pub fn water(&self, x: f64, y: f64) -> f64 {
        let q = ((x / 7.6).powi(2) + ((y - 5.0) / 11.5).powi(2)).sqrt(); // rings spreading from the body
        let mut w = 0.17 * (2.0 * PI * (q - 1.0) / 0.27).cos() * (-(q - 1.0).clamp(0.0, 9.0) / 0.8).exp();
        for (cx, cy, a) in [(13.4, 12.0, 0.1), (-12.6, 13.0, 0.1)] {
            let s = ((x - cx).powi(2) + (y - cy).powi(2)).sqrt();
            w = w + a * (2.0 * PI * s / 1.7).cos() * (-s / 3.5).exp();
        }
        let r = (x * x + y * y).sqrt();
        (WATER + w) * smoothstep(self.r + 0.3, self.r - 1.6, r).powf(0.5)
    }
    pub fn top(&self, x: f64, y: f64) -> f64 {
        self.ground(x, y).max(self.water(x, y))
    }
    pub fn at(&self, x: f64, y: f64) -> f64 {
        self.top(x, y)
    }
}

/// A webbed flipper lying on the surface z = H + ref(x, y): heel at c (x, y), fingers fanned about the heading
/// `ang` (radians). Returns (primitive, [(claw root, direction)]).
fn flipper<'a>(
    cfg: &Cfg,
    c: [f64; 2],
    ang: f64,
    l: f64,
    rf: &'a (dyn Fn(f64, f64) -> f64 + Send + Sync),
    top: f64,
    spread: f64,
    web: f64,
    bone: f64,
    heel: f64,
    n: usize,
) -> (impl Prim + 'a, Vec<(V3, V3)>) {
    let (web, bone) = (cfg.pick(web, web + 0.35), cfg.pick(bone, bone + 0.1));
    let th = linspace(-spread, spread, n).collect::<Vec<_>>();
    let ln =
        linspace(-1.0, 1.0, n).map(|a| a.abs()).map(|a| a.powf(1.5)).map(|a| 0.13 * a).map(|a| 1.0 - a).map(|a| l * a).collect::<Vec<_>>();
    let (ca, sa) = (ang.cos(), ang.sin());
    let func_ = {
        let ln = ln.clone();
        let th = th.clone();
        move |p: V3| {
            let (dx, dy) = (p[0] - c[0], p[1] - c[1]);
            let (u, vv) = (ca * dx + sa * dy, -sa * dx + ca * dy);
            let (r, t) = ((u * u + vv * vv).sqrt() + 1e-06, vv.atan2(u));
            let (mut ridge, mut edge) = (0.0, 0.76 * l);
            for (ti, li) in th.iter().copied().zip(ln.iter().copied()) {
                let off = r * (t - ti).clamp(-1.5, 1.5).sin().abs();
                let knuckle = 1.0 + 0.28 * (-((r / li - 0.5) / 0.09).powi(2)).exp() + 0.2 * (-((r / li - 0.82) / 0.07).powi(2)).exp();
                ridge = f64::max(ridge, (-(off / 0.52).powi(2)).exp() * bone * knuckle);
                edge = edge.max(0.76 * l + (li - 0.76 * l) * (-(off / 0.72).powi(2)).exp());
            }
            let thick = web + ridge + heel * (-(r / (0.36 * l)).powi(2)).exp();
            let h = p[2] - top - rf(p[0], p[1]);
            let side = if t.abs() > spread { r * (t.abs() - spread).clamp(0.0, 1.57).sin() - 0.55 } else { -0.55 };
            let side = if t.abs() > spread + 1.57 { r - 0.55 } else { side };
            smax(smax(h - thick, r - edge, 0.5), side, 0.4).max(-h - 0.6) * 0.72
        }
    };
    let zc = top + rf(c[0], c[1]);
    let (lo, hi) = (v(c[0] - l - 1.0, c[1] - l - 1.0, zc - 2.6), v(c[0] + l + 1.0, c[1] + l + 1.0, zc + 5.0));
    let mut claws = Vec::new();
    for (ti, li) in th.iter().copied().zip(ln.iter().copied()) {
        let d = [(ang + ti).cos(), (ang + ti).sin()];
        let p0 = [c[0] + d[0] * (li - 0.5), c[1] + d[1] * (li - 0.5)];
        claws.push((v(p0[0], p0[1], top + rf(p0[0], p0[1]) + web + 0.25), v(d[0], d[1], 0.0)));
    }
    (Func(func_, lo, hi), claws)
}

/// Beaver-like paddle: blade from c along `along`, curling toward `normal`, thick in the middle, ribbed.
fn paddle(cfg: &Cfg, c: V3, along: V3, normal: V3, l: f64, ww: f64) -> impl Prim {
    let cfg = *cfg;
    let m = basis(along, along.cross(normal));
    let t = cfg.pick(0.42, 0.6);
    let func_ = move |p: V3| {
        let d = v(p[0] - c[0], p[1] - c[1], p[2] - c[2]);
        let a = m.0[0][0] * d[0] + m.0[0][1] * d[1] + m.0[0][2] * d[2];
        let b = m.0[1][0] * d[0] + m.0[1][1] * d[1] + m.0[1][2] * d[2];
        let w = m.0[2][0] * d[0] + m.0[2][1] * d[1] + m.0[2][2] * d[2];
        let q = (w / l).clamp(0.0, 1.0);
        let a = a - 0.16 * l * q * q;
        let hw = ww * (1.0 - (if q > 0.55 { (q - 0.55) / 0.45 } else { (0.55 - q) / 0.62 }).powi(2)).clamp(0.004, 1.0).sqrt();
        let e = b.abs() / hw;
        let rib = 0.1 * (2.0 * PI * (w + 0.35 * b.abs()) / 1.35).cos() * f64::from(e < 1.3) * smoothstep(1.0, 0.7, e);
        let half = t + 0.75 * (-(b / 0.95).powi(2)).exp() * (1.0 - 0.6 * q) + rib;
        let out = (b.abs() - hw).max((-w - 0.5).max(w - l));
        smax(a.abs() - half, out, 0.45) * 0.66
    };
    let e = l + ww;
    Func(func_, c - V3::splat(e), c + V3::splat(e))
}

/// Bellowing head. Local frame: -y forward, z up, unit about the skull's radius.
fn head(cfg: &Cfg, f: &mut Field, c: V3, m: M3, s: f64) -> (impl Fn(f64, f64, f64) -> V3, impl Fn(f64, f64, f64) -> V3) {
    let pp = move |x: f64, y: f64, z: f64| c + m * v(x, y, z) * s;
    let e = |q: V3, r: V3, rm: Option<M3>| Ellipsoid(pp(q[0], q[1], q[2]), r * s, rm.map_or(m, |rm| m * rm));
    let (sn, cn) = 0.62f64.sin_cos();
    let jaw = move |x: f64, y: f64, z: f64| pp(x, cn * (y + 0.1) - sn * (z + 0.45) - 0.1, sn * (y + 0.1) + cn * (z + 0.45) - 0.45);
    let jr = m * rot(0.62f64.to_degrees(), 0.0, 0.0);
    let mut ops = vec![
        add(e(v(0.0, 0.2, 0.25), v(1.5, 1.65, 1.25), None), 0.8),
        add(e(v(0.0, -1.5, 0.2), v(1.0, 1.75, 0.78), Some(rot(6.0, 0.0, 0.0))), 0.9),
        add(e(v(0.0, -1.0, 0.8), v(0.5, 1.2, 0.42), Some(rot(14.0, 0.0, 0.0))), 0.6),
    ];
    for sx in [-1.0, 1.0] {
        ops.push(add(e(v(sx * 1.05, -0.35, -0.2), v(0.62, 0.95, 0.75), None), 0.7)); // cheek
        ops.push(add(e(v(sx * 0.55, -2.62, 0.0), v(0.72, 0.8, 0.62), Some(rot(0.0, sx * 12.0, sx * 10.0))), 0.45)); // whisker pad
        ops.push(add(
            limb(&[pp(sx * 0.3, -1.75, 0.86), pp(sx * 0.85, -1.38, 1.16), pp(sx * 1.4, -0.7, 1.22)], &[0.27 * s, 0.33 * s, 0.24 * s], 3),
            0.4,
        ));
    }
    ops.push(add(limb(&[jaw(0.0, 0.1, -0.45), jaw(0.0, -1.2, -0.72), jaw(0.0, -2.35, -0.72)], &[0.95 * s, 0.82 * s, 0.7 * s], 4), 0.8));
    ops.push(add(Ellipsoid(jaw(0.0, -2.5, -0.8), v(0.62, 0.5, 0.5) * s, jr), 0.4));
    f.apply_ops(&ops);
    // mouth: the wedge between the jaws, hollowed back into the throat
    f.sub(Ellipsoid(pp(0.0, -1.95, -0.92), v(0.8, 1.75, 0.62) * s, m * rot(18.0, 0.0, 0.0)), 0.35);
    f.sub(Ellipsoid(jaw(0.0, -1.55, 0.02), v(0.6, 1.15, 0.36) * s, jr), 0.3);
    f.add(
        limb(
            &[jaw(0.0, -0.3, -0.35), jaw(0.0, -1.3, -0.2), jaw(0.0, -2.1, -0.12), jaw(0.08, -2.5, -0.2)],
            &[0.42 * s, 0.4 * s, 0.34 * s, 0.24 * s],
            4,
        ),
        0.2,
    );
    f.sub(limb(&[jaw(0.0, -1.0, 0.2), jaw(0.0, -2.2, 0.22)], &vec![0.09 * s; 2], 2), 0.2);
    // snout wrinkles
    for (_, y) in [-1.35, -1.75, -2.15].into_iter().enumerate() {
        let pts = linspace(-1.05, 1.05, 9)
            .map(|a| f.surface_point(pp(0.0, y, 0.2), m * v(a.sin(), 0.1 * a.abs(), a.cos()), 1.6 * s))
            .collect::<Vec<_>>();
        let pts = pts.iter().copied().flatten().collect::<Vec<_>>();
        if pts.len() > 3 {
            f.sub(Tube::new(&pts, &vec![0.24; pts.len()], false), 0.35);
        }
    }
    let face = vec![Pelt::locks(
        cfg,
        &[
            (pp(0.0, -0.3, 0.7), pp(0.0, 0.6, 0.4), 1.25 * s),
            (pp(-1.1, -0.2, -0.1), pp(1.1, -0.2, -0.1), 0.9 * s),
            (jaw(0.0, -0.3, -0.9), jaw(0.0, -2.2, -1.2), 0.75 * s),
        ],
        m * v(0.0, 1.0, -0.35),
        0.7,
        2.0,
        0.2,
        77,
    )];
    fur_pass(f, &face, &Pelt::locks(cfg, &[], v(0.0, 1.0, 0.0), 1.0, 2.0, 0.0, 78), &[], 0.6);
    // nose leather
    f.add(e(v(0.0, -3.18, 0.52), v(0.5, 0.34, 0.34), None), 0.15);
    for sx in [-1.0, 1.0] {
        f.sub(limb(&[pp(sx * 0.22, -3.6, 0.5), pp(sx * 0.42, -3.25, 0.62)], &[0.13 * s, 0.09 * s], 2), 0.08);
        // eye: deep socket, ball, heavy lids
        let eo = pp(sx * 0.96, -1.24, 0.7);
        f.sub(Sphere(eo + m * v(sx * 0.2, -0.22, 0.0) * s, 0.36 * s), 0.3);
        f.add(Sphere(eo, 0.36 * s), 0.04);
        let ax = (m * v(sx * 0.8, -0.75, 0.1)).unit();
        let bb = basis(ax, m.0[2]);
        for (a0, a1, r) in [(25.0 - 14.0 * sx, 155.0 - 14.0 * sx, 0.15), (205.0, 335.0, 0.1)] {
            let pts = linspace(a0, a1, 8)
                .map(|a| a.to_radians())
                .map(|q| eo + (ax * 0.13 + (bb.0[0] * q.cos() + bb.0[1] * q.sin()) * 0.37) * s)
                .collect::<Vec<_>>();
            f.add(Tube::new(&pts, &vec![r * s; 8], true), 0.12);
        }
        f.sub(Sphere(eo + ax * 0.37 * s, 0.11 * s), 0.05);
        // whisker follicles in rows
        for i in 0..3 {
            for j in 0..4 {
                let o = pp(sx * 0.4, -2.55, 0.0);
                let d = m * v(sx * (0.95 - 0.2 * j as f64), -0.35 - 0.3 * j as f64, 0.35 - 0.33 * i as f64);
                let p = f.surface_point(o, d, 1.4 * s);
                if let Some(p) = p {
                    f.sub(Sphere(p, 0.2), 0.08);
                }
            }
        }
        if !cfg.fdm {
            for (z, w) in [(0.12, 0.0), (-0.12, 0.35), (-0.36, 0.7)] {
                // drooping bristles
                f.add(
                    limb(
                        &[pp(sx * 1.05, -2.6, z), pp(sx * 1.6, -2.65 + 0.2 * w, z - 0.12), pp(sx * 1.95, -2.45 + 0.3 * w, z - 0.75)],
                        &[0.36, 0.33, 0.3],
                        4,
                    ),
                    0.1,
                );
            }
        }
        // tusk: a socket swelling, then a long curve down and forward
        f.add(e(v(sx * 0.66, -2.72, -0.38), v(0.36, 0.36, 0.4), None), 0.25);
        f.add(
            limb(
                &[pp(sx * 0.66, -2.7, -0.3), pp(sx * 0.84, -2.98, -1.2), pp(sx * 0.9, -2.98, -2.0), pp(sx * 0.84, -2.7, -2.75)],
                &[0.27 * s, 0.26 * s, 0.21 * s, cfg.r_feature(0.32)],
                5,
            ),
            0.06,
        );
        // teeth: upper cheek teeth, lower row and canine
        for (_, y) in [-1.2, -1.55, -1.9, -2.25].into_iter().enumerate() {
            f.add(limb(&[pp(sx * 0.72, y, -0.36), pp(sx * 0.7, y, -0.8)], &[0.15 * s, cfg.r_feature(0.2)], 2), 0.04);
        }
        for (i, y) in [-1.1, -1.5, -1.9, -2.35].into_iter().enumerate() {
            let b = if i == 3 { 0.2 } else { 0.0 };
            f.add(
                limb(&[jaw(sx * (0.66 - 0.1 * i as f64 / 3.0), y, -0.35), jaw(sx * 0.62, y, 0.12 + b)], &[0.16 * s, cfg.r_feature(0.2)], 2),
                0.04,
            );
        }
        // ear: small, folded back
        let (b0, tip) = (pp(sx * 1.2, 0.35, 0.95), pp(sx * 1.95, 1.15, 1.5));
        let op = m * v(sx * 0.55, -0.8, 0.35).unit();
        let t = cfg.pick(0.95, 1.25);
        f.add(FlatCone::new(b0, tip, 0.52 * s, 0.24 * s, t, op.cross(tip - b0)).rounded(0.3), 0.25);
        f.sub(
            Ellipsoid(
                b0 + (tip - b0) * 0.55 + op * (t * 0.5 + 0.12),
                v(0.28, 0.5, 0.17) * s,
                M3([op.cross(tip - b0).unit(), (tip - b0).unit(), op.cross(tip - b0).cross(tip - b0).unit()]),
            ),
            0.12,
        );
    }
    (pp, jaw)
}

/// A rolled swag, a billy can on its side and a slouch hat, left at the water's edge.
fn camp(cfg: &Cfg, g: &mut Field, h: f64, land: &Land) {
    // swag: blanket roll with a spiral end, two straps and a carrying cord
    let a: f64 = 0.95;
    let (ax, mut c) = (v(a.cos(), a.sin(), 0.0), v(-17.2, -8.4, 0.0));
    c.0[2] = h + land.at(c[0], c[1]) + 1.55;
    let sd = v(-ax[1], ax[0], 0.0);
    let (rr, lh) = (2.0, 3.9);
    let swag = |p: V3| {
        let d = v(p[0] - c[0], p[1] - c[1], p[2] - c[2]);
        let (w, u, vv) = (ax[0] * d[0] + ax[1] * d[1], sd[0] * d[0] + sd[1] * d[1], d[2]);
        let (r, t) = ((u * u + vv * vv).sqrt(), vv.atan2(u));
        let rr = rr + 0.09 * (3.0 * t + 0.8 * w).sin() + 0.07 * (2.6 * w + 2.0 * t).sin();
        let rr = rr - 0.38 * ((-((w - 2.0) / 0.5).powi(2)).exp() + (-((w + 2.0) / 0.5).powi(2)).exp()); // pinched by the straps
        let coil = 0.32 * ((2.0 * PI * (r / 0.72 - t / (2.0 * PI))).cos() - 0.1).clamp(0.0, 1.0) * f64::from(r < rr);
        let lap = 0.28 * smoothstep(0.35, 0.0, (t - 0.7).abs()); // the free edge
        smax(r - rr - lap, w.abs() - lh + coil, 0.35) * 0.75
    };
    g.add(Func(swag, c - V3::splat(5.2), c + V3::splat(5.2)), 0.0);
    for w in [-2.0, 2.0] {
        g.add(Ring(c + ax * w, ax.unit(), rr - 0.12, 0.36), 0.05);
        g.add(Ellipsoid(c + ax * w + v(0.0, 0.0, rr + 0.1) + sd * 0.4, v(0.55, 0.55, 0.4), M3::ID), 0.06);
    }
    // billy can on its side, its wire handle thrown forward, tea running out
    let (b, mut c) = (2.45, v(17.2, -8.0, 0.0));
    let ax = v(f64::cos(b), f64::sin(b), 0.1) * -1.0;
    let ax = ax.unit();
    c.0[2] = h + land.at(c[0], c[1]) + 1.75;
    let mm = basis(ax, v(0.0, 0.0, 1.0));
    let wall = cfg.pick(0.62, 1.0);
    let billy = |p: V3| {
        let d = v(p[0] - c[0], p[1] - c[1], p[2] - c[2]);
        let u = mm.0[0][0] * d[0] + mm.0[0][1] * d[1] + mm.0[0][2] * d[2];
        let vv = mm.0[1][0] * d[0] + mm.0[1][1] * d[1] + mm.0[1][2] * d[2];
        let w = mm.0[2][0] * d[0] + mm.0[2][1] * d[1] + mm.0[2][2] * d[2];
        let r = (u * u + vv * vv).sqrt();
        let rim = 0.26 * (-((w - 2.45) / 0.26).powi(2)).exp()
            + 0.16 * (-((w + 1.9) / 0.22).powi(2)).exp()
            + 0.12 * (-((w - 0.9) / 0.22).powi(2)).exp();
        let dent = 0.35 * (-(((u - 1.6) / 0.9).powi(2) + (w / 0.9).powi(2))).exp();
        let out = smax(r - 2.1 - rim + dent, w.abs() - 2.7, 0.2);
        out.max(-(r - (2.1 - wall)).max(-1.7 - w)) * 0.85
    };
    g.add(Func(billy, c - V3::splat(3.8), c + V3::splat(3.8)), 0.05);
    let (m, u) = (c + ax * 2.3, ax.cross(v(0.0, 0.0, 1.0)).unit());
    let pts = linspace(0.0, PI, 13).map(|q| m + u * 2.2 * q.cos() + ax * 2.6 * q.sin() - v(0.0, 0.0, 1.5 * q.sin())).collect::<Vec<_>>();
    g.add(Tube::new(&pts, &vec![cfg.r_feature(0.34); 13], false), 0.08);
    // slouch hat, crown creased, one side of the brim turned up
    let (hx, hy) = (-0.6, -19.4);
    let hz = h + land.at(hx, hy) - 0.1;
    let mh = rot(-12.0, 6.0, 28.0);
    let t = cfg.pick(0.36, 0.52);
    let hat = |p: V3| {
        let d = v(p[0] - hx, p[1] - hy, p[2] - hz);
        let u = mh.0[0][0] * d[0] + mh.0[0][1] * d[1] + mh.0[0][2] * d[2];
        let vv = mh.0[1][0] * d[0] + mh.0[1][1] * d[1] + mh.0[1][2] * d[2];
        let w = mh.0[2][0] * d[0] + mh.0[2][1] * d[1] + mh.0[2][2] * d[2];
        let r = ((u / 1.15).powi(2) + vv * vv).sqrt();
        let brim = 0.35 + 0.5 * (u / 3.2).clamp(0.0, 2.0).powi(2) * f64::from(u > 0.0) + 0.12 * (2.0 * vv.atan2(u)).sin();
        let disc = smax(r - 3.05, (w - brim).abs() - t, 0.25);
        let crease = 0.75 * (-(vv / 0.5).powi(2)).exp() * smoothstep(2.0, 0.6, u.abs()) + 0.3 * smoothstep(-0.4, -1.9, u);
        let crown = smax(r - 1.75 + 0.1 * w - 0.16 * (-((w - 0.85) / 0.28).powi(2)).exp(), w - 2.5 + crease, 0.45);
        disc.min(crown.max(-w - 0.5)) * 0.7
    };
    g.add(Func(hat, v(hx, hy, hz) - V3::splat(4.4), v(hx, hy, hz) + V3::splat(4.4)), 0.12);
}

/// Bank, water, plants and the camp, in one field.
fn scene(cfg: &Cfg, top_: f64, r_top: f64, land: &Land, seed: u64) -> Result<Manifold> {
    let mut rng = Rng::new(seed);
    let mut g = Field::new(v(-r_top, -r_top, top_ - 0.6), v(r_top, r_top, top_ + 16.5), cfg.vox(0.15));
    g.add(Func(|p: V3| (p[2] - top_ - land.top(p[0], p[1])) * 0.82, v(-r_top, -r_top, top_ - 0.6), v(r_top, r_top, top_ + 5.5)), 0.0);
    let pt = |x: f64, y: f64, z: f64| v(x, y, top_ + land.at(x, y) + z);
    for (x, y, s) in [
        (13.2, -14.2, 1.5),
        (15.2, -13.0, 0.9),
        (-13.8, -15.0, 1.3),
        (-19.8, 2.0, 1.5),
        (20.2, 1.4, 1.7),
        (18.6, -1.0, 1.0),
        (5.4, -20.6, 1.0),
        (-7.6, -19.8, 0.9),
        (9.0, 19.4, 1.4),
        (-6.8, 20.4, 1.2),
        (-20.4, 0.0, 0.9),
    ] {
        // stones
        for _ in 0..2 {
            let o = [rng.uniform(-0.35, 0.35) * s, rng.uniform(-0.35, 0.35) * s];
            g.add(
                Ellipsoid(
                    pt(x, y, 0.1 * s) + v(o[0], o[1], 0.0),
                    v(rng.uniform(0.75, 1.0), rng.uniform(0.6, 0.85), rng.uniform(0.42, 0.65)) * s,
                    rot(rng.uniform(-14.0, 14.0), rng.uniform(-14.0, 14.0), rng.uniform(0.0, 180.0)),
                ),
                0.25,
            );
        }
    }
    // reedmace: strap leaves arching out of a tussock, stems with a brown head and spike
    let lw = cfg.pick(0.62, 0.8);
    for (x, y, n, top) in [(16.8, 11.6, 3, 13.6), (-17.6, 8.6, 3, 14.6), (-13.6, 16.0, 2, 11.8), (20.0, 5.8, 2, 10.5)] {
        let c = pt(x, y, 0.0);
        g.add(Ellipsoid(c, v(2.0, 1.9, 1.0), M3::ID), 0.6);
        let out = v(x, y, 0.0).unit();
        for j in 0..n {
            let q = 2.0 * PI * j as f64 / n as f64 + x;
            let b = c + v(q.cos(), q.sin(), 0.0) * 0.95;
            let h = top * (1.0 - 0.17 * j as f64);
            let tip = b + v(q.cos(), q.sin(), 0.0) * 0.8 - out * 0.7 + v(0.0, 0.0, h);
            let mid = (b + tip) / 2.0 - out * 0.35;
            let qq = limb(&[b, mid, tip], &[cfg.r_haft(0.5), cfg.r_haft(0.45), cfg.r_feature(0.36)], 6);
            g.add(qq, 0.15);
            let (a, e) = (mid + (tip - mid) * 0.32, mid + (tip - mid) * 0.8);
            g.add(limb(&[a, a + (e - a) * 0.12, a + (e - a) * 0.88, e], &[0.5, 0.88, 0.84, 0.46], 3), 0.06);
        }
        for j in 0..7 {
            let q = 2.0 * PI * (j as f64 + 0.5) / 7.0 + y + rng.uniform(-0.2, 0.2);
            let mut d = v(q.cos(), q.sin(), 0.0);
            if [(c + d * 3.0)[0], (c + d * 3.0)[1]][0].hypot([(c + d * 3.0)[0], (c + d * 3.0)[1]][1]) > r_top - 1.2 {
                d = (d - out * 1.1 * 0.0f64.max(d.dot(out))).unit();
            }
            let (h, rch) = (top * rng.uniform(0.5, 0.92), rng.uniform(1.4, 3.0));
            let pts = vec![
                c + d * 0.7,
                c + d * (0.8 + 0.25 * rch) + v(0.0, 0.0, h * 0.55),
                c + d * (0.8 + 0.6 * rch) + v(0.0, 0.0, h * 0.92),
                c + d * (0.8 + rch) + v(0.0, 0.0, h),
            ];
            let sd = d.cross(v(0.0, 0.0, 1.0));
            for o in [-0.5, 0.0, 0.5] {
                // a strap: three strands side by side
                g.add(
                    limb(
                        &pts.iter().copied().zip([1.0, 1.1, 0.8, 0.1]).map(|(p0, w)| p0 + sd * o * lw * w).collect::<Vec<_>>(),
                        &[cfg.r_feature(0.38), cfg.r_feature(0.36), cfg.r_feature(0.32), cfg.r_feature(0.3)],
                        4,
                    ),
                    0.12,
                );
            }
        }
    }
    for (x, y, s) in
        [(-5.8, -21.0, 0.8), (-14.8, -16.6, 0.85), (14.4, -17.2, 0.85), (21.8, -2.6, 0.8), (-21.6, -1.6, 0.85), (2.6, 21.6, 0.8)]
    {
        // grass
        let c = pt(x, y, -0.25);
        for j in 0..9 {
            // plain tapering blades: the inner ones stand, the outer ones lean
            let (q, w) = (2.4 * j as f64 + x, ((j as f64 + 0.3) / 9.0).sqrt());
            let d = v(q.cos(), q.sin(), 0.0) * w * s;
            let h = s * rng.uniform(3.2, 4.4) * (1.1 - 0.45 * w);
            g.add(
                limb(
                    &[c + d * 0.9, c + d * 1.2 + v(0.0, 0.0, h * 0.5), c + d * 1.9 + v(0.0, 0.0, h)],
                    &[0.5, 0.42, cfg.r_feature(0.28)],
                    3,
                ),
                0.04,
            );
        }
    }
    // lily pads: notched discs with veins, on the water
    for (x, y, r, a) in [
        (-14.2, 3.4, 2.6, 0.6),
        (-8.0, 16.6, 1.8, 2.4),
        (14.4, 3.2, 2.5, 3.0),
        (12.8, 15.4, 1.8, 1.4),
        (-10.8, 7.4, 1.6, 5.2),
        (8.4, 17.4, 1.5, 3.0),
    ] {
        let z = top_ + WATER;
        let pad = |p: V3| {
            let (q, t) = (((p[0] - x).powi(2) + (p[1] - y).powi(2)).sqrt(), (p[1] - y).atan2(p[0] - x) - a);
            let t = modulo(t + PI, 2.0 * PI) - PI;
            let vein = 0.13 * ((9.0 * t).cos() * 4.0 - 3.0).clamp(0.0, 1.0) * f64::from(q < 0.85 * r);
            let rim = 0.24 * smoothstep(0.78 * r, r, q);
            let notch = 0.32 * q + 0.05 - q * t.clamp(-1.5, 1.5).sin().abs();
            smax((q - r).max(notch * f64::from(t.abs() < 1.5) - 9.0 * f64::from(t.abs() >= 1.5)), p[2] - z - 0.42 - vein - rim, 0.15)
                .max(z - 0.7 - p[2])
                * 0.8
        };
        g.add(Func(pad, v(x - r - 0.3, y - r - 0.3, z - 0.8), v(x + r + 0.3, y + r + 0.3, z + 1.2)), 0.0);
    }
    let c = v(14.5, 3.2, top_ + WATER + 0.6); // water-lily flower
    for (ring, (n, el, ln)) in [(8, 0.3, 2.1), (6, 0.9, 1.8)].into_iter().enumerate() {
        for j in 0..n {
            let q = 2.0 * PI * (j as f64 + 0.5 * ring as f64) / n as f64;
            let d = v(q.cos() * f64::cos(el), q.sin() * f64::cos(el), f64::sin(el));
            g.add(limb(&[c + d * 0.2, c + d * ln * 0.6, c + d * ln], &[0.4, 0.52, cfg.r_feature(0.3)], 3), 0.04);
        }
    }
    g.add(Sphere(c + v(0.0, 0.0, 0.6), 0.55), 0.1);
    // frog on a pad, watching
    let (f, m, e) = (v(-14.3, 3.5, top_ + WATER + 1.3), rot(0.0, 0.0, -20.0), 1.3);
    let l = |x: f64, y: f64, z: f64| f + m * v(x, y, z) * e;
    g.add(Ellipsoid(l(0.0, 0.25, 0.1), v(0.72, 1.15, 0.62) * e, m * rot(-28.0, 0.0, 0.0)), 0.1);
    g.add(Ellipsoid(l(0.0, -0.75, 0.5), v(0.72, 0.72, 0.4) * e, m * rot(-10.0, 0.0, 0.0)), 0.25);
    for sx in [-1.0, 1.0] {
        g.add(Sphere(l(sx * 0.42, -0.62, 0.86), 0.3 * e), 0.06);
        g.add(
            limb(
                &[l(sx * 0.5, 0.95, -0.2), l(sx * 1.15, 0.15, 0.05), l(sx * 0.98, 1.0, -0.6), l(sx * 1.4, 0.6, -0.7)],
                &[0.52, 0.5, 0.38, 0.36],
                3,
            ),
            0.05,
        );
        g.add(limb(&[l(sx * 0.55, -0.4, 0.1), l(sx * 0.85, -0.55, -0.65), l(sx * 0.95, -0.85, -0.7)], &[0.42, 0.36, 0.36], 2), 0.06);
    }
    camp(cfg, &mut g, top_, land);
    g.map(|p, d| {
        let lim = (top_ - 0.5 - p[2]).max((p[0] * p[0] + p[1] * p[1]).sqrt() - (r_top - 0.25));
        d.max(lim)
    });
    g.to_solid()
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 2041;
    let dd = DIAM;
    let (_, h, r_top) = base_dims(dd);
    let mut rng = Rng::new(seed);
    let land = Land::new(r_top, seed);
    let pp = |x: f64, y: f64, z: f64| v(x, y, h + z);
    let mut f = Field::new(v(-16.0, -22.5, h + 0.2), v(16.0, 23.0, h + 33.0), cfg.vox(cfg.pick(0.145, 0.155)));
    // ---- trunk: rump awash, chest up on the bank, neck rearing
    let axis = vec![
        pp(-1.6, 15.6, 1.8),
        pp(-1.2, 11.0, 3.8),
        pp(-0.6, 5.4, 6.4),
        pp(0.0, 0.0, 9.6),
        pp(0.3, -4.4, 13.8),
        pp(0.9, -7.4, 18.6),
        pp(1.4, -9.2, 22.2),
    ];
    let mut ops = vec![
        add(limb(&axis, &[2.6, 4.8, 6.5, 6.7, 5.7, 4.3, 3.4], 6), 0.0),
        add(Ellipsoid(pp(-0.4, 3.0, 5.0), v(7.6, 7.6, 5.2), rot(-22.0, 0.0, 0.0)), 2.0),
        add(Ellipsoid(pp(0.2, -5.6, 10.4), v(5.0, 4.0, 5.8), rot(-20.0, 0.0, 0.0)), 2.0),
        add(Ellipsoid(pp(0.2, -3.6, 5.6), v(6.0, 5.6, 4.4), rot(-12.0, 0.0, 0.0)), 2.0),
    ]; // belly spread by its weight; chest; breast pressed into the mud

    // ---- fore limbs: the right reaches ahead, the left is braced
    let mut arms = Vec::new();
    for (sx, sh, el, wr, ang, l) in [
        (-1.0, pp(-5.0, -3.6, 13.0), pp(-9.8, -4.4, 8.8), pp(-8.6, -10.2, 0.0), -1.78, 6.4),
        (1.0, pp(5.2, -3.2, 12.8), pp(10.6, -2.0, 8.6), pp(10.4, -7.0, 0.0), -1.32, 6.2),
    ] {
        let wr = pp(wr[0], wr[1], land.at(wr[0], wr[1]) + 1.9);
        let vv = (wr - el).unit();
        ops.push(add(Ellipsoid(sh + v(sx * 0.4, 0.4, 0.4), v(3.0, 3.5, 4.3), rot(-14.0, sx * -28.0, 0.0)), 1.6)); // shoulder
        ops.push(add(limb(&[sh, (sh + el) / 2.0 + v(0.0, 0.0, 0.5), el], &[3.3, 3.0, 2.3], 4), 1.2));
        ops.push(add(Ellipsoid((sh + el) / 2.0 + v(sx * 0.3, 1.5, -0.5), v(2.0, 2.0, 3.0), rot(0.0, sx * -48.0, 0.0)), 1.0)); // triceps
        ops.push(add(Sphere(el + v(sx * 0.4, 0.8, 0.1), 1.75), 0.7));
        ops.push(add(limb(&[el, el + (wr - el) * 0.4, wr], &[2.2, 2.3, 1.6], 4), 0.8));
        ops.push(add(Ellipsoid(el + vv * 2.4 + v(sx * 0.7, -0.4, 0.5), v(1.5, 1.4, 2.8), basis(vv, v(0.0, 0.0, 1.0))), 0.7));
        arms.push((sx, sh, el, wr, ang, l));
    }
    f.apply_ops(&ops);
    // ---- blubber rolls: creases round the neck and over the flanks
    let axs = axis.clone();
    for (_, (q, a0, a1)) in
        [(1.5, 20.0, 160.0), (2.05, 25.0, 155.0), (2.6, 30.0, 150.0), (4.35, 5.0, 175.0), (4.8, -5.0, 185.0)].into_iter().enumerate()
    {
        let j = q as usize;
        let c = axs[j] + (axs[j + 1] - axs[j]) * (q - j as f64);
        let t = (axs[j + 1] - axs[j]).unit();
        let bb = basis(t, v(0.0, 0.0, 1.0));
        for (lo, hi) in [(a0 - 62.0, a0 + 38.0), (a1 - 38.0, a1 + 62.0)] {
            let pts = linspace(lo, hi, 16)
                .map(|a| {
                    f.surface_point(
                        c + t * 0.7 * (3.0 * a.to_radians()).sin(),
                        bb.0[0] * a.to_radians().cos() + bb.0[1] * a.to_radians().sin(),
                        10.5,
                    )
                })
                .collect::<Vec<_>>();
            let pts = pts.iter().copied().flatten().filter(|p| p[2] > h + 1.2).collect::<Vec<_>>();
            let keep = pts
                .iter()
                .copied()
                .enumerate()
                .filter(|&(k, p)| k == 0 || (p - pts[k - 1]).len() < 2.2)
                .map(|(_k, p)| p)
                .collect::<Vec<_>>();
            if keep.len() > 4 {
                f.sub(
                    Tube::new(&keep, &linspace(0.25, PI - 0.25, keep.len()).map(|a| a.sin()).map(|a| 0.55 * a).collect::<Vec<_>>(), false),
                    0.9,
                );
            }
        }
    }
    // ---- coat
    let mut regs = (0..5)
        .map(|i| {
            Pelt::locks(
                cfg,
                &[(axs[i], axs[i + 1], 7.6)],
                (axs[i] - axs[i + 1]).unit() + v(0.0, 0.0, -0.45),
                1.2,
                3.3,
                0.36,
                seed + i as u64,
            )
        })
        .collect::<Vec<_>>();
    for (sx, sh, el, wr, ..) in arms.iter().copied() {
        regs.push(Pelt::locks(cfg, &[(sh + v(sx * 1.2, 0.0, 0.0), el, 3.3)], (el - sh) + v(0.0, 0.5, -1.0), 1.0, 2.8, 0.3, seed + 11));
        regs.push(Pelt::locks(cfg, &[(el, wr, 2.7)], wr - el, 0.85, 2.3, 0.23, seed + 12));
    }
    fur_pass(
        &mut f,
        &regs,
        &Pelt::locks(cfg, &[], v(0.0, 0.5, -1.0), 1.0, 2.8, 0.2, seed + 13),
        &arms.iter().map(|(_, _, _, wr, ..)| (*wr + v(0.0, 0.0, -0.6), *wr + v(0.0, 0.0, -1.4), 1.5)).collect::<Vec<_>>(),
        0.7,
    );
    // ---- flippers and tail
    let claw_t = cfg.pick(0.26, 0.5);
    let (top_, water) = (|x: f64, y: f64| land.top(x, y), |x: f64, y: f64| land.water(x, y));
    for (_, _, _, wr, ang, l) in arms.iter().copied() {
        let (prim, claws) = flipper(cfg, [wr[0], wr[1]], ang, l, &top_, h, 1.05, 0.6, 0.8, 2.4, 5);
        f.add(prim, 0.7);
        for (p, d) in claws {
            f.add(limb(&[p - d * 0.3, p + d * 0.75 + v(0.0, 0.0, 0.12), p + d * 1.65 + v(0.0, 0.0, -0.75)], &[0.56, 0.5, claw_t], 4), 0.06);
        }
    }
    for (sx, x, y, ang) in [(-1.0, -6.6, 11.6, 2.62), (1.0, 4.6, 12.6, 0.62)] {
        // hind flippers awash
        f.add(limb(&[pp(sx * 2.6 - 1.2, 11.0, 2.6), pp(x, y, WATER + 0.7)], &[2.0, 1.3], 3), 1.0);
        let (prim, _) = flipper(cfg, [x, y], ang, 5.4, &water, h, 0.72, 0.45, 0.65, 1.5, 4);
        f.add(prim, 0.5);
    }
    let tl = vec![pp(-1.6, 14.6, 2.6), pp(-1.9, 17.2, 2.6), pp(-2.0, 19.0, 4.0)];
    f.add(limb(&tl, &[2.6, 1.8, 1.25], 5), 1.0);
    f.add(paddle(cfg, tl[tl.len() - 1] - v(0.0, 0.1, 0.4), v(-0.12, 0.22, 1.0).unit(), v(0.12, 1.0, -0.2), 8.8, 3.1), 0.6);
    // ---- head
    let (s, hc, hm) = (2.35, pp(1.7, -9.8, 23.6), rot(-10.0, -5.0, 14.0));
    // ---- mane: rings of wet locks from the shoulders forward to the cheeks, the front ones on top
    f.add(Ellipsoid(hc + hm * v(0.0, 0.5, -0.3) * s, v(1.6, 1.6, 1.55) * s, hm), 1.5);
    let (a0_, a1_) = (hc + hm * v(0.0, 0.5, -0.2) * s, pp(0.1, -1.6, 12.6));
    let mut locks = Vec::new();
    for i in (0..8).rev() {
        let q = i as f64 / 7.0;
        let (o, ax) = (a0_ + (a1_ - a0_) * q, (a1_ - a0_ + v(0.0, 2.0 * (1.0 - q), 0.0)).unit());
        let uu = v(0.0, 0.0, 1.0).cross(ax).unit();
        let vv = ax.cross(uu);
        let n = 16 + 2 * (i % 2);
        for j in 0..n {
            let a = 2.0 * PI * (j as f64 + 0.5 * (i % 2) as f64) / n as f64 + rng.uniform(-0.1, 0.1);
            let rd = uu * a.cos() + vv * a.sin();
            if q > 0.55 && rd[1] < 0.15 && rd[0].abs() > 0.4 {
                continue; // leave the shoulders to the short coat
            }
            let Some(p) = f.surface_point(o, rd, 9.0) else {
                continue;
            };
            let up = 0.0f64.max(rd[2]);
            let d = ax * 0.8 + rd * rng.uniform(0.42, 0.62) + v(rng.uniform(-0.2, 0.2), 0.0, -0.45 - 0.2 * up);
            locks.push(Box::new(nemean_lion::lock(
                cfg,
                p - rd * 0.5,
                d,
                v(rng.uniform(-0.7, 0.7), 0.2, -0.75 + 0.5 * up),
                rng.uniform(3.6, 5.6) * (1.0 - 0.15 * q),
                0.92 * rng.uniform(0.75, 1.15),
                None,
            )));
        }
    }
    for (i, q) in linspace(3.3, 0.6, 19).enumerate() {
        // crest of locks down the spine, thrown left and right by turns
        let j = q as usize;
        let (c, t) = (axs[j] + (axs[j + 1] - axs[j]) * (q - j as f64), (axs[j] - axs[j + 1]).unit());
        let nrm = (v(0.0, 0.0, 1.0) - t * t[2]).unit();
        for mut o in if i % 2 != 0 { [-0.13, 0.05] } else { [-0.05, 0.13] } {
            o += rng.uniform(-0.03, 0.03);
            let rd = (nrm + v(o, 0.0, 0.0)).unit();
            let p = f.surface_point(c, rd, 9.0);
            if let Some(p) = p {
                locks.push(Box::new(nemean_lion::lock(
                    cfg,
                    p - rd * 0.35,
                    t * 0.8 + rd * rng.uniform(0.6, 0.85) + v(o * 3.0, 0.0, 0.0),
                    t * 0.5 + v(o * 3.0, 0.0, -0.55),
                    (1.7 + 0.6 * q) * rng.uniform(0.85, 1.2),
                    0.5 + 0.1 * q,
                    None,
                )));
            }
        }
    }
    for lk in &locks {
        f.add(lk, 0.16);
    }
    let (l, jaw) = head(cfg, &mut f, hc, hm, s);
    for sx in [-1.0, 1.0] {
        // cheek locks, over the join
        for j in 0..6 {
            let a = (-75.0 + 27.0 * j as f64).to_radians();
            f.add(
                nemean_lion::lock(
                    cfg,
                    l(sx * 1.3 * a.cos(), 0.35, 0.1 + 1.0 * a.sin()),
                    hm * v(sx * 0.75 * a.cos(), 0.85, 0.6 * a.sin() - 0.35),
                    v(0.0, 0.4, -0.7),
                    3.2,
                    0.78,
                    None,
                ),
                0.16,
            );
        }
    }
    for j in 0..5 {
        // forelock
        f.add(
            nemean_lion::lock(
                cfg,
                l(-0.5 + 0.25 * j as f64, -0.35, 1.35),
                hm * v(0.35 * (j as f64 - 2.0), 0.95, 0.3),
                v(0.0, 0.3, -0.5),
                2.7,
                0.66,
                None,
            ),
            0.16,
        );
    }
    for j in 0..5 {
        // beard, dripping
        f.add(
            nemean_lion::lock(
                cfg,
                jaw(-0.5 + 0.25 * j as f64, -1.9 + 0.4 * (j as f64 - 2.0).abs(), -1.25),
                v(0.1 * (j as f64 - 2.0), 0.25, -1.0),
                v(0.0, 0.5, -0.3),
                3.0 - 0.45 * (j as f64 - 2.0).abs(),
                0.62,
                None,
            ),
            0.18,
        );
    }
    if cfg.fdm {
        f.map(|_, d| d - 0.06);
    }
    let head_top = l(0.0, 0.2, 1.5)[2] - h; // -> info
    let base = textured_base(dd, Style::Earth, seed, cfg)?;
    let mut m = base.union(&scene(cfg, h, r_top, &land, seed)?).union(&f.to_solid()?);
    let parts = m.decompose();
    if parts.len() > 1 {
        m = largest(m);
    }
    let solid = m;
    Ok(Built { pieces: vec![("", solid)], info: vec![("head_top", head_top)] })
}

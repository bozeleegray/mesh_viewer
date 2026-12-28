//! Kappa, Small, 25 mm base: the river imp of Japanese folklore in the crouch of a sumo wrestler on a boulder in its
//! stream, one webbed palm planted on the rock, a bitten cucumber in the other fist, daring the next traveller to a bout.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, Pair, V3, basis, linspace, modulo, rot, smoothstep, v};
use crate::kits::limbs::limb;
use crate::kits::monster::num::FieldExt;
use crate::kits::sea::{Fall, Web, drape, strand, web};
use crate::mesh::largest;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{Ellipsoid, Field, Func, Prim, Sphere, Tube, add, smax, smin};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::Arc;

const WATER: f64 = 0.75;
const ROCK: f64 = 2.7;
/// Webbed hand or foot lying on a surface, with a hooked claw on every finger.
fn paw(cfg: &Cfg, f: &mut Field, c: V3, mm: M3, ll: f64, spread: f64, curl: f64, k: f64, heel: f64) {
    f.add(web(cfg, c, mm, Web { length: ll, fingers: 4, spread, heel, curl, sheet: 0.3, under: 0.6, bone: 0.42 }), k);
    let (r0, r1) = (cfg.pick(0.34, 0.46), cfg.pick(0.24, 0.42));
    for t in linspace(-spread, spread, 4) {
        let ln = ll * (1.0 - 0.14 * (t / spread).abs().powf(1.5)) - 0.1;
        let d = mm.0[0] * t.cos() + mm.0[1] * t.sin();
        let p = c + d * ln + mm.0[2] * (0.35 - curl * ln * ln);
        f.add(limb(&[p - d * 0.3, p + d * 0.35 + mm.0[2] * 0.12, p + d * 0.95 - mm.0[2] * 0.3], &[r0, r0, r1], 3), 0.05);
    }
}

/// Three webbed fingers and a thumb closed round a rod of radius rc through c along ax; palm: from rod to palm.
fn fist(cfg: &Cfg, f: &mut Field, c: V3, ax: V3, palm: V3, rc: f64) {
    let ax = ax.unit();
    let e0 = (palm - ax * palm.dot(ax)).unit();
    let e1 = ax.cross(e0);
    let r = cfg.pick(0.35, 0.44);
    f.add(Ellipsoid(c + e0 * (rc + 0.45), v(1.15, 0.95, 0.6), M3([ax, e1, e0])), 0.25);
    for z in [-0.8, 0.0, 0.8] {
        // tendons on the back of the hand
        f.add(
            limb(
                &[
                    c + e0 * (rc + 1.15) - e1 * 0.75 + ax * 0.4 * z,
                    c + e0 * (rc + 1.1) + ax * 0.9 * z,
                    c + e0 * (rc + 0.45) + e1 * 0.95 + ax * z,
                ],
                &[0.22, 0.27, 0.36],
                4,
            ),
            0.12,
        );
    }
    let arc = |z: f64, a0: f64, a1: f64, rad: f64, dz: f64| {
        linspace(a0, a1, 9)
            .enumerate()
            .map(|(i, a)| c + ax * (z + dz * i as f64 / 8.0) + (e0 * a.cos() + e1 * a.sin()) * (rc + rad))
            .collect::<Vec<_>>()
    };
    for (i, z) in [-0.85, 0.0, 0.85].into_iter().enumerate() {
        let p = arc(z, 0.35, 3.75 - 0.2 * (i as f64 - 1.0).abs(), 0.2, 0.12 * (i as f64 - 1.0));
        f.add(limb(&p, &[1.2, 1.1, 1.0, 1.18, 1.0, 0.98, 1.1, 0.9, 0.8].into_iter().map(|q| r * q).collect::<Vec<_>>(), 2), 0.06);
        let t = (p[p.len() - 1] - p[p.len() - 2]).unit();
        f.add(
            limb(
                &[p[p.len() - 1], p[p.len() - 1] + t * 0.8 - (p[p.len() - 1] - c).unit() * 0.1],
                &[0.32, cfg.pick(0.24, 0.38)],
                2,
            ),
            0.03,
        );
    }
    for z in [-0.42, 0.42] {
        // web between the fingers
        f.add(Tube::new(&arc(z, 0.4, 2.1, 0.02, 0.0), &vec![0.32; 9], false), 0.12);
    }
    let p = arc(1.25, -0.3, -2.1, 0.25, 0.4);
    f.add(limb(&p, &[r * 1.25, r * 1.2, r * 1.1, r, r, r * 1.1, r, r * 0.9, r * 0.75], 2), 0.1);
}

/// Carapace. c: centre, u: toward the neck, nr: outward from the back.
fn shell(cfg: &Cfg, c: V3, u: V3, nr: V3) -> impl Prim + 'static {
    let mm = M3([u.cross(nr), u, nr]);
    let (aa, bb, cc) = (4.35, 5.0, 3.5);
    let row = |x: f64, ys: &[f64]| ys.iter().map(|&y| [x, y]).collect::<Vec<_>>();
    let mut pts = row(0.0, &[3.75, 1.85, 0.0, -1.85, -3.75]);
    for s in [-1.0, 1.0] {
        pts.extend([[2.35, 2.75], [2.65, 0.92], [2.65, -0.92], [2.35, -2.75]].map(|[x, y]| [s * x, y]));
    }
    let fd = cfg.pick(1.0, 1.2);
    let fn_ = move |at: V3| {
        let V3([x, y, z]) = mm.inv(at - c);
        let rho = ((x / aa).powi(2) + (y / bb).powi(2)).sqrt() + 1e-06;
        // the scute it lies on, and the distance to the border of that
        let square = |[px, py]: [f64; 2]| (x - px).powi(2) + (y - py).powi(2);
        let mut i1 = 0;
        for j in 1..pts.len() {
            if square(pts[j]) < square(pts[i1]) {
                i1 = j;
            }
        }
        let m1 = square(pts[i1]);
        let others = pts.iter().enumerate().filter(|&(j, _)| j != i1);
        let e = others
            .map(|(_, &p)| (square(p) - m1) / (2.0 * (pts[i1][0] - p[0]).hypot(pts[i1][1] - p[1]) + 1e-6))
            .fold(9.0, f64::min);
        let inner = (0.85 - rho) * 4.4;
        let e = e.min(inner.max(0.0));
        let scute = 0.34 * smoothstep(0.0, 0.32, e)
            + 0.2 * (e / 1.1).clamp(0.0, 1.0)
            + 0.055 * (2.0 * PI * e / 0.4).sin() * smoothstep(0.2, 0.45, e);
        let keel = if i1 < 5 { 0.32 * (-(x / 0.3).powi(2)).exp() * smoothstep(0.1, 0.8, e) } else { 0.0 };
        let a = (x / aa).atan2(y / bb);
        let q = (modulo(a * 22.0 / (2.0 * PI), 1.0) - 0.5).abs() * 2.0 * PI / 22.0 * 4.6 * rho; // 0 on a joint
        let marg = (0.12 + 0.15 * smoothstep(0.0, 0.2, q)) * smoothstep(-0.02, -0.3, inner);
        let rel = (if inner > 0.0 { scute + keel } else { marg }) * fd;
        let dome = ((x / aa).powi(2) + (y / bb).powi(2) + (z.max(0.0) / cc).powi(2)).sqrt();
        let body = (dome - 1.0) * 3.4;
        let flare = 0.5 * (-((z - 0.15) / 0.5).powi(2)).exp(); // the rim turns outward
        let edge = 0.1 * (a * 11.0).cos().abs() * (-(z / 0.6).powi(2)).exp();
        smax(body - rel - flare + edge, -z - 0.55, 0.3) * 0.72
    };
    let e = V3::splat(6.0);
    Func(fn_, c - e, c + e)
}

/// Stream (flowing toward +x) parting round the boulder, and a gravel bank behind, as a height field.
struct River {
    r: f64,
    n1: Noise2,
    n2: Noise2,
}

impl River {
    fn new(r_top: f64, seed: u64) -> River {
        River { r: r_top - 0.25, n1: Noise2::new(2.6, seed), n2: Noise2::new(0.8, seed + 1) }
    }

    fn top(&self, x: f64, y: f64) -> f64 {
        let (n1, n2) = (&self.n1, &self.n2);
        let yy = y + 0.6;
        let r2 = (x * x + yy * yy).max(20.0);
        // stream function of flow round a cylinder
        let psi = yy * (1.0 - 0.8 * 6.4 * 6.4 / r2) + 0.35 * n1.at(0.5 * x, y);
        let w = WATER + 0.15 * (2.0 * PI * psi / 1.15).sin() + 0.05 * n2.at(0.5 * x, 1.5 * y);
        let s = r2.sqrt();
        let up = (-x / s).clamp(0.0, 1.0);
        let w = w + 0.55 * up * (-((s - 7.2) / 0.7).powi(2)).exp() * (1.0 + 0.35 * n2.at(x, y)); // water piling up on the rock
        let q = y - 7.6 + 0.35 * x + 0.03 * x * x + 0.5 * n1.at(x, y);
        let bank = smoothstep(-0.3, 1.0, q);
        let w = w * (1.0 - bank) + bank * (1.35 + 0.15 * n1.at(x + 7.0, y) + 0.12 * n2.at(x, y));
        let e = smoothstep(self.r + 0.1, self.r - 1.2, (x * x + y * y).sqrt()).powf(0.7);
        (w + 0.3) * e - 0.3
    }
}

fn boulder(hh: f64, seed: u64) -> impl Prim {
    let (n1, n2, n3) = (Noise3::new(3.2, seed), Noise3::new(1.1, seed + 1), Noise3::new(0.45, seed + 2));
    let fn_ = move |p: V3| {
        let (_x, y, z) = (p[0], p[1] + 0.6, p[2] - hh);
        let rough = 0.45 * n1.at(p) + 0.16 * n2.at(p) + 0.05 * n3.at(p);
        let a = y.atan2(p[0]);
        let side = ((p[0] / 1.07).powi(2) + (y / 0.98).powi(2)).sqrt() - (7.25 + 0.3 * (3.0 * a + 1.0).sin() - 0.2 * z);
        let strat = 0.14 * (2.4 * z + 1.2 * n1.at(p)).sin().abs(); // bedding planes
        let crack = 0.3 * (-(n1.at(v(p[0] + 9.0, p[1], p[2])) / 0.05).powi(2)).exp();
        let top = z - ROCK + 0.012 * (p[0] * p[0] + y * y);
        smax(side + rough + strat, top + 0.3 * rough, 0.9) * 0.8 + 0.6 * crack
    };
    Func(fn_, v(-9.0, -9.0, hh - 0.7), v(9.0, 8.6, hh + 3.6))
}

/// Knobbly cucumber from a (stalk) to b (flower end, or bitten off).
fn cucumber(cfg: &Cfg, f: &mut Field, a: V3, b: V3, r: f64, bite: bool, seed: f64, k: f64) {
    let (a, b) = (a, b);
    let (ax, ll) = ((b - a).unit(), (b - a).len());
    let bb = basis(ax, if ax[2].abs() < 0.8 { v(0.0, 0.0, 1.0) } else { v(0.0, 1.0, 0.0) });
    let m = (a + b) / 2.0 + bb.0[1] * 0.06 * ll;
    f.add(
        limb(
            &[a, a + (m - a) * 0.5 + bb.0[1] * 0.02 * ll, m, b],
            &[0.72 * r, r, 1.04 * r, if bite { 0.95 * r } else { 0.72 * r }],
            5,
        ),
        k,
    );
    f.add(limb(&[a - ax * 0.35 * r, a - ax * (r + 0.5) - bb.0[1] * 0.2], &[0.34, cfg.pick(0.31, 0.5)], 2), 0.1);
    for i in 0..(ll / 0.62) as usize {
        for j in 0..5 {
            let t = 2.0 * PI * (j as f64 + 0.5 * (i % 2) as f64) / 5.0 + 0.2 * seed;
            let o = a + ax * (0.5 + 0.62 * i as f64);
            if let Some(p) = f.surface_point(o + bb.0[1] * 0.05 * ll, bb.0[0] * t.cos() + bb.0[1] * t.sin(), 2.0 * r) {
                if (0.7 * r) < (p - o).len() && (p - o).len() < 1.2 * r {
                    f.add(Sphere(p, 0.21 * r), 0.06);
                }
            }
        }
    }
    if bite {
        for (t, z, w) in [(-2.0_f64, 0.75_f64, 0.9_f64), (-0.5, 0.95, 0.75), (1.0, 1.1, 0.7)] {
            // beak marks, deepest in front
            f.sub(Sphere(b + ax * z * r + (bb.0[0] * t.cos() + bb.0[1] * t.sin()) * (0.75 * r), w * r), 0.1);
        }
    }
}

/// Beaked imp's face. Local frame: -y forward, z up. Returns the local-to-world map.
fn head(cfg: &Cfg, f: &mut Field, c: V3, mm: M3, s: f64) -> impl Fn(f64, f64, f64) -> V3 {
    let pp = move |x: f64, y: f64, z: f64| c + mm * v(x, y, z) * s;
    let ee = |q: V3, r: V3, rr: Option<M3>| Ellipsoid(pp(q[0], q[1], q[2]), r * s, rr.map_or(mm, |rr| mm * rr));
    let diam = |x: f64, y: f64, z: f64| (mm * v(x, y, z)).unit();
    let mut ops = vec![
        add(ee(v(0.0, 0.15, 0.25), v(2.35, 2.3, 1.85), None), 0.6),
        add(ee(v(0.0, -0.7, -0.75), v(1.9, 1.6, 1.15), None), 0.6),
    ];
    for sx in [-1.0, 1.0] {
        // cheek brow
        ops.push(add(ee(v(sx * 1.45, -0.85, -0.75), v(0.8, 0.95, 0.75), None), 0.4));
        ops.push(add(ee(v(sx * 1.05, -1.35, 0.95), v(0.95, 0.75, 0.5), Some(rot(0.0, sx * -16.0, sx * 14.0))), 0.35));
    }
    f.apply_ops(&ops);
    // beak: two horny plates, parted, hooked at the tip
    f.add(ee(v(0.0, -2.15, -1.62), v(1.1, 1.35, 0.42), Some(rot(14.0, 0.0, 0.0))), 0.12);
    let upper = move |p: V3| {
        let V3([x, y, z]) = mm.inv((p - c) / s);
        let q = ((-1.2 - y) / 2.35).clamp(0.0, 1.3); // 0 at the root, 1 at the tip
        let ridge = -0.05 - 0.75 * q.powf(1.8) + 0.12 * (-(x / 0.22).powi(2)).exp();
        let wide = 1.5 * (1.02 - q.powf(2.4)).clamp(0.0, 1.0).sqrt() + 0.05;
        let top = z - (ridge + 0.35 - 0.62 * (x.abs() / 1.5).powi(2));
        // cutting edge, dropping into the hook
        let low = -0.92 - 0.55 * q.powi(5) - 0.12 * (2.2 * x).cos() * (1.0 - q) - z;
        smax(smax(top, low, 0.12), smax((x.abs() - wide) * 0.8, (-3.55 - y).max(y + 0.9), 0.15), 0.25) * 0.75 * s
    };
    f.add(Func(upper, c - V3::splat(4.4 * s), c + V3::splat(4.4 * s)), 0.07);
    f.add(
        limb(&[pp(0.0, -3.2, -0.75), pp(0.0, -3.62, -1.05), pp(0.0, -3.6, -1.6)], &[0.42 * s, 0.38 * s, cfg.pick(0.27, 0.4)], 3),
        0.15,
    );
    f.sub(ee(v(0.0, -2.3, -1.17), v(1.45, 1.35, 0.14), Some(rot(4.0, 0.0, 0.0))), 0.08); // gape
    f.add(limb(&[pp(0.0, -1.0, -1.2), pp(0.05, -2.2, -1.12), pp(0.1, -2.85, -1.2)], &[0.4, 0.42, 0.32], 3), 0.05); // tongue
    for sx in [-1.0, 1.0] {
        f.sub(limb(&[pp(sx * 0.42, -2.35, 0.2), pp(sx * 0.52, -2.05, 0.3)], &[0.15, 0.13], 2), 0.06); // nostril
        // grin
        f.sub(
            Tube::new(
                &[pp(sx * 1.3, -1.7, -1.15), pp(sx * 1.75, -1.35, -1.0), pp(sx * 2.0, -0.95, -0.6)],
                &[0.2, 0.17, 0.08],
                false,
            ),
            0.12,
        );
        // eye: ball, slit pupil, slanting lid, bag
        let (eo, r) = (pp(sx * 1.12, -1.72, 0.52), 0.68 * s);
        let ax = diam(sx * 0.42, -1.0, 0.05);
        f.sub(Sphere(eo + ax * 0.4 * r, 0.98 * r), 0.12);
        f.add(Sphere(eo, r), 0.0);
        let bb = basis(ax, mm.0[2]);
        let pl = diam(-sx * 0.42, -0.12, 1.0);
        let lid = move |p: V3| {
            let d = p - eo;
            let (q, hgt, dep) = (d.len(), pl.dot(d), ax.dot(d));
            smax(smax(q - r - 0.24, 0.3 * r - hgt, 0.12), -dep - 0.6 * r, 0.1)
        };
        f.add(Func(lid, eo - V3::splat(r) - V3::splat(0.4), eo + V3::splat(r) + V3::splat(0.4)), 0.05);
        let low = linspace(PI + 0.15, 2.0 * PI - 0.15, 10)
            .map(|t| eo + (ax * 0.42 + (bb.0[0] * t.cos() + bb.0[1] * t.sin()) * 0.9).unit() * (r + 0.03))
            .collect::<Vec<_>>();
        f.add(Tube::new(&low, &vec![0.18 * s; 10], false), 0.08);
        f.sub(Ellipsoid(eo + ax * r - bb.0[1] * 0.15 * r, v(0.13 * s, 0.4 * s, 0.3 * s), bb), 0.03);
    }
    pp
}

/// The sara: a lipped dish brim-full of water.
fn dish(f: &mut Field, pp: impl Fn(f64, f64, f64) -> V3, mm: M3, s: f64) -> V3 {
    let c = pp(0.0, 0.2, 1.95);
    let r0 = 1.72 * s;
    let fn_ = move |p: V3| {
        let V3([x, y, z]) = mm.inv(p - c);
        let q = (x * x + y * y).sqrt();
        let a = y.atan2(x);
        let lip = r0 + 0.35 * smoothstep(-0.5, 0.5, z) + 0.06 * (9.0 * a).cos();
        let water = 0.12 + 0.07 * (2.0 * PI * q / 0.85).cos() * (-q / 2.2).exp();
        let top = water * smoothstep(r0, r0 - 0.4, q) + 0.52 * (-((q - r0 - 0.08) / 0.27).powi(2)).exp();
        smax(q - lip, (z - top).max(-z - 1.1), 0.14) * 0.75
    };
    f.add(Func(fn_, c - V3::splat(3.2), c + V3::splat(3.2)), 0.06);
    c
}

fn scene(cfg: &Cfg, g: &mut Field, hh: f64, r_top: f64, seed: u64) {
    let mut rng = Rng::new(seed);
    let land = Arc::new(River::new(r_top, seed));
    let pp = |x: f64, y: f64, z: f64| v(x, y, hh + land.top(x, y) + z);
    let ground = land.clone();
    g.add(
        Func(move |p: V3| (p[2] - hh - ground.top(p[0], p[1])) * 0.85, v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, hh + 2.6)),
        0.0,
    );
    g.add(boulder(hh, seed + 4), 0.25);
    for (x, y, s) in [
        (-9.3, 1.8, 0.95),
        (-9.9, 0.2, 0.6),
        (9.3, -2.2, 0.9),
        (8.6, -4.6, 0.7),
        (-1.4, 9.9, 0.75),
        (1.6, 10.2, 0.6),
        (-8.3, 5.6, 0.7),
        (-0.2, 9.0, 0.5),
        (9.9, 2.9, 0.7),
    ] {
        g.add(
            Ellipsoid(pp(x, y, 0.05), v(1.15, 0.9, 0.7) * s, {
                let r = rng.uniforms(-15.0, 15.0, 2);
                rot(r[0], r[1], rng.uniform(0.0, 180.0))
            }),
            0.12,
        );
    }
    // basket of offered cucumbers on the bank
    let c = pp(4.3, 7.9, -0.15);
    let fd = cfg.pick(1.0, 1.25);
    let basket = move |p: V3| {
        let (x, y, z) = (p[0] - c[0], p[1] - c[1], p[2] - c[2]);
        let (q, a) = ((x * x + y * y).sqrt(), y.atan2(x));
        let rr = 1.55 + 0.2 * z;
        let weave = 0.15 * fd * (2.0 * PI * z / 0.9).sin() * (2.5 * (7.0 * a).sin()).tanh();
        let rim = 0.24 * (-((z - 1.75) / 0.2).powi(2)).exp();
        smax(smax(q - rr - weave - rim, z - 1.95, 0.12), -z - 0.4, 0.1) * 0.7
    };
    g.add(Func(basket, c - V3::splat(2.7), c + V3::splat(2.7)), 0.05);
    for (i, [x, y, z, a, t]) in
        [[-0.5_f64, -0.1_f64, 1.95_f64, 25.0_f64, 0.25_f64], [0.55, 0.0, 2.0, 40.0, 0.1], [0.1, 0.1, 2.75, -35.0, 0.15]]
            .into_iter()
            .enumerate()
    {
        let d = v(a.to_radians().cos(), a.to_radians().sin(), t) * 1.35;
        let o = c + v(x, y, z);
        cucumber(cfg, g, o - d, o + d, 0.56, false, i as f64, 0.03);
    }
    // cucumber floating by, ayu trout breaking the surface
    let o = pp(-6.6, -7.0, 0.12);
    cucumber(cfg, g, o + v(-1.5, 1.2, 0.0), o + v(1.4, -1.0, 0.1), 0.72, false, 5.0, 0.03);
    let o = pp(6.3, -7.2, 0.0);
    let t = v(0.85, 0.55, 0.0).unit();
    let n = v(-t[1], t[0], 0.0);
    let q = vec![
        o - t * 2.3 + v(0.0, 0.0, 0.75),
        o - t * 1.2 + v(0.0, 0.0, 0.75),
        o + v(0.0, 0.0, 0.45),
        o + t * 1.4 + v(0.0, 0.0, 0.0),
    ];
    g.add(limb(&q, &[0.42, 0.78, 0.8, 0.45], 5), 0.12);
    g.add(
        limb(
            &[o - t * 0.8 + v(0.0, 0.0, 1.2), o - t * 0.15 + v(0.0, 0.0, 1.85), o + t * 0.3 + v(0.0, 0.0, 1.0)],
            &[0.35, cfg.pick(0.31, 0.5), 0.35],
            3,
        ),
        0.15,
    );
    for sx in [-1.0, 1.0] {
        g.sub(Sphere(o - t * 2.0 + n * sx * 0.62 + v(0.0, 0.0, 1.0), 0.17), 0.03);
        for [w, up] in [[0.35, 1.0], [0.9, 0.8]] {
            // forked tail fan, lifted out of the water
            g.add(
                limb(
                    &[
                        o + t * 1.2 + v(0.0, 0.0, 0.15),
                        o + t * 1.9 + n * sx * 0.45 * w + v(0.0, 0.0, 0.5 * up),
                        o + t * (2.1 + 0.6 * w) + n * sx * w + v(0.0, 0.0, up),
                    ],
                    &[0.42, 0.34, cfg.pick(0.31, 0.48)],
                    3,
                ),
                0.2,
            );
        }
    }
    g.sub(limb(&[o - t * 3.0 + v(0.0, 0.0, 0.62), o - t * 2.3 + n * 0.45 + v(0.0, 0.0, 0.62)], &[0.1, 0.1], 2), 0.03);
    // reeds
    let rl = vec![cfg.pick(0.36, 0.52), cfg.pick(0.37, 0.52), cfg.pick(0.31, 0.48), cfg.pick(0.18, 0.43)];
    for [bx, by] in [[-6.6, 7.2], [-5.2, 8.3]] {
        for j in 0..5 {
            let a = 2.0 * PI * j as f64 / 5.0 + bx;
            let mut d = v(a.cos(), a.sin(), 0.0) * rng.uniform(0.9, 1.6);
            if (bx + 1.4 * d[0]).hypot(by + 1.4 * d[1]) > r_top - 0.6 || d[1] < -0.6 {
                d = d * 0.35;
            }
            let h = rng.uniform(4.0, 7.4);
            let b = pp(bx, by, -0.2) + d * 0.35;
            let w = d.cross(v(0.0, 0.0, 1.0)).unit() * 0.22;
            for sx in [-1.0, 1.0] {
                g.add(
                    limb(
                        &[
                            b + w * sx,
                            b + d * 0.3 + w * sx + v(0.0, 0.0, 0.5 * h),
                            b + d * 0.8 + w * 0.6 * sx + v(0.0, 0.0, 0.85 * h),
                            b + d * 1.5 + v(0.0, 0.0, h),
                        ],
                        &rl,
                        5,
                    ),
                    0.12,
                );
            }
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1713;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let mut rng = Rng::new(seed);
    let pp = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let grid = || Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, hh + 17.5), cfg.vox(0.07));
    let mut f = grid();
    // torso and plastron
    f.apply_ops(&vec![
        add(Ellipsoid(pp(0.0, 1.7, 5.3), v(3.1, 2.6, 2.3), M3::ID), 0.0),
        add(Ellipsoid(pp(0.0, 0.4, 6.6), v(3.05, 2.7, 2.7), rot(14.0, 0.0, 0.0)), 0.8),
        add(Ellipsoid(pp(0.0, 0.4, 9.0), v(3.0, 2.2, 2.0), rot(22.0, 0.0, 0.0)), 0.9),
    ]);
    // distance into the plastron, from its border
    let plastron = |p: V3| ((2.25 - 0.09 * (p[2] - hh - 7.0).powi(2) - p[0].abs()) * 0.9).min(-p[1] - 0.2).min(9.0);
    f.map(|p, d| {
        let (x, z) = (p[0], p[2] - hh);
        let rows = (modulo((z + 0.12 * x * x + 0.2) / 1.35, 1.0) - 0.5).abs() * 1.35;
        let groove = rows.min((x + 0.08 * (3.0 * z).sin()).abs());
        let plate = smoothstep(0.0, 0.3, plastron(p)) * (0.4 - 0.27 * smoothstep(0.24, 0.02, groove));
        if d.abs() < 1.2 { d - plate } else { d }
    });
    // limbs
    let mut sk = Vec::new();
    let mut legs = Pair([[V3::default(); 2]; 2]);
    for sx in [-1.0, 1.0] {
        let (hip, kn, an) = (pp(sx * 1.7, 1.5, 4.6), pp(sx * 5.0, -2.3, 6.5), pp(sx * 4.3, -1.4, 3.5));
        legs[sx] = [kn, an];
        sk.push(add(limb(&[hip, (hip + kn) / 2.0 + v(sx * 0.2, 0.1, 0.1), kn], &[1.7, 1.55, 0.95], 5), 0.5));
        sk.push(add(Sphere(kn + v(sx * 0.1, -0.2, 0.15), 0.98), 0.25));
        sk.push(add(
            limb(&[kn, (kn + an) / 2.0 + v(0.0, 0.5, 0.0), an, an + v(sx * 0.1, -0.5, -0.5)], &[0.9, 1.0, 0.62, 0.65], 5),
            0.25,
        ));
    }
    let (s_r, e_r, w_r) = (pp(-2.7, 0.3, 9.6), pp(-5.6, -1.2, 7.7), pp(-5.5, -3.7, 9.2));
    let (s_l, e_l, w_l) = (pp(2.7, 0.3, 9.6), pp(3.7, -2.6, 7.5), pp(1.6, -4.4, ROCK + 1.25));
    for [a, b, c] in [[s_r, e_r, w_r], [s_l, e_l, w_l]] {
        sk.push(add(Sphere(a, 1.25), 0.6));
        sk.push(add(limb(&[a, (a + b) / 2.0, b], &[1.1, 0.95, 0.68], 5), 0.3));
        sk.push(add(Sphere(b + (b - (a + c) / 2.0).unit() * 0.2, 0.68), 0.2));
        sk.push(add(limb(&[b, b + (c - b) * 0.35, c], &[0.7, 0.86, 0.52], 5), 0.2));
    }
    f.apply_ops(&sk);
    // wet, warty skin on back, arms and legs, but not on the plastron
    let n1 = Noise3::new(0.62, seed);
    f.map(|p, d| {
        let warty = d.abs() < 0.5 && !(plastron(p) > -0.2 && p[0].abs() < 2.6);
        if warty { d - 0.17 * (n1.at(p) - 0.12).clamp(0.0, 1.0) } else { d }
    });
    // shell
    let u = v(0.0, -0.42, 0.91).unit();
    let nr = v(0.0, 0.91, 0.42).unit();
    let sc = pp(0.0, 2.75, 7.7);
    f.add(shell(cfg, sc, u, nr), 0.08);
    // the stream and the boulder
    let mut g = grid();
    scene(cfg, &mut g, hh, r_top, seed);
    let top_at = |x: f64, y: f64| g.surface_point(pp(x, y, 1.0), v(0.0, 0.0, 1.0), 4.0).ok_or("nothing to stand on");
    // feet, planted hand
    for sx in [-1.0, 1.0] {
        let a = (-90.0 + sx * 24.0_f64).to_radians();
        let p = legs[sx][1];
        let q = top_at(p[0] + sx * 0.1, p[1] - 0.5)?;
        let d = (top_at(p[0] + 2.4 * a.cos(), p[1] - 0.5 + 2.4 * a.sin())? - q).unit();
        let ss = v(0.0, 0.0, 1.0).cross(d).unit();
        paw(cfg, &mut f, q + v(0.0, 0.0, 0.18), M3([d, ss, d.cross(ss)]), 3.3, 0.6, 0.0, 0.3, 0.75);
    }
    let q = top_at(w_l[0], w_l[1] - 0.15)?;
    let d = v(-0.12, -1.0, -0.22).unit();
    let ss = v(0.0, 0.0, 1.0).cross(d).unit();
    f.add(limb(&[w_l, q + v(0.0, 0.0, 0.45)], &[0.56, 0.68], 2), 0.2);
    paw(cfg, &mut f, q + v(0.0, 0.0, 0.2), M3([d, ss, d.cross(ss)]), 2.75, 0.75, 0.02, 0.25, 0.6);
    f.zip(&g, |_, d, e| smin(d, e, 0.07));
    drop(g);

    // head
    let (s, hc, hm) = (1.12, pp(0.1, -1.7, 11.9), rot(-9.0, 4.0, -12.0));
    f.add(limb(&[pp(0.0, 0.6, 9.6), pp(0.0, -0.6, 11.0)], &[1.75, 1.55], 3), 0.4);
    for i in 0..3 {
        // wrinkles of the neck
        let o = pp(0.0, 0.2 - 0.3 * i as f64, 10.0 + 0.4 * i as f64);
        let pts = linspace(-1.2, 1.2, 11).map(|t| f.surface_point(o, v(t.sin(), -t.cos(), -0.35), 2.6)).collect::<Vec<_>>();
        let pts = pts.into_iter().flatten().collect::<Vec<_>>();
        if pts.len() > 4 {
            f.sub(Tube::new(&pts, &vec![0.13; pts.len()], false), 0.15);
        }
    }
    let ll = head(cfg, &mut f, hc, hm, s);
    // hair: wet locks from under the dish, two rows; then the dish over their roots
    let base_f = Field { d: f.d.clone(), ..f.like() };
    let tip = cfg.pick(0.18, 0.47);
    for (row, n) in [22, 19].into_iter().enumerate() {
        for j in 0..n {
            let a = 2.0 * PI * (j as f64 + 0.5 * row as f64) / n as f64 + rng.uniform(-0.06, 0.06);
            let d = v(a.sin(), a.cos(), 0.0); // 0 at the back
            let fr = smoothstep(-0.35, -0.85, d[1]);
            let ln = (3.9 * (1.0 - fr) + 2.0 * fr) * (1.0 - 0.25 * row as f64) * rng.uniform(0.85, 1.15);
            let Some(p) = base_f.surface_point(ll(0.0, 0.2, 0.6), hm * (d * 1.35 + v(0.0, 0.0, 1.0)).unit(), 4.0) else {
                continue;
            };
            let pts = drape(
                &base_f,
                p,
                hm * (d + v(0.9 * fr * (d[0] + 0.12).signum(), 0.0, 0.1)),
                ln,
                0.2 + 0.2 * row as f64,
                Fall { sag: 0.5, steps: 7, wave: 0.12, phase: rng.uniform(0.0, 6.0) },
            );
            f.add(strand(&pts, rng.uniform(0.36, 0.48) * cfg.pick(1.0, 1.15), tip), 0.04);
        }
    }
    let dc = dish(&mut f, ll, rot(-1.0, 1.0, -12.0), s); // held level, whatever the head does: spilt water is lost strength
    let head_top = dc[2] + 0.6 - hh;
    // waterweed trailing from the lower rim of the shell
    for j in 0..15 {
        let a = -0.8 + 1.6 * j as f64 / 14.0;
        let o = sc + v(1.0, 0.0, 0.0) * (4.75 * a.sin() * 0.86) - u * 5.0 * a.cos() + nr * 0.15;
        let pts = drape(
            &base_f,
            o + u * 0.3,
            (nr * 0.35 - u).unit(),
            rng.uniform(1.6, 3.4),
            0.24,
            Fall { sag: 0.7, steps: 8, wave: 0.3, phase: 2.0 * j as f64 },
        );
        f.add(strand(&pts, rng.uniform(0.32, 0.46) * cfg.pick(1.0, 1.2), tip), 0.1);
    }

    // cucumber and the fist that holds it
    let ax = v(0.22, -0.3, 1.0).unit();
    let c = pp(-5.2, -4.75, 9.9);
    cucumber(cfg, &mut f, c - ax * 1.9, c + ax * 3.5, 0.8, true, 3.0, 0.03);
    fist(cfg, &mut f, c, ax, w_r - c, 0.8);
    f.add(limb(&[w_r, w_r + (c - w_r) * 0.3], &[0.56, 0.66], 2), 0.25);
    f.floor(hh - 0.5);
    f.within(r_top - 0.25);
    f.map(|_, d| d - cfg.pick(0.05, 0.12));
    f.floor(hh - 0.5);
    f.within(r_top - 0.25);
    f.fill_voids();
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    let m = base.union(&f.to_solid()?);
    let m = largest(m);
    figure(if cfg.draft { m } else { m.simplify(0.005) }, &[("head_top", head_top)])
}

//! Darkmantle, Small, 25 mm base: a cave hunter flung open like an umbrella, beak and suckers towards its prey, clinging
//! to a broken stone spire. Folded up, its mantle passes for a stalactite.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::UP;
use crate::geom::{M3, V3, basis, linspace, modulo, rot, v};
use crate::kits::common::smoothstep;
use crate::kits::limbs::limb;
use crate::kits::membrane::polyline;
use crate::kits::monster::num::arclen;
use crate::kits::parts::HardUnion;
use crate::kits::skin::{Spot, Swept, Web};
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::sdf::{Cone, Ellipsoid, Field, Func, Op, Prim, Ring, Sphere, Tube, add, smax, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

fn bend(pts: &[V3]) -> Vec<V3> {
    spline(pts, 14)
}

/// The umbrella: a hub with its mouth facing out along `ax`, and eight arms round it. Angles run from the top.
struct Umbrella {
    hub: V3,
    ax: V3,
    e1: V3,
    e2: V3,
    /// The arms, clockwise from the top: angle and curve.
    paths: Vec<(i32, Vec<V3>)>,
}

impl Umbrella {
    fn new(hh: f64) -> Umbrella {
        let ax = v(0.0, -0.93, -0.36).unit();
        let e1 = (UP - ax * ax[2]).unit();
        let e2 = e1.cross(ax);
        let e2 = if e2[0] < 0.0 { -e2 } else { e2 };
        let mut u = Umbrella { hub: v(0.0, -0.4, hh + 10.6), ax, e1, e2, paths: Vec::new() };
        let w = |x: f64, y: f64, z: f64| v(x, y, hh + z);
        for a in [38, 78, 120, 160, -160, -120, -78, -38_i32] {
            let sx = a.signum() as f64;
            let k = if sx > 0.0 { 0.45 } else { 0.0 }; // the two sides are not mirror images
            let p = |deg: f64, rho: f64, h: f64| u.at(deg, rho, h);
            let path = match a.abs() {
                38 => bend(&[
                    p(sx * 38.0, 1.3, 0.2),
                    p(sx * 42.0, 3.8, 0.5),
                    p(sx * 45.0, 6.8, 1.0 + k),
                    p(sx * 46.0, 9.0, 2.4 + k),
                    p(sx * 40.0, 9.9, 4.2),
                ]),
                78 => bend(&[
                    p(sx * 78.0, 1.3, 0.2),
                    p(sx * 80.0, 3.9, 0.6),
                    p(sx * 82.0, 6.8, 1.4),
                    p(sx * 81.0 + 4.0 * k, 9.3, 2.6),
                    p(sx * 74.0, 10.4 - k, 4.0),
                ]),
                120 => bend(&[
                    p(sx * 120.0, 1.3, 0.2),
                    p(sx * 119.0, 3.6, 0.9),
                    p(sx * 117.0, 6.2, 2.2),
                    p(sx * 113.0, 8.2, 3.4 - k),
                    w(sx * 9.2, -5.6 - k, 4.6),
                ]),
                _ => bend(&[
                    p(sx * 160.0, 1.3, 0.2),
                    p(sx * 158.0, 3.2, 1.0),
                    w(sx * 2.9, -3.2, 5.4),
                    w(sx * 3.4, -2.8 + k, 2.9),
                    w(sx * 4.8, -4.4, 1.2),
                    w(sx * 6.4, -4.4 - k, 1.0),
                ]),
            };
            u.paths.push((a, path));
        }
        u
    }

    fn at(&self, deg: f64, rho: f64, h: f64) -> V3 {
        let a = deg.to_radians();
        self.hub + (self.e1 * a.cos() + self.e2 * a.sin()) * rho + self.ax * h
    }
}

/// Arms, webbing and suckers. Returns the suckers, which go on last.
fn arms(cfg: &Cfg, ops: &mut Vec<Op>, arms: &Umbrella) -> Vec<(V3, V3, f64)> {
    let mut late = Vec::new();
    let tip = cfg.pick(0.32, 0.55);
    for (_, qq) in &arms.paths {
        let k = linspace(0.0, 1.0, qq.len()).collect::<Vec<_>>();
        let r = k.iter().copied().map(|tt| (1.08 - 0.86 * tt.powf(0.8)).max(tip)).collect::<Vec<_>>();
        for i in (0..qq.len() - 1).step_by(8) {
            ops.push(add(
                Tube::new(&qq[i..(i + 9).min(qq.len())], &r[i..(i + 9).min(qq.len())], true),
                if i == 0 { 0.25 } else { 0.04 },
            ));
        }
        // two staggered rows of suckers on the inner face
        let s = arclen(qq);
        let (mut x, mut j) = (1.3, 0);
        while x < s[s.len() - 1] - 0.35 {
            let i = s.partition_point(|&a| a < x).clamp(1, qq.len() - 2);
            let t = (qq[i + 1] - qq[i - 1]).unit();
            let inn = arms.ax * 1.0 - (qq[i] - arms.hub).unit() * 0.25;
            let inn = (inn - t * inn.dot(t)).unit();
            let sd = t.cross(inn);
            let d = (inn + sd * (if j % 2 == 1 { 0.62 } else { -0.62 })).unit();
            let q = (0.6 * r[i]).max(cfg.pick(0.27, 0.46));
            late.push((qq[i] + d * r[i] * 0.92, d, q));
            x += q * cfg.pick(1.75, 2.1);
            j += 1;
        }
    }
    let th = cfg.pick(0.4, 0.58);
    for (i, pair) in arms.paths.windows(2).enumerate() {
        let [(a, aa), (b, bb)] = pair else { unreachable!() };
        let f = match (a.abs(), b.abs()) {
            (160, 160) => 0.30,
            (160, _) | (_, 160) => 0.52,
            _ => 0.66,
        };
        // the inner part of an arm, from the hub
        let cut = |q: &[V3]| {
            let mut c = vec![arms.hub + arms.ax * 0.2];
            c.extend(&q[..((q.len() as f64 * f) as usize).max(4)]);
            polyline(&c)
        };
        ops.push(add(Web::new(cut(aa), cut(bb), th, 0.75, -arms.ax, 0.22, 40 + i as u64), 0.12));
    }
    late
}

/// Mantle: a stalactite. Runs of flowstone down its length, growth bands and hanging drips.
fn mantle(cfg: &Cfg, ops: &mut Vec<Op>, arms: &Umbrella, hh: f64, seed: u64) {
    let vv = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let (n1, n2) = (Noise3::new(1.5, seed), Noise3::new(0.5, seed + 1));
    let stone = move |Spot { t, s, phi, r, q }: Spot| {
        let a = n1.at(v(q[0], q[1], q[2] * 0.45));
        let run = (3.5 * phi + 1.5 * a).sin().abs(); // flowstone ribs
        let band = 0.5 + 0.5 * (4.2 * s + 1.6 * (2.0 * phi).sin() + 1.2 * a).sin();
        let fade = smoothstep(0.1, 0.25, t);
        (0.32 * run.powf(1.5) - 0.13 + 0.13 * band.powi(3)) * (r / 1.6).clamp(0.3, 1.1) * fade + 0.05 * n2.at(q)
    };
    ops.push(add(
        Swept::new(
            &[
                arms.hub - arms.ax * 0.2,
                vv(0.0, 1.2, 11.7),
                vv(0.0, 2.7, 13.6),
                vv(0.1, 3.9, 16.2),
                vv(0.35, 4.6, 18.8),
                vv(0.3, 4.9, 21.0),
                vv(0.0, 4.7, 22.8),
            ],
            &[2.1, 2.75, 3.0, 2.35, 1.4, 0.8, cfg.pick(0.36, 0.55)],
            v(0.0, 1.0, 0.3),
            stone,
        ),
        0.35,
    ));
    for sx in [-1.0, 1.0] {
        // side fins, laid back along the mantle
        let aa = polyline(&bend(&[vv(sx * 1.6, 3.4, 15.0), vv(sx * 3.1, 4.4, 16.4), vv(sx * 3.9, 5.7, 19.2)]));
        let bb = polyline(&bend(&[vv(sx * 1.6, 3.4, 15.0), vv(sx * 1.6, 4.4, 17.6), vv(sx * 1.0, 5.0, 20.2)]));
        ops.push(add(Web::new(aa, bb, cfg.pick(0.44, 0.6), 0.3, v(0.0, 1.0, 0.0), 0.2, (60.0 + sx) as u64), 0.2));
        ops.push(add(
            Tube::new(
                &bend(&[vv(sx * 1.6, 3.4, 15.0), vv(sx * 3.1, 4.4, 16.4), vv(sx * 3.9, 5.7, 19.2)]),
                &linspace(0.62, cfg.pick(0.36, 0.55), 29).collect::<Vec<_>>(),
                true,
            ),
            0.1,
        ));
    }
}

/// Eyes over the rim of the umbrella, and the beak in its ring of lips at the hub.
fn face(cfg: &Cfg, f: &mut Field, arms: &Umbrella, hh: f64) {
    let vv = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let mut ops = Vec::new();
    for sx in [-1.0, 1.0] {
        let c = vv(sx * 1.55, -0.75, 13.4);
        let d = v(sx * 0.42, -1.0, 0.18).unit();
        let mm = basis(d, v(0.0, 0.0, 1.0));
        ops.push(add(Ellipsoid(c - d * 0.35, v(1.2, 1.2, 1.15), M3::ID), 0.45));
        ops.push(sub(Sphere(c + d * 0.85, 0.72), 0.12));
        ops.push(add(Sphere(c + d * 0.28, 0.82), 0.03));
        let rr = cfg.pick(0.27, 0.42);
        let ll = |x: f64, y: f64, z: f64| c + mm * v(x, y, z);
        // heavy upper lid
        ops.push(add(
            limb(
                &[ll(-1.0, 0.05, 0.45), ll(-0.55, 0.72, 0.75), ll(0.25, 0.85, 0.75), ll(1.0, 0.25, 0.4)],
                &[rr, rr * 1.7, rr * 1.7, rr],
                5,
            ),
            0.1,
        ));
        ops.push(add(
            limb(&[ll(-0.95, -0.1, 0.5), ll(-0.3, -0.78, 0.72), ll(0.55, -0.72, 0.68), ll(1.0, 0.1, 0.4)], &[rr, rr, rr, rr], 5),
            0.08,
        ));
        if !cfg.fdm {
            // bar pupil
            ops.push(sub(
                HardUnion(
                    [-0.4_f64, -0.2, 0.0, 0.2, 0.4]
                        .into_iter()
                        .map(|x| {
                            Box::new(Ellipsoid(ll(x, -0.02, 1.08), v(0.16, 0.15 - 0.09 * x.abs(), 0.2), mm)) as Box<dyn Prim>
                        })
                        .collect(),
                ),
                0.03,
            ));
        }
    }
    let (h, a) = (arms.hub, arms.ax);
    ops.push(sub(Ellipsoid(h + a * 1.6, v(1.35, 1.35, 1.35), M3::ID), 0.2));
    for i in 0..12 {
        // folded lips
        let g = 2.0 * PI * i as f64 / 12.0;
        let d = arms.e1 * g.cos() + arms.e2 * g.sin();
        ops.push(add(
            limb(&[h + d * 1.75 + a * 0.2, h + d * 1.5 + a * 1.05, h + d * 1.0 + a * 1.25], &[0.42, 0.44, 0.32], 3),
            0.1,
        ));
    }
    let tip = cfg.pick(0.24, 0.5);
    for (sg, ln, w) in [(1.0, 2.3, 0.85), (-1.0, 1.75, 0.7)] {
        // beak: the upper half hooks over the lower
        let b = h + arms.e1 * sg * 0.55 + a * 0.2;
        ops.push(add(
            limb(
                &[
                    b,
                    b + a * ln * 0.55 + arms.e1 * sg * 0.12,
                    b + a * ln - arms.e1 * sg * 0.42,
                    b + a * (ln + 0.22) - arms.e1 * sg * 0.85,
                ],
                &[w, w * 0.82, w * 0.5, tip],
                5,
            ),
            0.06,
        ));
    }
    f.apply_ops(&ops);
}

/// Stalagmite: stacked drip rings, each lapped over the last, on a splayed foot.
fn spike(cfg: &Cfg, ops: &mut Vec<Op>, x: f64, y: f64, h: f64, r: f64, hh: f64, seed: u64) {
    let (n1, turn, thick) = (Noise3::new(0.9, seed), seed as f64, cfg.pick(0.34, 0.55));
    let fn_ = move |p: V3| {
        let (dx, dy, z) = (p[0] - x - 0.05 * (p[2] - hh) * turn.sin(), p[1] - y, p[2] - hh);
        let a = dy.atan2(dx);
        let t = (z / h).clamp(0.0, 1.0);
        let n = n1.at(p);
        let ring = modulo((z + 0.18 * (3.0 * a + turn).sin() + 0.12 * n) / 0.85, 1.0);
        let rr = r * (1.0 - t).powf(0.8) * 0.86 + thick + 0.1 * (PI * ring).sin().powf(0.8) + 0.5 * r * (-z.max(0.0) / 0.5).exp();
        let rr = rr + 0.09 * (6.0 * a + 2.0 * n).sin() * (1.0 - t);
        ((dx * dx + dy * dy).sqrt() - rr).max(z - h) * 0.7
    };
    let m = r * 1.7 + 0.8;
    ops.push(add(Func(fn_, v(x - m, y - m, hh - 0.4), v(x + m, y + m, hh + h + 0.4)), 0.15));
}

/// The broken spire it clings to: flowstone curtains, ledges and a snapped top.
fn spire(hh: f64, seed: u64) -> impl Prim {
    let c = v(0.0, 1.6, hh);
    let (n1, n2) = (Noise3::new(1.6, seed + 3), Noise3::new(0.5, seed + 4));
    let fn_ = move |p: V3| {
        let (x, y, z) = (p[0] - c[0], p[1] - c[1], p[2] - c[2]);
        let (r, a) = ((x * x + y * y).sqrt(), y.atan2(x));
        let (n, m) = (n1.at(v(p[0], p[1], p[2] * 0.6)), n2.at(p));
        let lap = modulo((z + 0.3 * n + 0.2 * (3.0 * a).sin()) / 1.7, 1.0);
        let rr = 2.0 + 1.9 * (-z.max(0.0) / 1.8).exp() + 0.26 * (PI * lap.powf(0.7)).sin().powf(0.9);
        let rr = rr + 0.36 * (5.0 * a + 1.2 * n).sin().abs().powf(1.2) - 0.1 + 0.05 * m;
        smax(r - rr, z - 9.3 - 0.25 * x + 0.3 * n, 0.15) * 0.7
    };
    Func(fn_, c - v(5.4, 5.4, 0.4), c + v(5.4, 5.4, 10.6))
}

fn floor(hh: f64, r_top: f64, seed: u64, pool: [f64; 2]) -> impl Prim {
    let (nz, fine, big) = (Noise3::new(2.2, seed + 5), Noise3::new(0.5, seed + 6), Noise3::new(4.5, seed + 7));
    let fn_ = move |p: V3| {
        let n = nz.at(v(p[0], p[1], p[2] * 0.0));
        let h = 0.5 + 0.22 * n + 0.06 * fine.at(v(p[0], p[1], p[2] * 0.0))
            - 0.3 * (1.0 - big.at(v(p[0], p[1], p[2] * 0.0)).abs() / 0.05).clamp(0.0, 1.0);
        let q = (((p[0] - pool[0]) / 3.1).powi(2) + ((p[1] - pool[1]) / 2.1).powi(2)).sqrt() + 0.14 * n;
        let w = smoothstep(0.95, 1.12, q);
        let ring = 0.07 * (11.0 * q).sin() * smoothstep(1.0, 0.7, q); // rings from a falling drop
        let h = h * w + (0.3 + ring) * (1.0 - w) + 0.12 * (-((q - 1.15) / 0.1).powi(2)).exp();
        (p[2] - hh - h * ((r_top - 0.25 - (p[0] * p[0] + p[1] * p[1]).sqrt()) / 1.1).clamp(0.0, 1.0).powf(0.6)) * 0.75
    };
    Func(fn_, v(-r_top, -r_top, hh - 0.5), v(r_top, r_top, hh + 1.6))
}

/// Smaller stalagmites, a dropped torch still burning, cave mushrooms, stones.
fn litter(cfg: &Cfg, ops: &mut Vec<Op>, hh: f64, seed: u64) {
    for (i, [x, y, h, r]) in
        [[-7.6, 4.4, 5.6, 1.35], [-9.3, 1.6, 2.7, 0.85], [-5.4, 7.6, 3.4, 1.0], [7.9, 4.6, 4.2, 1.15], [6.0, 7.4, 2.4, 0.8]]
            .into_iter()
            .enumerate()
    {
        spike(cfg, ops, x, y, h, r, hh, seed + 20 + i as u64);
    }
    let (a, b) = (v(-1.0, -10.0, hh + 0.85), v(-6.6, -7.6, hh + 1.15)); // torch
    let e = (b - a).unit();
    ops.push(add(limb(&[a, b], &[0.44, 0.54], 3), 0.05));
    for t in [0.72, 0.8, 0.88, 0.96] {
        ops.push(add(Ring(a + (b - a) * t, (e + v(0.0, 0.0, 0.25)).unit(), 0.55, 0.24), 0.06));
    }
    let rt = cfg.pick(0.27, 0.5);
    for (d, ln, r) in [
        (v(-0.55, 0.15, 1.0), 2.5, 0.62),
        (v(-1.0, 0.3, 0.75), 2.0, 0.52),
        (v(-0.35, -0.55, 0.8), 1.7, 0.46),
        (v(-0.6, 0.8, 0.6), 1.6, 0.46),
    ] {
        let d = d.unit();
        let p = b + e * 0.2;
        ops.push(add(
            limb(&[p, p + d * ln * 0.45 + v(0.18, 0.0, 0.0), p + d * ln + v(-0.1, 0.0, 0.25)], &[r, r * 0.95, rt], 5),
            0.12,
        ));
    }
    for [x, y, h, r] in [[9.0, -0.6, 1.7, 0.95], [8.6, 0.9, 1.1, 0.65]] {
        // mushrooms
        let p = v(x, y, hh + 0.1);
        ops.push(add(limb(&[p, p + v(0.1, 0.0, h)], &[0.5, 0.42], 3), 0.1));
        ops.push(add(Ellipsoid(p + v(0.1, 0.0, h + 0.15), v(r, r, r * 0.66), M3::ID), 0.05));
        ops.push(sub(Ellipsoid(p + v(0.1, 0.0, h - r * 0.6), v(r * 0.88, r * 0.88, r * 0.55), M3::ID), 0.06));
        ops.push(add(limb(&[p, p + v(0.1, 0.0, h)], &[0.5, 0.42], 3), 0.05));
    }
    for (x, y, q) in [(9.4, -3.0, 0.6), (-9.8, -2.6, 0.7), (-9.2, -4.0, 0.42), (1.6, 9.8, 0.7), (0.2, 10.3, 0.42)] {
        ops.push(add(Ellipsoid(v(x, y, hh + 0.6), v(q * 1.25, q, q * 0.85), rot(6.0, 0.0, x * 25.0)), 0.06));
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 2077;
    let diam = 25.0;
    let (rr, hh, r_top) = base_dims(diam);
    let mut f = Field::new(v(-rr + 0.1, -rr + 0.1, hh - 0.7), v(rr - 0.1, rr - 0.1, hh + 24.5), cfg.vox(0.1));
    let umbrella = Umbrella::new(hh);
    let mut ops = Vec::new();
    ops.push(add(Ellipsoid(umbrella.hub, v(2.2, 1.7, 2.2), M3::ID), 0.0));
    mantle(cfg, &mut ops, &umbrella, hh, seed);
    let late = arms(cfg, &mut ops, &umbrella);
    f.apply_ops(&ops);
    face(cfg, &mut f, &umbrella, hh);
    let mut ops = Vec::new();
    for (p, d, q) in late.iter().copied() {
        // suckers: a low stub with a dished face
        ops.push(add(Cone(p - d * q * 0.5, p + d * q * 0.35, q * 0.85, q), 0.05));
    }
    if !cfg.fdm {
        for (p, d, q) in late.iter().copied() {
            if q > 0.3 {
                ops.push(sub(Sphere(p + d * q * 1.62, q * 0.72), 0.04));
            }
        }
    }
    f.apply_ops(&ops);
    let mut ops = Vec::new();
    ops.push(add(spire(hh, seed), 0.12));
    ops.push(add(floor(hh, r_top, seed, [4.2, -8.0]), 0.12));
    litter(cfg, &mut ops, hh, seed);
    f.apply_ops(&ops);
    f.map(|_, d| d - cfg.pick(0.02, 0.07)); // grow thin edges over the minimum feature
    f.floor(hh - 0.5);
    f.map(|p, d| if p[2] < hh + 1.0 { d.max(p[0].hypot(p[1]) - (r_top - 0.2)) } else { d.max(p[0].hypot(p[1]) - (rr - 0.05)) });
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    let out = base.union(&f.to_solid()?);
    let fig_top = out.bounding_box().map_or(0.0, |b| b.max()[2]) - hh;
    figure(out, &[("fig_top", fig_top)])
}

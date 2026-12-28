//! Quaggoth (#1073), Medium, 25 mm base: a shaggy pale brute of the Underdark, half climbed down from a rock spire.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{interp, linspace, rot, v, M3, V3};
use crate::kits::monster::abominable_yeti;
use crate::kits::loft::muscle;
use crate::kits::monster::loft::{cord, lock, Loft};
use crate::kits::monster::num::{arange, smoothstep, FieldExt};
use crate::kits::place::Local;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Sphere};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;

const DIAM: f64 = 25.0;
const DOWN: V3 = v(0.0, 0.0, -1.0);

/// Hooked claw from e along t, curling toward `bend`.
fn claw(cfg: &Cfg, f: &mut Field, e: V3, t: V3, bend: V3, r: f64, l: f64) {
    f.add(cord(&[e - t * 0.2, e + t * 0.45 * l, e + (t + bend * 0.45).unit() * l], &[r, r * 0.85, cfg.pick(0.2, 0.46)]), 0.06);
}

/// Four thick fingers and a thumb round the palm centre c. curl: bend of the finger joints in degrees.
fn hand(cfg: &Cfg, f: &mut Field, wr: V3, c: V3, fwd: V3, palm: V3, s: f64, curl: &[f64; 2], spread: f64, thumb: f64, l_claw: f64) {
    let fwd = fwd.unit();
    let pn = (palm - fwd * palm.dot(fwd)).unit();
    let sd = pn.cross(fwd);
    f.add(Cone(wr, c, 1.25 * s, 1.35 * s), 0.5);
    f.add(Ellipsoid(c, v(1.95, 1.0, 1.7) * s, M3([sd, pn, fwd])), 0.5);
    let finger = |o: V3, d: V3, seg: &[f64; 2], r: f64, cu: &[f64; 2], f: &mut Field| {
        let (mut p, mut a) = (o, 0.0);
        for (i, (l, b)) in seg.iter().zip(cu).enumerate() {
            a += b.to_radians();
            let q = p + (d * a.cos() + pn * a.sin()) * *l * s;
            f.add(Cone(p, q, r * s, r * s * 0.94), if i == 0 { 0.25 } else { 0.1 });
            f.add(Sphere(q - pn * 0.1 * s, r * s * 1.06), 0.08);
            p = q;
        }
        claw(cfg, f, p, d * a.cos() + pn * a.sin(), pn, (0.52 * s).max(0.4), l_claw);
    };
    for i in 0..4 {
        let u = i as f64 - 1.5;
        finger(
            c + sd * u * 0.98 * s + fwd * 1.1 * s,
            (fwd + sd * spread * u).unit(),
            if i == 1 || i == 2 { &[1.75, 1.35] } else { &[1.5, 1.2] },
            0.7,
            curl,
            f,
        );
    }
    finger(
        c + sd * thumb * 1.5 * s - fwd * 0.3 * s,
        (fwd * 0.6 + sd * thumb).unit(),
        &[1.3, 1.1],
        0.72,
        &[curl[0] * 0.6, curl[1] * 0.7],
        f,
    );
}

fn foot(cfg: &Cfg, f: &mut Field, an: V3, c: V3, yaw: f64, s: f64) {
    let a = yaw.to_radians();
    let (ff, ss, up) = (v(a.sin(), -a.cos(), 0.0), v(a.cos(), a.sin(), 0.0), v(0.0, 0.0, 1.0));
    f.add(Cone(an, c + up * 1.2 * s - ff * 1.3 * s, 1.6 * s, 1.35 * s), 0.5);
    f.add(Cone(an - up * 0.4 * s, c + up * 0.9 * s + ff * 1.4 * s, 1.5 * s, 1.0 * s), 0.5);
    f.add(Ellipsoid(c + up * 0.6 * s + ff * 0.6 * s, v(2.0, 2.8, 0.9) * s, rot(0.0, 0.0, yaw)), 0.4);
    for i in 0..4 {
        let u = i as f64 - 1.5;
        let d = (ff + ss * 0.18 * u).unit();
        let q = c + ss * u * 0.98 * s + ff * (2.8 - 0.18 * u * u) * s + up * 0.72 * s;
        f.add(Ellipsoid(q, v(0.66, 0.95, 0.7) * s, rot(0.0, 0.0, yaw)), 0.15);
        claw(cfg, f, q + d * 0.6 * s, d, DOWN, 0.42, 1.5 * s);
    }
}

fn head(cfg: &Cfg, f: &mut Field, k: &Local) {
    f.add(k.ell([0.0, 0.5, 0.5], [2.8, 3.0, 2.6]), 0.8);
    f.add(k.ell_r([0.0, -2.2, -0.35], [2.0, 2.3, 1.35], rot(-6.0, 0.0, 0.0)), 0.6); // muzzle
    f.add(k.ell_r([0.0, -1.4, -3.0], [1.6, 2.5, 0.85], rot(26.0, 0.0, 0.0)), 0.5); // dropped jaw
    f.sub(k.ell_r([0.0, -3.0, -1.95], [1.3, 2.6, 0.85], rot(12.0, 0.0, 0.0)), 0.15); // gape
    f.add(k.ell_r([0.0, -1.9, -2.55], [0.75, 1.7, 0.4], rot(24.0, 0.0, 0.0)), 0.12); // tongue
    f.add(k.ell([0.0, -4.25, 0.25], [1.05, 0.6, 0.68]), 0.15); // nose
    for x in [-1.0, 1.0] {
        f.sub(k.ell([x * 0.42, -4.75, 0.15], [0.24, 0.35, 0.2]), 0.05);
        f.sub(k.ell([x * 1.3, -2.3, 1.1], [0.7, 0.75, 0.5]), 0.15);
        f.add(k.sphere([x * 1.28, -1.95, 1.05], 0.52), 0.03);
        f.sub(k.sphere([x * 1.36, -2.5, 1.02], 0.16), 0.02);
        f.add(
            cord(
                &[v(x * 0.3, -2.7, 1.2), v(x * 1.2, -2.6, 1.8), v(x * 2.2, -1.5, 1.95), v(x * 2.7, -0.4, 1.5)]
                    .into_iter()
                    .map(|q| k.at(q))
                    .collect::<Vec<_>>(),
                &[0.5, 0.62, 0.58, 0.4].iter().map(|&a| a * k.s).collect::<Vec<_>>(),
            ),
            0.25,
        );
        f.add(k.ell([x * 1.8, -1.5, -0.1], [0.85, 1.0, 0.65]), 0.35);
        f.add(k.ell_r([x * 2.6, 0.7, 2.5], [1.15, 0.7, 1.2], rot(0.0, x * 25.0, 0.0)), 0.25); // round ears
        f.sub(k.ell_r([x * 2.7, 0.05, 2.6], [0.65, 0.5, 0.7], rot(0.0, x * 25.0, 0.0)), 0.12);
        for j in 0..3 {
            // snarl creases
            f.sub(
                cord(
                    &[
                        k.p(x * (0.7 + 0.22 * j as f64), -3.7 + 0.5 * j as f64, 0.95),
                        k.p(x * (1.35 + 0.2 * j as f64), -3.5 + 0.55 * j as f64, 0.0),
                    ],
                    &[0.1, 0.13],
                ),
                0.06,
            );
        }
        f.add(k.cone([x * 1.0, -3.65, -1.0], [x * 0.98, -3.85, -2.3], 0.48, cfg.pick(0.26, 0.46)), 0.08);
        f.add(k.cone([x * 1.0, -3.2, -3.5], [x * 1.08, -3.55, -2.3], 0.48, cfg.pick(0.26, 0.46)), 0.08);
        f.add(k.cone([x * 0.38, -4.0, -1.1], [x * 0.38, -4.1, -1.65], cfg.pick(0.36, 0.46), cfg.pick(0.29, 0.45)), 0.05);
        f.add(k.cone([x * 0.36, -3.5, -3.75], [x * 0.36, -3.65, -3.2], cfg.pick(0.36, 0.46), cfg.pick(0.29, 0.45)), 0.05);
        for j in 0..2 {
            f.add(
                k.cone(
                    [x * 1.2, -2.7 + 0.8 * j as f64, -1.1],
                    [x * 1.18, -2.7 + 0.8 * j as f64, -1.7],
                    cfg.pick(0.36, 0.46),
                    cfg.pick(0.29, 0.45),
                ),
                0.05,
            );
        }
    }
}

/// The spire, with its ledge, split floor plates and rubble.
fn rock(cfg: &Cfg, f: &mut Field, mut seed: u64) {
    for (c, r, q, n) in [
        (v(4.2, 4.2, 1.6), 5.6, v(1.05, 0.95, 0.9), 15),
        (v(5.0, 4.8, 9.0), 4.6, v(1.0, 0.95, 1.25), 14),
        (v(5.9, 5.0, 17.0), 3.8, v(1.0, 0.95, 1.5), 13),
        (v(6.9, 5.2, 25.0), 3.1, v(1.0, 0.95, 1.45), 13),
        (v(7.0, 5.2, 29.6), 2.5, v(1.05, 1.0, 1.35), 12),
        (v(6.0, -2.6, 1.7), 4.2, v(1.0, 1.0, 0.95), 13),
        (v(-7.6, 6.0, 0.6), 2.4, v(1.1, 0.9, 0.9), 12),
        (v(-4.4, 8.6, 0.4), 1.7, v(1.0, 1.0, 1.0), 11),
    ] {
        seed += 1;
        f.add(abominable_yeti::ice(c, r, seed, q, n), 0.35);
    }
    let (crack, grain) = (Noise3::new(2.6, seed + 40), Noise3::new(0.9, seed + 41));
    f.map(|p, d| {
        if d.abs() >= 0.6 {
            return d;
        }
        d + 0.1 * grain.at(p) + cfg.pick(0.34, 0.2) * (-(crack.at(v(p[0], p[1], 0.6 * p[2])) / 0.11).powi(2)).exp()
    });
}

fn floor(f: &mut Field, r_top: f64, seed: u64) {
    let (n1, n2) = (Noise2::new(3.4, seed), Noise2::new(1.0, seed + 1));
    let func_ = move |p: V3| {
        let h = 0.55 + 0.35 * n1.at(p[0], p[1]) + 0.1 * n2.at(p[0], p[1])
            - 0.35 * (1.0 - n1.at(p[0] + 20.0, p[1]).abs() / 0.09).clamp(0.0, 1.0);
        let w = ((r_top - 0.2 - p[0].hypot(p[1])) / 0.9).clamp(0.0, 1.0);
        (p[2] - (h * w - 0.12)) * 0.8
    };
    f.add(Func(func_, v(-r_top, -r_top, -0.6), v(r_top, r_top, 1.8)), 0.3);
}

fn toadstool(f: &mut Field, x: f64, y: f64, h: f64, r: f64) {
    let top = v(x * 1.03, y * 1.03, h);
    f.add(Cone(v(x, y, 0.0), top, 0.3 * r + 0.3, 0.2 * r + 0.3), 0.3);
    let cap = move |p: V3| {
        let q = (p[0] - top[0]).hypot(p[1] - top[1]);
        (((q * q + ((p[2] - top[2]) / 0.75).powi(2)).sqrt() - r) * 0.8).max(top[2] - 0.35 * (1.0 - q / r) - p[2])
    };
    f.add(Func(cap, top - V3::splat(r) - V3::splat(0.2), top + V3::splat(r) + V3::splat(0.2)), 0.15);
}

fn skull(f: &mut Field, c: V3, r: M3, s: f64) {
    let k = Local::new(c, r, s);
    f.add(k.ell([0.0, 0.0, 0.0], [1.8, 2.2, 1.8]), 0.15);
    f.add(k.cuboid([0.0, -1.6, -1.1], [1.1, 0.8, 0.9], 0.35), 0.35);
    for x in [-1.0, 1.0] {
        f.sub(k.sphere([x * 0.78, -2.05, -0.1], 0.58), 0.08);
    }
    f.sub(k.ell([0.0, -2.4, -0.95], [0.3, 0.45, 0.4]), 0.05);
}

/// Ring round the axis n; squash stretches it along u (chain links).
fn torus(f: &mut Field, c: V3, n: V3, rm: f64, r: f64, k: f64, squash: f64, u: Option<V3>) {
    let n = n.unit();
    let u = u.map_or(n.cross(v(0.3, 0.9, 0.2)).unit(), |u| (u - n * u.dot(n)).unit());
    let vv = n.cross(u);
    let p = linspace(0.0, 2.0 * PI, 17).map(|a| c + (u * a.cos() * squash + vv * a.sin()) * rm).collect::<Vec<_>>();
    for (a, b) in p.windows(2).map(|w| (w[0], w[1])) {
        f.add(Cone(a, b, r, r), k);
    }
}

/// A lock of fur rooted where the ray from o along d leaves the bare body, combed along `flow`. size: length and
/// width.
fn tuft(cfg: &Cfg, f: &mut Field, bare: &Field, rng: &mut Rng, o: V3, d: V3, flow: V3, size: [f64; 2], lift: f64, droop: f64, t_max: f64) {
    let Some(q) = bare.surface_point(o, d, t_max).filter(|q| q[2] >= 2.2) else {
        return;
    };
    let nr = bare.grad(q, 0.3).unit();
    let fl = flow - nr * flow.dot(nr);
    if fl.len() < 0.15 {
        return;
    }
    let fl = fl.unit();
    let d0 = (fl + nr * lift + V3(std::array::from_fn(|_| rng.uniform(-0.1, 0.1)))).unit();
    let b = (fl - nr * 0.12 + DOWN * droop + V3(std::array::from_fn(|_| rng.uniform(-0.12, 0.12)))).unit();
    let l = size[0] * rng.uniform(0.85, 1.15);
    let w = size[1] * rng.uniform(0.85, 1.15);
    let wob = rng.uniform(0.04, 0.1) * rng.choice(&[-1.0, 1.0]);
    f.add(lock(cfg, q - nr * 0.25, d0, l, w, d0.cross(nr), b, 0.36, 9, wob), 0.14);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1073;
    let (r_b, top, r_top) = base_dims(DIAM);
    let mut rng = Rng::new(seed);
    let h = cfg.vox(0.112);
    let (lo, hi) = (v(-r_b, -r_b, -0.6), v(r_b, r_b, 36.0));
    // ---- the beast, on its own field so that the fur is never rooted on the rock
    let mut f = Field::new(lo, hi, h);
    let up = v(0.0, 0.8, 0.6).unit();
    let body = Loft::new(
        &[
            [-0.6, 1.8, 10.2, 2.6, 2.2, 2.2],
            [-0.8, 1.2, 12.6, 3.9, 3.0, 3.0],
            [-1.2, 0.2, 16.0, 4.1, 3.1, 3.4],
            [-1.5, -1.2, 19.6, 5.2, 3.7, 4.0],
            [-1.8, -2.8, 22.4, 5.0, 3.4, 3.6],
            [-2.0, -4.2, 23.8, 3.2, 2.5, 2.7],
        ],
        Some(up),
        26,
    );
    f.add(body.clone(), 0.0);
    let k = Local::new(v(-2.6, -6.4, 24.6), rot(0.0, 0.0, -14.0) * rot(8.0, 0.0, 0.0) * rot(0.0, -7.0, 0.0), 0.92);
    f.add(Cone(v(-1.9, -3.2, 22.8), k.p(0.0, 1.0, 0.2), 3.2, 2.5), 1.0);
    let arm = [[v(-5.6, -1.4, 21.4), v(-8.6, 0.8, 16.4), v(-6.6, -3.6, 13.2)], [v(3.2, -1.8, 22.0), v(8.0, -2.0, 23.4), v(7.0, 0.0, 27.0)]];
    let leg = [
        (v(-3.0, 1.6, 11.6), v(-5.6, -2.2, 7.6), v(-4.6, 1.6, 3.6), v(-4.8, -0.6, 0.6), -16.0),
        (v(1.9, 1.4, 11.8), v(5.4, -3.6, 12.2), v(5.6, 0.0, 8.0), v(5.8, -2.2, 5.6), 12.0),
    ];
    for x in [-1.0, 1.0] {
        let [sh, el, wr] = arm[usize::from(x > 0.0)];
        f.add(Sphere(sh, 2.75), 1.0);
        f.add(Cone(sh, el, 2.2, 1.65), 0.7);
        f.add(muscle(sh + (el - sh) * 0.1, sh + (el - sh) * 0.95, 1.75, 1.95, 0.6), 0.5);
        f.add(Cone(el, wr, 1.85, 1.2), 0.5);
        f.add(muscle(el, el + (wr - el) * 0.75, 1.95, 2.05, 0.55), 0.5);
        let (hp, kn, an, so, yaw) = leg[usize::from(x > 0.0)];
        f.add(Sphere(hp, 2.75), 0.9);
        f.add(Cone(hp, kn, 2.6, 1.9), 0.7);
        f.add(Cone(kn, an, 1.9, 1.25), 0.5);
        f.add(Ellipsoid(kn + (an - kn) * 0.35 + v(0.0, 0.5, 0.0), v(1.75, 1.75, 2.0), M3::ID), 0.5);
        foot(cfg, &mut f, an, so, yaw, 0.82);
        let c = body.at_t(0.72).0;
        f.add(Ellipsoid(c + v(x * 2.1, -3.2, -0.6), v(2.3, 1.5, 1.9), rot(-25.0, 0.0, x * 14.0)), 0.6);
        // pectorals
    }
    for i in 0..3 {
        // belly creases
        let pts = [-1.8, -0.9, 0.0, 0.9, 1.8]
            .into_iter()
            .map(|x| f.surface_point(v(-1.0 + x, 0.4, 16.8 - 1.5 * i as f64), v(0.0, -1.0, -0.1), 9.0))
            .collect::<Option<Vec<_>>>();
        if let Some(pts) = pts {
            f.sub(cord(&pts, &[0.1, 0.2, 0.24, 0.2, 0.1]), 0.2);
        }
    }
    // ---- coat
    let mut bare = Field { d: f.d.clone(), ..f };
    let limb = |a: V3, b: V3, rows: &[f64], n: usize, l: f64, w: f64, flow: V3, side: f64, droop: f64, rng: &mut Rng, f: &mut Field| {
        let ax = (b - a).unit();
        let e1 = ax.cross(v(0.3, 1.0, 0.2)).unit();
        let e2 = ax.cross(e1);
        for (i, u) in rows.iter().copied().enumerate() {
            for j in 0..n {
                let g = 2.0 * PI * (j as f64 + 0.5 * (i % 2) as f64) / n as f64 + rng.uniform(-0.15, 0.15);
                let d = e1 * g.cos() + e2 * g.sin();
                // side: +-1 leaves the inner face of a limb bare, 0 covers it all round
                if d[0] * side >= -0.6 {
                    tuft(cfg, f, &bare, rng, a + (b - a) * u, d, flow, [l, w], 0.24, droop, 3.8);
                }
            }
        }
    };
    for x in [-1.0, 1.0] {
        // legs first: the coat of the trunk falls over them
        let (hp, kn, an, _, _) = leg[usize::from(x > 0.0)];
        limb(kn, an, &[0.75, 0.5, 0.25, 0.0], 10, 2.3, 0.72, DOWN + (an - kn).unit() * 0.6, 0.0, 0.5, &mut rng, &mut f);
        limb(hp, kn, &[0.95, 0.7, 0.45, 0.2], 10, 2.7, 0.78, DOWN + (kn - hp).unit() * 0.4, x, 0.5, &mut rng, &mut f);
        for (a, u) in
            [(-60.0, 0.5), (-20.0, 0.7), (20.0, 0.7), (60.0, 0.5), (-40.0, 0.1), (0.0, 0.25), (40.0, 0.1), (-20.0, -0.35), (20.0, -0.35)]
        {
            // kneecap
            tuft(
                cfg,
                &mut f,
                &bare,
                &mut rng,
                kn,
                v(f64::to_radians(a).sin() + 0.25 * x, -f64::to_radians(a).cos(), u).unit(),
                DOWN + v(0.0, -0.2, 0.0),
                [2.4, 0.72],
                0.2,
                0.6,
                6.0,
            );
        }
        let [sh, el, wr] = arm[usize::from(x > 0.0)];
        let fl = if x < 0.0 { (wr - el).unit() } else { DOWN + v(0.0, 0.2, 0.0) };
        limb(
            el,
            wr,
            if x > 0.0 { &[0.8, 0.6, 0.4, 0.2, 0.02][..] } else { &[0.42, 0.25, 0.08, -0.05][..] },
            9,
            2.6,
            0.72,
            fl + DOWN * 0.4,
            0.0,
            0.5,
            &mut rng,
            &mut f,
        );
        limb(sh, el, &[0.9, 0.68, 0.46, 0.24, 0.0], 10, 2.9, 0.78, (el - sh).unit() * 0.7 + DOWN * 0.8, 0.0, 0.8, &mut rng, &mut f);
    }
    for (i, t) in linspace(0.05, 0.97, 13).enumerate() {
        let (c, tg, u, s, _) = body.at_t(t);
        for a in arange(-126.0, 127.0, 18.0).map(|a| a + (9.0 * (i % 2) as f64)) {
            let g = a.to_radians();
            tuft(
                cfg,
                &mut f,
                &bare,
                &mut rng,
                c,
                u * g.cos() + s * g.sin(),
                -tg + DOWN * 0.45,
                [2.8 + 1.5 * smoothstep(0.45, 0.85, t), 0.82],
                0.38,
                0.4,
                8.0,
            );
        }
    }
    // ---- head and ruff
    head(cfg, &mut f, &k);
    let head_top = k.p(0.0, 0.5, 3.1)[2];
    bare.d = f.d.clone();
    for x in [-1.0, 1.0] {
        for i in 0..8 {
            let u = i as f64 / 7.0;
            tuft(
                cfg,
                &mut f,
                &bare,
                &mut rng,
                k.p(x * (1.6 - 0.6 * u), 0.8, 1.4 - 3.8 * u),
                k.r * v(x, -0.1, -0.4 * u).unit(),
                k.r * v(x * 0.3, 0.8, -0.8),
                [2.9, 0.78],
                0.45,
                0.4,
                4.0,
            );
        }
    }
    for x in [-0.9, 0.0, 0.9] {
        f.add(
            lock(
                cfg,
                k.p(x, -2.2 + 0.3 * x.abs(), -3.8),
                k.r * v(0.15 * x, -0.1, -1.0),
                2.3 - 0.4 * x.abs(),
                0.6,
                k.r * v(1.0, 0.0, 0.0),
                DOWN,
                0.34,
                8,
                0.1,
            ),
            0.14,
        );
    }
    for (x, y) in [(0.0, -1.2), (-1.0, -0.6), (1.0, -0.6), (-0.5, 0.4), (0.5, 0.4), (0.0, 1.5), (-1.4, 1.2), (1.4, 1.2)] {
        tuft(
            cfg,
            &mut f,
            &bare,
            &mut rng,
            k.p(x * 0.6, y * 0.5 + 0.3, 0.6),
            k.r * v(x, y, 3.0).unit(),
            k.r * v(0.25 * x, 1.0, 0.0),
            [2.9, 0.72],
            0.5,
            0.15,
            4.0,
        );
    }
    // ---- hands
    let [_, el, wr] = arm[0];
    let fw = v(0.4, -0.8, -0.05).unit();
    hand(cfg, &mut f, wr, wr + (wr - el).unit() * 0.8 + fw * 1.3, fw, v(0.45, 0.0, -1.0), 0.88, &[-8.0, 34.0], 0.34, 1.0, 2.3);
    // ---- the rock, then the gripping hand laid on it
    let mut g = Field::new(lo, hi, h);
    rock(cfg, &mut g, seed);
    floor(&mut g, r_top, seed + 7);
    let wr_l = arm[1][2];
    let pal = g.surface_point(v(7.0, 5.3, 28.6), v(0.0, -1.0, 0.0), 8.0).unwrap();
    for j in 0..4 {
        // claw marks down the spire
        let p0 = linspace(21.0 - 0.5 * j as f64, 13.5 + 0.5 * j as f64, 12)
            .map(|z| g.surface_point(v(6.0, 5.0, z), v(1.0, -0.75 + 0.36 * j as f64 - 0.02 * (z - 18.0), 0.0).unit(), 10.0))
            .collect::<Option<Vec<_>>>();
        if let Some(p0) = p0 {
            g.sub(
                cord(
                    &p0,
                    &linspace(0.0, 1.0, 12)
                        .map(|a| interp(a, &[0.0, 0.2, 0.6, 1.0], &[0.15, 0.42, 0.42, 0.12]))
                        .map(|a| a * cfg.pick(1.0, 0.8))
                        .collect::<Vec<_>>(),
                ),
                cfg.pick(0.06, 0.2),
            );
        }
    }
    f.zip(&g, |_, d, e| d.min(e));
    let c = pal + v(0.0, -0.5, 0.0);
    f.add(Cone(wr_l, c, 1.15, 1.2), 0.5);
    f.add(Ellipsoid(c, v(1.75, 0.95, 1.6), M3::ID), 0.4);
    for (i, a) in [-46.0, -16.0, 14.0, 44.0, 100.0].into_iter().enumerate() {
        // fingers follow the stone
        let d = v(f64::to_radians(a).sin(), 0.0, f64::to_radians(a).cos());
        let mut p0 = vec![c + d * 1.0];
        for t in (if i < 4 { v(1.9, 3.1, 4.2) } else { v(1.7, 2.5, 3.3) }).0 {
            let o = c + d * t;
            let q = g.surface_point(v(7.0, 5.4, o[2].min(32.0)), v(o[0] - 7.0, -3.4, 0.0).unit(), 8.0).unwrap();
            let q = q + v(q[0] - 7.0, q[1] - 5.4, 0.0).unit() * 0.42;
            p0.push(v(q[0], q[1], o[2]));
        }
        f.add(Cone(p0[0], p0[1], 0.66, 0.64), 0.25);
        f.add(Cone(p0[1], p0[2], 0.64, 0.58), 0.1);
        f.add(Sphere(p0[1], 0.7), 0.1);
        f.add(
            cord(&[p0[2], (p0[2] + p0[3]) / 2.0 + v(0.0, -0.25, 0.0), p0[3] + v(0.0, 0.1, 0.0)], &[0.46, 0.42, cfg.pick(0.2, 0.46)]),
            0.06,
        );
    }
    // ---- shackle and chain on the right wrist
    let [_, el, wr] = arm[0];
    let ax = (wr - el).unit();
    let sc = wr - ax * 1.0;
    f.add(Cone(sc - ax * 0.35, sc + ax * 0.35, 1.95, 1.95), 0.05);
    for e in [-0.75, 0.75] {
        torus(&mut f, sc + ax * e, ax, 1.9, cfg.pick(0.32, 0.5), 0.04, 1.0, None);
    }
    let p0 = sc + DOWN * 2.6 + v(-0.6, 0.0, 0.0);
    let r = cfg.pick(0.32, 0.5);
    for i in 0..3 {
        torus(
            &mut f,
            p0 + DOWN * (i as f64 * 1.75),
            if i % 2 != 0 { v(1.0, 0.3, 0.0) } else { v(-0.3, 1.0, 0.0) },
            cfg.pick(0.72, 0.8),
            r,
            0.05,
            1.45,
            Some(DOWN),
        );
    }
    // ---- dressing
    for (x, y, z, r) in [(-7.6, -6.6, 3.3, 1.7), (-9.4, -4.6, 2.2, 1.2), (-5.7, -8.6, 1.9, 1.05)] {
        toadstool(&mut f, x, y, z, r);
    }
    skull(&mut f, v(1.0, -8.6, 1.55), rot(0.0, 0.0, 18.0) * rot(-10.0, 14.0, 0.0), 0.86);
    for _ in 0..16 {
        let (a, q, s) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(6.0, 10.4), rng.uniform(0.35, 0.75));
        f.add(
            Cuboid(
                v(q * a.cos(), q * a.sin(), 0.5),
                v(s * 1.2, s, s * 0.8),
                0.15,
                rot(rng.uniform(-40.0, 40.0), rng.uniform(-40.0, 40.0), rng.uniform(0.0, 180.0)),
            ),
            0.1,
        );
    }
    // ---- keep to the base
    f.map(|_, d| d - cfg.pick(0.04, 0.1));
    f.map(|p, d| d.max(-0.55 - p[2]));
    f.map(|p, d| {
        let rad = (p[0] * p[0] + p[1] * p[1]).sqrt();
        d.max(if p[2] < 0.4 { rad - (r_top - 0.15) } else { rad - (r_b - 0.15) })
    });
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    f.fill_voids();
    let m = bevel_base(DIAM, cfg).union(&f.to_solid()?.translate(0.0, 0.0, top));
    let mut parts = m.decompose();
    parts.sort_by(|a, b| b.volume().total_cmp(&a.volume()));
    if parts.len() > 1 && parts[1].volume() > 0.1 && !cfg.fdm && !cfg.draft {
        return Err("detached piece".into());
    }
    let solid = parts[0].simplify(cfg.vox(0.004));
    Ok(Built { pieces: vec![("", solid)], info: vec![("top", head_top)] })
}

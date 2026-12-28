//! Humbaba (Huwawa), Large, 50 mm base: the giant whom Enlil set to guard the Cedar Forest, fought by Gilgamesh and Enkidu
//! in the Epic of Gilgamesh. He comes out of the trees over a felled cedar, one paw raised to strike, one hooked in a trunk.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, Pair, V3, interp, linspace, rot, v};
use crate::kits::common::{arange, arclen};
use crate::kits::fur::{FurRegion, LockFur, fur_pass};
use crate::kits::limbs::limb;
use crate::kits::monster::num::interp3;
use crate::kits::monster::thunderbird;
use crate::kits::undead::spline;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{Cone, Displace, Ellipsoid, Field, Func, Prim, Sphere, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const TREE: [f64; 2] = [15.6, 9.4];
const LOG: [V3; 2] = [v(-3.6, -12.4, 2.5), v(20.4, -4.4, 2.3)];
const RX: f64 = 4.9;
const RY: f64 = 4.5;
const RZ: f64 = 5.3;
fn ground(hh: f64, r_top: f64, seed: u64) -> impl Prim {
    let (n1, n2, n3, n4) =
        (Noise2::new(6.0, seed), Noise2::new(1.7, seed + 1), Noise2::new(5.0, seed + 2), Noise2::new(0.55, seed + 3));
    let fn_ = move |p: V3| {
        let (x, y) = (p[0], p[1]);
        let r = x.hypot(y);
        // litter, roots
        let top = 0.75
            + 0.2 * n1.at(x, y)
            + 0.12 * n2.at(x, y)
            + 0.09 * n4.at(x, y)
            + 0.3 * (1.0 - n3.at(x, y).abs() / 0.09).clamp(0.0, 1.0);
        let top = top * ((r_top - 0.25 - r) / 0.9).clamp(0.0, 1.0).powf(0.5);
        ((p[2] - hh - top) * 0.8).max(r - (r_top - 0.25))
    };
    Func(fn_, v(-r_top, -r_top, hh - 0.6), v(r_top, r_top, hh + 1.7))
}

/// A sawn length of trunk from a to b: furrowed bark on the side, growth rings on the ends.
fn bark(a: V3, b: V3, r0: f64, r1: f64, seed: u64, rough: f64) -> impl Prim {
    let (a, b) = (a, b);
    let ln = (b - a).len();
    let w = (b - a) / ln;
    let u = w.cross(if w[2].abs() < 0.8 { v(0.3, 0.1, 1.0) } else { v(1.0, 0.0, 0.0) }).unit();
    let vv = w.cross(u);
    let (nz, big) = (Noise3::new(0.95, seed), Noise3::new(4.0, seed + 1));
    let fn_ = move |at: V3| {
        let (dx, dy, dz) = (at[0] - a[0], at[1] - a[1], at[2] - a[2]);
        let [p, q, h] = [u, vv, w].map(|e| dx * e[0] + dy * e[1] + dz * e[2]);
        let rad = (p * p + q * q).sqrt();
        let side = rad - (r0 + (r1 - r0) * (h / ln).clamp(0.0, 1.0)) + 0.25 * big.at(v(p, q, h));
        let side = side + rough * (0.75 - 1.7 * nz.at(v(p, q, h * 0.27)).abs().min(0.45));
        let s = rad / 0.62;
        let cap = (-h).max(h - ln) + 0.17 * (2.0 * (s - s.floor()) - 1.0_f64).abs();
        side.max(cap) * 0.8
    };
    let m = r0.max(r1) + 0.6;
    Func(fn_, a.min(b) - V3::splat(m), a.max(b) + V3::splat(m))
}

/// A cedar of Lebanon: a leaning trunk and level boughs, each a flat spray of needle tufts.
fn cedar(cfg: &Cfg, f: &mut Field, pp: impl Fn(f64, f64, f64) -> V3 + Copy, rng: &mut Rng, seed: u64) {
    let nz = Noise3::new(0.8, seed);
    let path =
        vec![pp(TREE[0], TREE[1], -0.4), pp(15.8, 9.4, 12.0), pp(15.4, 9.2, 26.0), pp(15.0, 9.4, 38.0), pp(14.4, 9.8, 48.5)];
    f.add(
        Displace(
            limb(&path, &[3.0, 2.35, 2.0, 1.45, 0.7], 6),
            |p: V3| 0.5 * (0.6 - 1.7 * nz.at(v(p[0], p[1], p[2] * 0.2)).abs().min(0.5)),
            0.4,
        ),
        0.2,
    );
    for [a, l] in [[200.0_f64, 4.6_f64], [262.0, 4.4], [320.0, 4.0], [30.0, 4.0], [100.0, 5.0], [150.0, 4.6]] {
        // roots
        let d = v(a.to_radians().cos(), a.to_radians().sin(), 0.0);
        let c = pp(TREE[0], TREE[1], 0.0);
        f.add(
            limb(
                &[c + v(0.0, 0.0, 3.4) + d * 1.6, c + d * 3.0 + v(0.0, 0.0, 1.6), c + d * l + v(0.0, 0.0, 0.4)],
                &[1.1, 1.0, 0.6],
                5,
            ),
            0.6,
        );
    }
    // (height, bearing, length of the bough, half width of the spray)
    let boughs = [
        [30.0, 45.0, 5.6, 2.6],
        [32.5, 118.0, 6.6, 3.0],
        [37.5, -30.0, 6.4, 3.0],
        [38.6, 72.0, 6.0, 3.0],
        [39.8, 160.0, 7.4, 3.2],
        [42.6, 262.0, 6.4, 3.0],
        [44.2, 20.0, 6.0, 2.8],
        [45.0, 120.0, 6.2, 2.9],
        [47.6, 205.0, 5.2, 2.6],
        [48.4, 320.0, 4.8, 2.5],
        [49.8, 80.0, 3.4, 2.3],
    ];
    for (i, [z, a, mut ln, w]) in boughs.iter().copied().enumerate() {
        let t = interp(z, &[0.0, 12.0, 26.0, 38.0, 48.5], &[0.0, 1.0, 2.0, 3.0, 4.0]);
        let j = (t as usize).min(3);
        let c = path[j] + (path[j + 1] - path[j]) * (t - j as f64);
        let d = v(a.to_radians().cos(), a.to_radians().sin(), 0.0);
        let s = v(-d[1], d[0], 0.0);
        let up = v(0.0, 0.0, 1.0);
        let lim = 24.2 - 1.0; // stay over the base
        while {
            let q = c + d * (ln + 0.6);
            q[0].hypot(q[1])
        } > lim
        {
            ln -= 0.2;
        }
        f.add(limb(&[c - up * 1.0, c + d * ln * 0.5 - up * 0.2, c + d * ln * 0.95 + up * 0.1], &[0.95, 0.75, 0.55], 5), 0.3);
        for [lx, ly, rx, ry] in [
            [0.62_f64, 0.0_f64, ln * 0.42_f64, w * 0.72_f64],
            [0.5, 0.55, ln * 0.3, w * 0.5],
            [0.55, -0.55, ln * 0.3, w * 0.5],
            [0.88, 0.2, ln * 0.22, w * 0.45],
        ] {
            let o = c + d * ln * lx + s * w * ly + up * (0.25 - 0.25 * ly.abs());
            let mm = M3([d, s, up]);
            f.add(Ellipsoid(o, v(rx, ry, 0.72), mm), 0.25);
            for _ in 0..(9.0 * rx * ry) as usize + 6 {
                // tufts over the spray and round its edge
                let (th, q) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(0.0, 1.0).sqrt());
                let r = v(rx * q * th.cos(), ry * q * th.sin(), 0.62 * (1.0 - q * q).max(0.0).sqrt());
                let g = (v(th.cos() * q, th.sin() * q, 0.55 + 0.6 * (1.0 - q))
                    + V3(std::array::from_fn(|_| rng.uniform(-0.25, 0.25))))
                .unit();
                let p = o + mm * r;
                if p[0].hypot(p[1]) < 24.0 {
                    f.add(Cone(p, p + mm * g * 0.62, cfg.pick(0.38, 0.5), cfg.pick(0.31, 0.42)), 0.05);
                }
            }
        }
        for q in [0.45, 0.75] {
            // upright cones
            if (i + (q * 4.0) as usize) % 3 == 0 {
                let o = c + d * ln * q + s * w * 0.25 + up * 0.8;
                f.add(Ellipsoid(o + up * 0.7, v(0.62, 0.62, 1.05), M3::ID), 0.08);
            }
        }
    }
    for (z, a, l) in [(9.0_f64, -20.0_f64, 2.6_f64), (15.0, 95.0, 3.4), (20.5, 10.0, 3.0), (24.5, 140.0, 3.0)] {
        // dead snags
        let d = v(a.to_radians().cos(), a.to_radians().sin(), 0.25);
        let c = pp(15.7, 9.3, z);
        f.add(
            limb(&[c, c + d * (1.8 + l * 0.5), c + d * (1.8 + l) + v(0.0, 0.0, 0.4)], &[0.8, 0.6, cfg.pick(0.42, 0.5)], 4),
            0.3,
        );
    }
}

fn props(cfg: &Cfg, f: &mut Field, pp: impl Fn(f64, f64, f64) -> V3 + Copy, rng: &mut Rng, seed: u64) {
    let [a, b] = LOG.map(|q| pp(q[0], q[1], q[2]));
    f.add(bark(a, b, 2.75, 2.35, seed, 0.3), 0.1);
    let w = (b - a).unit();
    for (t, an, l) in [(5.2_f64, 200.0_f64, 1.7_f64), (17.5, 95.0, 2.6), (21.0, 160.0, 1.5)] {
        // lopped branches
        let (c, d) = (a + w * t, v(an.to_radians().cos() * 0.6, if an != 95.0 { -0.55 } else { 0.5 }, 0.75));
        f.add(limb(&[c + d * 1.6, c + d * (2.4 + l)], &[0.85, 0.7], 2), 0.25);
    }
    // stump, with the hinge of splinters where the tree broke away
    let c = pp(-14.0, -3.6, 0.0);
    f.add(bark(c - v(0.0, 0.0, 0.5), c + v(0.15, 0.0, 4.2), 3.25, 2.75, seed + 5, 0.3), 0.15);
    f.sub(Ellipsoid(c + v(-2.0, -1.8, 4.9), v(2.4, 2.2, 1.3), rot(18.0, -18.0, 0.0)), 0.08);
    for i in 0..6 {
        let q = c + v(1.9 - 0.35 * i as f64, 0.8 + 0.25 * (i % 3) as f64, 3.7);
        f.add(limb(&[q, q + v(0.1, 0.1, 1.2 + 0.9 * (i * 2 % 3) as f64)], &[0.62, cfg.pick(0.32, 0.48)], 2), 0.06);
    }
    for [an, l] in [[150.0_f64, 5.0_f64], [215.0, 5.2], [285.0, 4.8], [75.0, 4.8], [20.0, 4.6]] {
        let d = v(an.to_radians().cos(), an.to_radians().sin(), 0.0);
        f.add(
            limb(
                &[c + v(0.0, 0.0, 2.0) + d * 2.2, c + d * 3.6 + v(0.0, 0.0, 1.2), c + d * l + v(0.0, 0.0, 0.4)],
                &[0.95, 0.85, 0.55],
                5,
            ),
            0.5,
        );
    }
    // the bronze axe, left in the log
    let c = a + w * 18.4 + v(0.0, 0.0, 3.0);
    let d = v(0.3, -0.62, 0.62).unit(); // along the haft
    let e = d.cross(v(0.0, 0.0, -1.0)).cross(d).unit(); // the way the blade points, square to the haft
    let n = d.cross(e);
    let o = c - e * 1.5; // the eye
    f.add(limb(&[o - d * 1.7, o + d * 5.0, o + d * 11.0 + e * 0.35], &[0.62, 0.55, 0.62], 4), 0.05);
    f.add(Sphere(o + d * 11.2 + e * 0.35, 0.82), 0.15);
    for t in linspace(7.0, 10.0, 6) {
        // grip binding
        f.add(limb(&[o + d * t - n * 0.3, o + d * (t + 0.1) - e * 0.42, o + d * t + n * 0.3], &vec![0.3; 3], 2), 0.08);
    }
    let blade = move |p: V3| {
        let [h, q, t] = [d, e, n].map(|g| (p[0] - o[0]) * g[0] + (p[1] - o[1]) * g[1] + (p[2] - o[2]) * g[2]);
        let half = 1.0 + 0.2 * q.clamp(0.0, 4.0).powf(1.7);
        (h.abs() - half).max(t.abs() - (0.72 - 0.1 * q.clamp(0.0, 4.0))).max((-q - 0.3).max(q.hypot(h * 0.8) - 3.5)) * 0.8
    };
    f.add(Func(blade, o - V3::splat(4.6), o + V3::splat(4.6)), 0.05);
    for s in [-0.95, 0.95] {
        f.add(
            limb(
                &linspace(0.0, PI, 7).map(|q| o + d * s + n * 0.55 * q.cos() - e * 0.85 * q.sin()).collect::<Vec<_>>(),
                &vec![0.34; 7],
                2,
            ),
            0.05,
        );
    }
    // shield, thrown down on the roots, torn from rim to rim by three claws
    let (c, rr) = (pp(-12.6, -14.0, 1.9), rot(20.0, -14.0, 0.0));
    let gg = |x: f64, y: f64, z: f64| c + rr * v(x, y, z);
    let disc = move |p: V3| {
        let [x, y, z] = [0, 1, 2].map(|i| (p[0] - c[0]) * rr.0[i][0] + (p[1] - c[1]) * rr.0[i][1] + (p[2] - c[2]) * rr.0[i][2]);
        let r = x.hypot(y);
        let s = r / 1.15;
        let face = z - 0.075 * (3.9_f64.powi(2) - r * r) * 0.6 - 0.12 * (2.0 * (s - s.floor()) - 1.0_f64).abs();
        (r - 4.1).max(face - 0.35).max(-z - 1.6) * 0.8
    };
    f.add(Func(disc, c - V3::splat(5.0), c + V3::splat(5.0)), 0.1);
    f.add(
        limb(
            &linspace(0.0, 2.0 * PI, 25).map(|q| gg(4.05 * q.cos(), 4.05 * q.sin(), 0.15)).collect::<Vec<_>>(),
            &vec![0.48; 25],
            2,
        ),
        0.06,
    );
    f.add(Ellipsoid(gg(0.0, 0.0, 0.9), v(1.25, 1.25, 1.0), rr), 0.08);
    for q in linspace(0.0, 2.0 * PI, 12 + 1).take(12) {
        f.add(Sphere(gg(2.95 * q.cos(), 2.95 * q.sin(), 0.7), 0.36), 0.03);
    }
    for s in [-1.5_f64, 0.0, 1.5] {
        // clean through
        f.sub(
            Ellipsoid(gg(-0.62 * s + 0.3, 0.78 * s + 0.4, 0.7), v(3.5 - 0.35 * s.abs(), 0.4, 1.7), rr * rot(0.0, 0.0, 38.0)),
            0.05,
        );
    }
    // fallen cones, sticks and stones
    for (x, y, an) in [
        (3.0, -19.6, 25.0),
        (7.6, -16.2, 100.0),
        (-20.6, 2.4, 60.0),
        (-1.0, 20.6, 140.0),
        (8.6, 17.6, 10.0),
        (-5.4, -18.6, 160.0),
    ] {
        let r2 = rot(0.0, 0.0, an) * rot(0.0, 84.0, 0.0);
        let o = pp(x, y, 1.35);
        f.add(Ellipsoid(o, v(0.95, 0.95, 1.5), r2), 0.1);
        for i in 0..5 {
            for j in 0..7 {
                let (q, h) = (2.0 * PI * (j as f64 + 0.5 * (i % 2) as f64) / 7.0, -1.0 + 0.5 * i as f64);
                let r = 0.95 * (1.0 - (h / 1.5).powi(2)).max(0.0).sqrt();
                f.add(Ellipsoid(o + r2 * v(r * q.cos(), r * q.sin(), h), v(0.34, 0.34, 0.24), r2), 0.03);
            }
        }
    }
    for [x, y, an, l] in
        [[1.6_f64, -21.6_f64, 5.0_f64, 2.6_f64], [-20.6, -7.6, 80.0, 2.0], [4.6, 20.8, 160.0, 2.8], [21.8, -1.0, 100.0, 1.8]]
    {
        let d = v(an.to_radians().cos(), an.to_radians().sin(), 0.03);
        f.add(limb(&[pp(x, y, 1.05) - d * l, pp(x, y, 1.2), pp(x, y, 1.05) + d * l], &[0.45, 0.5, cfg.r_feature(0.36)], 3), 0.1);
    }
    for _ in 0..16 {
        let (q, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(10.0, 21.5));
        let s = rng.uniform(0.5, 1.0);
        f.add(
            thunderbird::shard(
                &[r * q.cos(), r * q.sin()],
                a[2] - 2.0,
                s,
                s,
                &[rng.uniform(-14.0, 14.0), rng.uniform(-14.0, 14.0)],
                rng.integers(0, 1000000) as u64,
                5,
                0.25,
            ),
            0.06,
        );
    }
}

/// A lion's paw at c (centre of the palm). toes: where the toes point; back: out of the back of the hand.
fn paw(cfg: &Cfg, f: &mut Field, c: V3, toes: V3, back: V3, s: f64, sx: f64, spread: f64, hook: f64) {
    let t = toes.unit();
    let u = back;
    let u = (u - t * u.dot(t)).unit();
    let mm = M3([t.cross(u), t, u]);
    let gg = |x: f64, y: f64, z: f64| c + mm * v(x, y, z) * s;
    let mut ops = vec![add(Ellipsoid(c, v(2.0, 2.0, 1.25) * s, mm), 0.5)];
    let toe = vec![v(-1.55, 1.3, -24.0), v(-0.55, 1.75, -8.0), v(0.55, 1.75, 8.0), v(1.55, 1.3, 24.0)];
    for V3([x, y, a]) in toe.iter().copied() {
        let a = (a * spread).to_radians();
        let d = v(a.sin(), a.cos(), 0.0);
        let o = v(x * (0.9 + 0.1 * spread), y - 0.4, 0.15);
        let k = o + d * 1.15 + v(0.0, 0.0, 0.5);
        let e = o + d * 2.05 + v(0.0, 0.0, 0.0);
        // pad
        ops.push(add(
            limb(
                &[
                    {
                        let q = o - d * 0.8;
                        gg(q[0], q[1], q[2])
                    },
                    {
                        let q = k;
                        gg(q[0], q[1], q[2])
                    },
                    {
                        let q = e;
                        gg(q[0], q[1], q[2])
                    },
                ],
                &(v(0.85, 0.82, 0.78) * s).0,
                4,
            ),
            0.15,
        ));
        ops.push(add(
            Ellipsoid(
                {
                    let q = e - d * 0.35 - v(0.0, 0.0, 0.55);
                    gg(q[0], q[1], q[2])
                },
                v(0.6, 0.72, 0.5) * s,
                mm,
            ),
            0.08,
        ));
        let (r0, tip) = (0.5 * s, cfg.pick(0.31, 0.5));
        ops.push(add(
            limb(
                &[
                    {
                        let q = e + v(0.0, 0.0, 0.3);
                        gg(q[0], q[1], q[2])
                    },
                    {
                        let q = e + d * 0.95 + v(0.0, 0.0, 0.35);
                        gg(q[0], q[1], q[2])
                    },
                    {
                        let q = e + d * 1.75 - v(0.0, 0.0, 0.25 * hook);
                        gg(q[0], q[1], q[2])
                    },
                    {
                        let q = e + d * 2.05 - v(0.0, 0.0, 1.15 * hook);
                        gg(q[0], q[1], q[2])
                    },
                ],
                &[r0, r0 * 0.95, (r0 * 0.75).max(tip), tip],
                5,
            ),
            0.06,
        ));
    }
    for (x, y, r) in [(-0.75, -0.25, 0.75), (0.75, -0.25, 0.75), (0.0, 0.25, 0.85)] {
        // palm pad, three lobes
        ops.push(add(Ellipsoid(gg(x, y, -1.05), v(r, 0.7, 0.45) * s, mm), 0.12));
    }
    let i = if t.cross(u)[0] * sx > 0.0 { -1.0 } else { 1.0 }; // dewclaw on the inner side
    ops.push(add(
        limb(&[gg(i * 1.4, -1.0, 0.0), gg(i * 2.25, -0.4, -0.2), gg(i * 2.6, 0.3, -0.4)], &(v(0.75, 0.68, 0.6) * s).0, 4),
        0.2,
    ));
    let tip = cfg.pick(0.31, 0.5);
    ops.push(add(
        limb(
            &[gg(i * 2.6, 0.3, -0.3), gg(i * 2.85, 1.05, -0.5), gg(i * 2.7, 1.5, -1.2)],
            &[0.46 * s, (0.38 * s).max(tip), tip],
            4,
        ),
        0.06,
    ));
    f.apply_ops(&ops);
}

fn snake_head(cfg: &Cfg, f: &mut Field, c: V3, fwd: V3, up: V3, s: f64) {
    let fwd = fwd.unit();
    let side = fwd.cross(up).unit();
    let mm = M3([side, fwd, side.cross(fwd)]);
    let gg = |x: f64, y: f64, z: f64| c + mm * v(x, y, z) * s;
    let mut ops = vec![
        add(Ellipsoid(gg(0.0, 0.3, 0.25), v(1.6, 1.7, 0.95) * s, mm), 0.4),
        add(limb(&[gg(0.0, 1.0, 0.55), gg(0.0, 2.6, 0.75), gg(0.0, 3.6, 0.65)], &(v(1.05, 0.9, 0.68) * s).0, 4), 0.25),
        add(limb(&[gg(0.0, 0.4, -0.5), gg(0.0, 1.8, -1.35), gg(0.0, 2.9, -1.9)], &(v(0.95, 0.66, 0.5) * s).0, 4), 0.15),
        add(limb(&[gg(0.0, 1.0, -0.4), gg(0.0, 2.4, -0.95), gg(0.0, 3.6, -1.0)], &(v(0.4, 0.36, 0.32) * s).0, 4), 0.05),
    ];
    for sx in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(gg(sx * 1.05, -0.1, 0.05), v(0.8, 1.2, 0.75) * s, mm), 0.25));
        ops.push(add(
            limb(&[gg(sx * 0.55, 2.2, 1.35), gg(sx * 1.0, 1.2, 1.35), gg(sx * 1.1, 0.3, 1.0)], &(v(0.26, 0.32, 0.26) * s).0, 3),
            0.1,
        ));
        ops.push(add(Sphere(gg(sx * 0.98, 1.3, 0.92), 0.42 * s), 0.03));
        ops.push(add(limb(&[gg(sx * 0.45, 3.2, 0.25), gg(sx * 0.47, 3.25, -0.85)], &[0.36 * s, cfg.pick(0.3, 0.46)], 2), 0.05));
        ops.push(sub(Sphere(gg(sx * 0.32, 4.2, 0.95), 0.17 * s), 0.05));
    }
    f.apply_ops(&ops);
}

/// Depth of the face at (x, z) in the frame of the head: a rounded mask with brow, cheeks and muzzle.
fn face_y(x: f64, z: f64) -> f64 {
    let y = RY * (1.0 - (x / RX).powi(2) - (z / RZ).powi(2)).clamp(0.02, 1.0).sqrt();
    let y = y + 0.75 * (-((z - 2.0) / 0.9).powi(2) - (x / 3.2).powi(2)).exp(); // brow
    let y = y + 0.55 * (-((x.abs() - 2.7) / 1.0).powi(2) - ((z + 0.9) / 1.0).powi(2)).exp(); // cheeks
    let y = y + 1.25 * (-(x / 2.6).powi(2) - ((z + 2.7) / 2.0).powi(2)).exp(); // muzzle
    -y
}

fn face(cfg: &Cfg, f: &mut Field, hc: V3, hm: M3, rng: &mut Rng) {
    let ll = |q: V3| hc + hm * q;
    let ee = |q: V3, r: V3, mm: M3| Ellipsoid(ll(q), r, hm * mm);
    let mask = move |p: V3| {
        let [x, y, z] =
            [0, 1, 2].map(|i| (p[0] - hc[0]) * hm.0[i][0] + (p[1] - hc[1]) * hm.0[i][1] + (p[2] - hc[2]) * hm.0[i][2]);
        let d = ((face_y(x, z) + 0.1 - y) * 0.6).max(y - 0.5);
        d.max((((x / RX).powi(2) + (z / RZ).powi(2)).sqrt() - 0.96) * 4.0)
    };
    f.add(Func(mask, hc - V3::splat(7.6), hc + V3::splat(7.6)), 0.3);
    f.sub(ee(v(0.0, -5.4, -2.8), v(2.05, 3.1, 1.35), M3::ID), 0.15); // the roar
    // tongue
    f.add(limb(&[ll(v(0.0, -2.6, -3.3)), ll(v(0.0, -4.2, -3.55)), ll(v(0.0, -5.1, -3.6))], &[0.95, 0.8, 0.6], 4), 0.1);
    for sx in [-1.0, 1.0] {
        f.sub(ee(v(sx * 1.85, face_y(1.85, 0.75) - 0.1, 0.75), v(0.95, 0.75, 0.85), M3::ID), 0.1);
    }
    let tip = cfg.pick(0.3, 0.46);
    for top in [true, false] {
        // teeth: fangs at the corners, blunt between
        for (i, x) in linspace(-1.55, 1.55, 7).enumerate() {
            let c = (1.0 - (x / 2.15).powi(2)).sqrt();
            let fang = [1, 5].contains(&i);
            let z0 = -2.8 + (if top { 1.0 } else { -1.0 }) * 1.38 * c;
            let l = (if fang { 1.25 } else { 0.62 }) * (if top { 1.0 } else { 0.85 });
            let y = face_y(x, z0) + 0.45;
            f.add(
                limb(
                    &[ll(v(x, y + 0.15, z0 + (if top { 0.2 } else { -0.2 }))), ll(v(x, y, z0 - (if top { l } else { -l })))],
                    &[if fang { 0.4 } else { 0.36 }, tip],
                    2,
                ),
                0.03,
            );
        }
    }
    let r = cfg.pick(0.46, 0.5);
    let gut = |f: &mut Field, pts: &[[f64; 2]], rad: f64, lift: f64| {
        let q = spline(&pts.iter().map(|&[x, z]| v(x, z, 0.0)).collect::<Vec<_>>(), 7);
        let q: Vec<V3> = q.iter().map(|q| ll(v(q[0], face_y(q[0], q[1]) - lift, q[1]))).collect();
        let rs: Vec<f64> = arclen(&q).iter().map(|s| rad * (1.0 + 0.07 * (s * 2.0 * PI / 1.15).sin())).collect();
        f.add(limb(&q, &rs, 2), 0.04);
    };
    // brow: a single run doubling back on itself from the crown down to the bridge of the nose
    gut(
        f,
        &[
            [-1.5, 4.75],
            [0.0, 4.85],
            [1.5, 4.75],
            [2.55, 4.3],
            [2.2, 3.85],
            [0.0, 3.92],
            [-2.2, 3.85],
            [-3.2, 3.4],
            [-2.9, 2.92],
            [-1.2, 2.95],
            [0.0, 2.8],
            [1.2, 2.95],
            [2.9, 2.92],
            [3.6, 2.4],
            [3.2, 2.02],
            [1.6, 2.1],
            [0.45, 1.6],
            [0.0, 1.3],
            [-0.45, 1.6],
            [-1.6, 2.1],
            [-3.2, 2.02],
            [-3.75, 2.45],
        ],
        r,
        0.12,
    );
    for sx in [1.0, -1.0] {
        // round the eye, then out over the cheekbone, down the jaw and back up beside the mouth
        gut(
            f,
            &[[sx * 0.6, 1.0], [sx * 0.95, -0.2], [sx * 1.9, -0.62], [sx * 2.95, -0.15], [sx * 3.25, 0.85], [sx * 2.95, 1.45]],
            cfg.pick(0.4, 0.46),
            0.0,
        );
        gut(
            f,
            &[[sx * 4.0, 2.1], [sx * 4.15, 1.1], [sx * 4.0, 0.0], [sx * 3.5, -0.95], [sx * 2.4, -1.4], [sx * 1.75, -1.3]],
            r,
            0.0,
        );
        gut(
            f,
            &[
                [sx * 4.45, 0.4],
                [sx * 4.45, -0.8],
                [sx * 4.0, -1.7],
                [sx * 3.05, -2.1],
                [sx * 2.95, -2.9],
                [sx * 2.55, -3.9],
                [sx * 1.5, -4.55],
                [sx * 0.0, -4.75],
            ],
            r,
            0.05,
        );
        gut(f, &[[sx * 4.2, -2.3], [sx * 3.9, -2.8], [sx * 3.75, -3.5], [sx * 3.2, -4.0]], r, 0.0);
        // eye: a staring ball with a drilled pupil under a heavy lid
        let (x, y) = (sx * 1.85, 0.75);
        let ey = face_y(1.85, 0.75);
        f.add(Sphere(ll(v(x, ey - 0.05, y)), 0.84), 0.0);
        f.sub(Sphere(ll(v(x * 0.97, ey - 1.0, y - 0.05)), 0.27), 0.04);
        f.add(
            limb(
                &[ll(v(x - 0.9, ey - 0.1, y + 0.3)), ll(v(x, ey - 0.72, y + 0.62)), ll(v(x + 0.9, ey - 0.1, y + 0.3))],
                &[0.28, 0.34, 0.28],
                4,
            ),
            0.05,
        );
    }
    // lips
    gut(
        f,
        &[
            [-2.05, -1.95],
            [-1.1, -1.42],
            [0.0, -1.3],
            [1.1, -1.42],
            [2.05, -1.95],
            [2.3, -2.75],
            [1.95, -3.6],
            [1.05, -4.08],
            [0.0, -4.2],
            [-1.05, -4.08],
            [-1.95, -3.6],
            [-2.3, -2.75],
            [-2.05, -1.95],
        ],
        cfg.pick(0.42, 0.48),
        0.1,
    );
    // nose: a fat bulb between two curled wings
    let ny = face_y(0.0, -0.4);
    f.add(
        limb(&[ll(v(0.0, ny - 0.1, 1.3)), ll(v(0.0, ny - 0.75, 0.3)), ll(v(0.0, ny - 0.95, -0.45))], &[0.5, 0.72, 1.0], 5),
        0.15,
    );
    for sx in [-1.0, 1.0] {
        f.add(ee(v(sx * 1.05, ny - 0.4, -0.62), v(0.72, 0.8, 0.62), M3::ID), 0.1);
        f.sub(ee(v(sx * 0.72, ny - 1.15, -1.15), v(0.3, 0.42, 0.3), M3::ID), 0.06);
    }
    // beard: loops of gut hanging from the jaw
    for (_, (n, y0, z0, l, wd)) in
        [(6, -2.6, -4.3, 6.6, 5.9), (5, -3.9, -5.0, 5.0, 4.7), (4, -4.8, -5.2, 3.3, 3.5)].into_iter().enumerate()
    {
        for i in 0..n {
            let x = (i as f64 - (n as f64 - 1.0) / 2.0) * wd / (n as f64 - 1.0) * 1.05;
            let ln = l * (1.0 - 0.35 * (x / 3.3).abs().powi(2)) + rng.uniform(-0.25, 0.25);
            let (w, z1, yb) = (0.47, z0 + 0.13 * x * x, y0 + 0.13 * x * x);
            let q = [
                v(-1.0, 0.8, 0.0),
                v(-1.0, 1.0, 0.45),
                v(-1.0, 1.0, 0.85),
                v(0.0, 0.0, 1.03),
                v(1.0, 1.0, 0.85),
                v(1.0, 1.0, 0.45),
                v(1.0, 0.8, 0.0),
            ]
            .into_iter()
            .map(|V3([sx, g, h])| hc + hm * v(x + sx * w * g, yb + 0.5, z1) - v(0.0, 0.12 * h * ln, h * ln))
            .collect::<Vec<_>>();
            f.add(limb(&q, &vec![r; 7], 5), 0.05);
        }
    }
    f.add(limb(&[ll(v(0.0, -2.2, -5.6)), ll(v(0.0, -2.4, -5.6)) - v(0.0, 0.0, 3.4)], &[1.7, 1.2], 3), 0.1); // what they hang on
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 3131;
    let diam = 50.0;
    let (rr, hh, r_top) = base_dims(50.0);
    let mut rng = Rng::new(seed);
    let pp = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let mut f = Field::new(v(-24.8, -24.8, hh - 0.6), v(24.8, 24.8, hh + 53.5), cfg.vox(0.178));
    f.add(ground(hh, r_top, seed + 1), 0.0);
    props(cfg, &mut f, pp, &mut rng, seed + 11);
    cedar(cfg, &mut f, pp, &mut rng, seed + 31);
    // the body, also in a field of its own, as the form that the scales follow
    let hc = pp(0.2, -5.2, 38.4);
    let hm = rot(9.0, 0.0, -7.0);
    let (chest, belly, pel) = (pp(0.0, 0.2, 29.2), pp(0.0, 0.2, 23.0), pp(0.0, 1.6, 18.2));
    let mut b = Field::new(v(-19.0, -13.0, hh + 1.0), v(19.0, 11.0, hh + 41.0), cfg.vox(0.2));
    let mut ops = vec![
        add(Ellipsoid(chest, v(6.9, 4.5, 5.6), rot(12.0, 0.0, 0.0)), 0.0),
        add(Ellipsoid(belly, v(5.4, 4.5, 4.9), M3::ID), 1.6),
        add(Ellipsoid(pel, v(5.2, 4.2, 3.6), M3::ID), 1.4),
        add(limb(&[pp(0.0, 0.6, 33.0), pp(0.0, -1.6, 35.6), hc + v(0.0, 1.4, -0.6)], &[4.0, 3.6, 3.4], 4), 1.2),
    ];
    let arms = Pair([
        [pp(-7.6, 0.6, 32.0), pp(-14.4, 2.2, 29.8), pp(-16.4, -3.2, 35.4)],
        [pp(7.6, 0.6, 32.0), pp(13.4, -2.6, 27.2), pp(14.6, 3.2, 31.0)],
    ]);
    let legs = Pair([
        [pp(-3.6, 1.8, 17.4), pp(-6.4, -1.8, 11.4), pp(-6.9, 3.4, 6.4), pp(-7.0, 1.2, 1.75)],
        [pp(3.5, 1.4, 16.2), pp(6.0, -6.6, 13.9), pp(6.1, -4.2, 9.2), pp(6.2, -8.0, 5.95)],
    ]);
    for sx in [-1.0, 1.0] {
        let [sh, el, wr] = arms[sx];
        let ax = (el - sh).unit();
        // breast trapezius biceps lat
        ops.push(add(Ellipsoid(pp(sx * 3.1, -3.0, 30.0), v(3.5, 1.7, 2.5), rot(8.0, sx * 14.0, 0.0)), 0.35));
        ops.push(add(limb(&[pp(sx * 1.6, 1.2, 35.4), pp(sx * 5.0, 1.2, 34.0), sh + v(0.0, 0.2, 0.8)], &[2.2, 2.1, 2.0], 3), 0.8));
        ops.push(add(Ellipsoid(sh + ax * 0.6 + v(0.0, 0.0, 0.4), v(3.0, 3.1, 3.3), M3::ID), 0.6));
        ops.push(add(limb(&[sh, sh + (el - sh) * 0.55, el], &[2.5, 2.35, 1.9], 4), 0.6));
        ops.push(add(
            limb(
                &[sh + ax * 2.6 + v(0.0, -0.7, 0.7), sh + ax * 4.4 + v(0.0, -0.9, 0.7), sh + ax * 6.2 + v(0.0, -0.4, 0.3)],
                &[1.5, 1.75, 1.2],
                4,
            ),
            0.35,
        ));
        ops.push(add(Sphere(el, 1.95), 0.4));
        ops.push(add(limb(&[el, el + (wr - el) * 0.35, wr], &[2.0, 2.35, 1.6], 4), 0.4));
        ops.push(add(
            limb(&[pp(sx * 5.4, 2.2, 31.5), pp(sx * 5.6, 2.0, 27.0), pp(sx * 4.2, 1.6, 22.0)], &[2.0, 1.9, 1.3], 4),
            0.8,
        ));
    }
    for sx in [-1.0, 1.0] {
        let [hp, kn, an, _] = legs[sx];
        ops.push(add(limb(&[hp, (hp + kn) / 2.0 + v(sx * 0.3, -0.4, 0.0), kn], &[3.5, 3.3, 2.2], 5), 0.9));
        ops.push(add(Ellipsoid(kn + v(0.0, -0.5, 0.1), v(1.9, 1.7, 2.0), M3::ID), 0.4));
        ops.push(add(limb(&[kn, kn + (an - kn) * 0.4 + v(0.0, 0.5, 0.0), an], &[2.1, 2.15, 1.25], 5), 0.4));
    }
    for sx in [-1.0, 1.0] {
        // belly muscle, under the plates
        for z in [24.6, 21.9] {
            ops.push(add(Ellipsoid(pp(sx * 1.5, -3.6, z), v(1.7, 1.2, 1.4), M3::ID), 0.3));
        }
    }
    b.apply_ops(&ops);
    f.apply_ops(&ops);
    f.add(Ellipsoid(hc + hm * v(0.0, 0.3, 0.1), v(RX, RY, RZ), hm), 0.5);
    let shingle = |rng: &mut Rng,
                   f: &mut Field,
                   a0: V3,
                   a1: V3,
                   flow: V3,
                   pitch: f64,
                   w: f64,
                   put: &dyn Fn(&mut Rng, &mut Field, V3, V3, V3, f64),
                   keep: &dyn Fn(V3) -> bool,
                   rad: f64,
                   t_max: f64,
                   fld: &Field| {
        let (a0, a1) = (a0, a1);
        let aa = (a1 - a0).unit();
        let u = aa.cross(if aa[2].abs() < 0.9 { v(0.31, 0.2, 0.93) } else { v(1.0, 0.0, 0.0) }).unit();
        let vv = aa.cross(u);
        let n = (((a1 - a0).len() / pitch).round_ties_even() as usize).max(1);
        for i in 0..n + 1 {
            let o = a0 + (a1 - a0) * i as f64 / n as f64;
            let m = ((2.0 * PI * rad / w) as usize).max(6);
            for j in 0..m {
                let q = 2.0 * PI * (j as f64 + 0.5 * (i % 2) as f64) / m as f64;
                let Some(p) = fld.surface_point(o, u * q.cos() + vv * q.sin(), t_max) else { continue };
                if !keep(p) {
                    continue;
                }
                let g = thunderbird::grad(fld, p, 0.3);
                let fl = flow - g * flow.dot(g);
                if fl.len() > 0.15 {
                    let w = w * rng.uniform(0.93, 1.07);
                    put(rng, f, p, fl.unit(), g, w);
                }
            }
        }
    };
    let scale = |_: &mut Rng, f: &mut Field, p: V3, d: V3, g: V3, w: f64| {
        let d = (d + g * 0.2).unit();
        let g = (g - d * g.dot(d)).unit();
        let mm = M3([d.cross(g), d, g]);
        f.add(Ellipsoid(p + d * w * 0.1 - g * 0.05, v(w * 0.56, w * 0.78, cfg.pick(0.37, 0.42)), mm), 0.02);
        f.add(limb(&[p - d * w * 0.35 + g * 0.2, p + d * w * 0.62 + g * 0.27], &[0.17, 0.2], 2), 0.08);
    };
    let beard = |p: V3| p[0].abs() < 3.4 && p[1] < -2.5 && p[2] > hh + 27.6;
    let trunk = |p: V3| p[0].abs() < 8.6 && p[2] > hh + 20.4 && !beard(p) && (!(p[0].abs() < 2.6 && p[1] < -1.5));
    shingle(&mut rng, &mut f, pp(0.0, 0.6, 18.8), pp(0.0, 0.4, 35.4), v(0.0, 0.0, -1.0), 1.1, 1.5, &scale, &trunk, 5.6, 9.0, &b);
    for sx in [-1.0, 1.0] {
        let [sh, el, _] = arms[sx];
        let ax = (el - sh).unit();
        shingle(&mut rng, &mut f, sh - ax * 0.6, el + ax * 0.6, ax, 1.05, 1.4, &scale, &|p: V3| p[0] * sx > 7.6, 2.7, 5.0, &b);
    }
    for sx in [-1.0, 1.0] {
        let [sh, _, _] = arms[sx];
        // cap of the shoulder and the slope up to the neck
        shingle(
            &mut rng,
            &mut f,
            sh + v(0.0, 0.0, -1.6),
            sh + v(0.0, 0.0, 3.0),
            v(sx * 0.5, 0.0, -1.0),
            1.1,
            1.5,
            &scale,
            &|p: V3| p[2] > hh + 30.4 && (5.6 < p[0] * sx && (p[0] * sx) < 10.6),
            3.2,
            5.0,
            &b,
        );
        shingle(
            &mut rng,
            &mut f,
            pp(sx * 2.4, 1.2, 33.4),
            pp(sx * 7.0, 1.0, 32.6),
            v(sx * 1.0, 0.0, -0.5),
            1.1,
            1.5,
            &scale,
            &|p: V3| p[2] > hh + 33.2 && !beard(p),
            2.6,
            4.5,
            &b,
        );
    }
    for sx in [-1.0, 1.0] {
        let [hp, kn, an, _] = legs[sx];
        let side = |p: V3| p[0] * sx > 0.4 && p[2] < hh + 17.0;
        shingle(&mut rng, &mut f, hp, kn, (kn - hp).unit() + v(0.0, 0.0, -0.4), 1.05, 1.35, &scale, &side, 3.0, 5.0, &b);
        shingle(
            &mut rng,
            &mut f,
            kn + v(0.0, 0.0, 0.6),
            kn + (an - kn) * 0.92,
            (an - kn).unit(),
            0.9,
            1.15,
            &scale,
            &side,
            1.8,
            3.2,
            &b,
        );
    }
    for z in arange(21.4, 27.6, 1.25).collect::<Vec<_>>() {
        // plates down the belly
        let q = [-2.6, -1.3, 0.0, 1.3, 2.6]
            .into_iter()
            .filter_map(|x| b.surface_point(pp(x, 0.0, z), v(0.0, -1.0, 0.0), 9.0))
            .collect::<Vec<_>>();
        f.add(
            limb(
                &q.iter().copied().enumerate().map(|(i, p)| p + v(0.0, 0.28, 0.12 * (i as f64 - 2.0).abs())).collect::<Vec<_>>(),
                &[0.45, 0.66, 0.68, 0.66, 0.45],
                3,
            ),
            0.06,
        );
    }
    // lion's forearms, then the paws
    let lock = |rng: &mut Rng, f: &mut Field, p: V3, d: V3, g: V3, w: f64, l: f64, out: f64| {
        let s = d.cross(g) * rng.uniform(-0.35, 0.35);
        f.add(
            limb(
                &[
                    p - g * 0.3,
                    p + (d + s * 0.4) * l * 0.4 + g * out * 0.5,
                    p + (d + s) * l * 0.8 + g * out * 0.8,
                    p + (d + s * 0.4) * l + g * out * 0.6,
                ],
                &[w * 0.75, w, w * 0.8, cfg.pick(0.31, 0.48)],
                4,
            ),
            0.07,
        );
    };
    for sx in [-1.0, 1.0] {
        let [_, el, wr] = arms[sx];
        let ax = (wr - el).unit();
        shingle(
            &mut rng,
            &mut f,
            el + ax * 0.6,
            wr - ax * 0.4,
            -ax + v(0.0, 0.0, -0.5),
            1.25,
            0.62,
            &|r, f, p, d, g, w| lock(r, f, p, d, g, w, 2.3, 0.7),
            &|_| true,
            0.8,
            3.6,
            &b,
        );
    }
    paw(cfg, &mut f, arms[-1.0][2] + v(-0.4, -1.3, 2.2), v(-0.12, -0.42, 0.9), v(0.0, 0.9, 0.42), 1.22, -1.0, 1.25, 1.0);
    let tr = pp(15.3, 9.2, 33.2);
    paw(cfg, &mut f, tr + v(-0.7, -3.3, 0.0), v(0.12, 0.12, 1.0), v(-0.1, -1.0, 0.1), 1.12, 1.0, 1.0, 1.25);
    let pw = vec![
        (arms[-1.0][2] + v(-0.4, -0.5, 1.6), v(-0.12, -0.42, 0.9), 2.7),
        (tr + v(-0.7, -3.7, -0.6), v(0.12, 0.12, 1.0), 2.5),
    ];
    fur_pass(
        &mut f,
        &pw.iter()
            .copied()
            .enumerate()
            .map(|(i, (c, t, rrr))| {
                LockFur::new(
                    cfg,
                    vec![(c - t.unit() * 1.4, c + t.unit() * 1.6, rrr)],
                    -t.unit(),
                    0.7,
                    2.2,
                    0.2,
                    seed + 40 + i as u64,
                )
            })
            .collect::<Vec<_>>(),
        &FurRegion::new(&[], v(0.0, 0.0, 1.0), 1.0, 2.0, 0.0, seed),
        &[(pw[0].0 + v(0.0, -2.6, -1.5), pw[0].0 + v(-0.4, -4.0, 1.5), 1.9)],
        0.5,
    );
    for x in [-1.4, -0.3, 0.8, 1.9] {
        // claw marks down the bark
        f.sub(
            limb(
                &[
                    pp(15.6 + x, 7.0 + 0.12 * x * x, 28.0),
                    pp(15.5 + x, 6.9 + 0.12 * x * x, 22.0),
                    pp(15.9 + x, 6.9 + 0.12 * x * x, 16.5 - x),
                ],
                &[0.3, 0.45, 0.2],
                4,
            ),
            0.08,
        );
    }
    // vulture's shanks and talons
    for sx in [-1.0, 1.0] {
        let [_, _, an, ft] = legs[sx];
        f.add(limb(&[an, (an + ft) / 2.0, ft], &[1.3, 1.05, 1.15], 4), 0.3);
        let ax = (ft - an).unit();
        let fr = (v(0.0, -1.0, 0.0) - ax * -ax[1]).unit();
        let lt = ax.cross(fr);
        for t in linspace(0.05, 0.9, 7) {
            // scutes
            let c = an + (ft - an) * t;
            f.add(
                limb(
                    &[-0.9, 0.0, 0.9]
                        .into_iter()
                        .map(|q| c + lt * q * 0.95 + fr * (1.02 - 0.55 * q * q) + ax * 0.12 * (1.0 - q * q))
                        .collect::<Vec<_>>(),
                    &[0.3, 0.36, 0.3],
                    3,
                ),
                0.08,
            );
        }
        f.add(limb(&[an + v(0.0, 0.6, 0.0), an - ax * 0.2 - fr * 1.6], &[0.9, cfg.pick(0.4, 0.5)], 3), 0.3); // spur
        let up = v(0.0, 0.0, 1.0);
        f.apply_ops(&thunderbird::foot(
            cfg,
            ft,
            v(sx * 0.16, -1.0, -0.05),
            up,
            1.18,
            &[[-36.0, 3.9], [0.0, 4.5], [36.0, 3.9], [180.0, 2.9]],
            if sx > 0.0 { 1.7 } else { 0.7 },
        ));
    }
    // fleece skirt: a rolled belt over three tiers of locks
    let mut wb = Field::new(v(-9.0, -8.0, hh + 14.0), v(9.0, 9.0, hh + 25.0), cfg.vox(0.2));
    wb.apply_ops(&[add(Ellipsoid(belly, v(5.4, 4.5, 4.9), M3::ID), 1.6), add(Ellipsoid(pel, v(5.2, 4.2, 3.6), M3::ID), 1.4)]);
    for [z, w] in [[20.5, 0.8], [19.2, 0.72]] {
        f.add(
            limb(
                &linspace(0.0, 2.0 * PI, 33)
                    .map(|q| {
                        wb.surface_point(pp(0.0, 1.0, z), v(q.cos(), q.sin(), 0.0), 9.0).expect("a waist")
                            + v(0.25 * q.cos(), 0.25 * q.sin(), 0.0)
                    })
                    .collect::<Vec<_>>(),
                &vec![w; 33],
                2,
            ),
            0.1,
        );
    }
    for [z, l] in [[14.6, 3.0], [16.4, 3.0], [18.2, 2.9]] {
        shingle(
            &mut rng,
            &mut f,
            pp(0.0, 0.4, z),
            pp(0.0, 0.4, z + 0.2),
            v(0.0, 0.0, -1.0),
            1.0,
            0.72,
            &|r, f, p, d, g, w| lock(r, f, p, (d + g * 0.12).unit(), g, w, l, 0.9),
            &|_| true,
            4.0,
            14.0,
            &b,
        );
    }
    for (z, l, n) in [(15.6_f64, 3.4_f64, 5), (17.0, 3.4, 6), (18.6, 3.2, 7)] {
        // and hanging between them
        for i in 0..n {
            let x = (i as f64 - (n as f64 - 1.0) / 2.0) * 1.0;
            if let Some(p) = wb.surface_point(pp(x, 1.0, z.max(17.6)), v(0.0, -1.0, 0.0), 9.0) {
                lock(
                    &mut rng,
                    &mut f,
                    p - v(0.0, 0.0, (17.6 - z).max(0.0)),
                    v(0.0, -0.12, -1.0),
                    v(0.0, -1.0, 0.0),
                    0.72,
                    l,
                    0.7,
                );
            }
        }
    }
    for sx in [-1.0, 1.0] {
        let [hp, kn, _, _] = legs[sx];
        // over the thighs
        shingle(
            &mut rng,
            &mut f,
            hp + (kn - hp) * 0.1,
            hp + (kn - hp) * 0.55,
            (kn - hp).unit() + v(0.0, 0.0, -0.6),
            1.7,
            0.72,
            &|r, f, p, d, g, w| lock(r, f, p, (d + g * 0.12).unit(), g, w, 2.9, 0.9),
            &|p: V3| p[0] * sx > 0.6 && p[2] < hh + 19.0,
            2.3,
            5.5,
            &b,
        );
    }
    // tail, ending in a snake's head
    let tail = vec![
        pp(0.0, 4.6, 18.0),
        pp(-0.6, 9.4, 14.6),
        pp(-2.4, 13.6, 7.8),
        pp(-7.0, 16.6, 3.0),
        pp(-13.0, 14.8, 2.4),
        pp(-17.4, 10.0, 4.4),
        pp(-18.2, 5.6, 9.6),
        pp(-17.0, 6.0, 15.0),
        pp(-16.2, 3.4, 18.0),
    ];
    let qq = spline(&tail, 14);
    let rs = linspace(0.0, 1.0, qq.len())
        .map(|t| interp(t, &[0.0, 0.15, 0.5, 0.85, 1.0], &[2.9, 2.2, 1.75, 1.35, 1.15]))
        .collect::<Vec<_>>();
    let t_ops = vec![add(limb(&qq, &rs, 1), 0.6)];
    f.apply_ops(&t_ops);
    let s = arclen(&qq);
    for (i, h) in arange(1.5, s[s.len() - 1] - 0.4, 0.95).collect::<Vec<_>>().into_iter().enumerate() {
        let c = interp3(h, &s, &qq);
        let c2 = interp3(h + 0.3, &s, &qq);
        let (r, ax) = (interp(h, &s, &rs), (c2 - c).unit());
        let u = ax.cross(v(0.2, 0.1, 1.0)).unit();
        let vv = ax.cross(u);
        let m = ((2.0 * PI * r / 1.05) as usize).max(6);
        for j in 0..m {
            let q = 2.0 * PI * (j as f64 + 0.5 * (i % 2) as f64) / m as f64;
            let g = u * q.cos() + vv * q.sin();
            scale(&mut rng, &mut f, c + g * r, ax, g, 1.12);
        }
    }
    snake_head(cfg, &mut f, qq[qq.len() - 1] + v(0.0, -0.5, 0.2), v(0.1, -1.0, -0.12), v(0.0, 0.0, 1.0), 1.25);
    // head: hair, ears, horns, face
    let ll = |q: V3| hc + hm * q;
    let mut hb = Field::new(hc - V3::splat(8.0), hc + V3::splat(8.0), cfg.vox(0.2));
    hb.add(Ellipsoid(hc + hm * v(0.0, 0.3, 0.1), v(RX, RY, RZ), hm), 0.0);
    hb.add(limb(&[ll(v(0.0, 1.0, -1.0)), pp(0.0, 0.4, 33.0)], &[4.3, 4.3], 3), 1.0);
    shingle(
        &mut rng,
        &mut f,
        ll(v(0.0, 0.6, -5.2)),
        ll(v(0.0, 0.6, 5.0)),
        hm * v(0.0, 0.55, -1.0),
        1.45,
        0.72,
        &|r, f, p, d, g, w| lock(r, f, p, d, g, w, 3.1, 1.0),
        &|p: V3| hm.inv(p - hc)[1] > 0.4,
        2.4,
        8.0,
        &hb,
    );
    for sx in [-1.0, 1.0] {
        let mm = rot(0.0, sx * 74.0, 0.0) * rot(-18.0, 0.0, 0.0); // ear, out from under the horn
        let c = v(sx * 6.1, 0.4, 0.9);
        let t = cfg.pick(0.6, 0.75);
        f.add(Ellipsoid(ll(c), v(1.05, t, 2.1), hm * mm), 0.25);
        f.sub(Ellipsoid(ll(c) + hm * mm * v(0.0, -t, 0.1), v(0.6, t * 0.8, 1.45), hm * mm), 0.08);
        let horn = [v(3.0, 0.2, 3.4), v(5.6, 0.3, 4.6), v(7.9, -0.3, 6.6), v(8.2, -1.3, 9.4), v(6.7, -2.2, 11.8)]
            .into_iter()
            .map(|q| ll(v(sx * q[0], q[1], q[2])))
            .collect::<Vec<_>>();
        let ww = spline(&horn, 10);
        let hr = linspace(0.0, 1.0, ww.len())
            .map(|t| interp(t, &[0.0, 0.35, 0.75, 1.0], &[1.6, 1.32, 0.8, cfg.pick(0.36, 0.52)]))
            .collect::<Vec<_>>();
        f.add(limb(&ww, &hr, 1), 0.2);
        for i in (5..24).step_by(2) {
            // growth rings, fading toward the tip
            let ax = (ww[i + 1] - ww[i - 1]).unit();
            let u = ax.cross(v(0.0, 1.0, 0.2)).unit();
            let vv = ax.cross(u);
            f.add(
                limb(
                    &linspace(0.0, 2.0 * PI, 13)
                        .map(|q| ww[i] + (u * q.cos() + vv * q.sin()) * (hr[i] - 0.12))
                        .collect::<Vec<_>>(),
                    &vec![0.3 - 0.005 * i as f64; 13],
                    1,
                ),
                0.12,
            );
        }
    }
    face(cfg, &mut f, hc, hm, &mut rng);
    if cfg.fdm {
        // round the knife edges that a 0.4 mm nozzle cannot draw, and thicken everything
        f.map(|_, d| d.clamp(-1.0, 1.0));
        f.blur(0.75);
        f.map(|_, d| d - 0.12);
    }
    f.floor(hh - 0.5);
    f.map(|p, d| d.max(p[0].hypot(p[1]) - (if p[2] < hh + 0.4 { r_top - 0.2 } else { rr - 0.3 })));
    f.fill_voids(); // the air pockets sealed in between overlapping scales and locks
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    let head_top = hc[2] + RZ - hh;
    let mut out = textured_base(diam, Style::Earth, seed, cfg)?;
    for q in f.to_solid()?.decompose() {
        if q.bounding_box().is_some_and(|b| b.min()[2] < hh - 0.05) {
            out = out.union(&q);
        }
    }
    figure(out, &[("head_top", head_top)])
}

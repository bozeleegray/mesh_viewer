//! Tree Blight, Huge (on the 50 mm Large base, like the Hydra and Demogorgon): a dead tree that eats. It hauls itself along
//! on its roots, and one of them has a victim by the ribs and is lifting the bones to the maw.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{frame, rot, v, M3, UP, V3};
use crate::kits::anatomy::pelvis_ops;
use crate::kits::bones;
use crate::kits::monster::undead::skull_ops;
use crate::kits::prims::Stone;
use crate::kits::skeleton::{ribcage_ops, shoulder, spine_ops, thorax_spine};
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, Cone, Displace, Ellipsoid, Field, Op, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;

/// Limbs of the tree: tapered tubes, with their axes kept for the bark.
struct Limbs(Vec<(Vec<V3>, Vec<f64>)>);

/// How a limb is drawn: blend, points per knot, the course of the taper, the swelling of its joints, and whether it has bark.
#[derive(Clone, Copy)]
struct Shape {
    k: f64,
    n: usize,
    ease: f64,
    knots: f64,
    bark: bool,
}
const LIMB: Shape = Shape { k: 0.6, n: 7, ease: 1.0, knots: 0.0, bark: true };

impl Limbs {
    fn add(&mut self, f: &mut Field, pts: &[V3], r0: f64, r1: f64, shape: Shape) -> Vec<V3> {
        let q = spline(pts, shape.n);
        let (m, x) = ((q.len() - 1) as f64, pts[pts.len() - 1][0]);
        let radius = |i: usize| {
            let i = i as f64;
            (r1 + (r0 - r1) * (1.0 - i / m).powf(shape.ease)) * (1.0 + shape.knots * (0.75 * i + 5.0 * x).sin())
        };
        let rs: Vec<f64> = (0..q.len()).map(radius).collect();
        f.add(Tube::new(&q, &rs, false), shape.k);
        if shape.bark {
            self.0.push((q.clone(), rs));
        }
        q
    }
}

/// One segment of a limb, with the frame that is carried along the axis so the grain does not jump at a bend.
struct Seg {
    a: V3,
    mid: V3,
    e: V3,
    u: V3,
    w: V3,
    len: f64,
    r: [f64; 2],
    /// One wrap scale per limb, so the grain runs through the joints.
    mean: f64,
    /// Length of the limbs before it.
    start: f64,
}

/// Cut furrows along the limbs: noise stretched along the axis of the nearest limb and wrapped round it.
fn bark(cfg: &Cfg, f: &mut Field, axes: &[(Vec<V3>, Vec<f64>)], amp: f64, seed: u64) {
    let (mut segs, mut start) = (Vec::new(), 0.0);
    for (q, rs) in axes {
        let mut u = frame(q[1] - q[0], UP).0;
        let mean = rs.iter().sum::<f64>() / rs.len() as f64;
        for i in 0..q.len() - 1 {
            let e = q[i + 1] - q[i];
            let len = e.len();
            let e = e / len;
            u = (u - e * u.dot(e)).unit();
            segs.push(Seg {
                a: q[i],
                mid: (q[i] + q[i + 1]) / 2.0,
                e,
                u,
                w: e.cross(u),
                len,
                r: [rs[i], rs[i + 1]],
                mean,
                start,
            });
            start += len;
        }
        start += 7.0;
    }
    let (n1, n2) = (Noise3::new(1.0, seed), Noise3::new(0.55, seed + 1));
    let mut relief = Field { d: f.d.clone(), ..*f };
    relief.map(|p, d| {
        if d.abs() >= 0.9 {
            return 0.0;
        }
        let (mut best, mut c, mut weight) = (1e9, V3::default(), 0.0);
        for s in &segs {
            let reach = s.len / 2.0 + s.r[0] * 1.6 + 1.5;
            if (0..3).any(|k| (p[k] - s.mid[k]).abs() >= reach) {
                continue;
            }
            let w = p - s.a;
            let t = w.dot(s.e).clamp(0.0, s.len);
            let q = w - s.e * t;
            let r = q.len();
            let gap = r - (s.r[0] + (s.r[1] - s.r[0]) * t / s.len);
            if gap < best {
                best = gap;
                c = v(q.dot(s.u) / r.max(1e-3) * s.mean, q.dot(s.w) / r.max(1e-3) * s.mean, s.start + t);
                weight = (s.r[0] / 1.5).min(1.0);
            }
        }
        let (sn, cs) = (0.1 * c[2]).sin_cos(); // the grain spirals up the limbs
        let (x, y) = (c[0] * cs - c[1] * sn, c[0] * sn + c[1] * cs);
        let a = n1.at(v(x * 0.95, y * 0.95, c[2] * 0.12));
        let b = n2.at(v(x * 0.8, y * 0.8, c[2] * 0.25));
        let cut = (1.0 - a.abs() / 0.3).clamp(0.0, 1.0) * 0.95 + 0.3 * (1.0 - b.abs() / 0.2).clamp(0.0, 1.0) - 0.25;
        amp * weight * cut * ((3.0 - best) / 0.6).clamp(0.0, 1.0)
    });
    relief.blur(cfg.pick(0.16, 0.2) / f.h); // no shreds where two limbs meet
    f.d.iter_mut().zip(&relief.d).for_each(|(d, g)| *d += g);
}

/// A dead branch: crooked, forking, ending in hooks. Collects the forks and tips.
fn dead(
    cfg: &Cfg,
    f: &mut Field,
    tt: &mut Limbs,
    p: V3,
    d: V3,
    ll: f64,
    r: f64,
    rng: &mut Rng,
    depth: usize,
    tips: &mut Vec<(V3, V3, f64)>,
) {
    let d = d.unit();
    let s = d.cross(rng.normal3(0.0, 1.0)).unit();
    let end = p + d * ll;
    let qq = tt.add(
        f,
        &[p, p + d * ll * 0.35 + s * 0.13 * ll, p + d * ll * 0.7 - s * 0.09 * ll, end],
        r,
        r * 0.62,
        Shape { k: 0.35, n: 4, bark: r > 0.9, ..LIMB },
    );
    tips.push((end, d, r * 0.62));
    if depth == 0 {
        let e = (d + s * 0.9 - UP * 0.5).unit(); // a hooked end
        tt.add(
            f,
            &[end - d * 0.2, end + d * 0.8 + e * 0.3, end + d * 1.2 + e * 1.3],
            (r * 0.62).max(cfg.pick(0.3, 0.68)),
            cfg.pick(0.34, 0.68),
            Shape { k: 0.12, n: 4, bark: false, ..LIMB },
        );
        return;
    }
    let a = rng.uniform(0.0, 6.28);
    let (u, vv, _) = frame(d, UP);
    for i in 0..2 {
        let o = u * (a + PI * i as f64).cos() + vv * (a + PI * i as f64).sin();
        dead(
            cfg,
            f,
            tt,
            qq[qq.len() - 1 - i * 4],
            (d + o * rng.uniform(0.6, 0.95) + UP * 0.15).unit(),
            ll * rng.uniform(0.6, 0.78),
            (r * 0.62).max(cfg.pick(0.42, 0.7)),
            rng,
            depth - 1,
            tips,
        );
    }
}

/// A rotten split in the trunk at c, facing ax: a swollen rim, a deep hollow and splinters pointing in.
fn maw(cfg: &Cfg, f: &mut Field, c: V3, ax: V3, w: f64, t: f64, rng: &mut Rng) {
    let s = UP.cross(ax).unit();
    let vv = ax.cross(s);
    let mm = M3([s, vv, ax]);
    f.add(Ellipsoid(c - ax * 0.9, v(w + 1.5, t + 1.5, 1.9), mm), 1.2);
    let splinters = Noise3::new(1.6, 77);
    f.sub(Displace(Ellipsoid(c + ax * 0.4, v(w, t, 6.6), mm), move |p: V3| 0.35 * splinters.at(p), 0.4), 0.3);
    for i in 0..15 {
        let a = 2.0 * PI * i as f64 / 15.0 + rng.uniform(-0.09, 0.09);
        let rim = c + s * a.cos() * w * 1.02 + vv * a.sin() * t * 1.02;
        let q = f.surface_point(rim - ax * 6.0, ax, 11.0);
        let q = q.map_or(rim, |q| q - ax * 0.7);
        let inn = ((c - rim) + ax * rng.uniform(-0.6, 1.6)).unit();
        let ll = rng.uniform(1.5, 2.6) * (0.6 + 0.4 * a.sin().abs());
        f.add(Cone(q, q + inn * ll * 0.5 + ax * 0.25, 0.75, 0.55), 0.2);
        f.add(Cone(q + inn * ll * 0.5 + ax * 0.25, q + inn * ll, 0.6, cfg.pick(0.26, 0.55)), 0.05);
    }
}

fn coil(c: V3, ax: V3, r: f64, turns: f64, pitch: f64, a0: f64, n: f64) -> Vec<V3> {
    let (u, vv, w) = frame(ax, UP);
    let m = (turns * n) as usize;
    (0..m + 1)
        .map(|i| {
            c + (u * (a0 + 2.0 * PI * i as f64 / n).cos() + vv * (a0 + 2.0 * PI * i as f64 / n).sin()) * r
                + w * pitch * (i as f64 / n - turns / 2.0)
        })
        .collect::<Vec<_>>()
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1048;
    let diam = 50.0;
    let (r_b, hh, r_top) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.17, 0.175));
    let mut rng = Rng::new(seed);
    let zz = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let mut f = Field::new(v(-r_b, -r_b, hh - 0.8), v(r_b, r_b, hh + 58.0), h);
    let mut tt = Limbs(Vec::new());
    // trunk: two stems grown together and twisted, leaning toward the prey
    tt.add(
        &mut f,
        &[zz(-1.6, 5.0, 7.0), zz(-1.7, 4.2, 12.5), zz(-0.6, 2.8, 18.5), zz(0.4, 1.8, 24.0), zz(-0.8, 2.6, 30.0)],
        6.0,
        3.9,
        Shape { knots: 0.04, ..LIMB },
    );
    tt.add(
        &mut f,
        &[zz(2.8, 6.2, 6.5), zz(3.2, 4.0, 13.0), zz(2.0, 1.4, 19.0), zz(-1.8, 2.2, 25.0), zz(-3.4, 4.4, 31.0)],
        4.2,
        2.6,
        Shape { k: 1.3, knots: 0.05, bark: false, ..LIMB },
    );
    let burl = Noise3::new(2.5, seed);
    f.add(Displace(Ellipsoid(zz(0.0, 5.2, 7.6), v(6.8, 5.6, 3.6), M3::ID), move |p: V3| 0.5 * burl.at(p), 0.6), 1.5);
    // five roots carry it, arched like legs
    for [a, r, zt, r0] in [
        [-104.0_f64, 15.5_f64, 8.8_f64, 2.6_f64],
        [-14.0, 15.0, 8.6, 2.6],
        [46.0, 14.0, 8.0, 2.5],
        [112.0, 13.0, 8.4, 2.5],
        [188.0, 15.0, 9.2, 2.6],
    ] {
        let t = a.to_radians();
        let (o, s) = (v(t.cos(), t.sin(), 0.0), v(-t.sin(), t.cos(), 0.0));
        let c = zz(0.3, 4.6, 0.0);
        let w = rng.uniform(-1.6, 1.6);
        let qq = tt.add(
            &mut f,
            &[
                c + o * 2.0 + UP * 7.5,
                c + o * 5.6 + UP * zt + s * w * 0.4,
                c + o * 9.4 + UP * (zt * 0.72) + s * w,
                c + o * (r - 1.6) + UP * 2.4 + s * w * 0.6,
                c + o * r + UP * 0.9,
            ],
            r0,
            1.3,
            Shape { k: 1.2, knots: 0.06, ..LIMB },
        );
        for [b, ll] in [[-0.75_f64, 3.8_f64], [0.0, 4.8], [0.8, 3.6]] {
            // split toes
            let d = o * b.cos() + s * b.sin();
            let e = qq[qq.len() - 1];
            tt.add(
                &mut f,
                &[
                    e + UP * 0.9 - d * 0.5,
                    e + d * ll * 0.4 + UP * 0.35,
                    e + d * ll * 0.75 + s * 0.4 * (3.0 * b + a).sin() - UP * 0.5,
                    e + d * ll - UP * 1.2,
                ],
                1.15,
                cfg.pick(0.5, 0.7),
                Shape { k: 0.4, n: 4, ..LIMB },
            );
        }
        for j in [6, 12, 17] {
            // rootlets
            let q = qq[j];
            let d = (-UP + s * rng.uniform(-0.7, 0.7) + o * rng.uniform(-0.3, 0.3)).unit();
            let ll = rng.uniform(2.0, 3.6).min(q[2] - hh - 0.5);
            if ll > 1.0 {
                tt.add(
                    &mut f,
                    &[q, q + d * ll * 0.5 + s * 0.3, q + d * ll],
                    0.75,
                    cfg.pick(0.38, 0.6),
                    Shape { k: 0.35, n: 4, bark: false, ..LIMB },
                );
            }
        }
    }
    // the sixth, the grasping root: out over the ground, up, and three times round the victim's ribs
    let (vc, v_r) = (zz(8.6, -13.4, 16.4), rot(-14.0, 24.0, -32.0));
    let vax = (v_r * v(0.0, 0.0, 1.0)).unit();
    let coil = coil(vc - vax * 0.6, vax, 3.5, 1.9, 2.7, 3.9, 10.0);
    tt.add(
        &mut f,
        &[
            vec![
                zz(2.6, 2.4, 7.0),
                zz(5.6, -2.0, 6.2),
                zz(7.4, -7.0, 3.2),
                zz(10.6, -11.6, 4.0),
                zz(13.6, -12.8, 8.6),
                (coil[0] + zz(13.4, -11.6, 11.2)) / 2.0 + UP * 0.4,
            ],
            coil[1..].to_vec(),
        ]
        .concat(),
        2.3,
        0.62,
        Shape { n: 4, k: 0.7, ease: 0.8, ..LIMB },
    );
    // boughs that claw forward
    let r1 = tt.add(
        &mut f,
        &[zz(-1.8, 2.0, 25.0), zz(-7.6, 0.6, 27.4), zz(-13.2, -2.4, 26.6), zz(-15.4, -7.4, 22.0), zz(-13.6, -11.8, 17.4)],
        2.9,
        1.5,
        Shape { k: 1.2, knots: 0.08, ..LIMB },
    );
    let l1 = tt.add(
        &mut f,
        &[zz(1.6, 1.8, 24.5), zz(7.4, 0.6, 28.4), zz(13.0, -2.2, 30.0), zz(15.2, -7.0, 33.0), zz(13.0, -11.6, 34.6)],
        2.9,
        1.5,
        Shape { k: 1.2, knots: 0.08, ..LIMB },
    );
    for qq in [r1, l1] {
        let (e, d) = (qq[qq.len() - 1], (qq[qq.len() - 1] - qq[qq.len() - 5]).unit());
        let (u, vv, _) = frame(d, UP);
        f.add(Sphere(e, 1.8), 0.6);
        for [a, ll] in [[0.4_f64, 6.0_f64], [1.7, 6.8], [2.9, 6.2], [4.6, 4.6]] {
            // long hooked claws
            let o = u * a.cos() + vv * a.sin();
            tt.add(
                &mut f,
                &[e, e + d * 0.35 * ll + o * 2.1, e + d * 0.75 * ll + o * 2.3 - UP * 0.3, e + d * ll + o * 0.9 - UP * 1.4],
                1.05,
                cfg.pick(0.34, 0.6),
                Shape { k: 0.45, n: 5, ..LIMB },
            );
        }
        for (i, o, ll) in [(8, v(0.1, 0.5, 1.0), 4.2), (13, v(0.2, -0.6, 1.0), 3.6), (17, v(-0.4, 0.8, -0.6), 3.0)] {
            dead(
                cfg,
                &mut f,
                &mut tt,
                qq[i],
                o.zip(v(e[0].signum(), 1.0, 1.0), |a, b| a * b),
                ll,
                0.95,
                &mut rng,
                usize::from(ll > 3.5),
                &mut Vec::new(),
            );
        }
    }
    // the bare crown
    let mut tips = Vec::new();
    for (d, ll, r, z) in [
        (v(-0.35, 0.25, 1.0), 8.0, 2.1, 29.5),
        (v(0.75, 0.35, 0.85), 8.0, 1.9, 28.0),
        (v(-0.95, 0.45, 0.65), 7.6, 1.8, 28.5),
        (v(0.15, 1.0, 0.6), 7.4, 1.8, 28.0),
        (v(0.35, -0.55, 1.0), 7.0, 1.6, 28.5),
        (v(-0.4, 0.9, 1.0), 6.4, 1.5, 29.0),
    ] {
        dead(cfg, &mut f, &mut tt, zz(if d[0] < 0.0 { -1.6 } else { 0.2 }, 2.8, z - 1.5), d, ll, r, &mut rng, 3, &mut tips);
    }
    // the maw, and two unequal hollows over it
    let q = f.surface_point(zz(0.2, 4.0, 15.2), v(0.0, -1.0, 0.0), 16.0).ok_or("no skin where q belongs")?;
    bark(cfg, &mut f, &tt.0, cfg.pick(0.85, 0.75), seed + 3);
    maw(cfg, &mut f, q + v(0.0, 0.3, 0.0), v(0.08, -1.0, 0.05).unit(), 4.0, 5.0, &mut rng);
    for [x, z, a, b] in [[-2.5, 22.6, 1.5, 1.05], [2.5, 23.2, 1.15, 0.85]] {
        let p = f.surface_point(zz(x, 3.0, z), v(0.1 * x.signum(), -1.0, 0.0), 14.0).ok_or("no skin where p belongs")?;
        let mm = rot(0.0, x.signum() * 26.0, 0.0);
        f.add(Ellipsoid(p + v(0.0, 0.5, 0.0), v(a + 0.9, 1.3, b + 0.85), mm), 0.7);
        f.sub(Ellipsoid(p - v(0.0, 0.6, 0.0), v(a, 2.6, b), mm), 0.25);
    }
    // the victim: a skeleton hanging in the coil, skull thrown back
    let rc = ribcage_ops(cfg, vc, v_r, 1.12, 0.34, 1.0);
    let thorax = thorax_spine(vc, v_r, 1.12);
    let vvv = |q: V3| vc + v_r * q;
    let pc = vvv(v(0.3, 0.6, -6.6));
    let (pv, pi) = pelvis_ops(cfg, pc, v_r * rot(12.0, 0.0, 10.0), 1.05);
    let (sk, si) = skull_ops(cfg, vvv(v(0.5, 0.9, 6.3)), v_r * rot(-38.0, 16.0, 14.0), 1.0, 32.0, true);
    let back = (v_r * v(0.0, 1.0, 0.0)).unit();
    let mut spine = vec![pi.sacrum_top, (pi.sacrum_top + thorax[0]) / 2.0 + back * 0.2];
    spine.extend(thorax);
    spine.push(si.base);
    let column = spine_ops(cfg, &spine, back, 0.72, 0.42, 0.62);
    let mut ops: Vec<Op> = rc.into_iter().chain(pv).chain(sk).chain(column).collect();
    for (sx, el, wr) in [(1.0, v(1.6, -0.6, -4.2), v(1.3, -2.4, -7.6)), (-1.0, v(-1.8, -1.6, -3.4), v(-0.8, -4.6, -5.6))] {
        // arms hang plumb
        let s0 = shoulder(vc, v_r, 1.12, sx);
        let (e0, w0) = (s0 + el, s0 + wr);
        ops.extend(
            [bones::bone(cfg, s0, e0, 0.45, 0.8), bones::bone(cfg, e0, w0, 0.45, 0.75)].into_iter().flatten().collect::<Vec<_>>(),
        );
        for j in [-1.0, 0.0, 1.0] {
            ops.push(add(
                Cone(w0, w0 + (w0 - e0).unit() * 1.7 + v(0.5 * j, 0.2 * j, 0.0), cfg.pick(0.36, 0.55), cfg.pick(0.36, 0.55)),
                0.1,
            ));
        }
    }
    for sx in [1.0, -1.0] {
        let h0 = pi.hips[sx];
        let k0 = if sx > 0.0 { h0 + v(0.9 * sx, -1.3, -5.4) } else { h0 + v(-0.6, -0.8, -4.0) };
        ops.extend(bones::bone(cfg, h0, k0, 0.52, 0.9)); // the right leg is gone below the knee
    }
    f.apply_ops(&ops);
    // older meals: skulls spiked on the crown, bones caught in the forks
    let big = tips.iter().copied().filter(|t| t.2 > cfg.pick(0.4, 0.6)).collect::<Vec<_>>();
    let mut used = Vec::new();
    let mut front = big.clone();
    front.sort_by(|a, b| a.0[1].total_cmp(&b.0[1]));
    for (e, _, _) in front {
        // the front ones first
        if used.len() < 4 && used.iter().all(|&g| (e - g).len() > 7.5) && e[0].hypot(e[1]) < 19.5 {
            used.push(e);
            let (ops, _) = skull_ops(
                cfg,
                e + UP * 0.9,
                rot(rng.uniform(-10.0, 15.0), rng.uniform(-20.0, 20.0), rng.uniform(-40.0, 40.0)),
                1.0,
                14.0,
                true,
            );
            f.apply_ops(&ops);
        }
    }
    let mut n = 0;
    for (e, _, _) in big.iter().rev().copied() {
        if n < 5 && used.iter().all(|&g| (e - g).len() > 4.0) {
            let o = v(rng.normal(0.0, 1.0), rng.normal(0.0, 1.0), 0.4).unit();
            f.apply_ops(&bones::bone(cfg, e - o * 2.6 + UP * 0.2, e + o * 2.8 + UP * 0.2, 0.5, 0.85));
            used.push(e);
            n += 1;
        }
    }
    let head_top = tips.iter().copied().map(|t| t.0[2]).fold(f64::MIN, f64::max) - hh;
    // base: heaved soil, clods, bones, a dropped sword, a dead sapling
    let nz = Noise3::new(1.7, seed + 8);
    let lump = |p: V3| 0.45 * nz.at(p);
    for i in 0..16 {
        let a = 2.0 * PI * i as f64 / 16.0 + rng.uniform(-0.1, 0.1);
        let s = rng.uniform(1.4, 2.4);
        f.add(
            Displace(
                Ellipsoid(
                    zz(0.4 + 8.2 * a.cos(), 5.4 + 7.6 * a.sin(), 0.1),
                    v(s * 1.2, s, s * 0.62),
                    rot(0.0, 0.0, a.to_degrees()),
                ),
                lump,
                0.5,
            ),
            0.6,
        );
    }
    for i in 0..16 {
        let (a, r, s) = (rng.uniform(0.0, 6.28), rng.uniform(12.0, 21.0), rng.uniform(0.6, 1.4));
        f.add(
            Stone::new(
                zz(r * a.cos(), r * a.sin(), 0.3 * s),
                v(s, 0.85 * s, 0.75 * s),
                rot(0.0, 0.0, 40.0 * i as f64),
                seed + 30 + i,
                12,
                0.2,
            ),
            0.15,
        );
    }
    let mut ops = bones::sword(cfg, zz(-4.4, -19.8, 0.75), v(-1.0, 0.62, 0.05).unit(), 9.5, 90.0);
    let (s2, _) = skull_ops(cfg, zz(-12.6, -8.4, 1.5), rot(-12.0, 14.0, -20.0), 1.0, 0.0, true);
    ops.extend(s2);
    ops.extend(bones::bone(cfg, zz(2.6, -17.8, 0.65), zz(7.4, -19.6, 0.65), 0.5, 0.9));
    ops.extend(bones::bone(cfg, zz(17.8, 2.0, 0.65), zz(19.4, 7.0, 0.65), 0.5, 0.9));
    ops.extend(bones::bone(cfg, zz(-19.6, 1.6, 0.65), zz(-17.6, -3.6, 0.65), 0.5, 0.85));
    ops.extend(bones::bone(cfg, zz(-6.0, 19.2, 0.65), zz(-1.0, 20.0, 0.65), 0.5, 0.85));
    f.apply_ops(&ops);
    let mut t2 = Limbs(Vec::new());
    dead(cfg, &mut f, &mut t2, zz(-13.4, 11.2, -0.4), v(-0.1, 0.1, 1.0), 4.6, 0.95, &mut rng, 2, &mut Vec::new());
    f.map(|p, d| {
        d.max(if p[2] < hh + 2.0 {
            (hh - 0.6 - p[2]).max((p[0].powi(2) + p[1].powi(2)).sqrt() - (r_top - 0.2))
        } else {
            (p[0].powi(2) + p[1].powi(2)).sqrt() - (r_b - 0.1)
        })
    });
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    f.fill_voids();
    figure(base.union(&f.to_solid()?), &[("head_top", head_top)])
}

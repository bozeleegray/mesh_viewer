//! Anubis, Medium, 25 mm base: the jackal-headed god of the dead of Egyptian myth, embalmer and guardian of
//! tombs, at work on a mummy. He bends over the lion bier for the Opening of the Mouth, the ritual adze at the
//! dead man's lips and a hand on his chest, and the rite is working: an arm has burst out of the wrappings and
//! taken the god by the forearm.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, Pair, UP, V3, basis, interp, linspace, modulo, rot, v};
use crate::kits::human::{Pchip, bare_foot_ops};
use crate::kits::limbs::limb;
use crate::kits::nile::jar;
use crate::kits::pose::fist;
use crate::kits::prims::Stretched;
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Op, Prim, Ring, Sphere, add, smax};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const DIAM: f64 = 25.0;
/// the hips stand this far behind the middle of the base
const PY: f64 = 3.7;
/// middle line of the bier
const BY: f64 = -4.0;
/// top of its mattress
const BZ: f64 = 7.3;

/// The torso's bent spine: upright body coordinates (x, y, z) to the world. The hips stay level, the
/// belly takes up the lean and everything above z = 20 moves with the chest.
struct Bend {
    z: Vec<f64>,
    r: Vec<M3>,
    p: Vec<V3>,
}

impl Bend {
    fn new(lean: f64, turn: f64, tilt: f64) -> Bend {
        let z: Vec<f64> = linspace(14.0, 20.0, 25).collect();
        let r: Vec<M3> = z
            .iter()
            .map(|z| {
                let t = (z - 14.0) / 6.0;
                let q = t * t * (3.0 - 2.0 * t);
                rot(lean * q, tilt * q, turn * q)
            })
            .collect();
        let (mut at, mut p) = (v(0.0, PY, 14.0), Vec::new());
        for m in &r {
            p.push(at);
            at = at + *m * v(0.0, 0.0, z[1] - z[0]);
        }
        Bend { z, r, p }
    }

    fn index(z: f64) -> usize {
        ((z - 14.0) / 0.25).round_ties_even().clamp(0.0, 24.0) as usize
    }

    fn rot(&self, z: f64) -> M3 {
        self.r[Bend::index(z)]
    }

    fn at(&self, x: f64, y: f64, z: f64) -> V3 {
        let i = Bend::index(z);
        self.p[i] + self.r[i] * v(x, y, z - self.z[i])
    }

    /// World to upright coordinates, for the chest.
    fn chest(&self) -> impl Fn(V3) -> V3 + Send + Sync + 'static {
        let (r, p) = (self.r[24], self.p[24]);
        move |q: V3| r.inv(q - p) + v(0.0, 0.0, 20.0)
    }
}

// ------------------------------------------------------------------ the god
fn torso(b: &Bend) -> Vec<Op> {
    let e = |x: f64, y: f64, z: f64, r: V3, k: f64, rr: M3| add(Ellipsoid(b.at(x, y, z), r, b.rot(z) * rr), k);
    let lim = |pts: &[[f64; 3]], rs: &[f64], k: f64| {
        add(limb(&pts.iter().map(|p| b.at(p[0], p[1], p[2])).collect::<Vec<_>>(), rs, 6), k)
    };
    let mut ops = vec![
        e(0.0, 0.0, 14.3, v(2.45, 1.8, 2.0), 0.0, M3::ID),
        e(0.0, -0.1, 16.8, v(2.15, 1.55, 2.4), 0.9, M3::ID),
        e(0.0, 0.05, 20.4, v(2.9, 1.9, 2.8), 1.0, M3::ID),
        e(0.0, 0.45, 22.9, v(3.45, 1.3, 1.2), 0.9, M3::ID),
        lim(&[[0.0, 0.4, 22.8], [0.0, 0.0, 24.5], [0.0, -0.7, 26.2]], &[1.6, 1.25, 1.2], 0.8),
    ];
    for sx in [-1.0, 1.0] {
        ops.push(e(sx * 1.4, -1.3, 21.75, v(1.45, 0.8, 1.0), 0.3, rot(-6.0, sx * 14.0, 0.0)));
        ops.push(e(sx * 2.3, 0.35, 20.0, v(0.85, 1.25, 2.3), 0.5, rot(0.0, sx * 10.0, 0.0)));
        ops.push(e(sx * 1.6, 1.45, 21.4, v(1.05, 0.62, 1.6), 0.35, rot(0.0, sx * 18.0, 0.0)));
        ops.push(e(sx * 0.8, 1.2, 17.8, v(0.75, 0.6, 2.2), 0.55, M3::ID));
        ops.push(e(sx * 1.75, -0.8, 17.4, v(0.6, 0.85, 1.6), 0.35, rot(0.0, -sx * 12.0, 0.0)));
        ops.push(lim(&[[sx * 0.7, 0.4, 25.0], [sx * 2.0, 0.35, 23.9], [sx * 3.4, 0.2, 23.2]], &[0.75, 0.8, 0.75], 0.5));
        for (i, z) in [19.1, 17.95, 16.8].into_iter().enumerate() {
            ops.push(e(sx * 0.6, -1.45 + 0.05 * i as f64, z, v(0.62, 0.42, 0.6), 0.16, M3::ID));
        }
    }
    ops
}

fn arm(sh: V3, el: V3, wr: V3) -> Vec<Op> {
    let (u, vv) = ((el - sh).unit(), (wr - el).unit());
    let out = u.cross(vv).unit();
    let front = out.cross(u).unit(); // the inside of the elbow
    vec![
        add(Ellipsoid(sh + u * 0.55, v(1.2, 1.25, 1.7), basis(u, front)), 0.45),
        add(limb(&[sh, el], &[0.95, 0.7], 6), 0.4),
        add(Ellipsoid(sh + (el - sh) * 0.58 + front * 0.32, v(0.72, 0.68, 1.45), basis(u, front)), 0.22),
        add(Ellipsoid(sh + (el - sh) * 0.52 - front * 0.42, v(0.7, 0.6, 1.6), basis(u, front)), 0.22),
        add(Sphere(el - front * 0.1, 0.7), 0.25),
        add(limb(&[el, el + (wr - el) * 0.35, wr], &[0.72, 0.84, 0.54], 6), 0.3),
        add(Ellipsoid(el + vv * 1.2 + out * 0.25, v(0.72, 0.8, 1.35), basis(vv, front)), 0.25),
    ]
}

fn leg(hp: V3, kn: V3, an: V3, sx: f64) -> Vec<Op> {
    let (t, s) = ((kn - hp).unit(), (an - kn).unit());
    vec![
        add(limb(&[hp, (hp + kn) / 2.0, kn], &[1.6, 1.38, 0.96], 6), 0.6),
        add(Ellipsoid(hp + (kn - hp) * 0.72 + v(sx * -0.45, -0.35, 0.0), v(0.6, 0.65, 1.2), basis(t, v(0.0, -1.0, 0.0))), 0.25),
        add(Ellipsoid(kn + v(0.0, -0.55, 0.05), v(0.62, 0.5, 0.7), M3::ID), 0.18),
        add(limb(&[kn, kn + (an - kn) * 0.45, an], &[0.93, 0.8, 0.54], 6), 0.35),
        // calf
        add(Ellipsoid(kn + (an - kn) * 0.31 + v(sx * 0.32, 0.55, 0.0), v(0.58, 0.68, 1.7), basis(s, v(0.0, 1.0, 0.0))), 0.22),
        add(Ellipsoid(kn + (an - kn) * 0.35 + v(-sx * 0.36, 0.5, 0.0), v(0.55, 0.66, 1.7), basis(s, v(0.0, 1.0, 0.0))), 0.22),
        add(limb(&[kn + v(0.0, -0.6, -0.9), an + v(0.0, -0.35, 0.8)], &[0.4, 0.3], 6), 0.25),
        add(limb(&[an + v(0.0, 0.55, 2.2), an + v(0.0, 0.55, 0.0)], &[0.32, 0.28], 2), 0.25), // tendon
    ]
}

/// An open hand laid on a surface: palm block, four jointed fingers and a thumb on the side `thumb`.
fn flat_hand(cfg: &Cfg, f: &mut Field, wr: V3, c: V3, fwd: V3, palm: V3, thumb: f64) {
    let (fwd, palm) = (fwd.unit(), palm.unit());
    let palm = (palm - fwd * palm.dot(fwd)).unit();
    let sd = palm.cross(fwd).unit() * thumb;
    f.add(limb(&[wr, c - fwd * 0.3], &[0.52, 0.5], 2), 0.2);
    f.add(Ellipsoid(c, v(0.92, 0.42, 1.0), M3([sd, fwd.cross(sd), fwd])), 0.2);
    for (x, ln) in [(0.66, 1.0), (0.22, 1.15), (-0.22, 1.08), (-0.64, 0.85)] {
        let a = c + sd * x + fwd * 0.65 - palm * 0.1;
        let d = (fwd + sd * x * 0.32).unit();
        let m = a + d * 0.75 * ln - palm * 0.05;
        let rs = [cfg.r_feature(0.28), cfg.r_feature(0.27), cfg.r_feature(0.22)];
        f.add(limb(&[a, m, m + d * 0.7 * ln + palm * 0.3], &rs, 3), 0.06);
        f.add(Sphere(a - palm * 0.12, 0.29), 0.08);
    }
    let pts = [c - fwd * 0.4 + sd * 0.6, c + sd * 1.25 + fwd * 0.2, c + sd * 1.45 + fwd * 0.95 + palm * 0.2];
    f.add(limb(&pts, &[0.34, cfg.r_feature(0.3), cfg.r_feature(0.24)], 3), 0.1);
}

/// A tall pointed ear cupped to the front. Columns of M: across, front, up; ln the length.
fn ear(cfg: &Cfg, b: V3, m: M3, ln: f64, w: f64) -> impl Prim {
    let t = cfg.pick(0.62, 1.0);
    let func = move |p: V3| {
        let d = m.inv(p - b);
        let (u, vv, z) = (d[0], d[1], d[2]);
        let q = (z / ln).clamp(0.0, 1.0);
        let half = w * interp(q, &[0.0, 0.12, 0.3, 0.5, 0.7, 0.88, 1.0], &[0.8, 0.96, 1.0, 0.84, 0.56, 0.27, 0.1]) + 0.1;
        let vv = vv - 0.5 * (u / w).powi(2) + 0.2 * q * q; // cupped, the tip leaning back
        let rim = 0.13 * (-((u.abs() - half + 0.22) / 0.13).powi(2)).exp();
        let body = smax(u.abs() - half, vv.abs() - t / 2.0 - rim * f64::from(u8::from(vv > 0.0)), 0.2);
        smax(body, (-0.6 - z).max(z - ln), 0.2) * 0.75
    };
    let c = b + m.0[2] * ln / 2.0;
    Func(func, c - V3::splat(ln * 0.68), c + V3::splat(ln * 0.68))
}

fn wig(b: &Bend, c: V3, m: M3, s: f64) -> Vec<Op> {
    let mut ops = vec![add(Ellipsoid(c + m * v(0.0, 0.95, -0.15) * s, v(1.72, 1.5, 1.72) * s, m), 0.0)];
    // the fall down the back, then a lappet hanging from each side of the head onto the chest
    let top = c + m * v(0.0, 1.5, -0.6) * s;
    let q = [top, b.at(0.0, 1.55, 24.6), b.at(0.0, 2.05, 23.0), b.at(0.0, 2.15, 21.3)];
    ops.push(add(ribbon(&q, &[1.55, 1.8, 1.75, 1.5], &[0.85, 0.75, 0.6, 0.5], m.0[0]), 0.5));
    for sx in [-1.0, 1.0] {
        let q = [
            c + m * v(sx * 1.45, 0.65, -0.1) * s,
            c + m * v(sx * 1.6, 0.55, -1.5) * s,
            b.at(sx * 1.75, -1.5, 23.4),
            b.at(sx * 1.65, -2.3, 21.3),
        ];
        ops.push(add(ribbon(&q, &[0.7, 0.85, 0.9, 0.85], &[0.75, 0.7, 0.55, 0.45], m.0[0]), 0.3));
    }
    ops
}

/// A flat strip along a curve: half-widths w across `side`, half-thicknesses t.
fn ribbon(pts: &[V3], w: &[f64], t: &[f64], side: V3) -> impl Prim {
    let q = spline(pts, 6);
    let along: Vec<f64> = linspace(0.0, 1.0, q.len()).collect();
    let [w, t] = [w, t].map(|a| {
        let knots: Vec<f64> = linspace(0.0, 1.0, a.len()).collect();
        along.iter().map(|&u| interp(u, &knots, a)).collect::<Vec<_>>()
    });
    let side = side.unit();
    let m = w.iter().chain(&t).copied().fold(f64::NEG_INFINITY, f64::max);
    let lo = q.iter().copied().reduce(V3::min).expect("points") - V3::splat(m);
    let hi = q.iter().copied().reduce(V3::max).expect("points") + V3::splat(m);
    let func = move |p: V3| {
        let mut out = f64::INFINITY;
        for i in 0..q.len() - 1 {
            let (a, b) = (q[i], q[i + 1]);
            let e = b - a;
            let l = e.len();
            let e = e / l;
            let sd = (side - e * side.dot(e)).unit();
            let nn = e.cross(sd);
            let d = p - a;
            let (g, x, y) = (d.dot(e), d.dot(sd), d.dot(nn));
            let u = (g / l).clamp(0.0, 1.0);
            let (hw, ht) = (w[i] + (w[i + 1] - w[i]) * u, t[i] + (t[i + 1] - t[i]) * u);
            let dx = (x.abs() - (hw - ht).max(0.0)).max(0.0);
            out = out.min((dx * dx + y * y + (g - u * l).powi(2)).sqrt() - ht);
        }
        out
    };
    Func(func, lo, hi)
}

/// Cut stripes where the wig itself is the surface. `along`: the stripe coordinate.
fn stripes(f: &mut Field, wig: &[Op], along: impl Fn(V3) -> f64 + Sync, pitch: f64) {
    let lo = wig.iter().map(|o| o.prim.bbox().0).reduce(V3::min).expect("parts") - V3::splat(1.0);
    let hi = wig.iter().map(|o| o.prim.bbox().1).reduce(V3::max).expect("parts") + V3::splat(1.0);
    let (flo, h, size) = (f.lo, f.h, f.n);
    let i0: [f64; 3] = std::array::from_fn(|k| ((lo[k] - flo[k]) / h).floor().clamp(0.0, size[k] as f64));
    let i1: [f64; 3] = std::array::from_fn(|k| (((hi[k] - flo[k]) / h).ceil() + 1.0).clamp(0.0, size[k] as f64));
    let mut w = Field::new(flo + V3(i0) * h, flo + (V3(i1) - V3::splat(1.0)) * h, h);
    w.apply_ops(wig);
    let n: [f64; 3] = std::array::from_fn(|k| (w.n[k] as f64).min(i1[k] - i0[k]));
    f.map(|p, d| {
        if !(0..3).all(|k| (i0[k]..i0[k] + n[k]).contains(&((p[k] - flo[k]) / h).round())) {
            return d;
        }
        if d.abs() < 0.6 && (w.sample(p) - d).abs() < 0.05 {
            d + 0.14 * (0.45 + 0.8 * (2.0 * PI * along(p) / pitch).sin()).clamp(0.0, 1.0)
        } else {
            d
        }
    });
}

/// The jackal's head. Local -y is forward, z up.
fn head(cfg: &Cfg, f: &mut Field, c: V3, m: M3, s: f64) {
    let l = |x: f64, y: f64, z: f64| c + m * (v(x, y, z) * s);
    let e = |q: V3, r: V3, rr: M3| Ellipsoid(l(q[0], q[1], q[2]), r * s, m * rr);
    let lim = |pts: &[[f64; 3]], rs: &[f64], n: usize| {
        limb(&pts.iter().map(|p| l(p[0], p[1], p[2])).collect::<Vec<_>>(), &rs.iter().map(|r| r * s).collect::<Vec<_>>(), n)
    };
    f.add(e(v(0.0, 0.2, 0.25), v(1.38, 1.6, 1.3), M3::ID), 0.25);
    let muzzle = [[0.0, -0.6, 0.15], [0.0, -1.75, -0.12], [0.0, -2.9, -0.28], [0.0, -3.95, -0.36]];
    f.add(lim(&muzzle, &[1.02, 0.82, 0.66, 0.52], 5), 0.4); // muzzle
    let jaw = [[0.0, 0.3, -0.85], [0.0, -1.4, -0.92], [0.0, -2.7, -0.98], [0.0, -3.55, -0.94]];
    f.add(lim(&jaw, &[0.82, 0.6, 0.46, 0.36], 5), 0.12); // jaw
    for sx in [-1.0, 1.0] {
        f.add(e(v(sx * 0.85, -0.25, -0.35), v(0.6, 0.95, 0.75), M3::ID), 0.3); // cheek
        f.add(e(v(sx * 0.36, -3.1, -0.45), v(0.4, 0.85, 0.42), M3::ID), 0.15); // lip pad
        let lip = [[sx * 0.3, -4.2, -0.78], [sx * 0.72, -3.2, -0.8], [sx * 0.86, -2.0, -0.74], [sx * 1.2, -0.95, -0.42]];
        f.sub(lim(&lip, &[0.12, 0.13, 0.13, 0.11], 5), 0.05); // lip line
        for j in 0..3 {
            // whisker pits
            f.sub(Sphere(l(sx * 0.76, -3.45 + 0.42 * f64::from(j), -0.32 + 0.1 * f64::from(j % 2)), 0.1), 0.04);
        }
        // eye: a socket, the ball, a heavy lid, and the kohl line running back
        f.sub(e(v(sx * 0.92, -1.12, 0.42), v(0.3, 0.46, 0.28), rot(0.0, 0.0, sx * 28.0)), 0.08);
        f.add(e(v(sx * 0.8, -1.08, 0.4), v(0.28, 0.36, 0.24), rot(0.0, 0.0, sx * 28.0)), 0.02);
        let lid = [[sx * 0.42, -1.72, 0.42], [sx * 0.86, -1.32, 0.74], [sx * 1.2, -0.6, 0.72], [sx * 1.42, 0.05, 0.52]];
        f.add(lim(&lid, &[0.17, 0.2, 0.18, 0.15], 5), 0.06);
        let kohl = [[sx * 0.6, -1.75, 0.2], [sx * 1.0, -1.1, 0.12], [sx * 1.28, -0.4, 0.2], [sx * 1.45, 0.1, 0.3]];
        f.add(lim(&kohl, &[0.14, 0.16, 0.15, 0.13], 5), 0.05);
    }
    f.add(e(v(0.0, -4.3, -0.14), v(0.46, 0.36, 0.36), M3::ID), 0.08); // nose
    for sx in [-1.0, 1.0] {
        f.sub(Sphere(l(sx * 0.27, -4.6, -0.1), 0.12 * s), 0.04);
    }
    f.sub(lim(&[[0.0, -1.2, 1.12], [0.0, -2.0, 0.72]], &[0.1, 0.08], 2), 0.15); // furrow between the brows
    for sx in [-1.0, 1.0] {
        let flip = M3([v(1.0, 0.0, 0.0), v(0.0, -1.0, 0.0), v(0.0, 0.0, 1.0)]);
        let me = m * rot(6.0, sx * 13.0, 0.0) * rot(0.0, 0.0, sx * 14.0) * flip;
        f.add(ear(cfg, l(sx * 0.92, 0.5, 1.0), me, 4.9, 1.12), 0.18);
    }
}

struct Joints {
    sh: Pair<V3>,
    el: Pair<V3>,
    wr: Pair<V3>,
    hip: Pair<V3>,
    kn: Pair<V3>,
    an: Pair<V3>,
}

/// Finely pleated kilt wrapped to the front, with a stiff banded apron panel (`_kilt` of `detailed/sobek.py`).
fn kilt(cfg: &Cfg, hh: f64) -> impl Prim + 'static {
    let hollow = cfg.pick(0.7, 1.1);
    let (z0, z1) = (hh + 9.2, hh + 15.7);
    let ns = Noise3::new(2.0, 5);
    let func = move |p: V3| {
        let q = ((z1 - p[2]) / (z1 - z0)).clamp(0.0, 1.05);
        let cy = -0.1 - 0.42 * q;
        let (rx, ry) = (2.5 + 0.98 * q.powf(0.7), 1.95 + 1.75 * q.powf(0.62));
        let y = p[1] - cy;
        let r = ((p[0] / rx).abs().powf(2.6) + (y / ry).abs().powf(2.6)).powf(1.0 / 2.6) + 1e-06;
        let a = p[0].atan2(-y);
        let pl = 0.13 * (17.0 * a + 0.35 * ns.at(p)).sin().abs() * (q * 5.0).clamp(0.2, 1.0);
        let d = (r - 1.0) * rx.min(ry) * 0.92 + pl;
        let hem = z0 + 0.55 * a.cos().clamp(-0.6, 0.0) * -1.0;
        // hollow under the hem
        smax(smax(d, (p[2] - z1).max(hem - p[2]), 0.12), -(p[2] - hem - 1.0).max(d + hollow), 0.2)
    };
    Func(func, v(-3.8, -4.6, z0 - 0.1), v(3.8, 3.5, z1 + 0.1))
}

fn god(cfg: &Cfg, f: &mut Field, b: &Bend, j: &Joints) {
    let mut ops = torso(b);
    for sx in [-1.0, 1.0] {
        ops.extend(arm(j.sh[sx], j.el[sx], j.wr[sx]));
        ops.extend(leg(j.hip[sx], j.kn[sx], j.an[sx], sx));
    }
    let mut det = Vec::new();
    for (sx, fwd) in [(-1.0, v(-0.2, -1.0, 0.0)), (1.0, v(0.1, -1.0, 0.0))] {
        let (body, d) = bare_foot_ops(cfg, j.an[sx], fwd, 0.3, 0.92, 1.0);
        ops.extend(body);
        det.extend(d);
    }
    f.apply_ops(&ops);
    f.apply_ops(&det);
    let pts = [b.at(0.0, -2.1, 22.3), b.at(0.0, -2.0, 20.4), b.at(0.0, -1.9, 18.0), b.at(0.0, -1.8, 16.4)];
    f.sub(limb(&pts, &[0.16, 0.16, 0.13, 0.1], 6), 0.3);
    f.sub(limb(&[b.at(0.0, 1.95, 21.5), b.at(0.0, 2.0, 19.5), b.at(0.0, 1.85, 16.6)], &[0.16, 0.14, 0.1], 6), 0.4);

    // bead rows raised out of the skin round the neck
    let chest = b.chest();
    let collar = |p: V3| {
        let c = chest(p);
        let (x, y, z) = (c[0], c[1], c[2]);
        let q = ((x / 1.18).powi(2) + ((y - 0.15) * 1.12).powi(2) + (0.72 * (z - 24.6)).powi(2)).sqrt();
        let a = x.atan2(-(y - 0.15));
        let mut lift = 0.1 * ((2.95 - q) / 0.1).clamp(0.0, 1.0);
        for (j, (r0, n)) in [(1.95, 26.0), (2.36, 30.0), (2.8, 26.0)].into_iter().enumerate() {
            let hw = if j < 2 { 0.23 } else { 0.3 };
            lift = f64::max(
                lift,
                0.24 * (1.0 - ((q - r0) / hw).powi(2)).clamp(0.0, 1.0).sqrt() * (0.6 + 0.4 * (a * n / 2.0).cos().abs()),
            );
        }
        if x.abs() < 3.45 && z > 20.0 { -lift } else { 0.0 }
    };
    let m = b.at(0.0, 0.0, 22.8);
    f.map_box(m - V3::splat(4.6), m + V3::splat(4.6), |p, d| if d.abs() < 0.8 { d + collar(p) } else { d });
    // kilt, belt, sash and the bull's tail
    f.add(Stretched::new(kilt(cfg, 0.0), v(0.0, PY, 0.0), M3::ID, v(1.0, 1.0, 1.0)), 0.08);
    f.add(
        Stretched::new(Ring(V3::splat(0.0), UP, 2.05, 0.36), v(0.0, PY - 0.15, 15.5), rot(6.0, 0.0, 0.0), v(1.24, 1.0, 1.15)),
        0.06,
    );
    for (sx, ln) in [(-1.0, 4.4), (1.0, 3.4)] {
        // sash ends
        let pts = [v(sx * 0.2, PY - 2.35, 15.5), v(sx * 0.55, PY - 2.95, 15.5 - ln / 2.0), v(sx * 0.8, PY - 3.35, 15.5 - ln)];
        f.add(ribbon(&pts, &[0.36, 0.5, 0.62], &[0.4, 0.4, 0.4], v(1.0, 0.0, 0.0)), 0.04);
    }
    f.add(Ellipsoid(v(0.0, PY - 2.45, 15.45), v(0.62, 0.42, 0.55), M3::ID), 0.05);
    let tail = [v(0.0, PY + 1.9, 15.4), v(0.1, PY + 2.9, 13.6), v(0.3, PY + 3.5, 10.4), v(0.8, PY + 4.1, 7.2)];
    f.add(limb(&tail, &[0.46, 0.42, 0.4, 0.42], 6), 0.1);
    let tuft = [v(0.8, PY + 4.1, 7.4), v(0.95, PY + 4.25, 6.3), v(1.2, PY + 4.3, 4.9)];
    f.add(limb(&tuft, &[0.45, 0.72, cfg.r_feature(0.3)], 6), 0.12);
    for j in 0..5 {
        let a = 2.0 * PI * f64::from(j) / 5.0;
        let o = v(a.cos(), a.sin(), 0.0);
        let pts = [v(0.85, PY + 4.15, 7.0) + o * 0.62, v(0.95, PY + 4.25, 6.3) + o * 0.76, v(1.15, PY + 4.3, 5.2) + o * 0.5];
        f.sub(limb(&pts, &[0.09, 0.12, 0.09], 3), 0.05);
    }
    for sx in [-1.0, 1.0] {
        // arm bands and wristlets
        let (sh, el, wr) = (j.sh[sx], j.el[sx], j.wr[sx]);
        let (u, vv) = ((el - sh).unit(), (wr - el).unit());
        for t in [-0.32, 0.0, 0.32] {
            f.add(Ring(sh + (el - sh) * 0.64 + u * t, u, 0.98, 0.2), 0.06);
        }
        for t in [-0.3, 0.0, 0.3] {
            f.add(Ring(wr - vv * 0.3 + vv * t, vv, 0.6, 0.2), 0.06);
        }
    }
}

/// The adze of the Opening of the Mouth: a haft held along x with a blade lashed under its end.
fn adze(cfg: &Cfg, f: &mut Field, hr: V3, tip: V3) {
    let rh = cfg.r_haft(0.42);
    let d = v(-1.0, -0.12, 0.24).unit();
    let e = hr + d * 4.0;
    f.add(limb(&[hr - d * 2.0, hr, e], &[0.5, rh, rh], 3), 0.0);
    f.add(Sphere(hr - d * 2.1, 0.62), 0.06);
    let b = (tip - e).unit();
    let pts = [e - b * 0.75, e + (tip - e) * 0.45 - v(0.3, 0.0, 0.0), tip];
    f.add(ribbon(&pts, &[0.5, 0.62, 0.72], &[0.44, 0.38, cfg.r_feature(0.31)], v(0.0, 1.0, 0.0)), 0.05);
    for t in [-0.42, 0.0, 0.42] {
        // lashing
        f.add(Ring(e - d * 0.25 + b * t, b, 0.56, 0.17), 0.03);
    }
    let (body, detail) = fist(cfg, hr, -d, v(0.1, 0.45, 1.0), 0.95);
    f.apply_each(&body);
    f.apply_each(&detail);
}

// ------------------------------------------------------------------ the bier and the mummy
/// One side of the bier: a rail that is a lion's body, its head at -x.
fn lion(cfg: &Cfg, f: &mut Field, y: f64) {
    f.add(Cuboid(v(0.2, y, 6.45), v(9.0, 0.5, 0.55), 0.16, M3::ID), 0.0);
    for i in 0..21 {
        // carved frieze along the rail
        let x = -7.2 + 0.72 * f64::from(i);
        for sg in [-1.0, 1.0] {
            f.sub(Cuboid(v(x, y + sg * 0.56, 6.45), v(if i % 3 != 0 { 0.1 } else { 0.2 }, 0.17, 0.32), 0.0, M3::ID), 0.0);
        }
    }
    f.add(limb(&[v(-8.0, y, 6.4), v(-8.75, y, 7.1), v(-9.0, y, 8.1)], &[0.8, 0.85, 0.8], 6), 0.25);
    // foreleg and hind leg on turned drums
    f.add(limb(&[v(-8.3, y, 6.4), v(-8.15, y, 4.6), v(-8.3, y, 3.0), v(-8.25, y, 1.5)], &[0.78, 0.6, 0.47, 0.44], 6), 0.2);
    f.add(Ellipsoid(v(8.0, y, 6.0), v(1.15, 0.68, 0.95), M3::ID), 0.2);
    f.add(limb(&[v(8.1, y, 6.0), v(7.55, y, 4.6), v(8.55, y, 3.0), v(8.25, y, 1.5)], &[0.86, 0.66, 0.46, 0.43], 6), 0.2);
    for x in [-8.3, 8.2] {
        f.add(Cone(v(x - 0.15, y, 0.0), v(x - 0.15, y, 0.55), 0.95, 0.8), 0.0);
        f.add(Ring(v(x - 0.15, y, 0.75), UP, 0.66, 0.2), 0.05);
        f.add(Ellipsoid(v(x - 0.3, y, 1.35), v(0.85, 0.56, 0.42), M3::ID), 0.12);
        for o in [-0.33, 0.0, 0.33] {
            f.add(Sphere(v(x - 0.92, y + o, 1.25), 0.27), 0.05);
        }
    }
    // head: a ruff of a mane, round ears, muzzle and brow
    let c = v(-9.1, y, 8.45);
    f.add(Ellipsoid(c + v(0.25, 0.0, 0.0), v(0.62, 1.16, 1.2), M3::ID), 0.12);
    for j in 0..12 {
        let a = 2.0 * PI * f64::from(j) / 12.0;
        let o = v(0.0, a.cos(), a.sin());
        let pts = [c + v(-0.35, 0.0, 0.0) + o * 0.95, c + v(0.3, 0.0, 0.0) + o * 1.22, c + v(0.9, 0.0, 0.0) + o * 1.0];
        f.sub(limb(&pts, &[0.1, 0.12, 0.1], 3), 0.05);
    }
    f.add(Ellipsoid(c + v(-0.3, 0.0, 0.05), v(0.72, 0.8, 0.85), M3::ID), 0.08);
    f.add(Ellipsoid(c + v(-0.95, 0.0, -0.22), v(0.45, 0.5, 0.42), M3::ID), 0.12);
    f.add(limb(&[c + v(-0.75, 0.0, 0.55), c + v(-1.3, 0.0, 0.02)], &[0.24, 0.22], 2), 0.08);
    f.sub(limb(&[c + v(-1.2, -0.5, -0.38), c + v(-1.48, 0.0, -0.32), c + v(-1.2, 0.5, -0.38)], &[0.09; 3], 3), 0.03);
    for sg in [-1.0, 1.0] {
        f.add(Sphere(c + v(-0.05, sg * 0.72, 0.85), 0.33), 0.05);
        f.sub(Sphere(c + v(-0.38, sg * 0.75, 0.9), 0.17), 0.03);
        f.sub(Sphere(c + v(-0.98, sg * 0.42, 0.2), 0.16), 0.04);
        f.add(limb(&[c + v(-0.98, sg * 0.15, 0.4), c + v(-0.75, sg * 0.62, 0.42)], &[0.15, 0.14], 1), 0.05);
    }
    // tail: up over the foot of the bier in an S
    let tail = [v(8.9, y, 6.3), v(9.9, y, 7.0), v(10.1, y, 8.8), v(9.5, y, 10.4), v(9.6, y, 11.6), v(10.0, y, 11.9)];
    f.add(limb(&tail, &[0.6, 0.5, 0.45, 0.43, 0.46, cfg.r_feature(0.4)], 6), 0.12);
    f.add(Ellipsoid(v(9.85, y, 11.85), v(0.62, 0.5, 0.55), M3::ID), 0.1);
}

/// Relief of overlapping bandages, wound one way and then the other. x: along the body, a: round it (mm).
fn windings(x: f64, a: f64, seed: f64) -> f64 {
    let p1 = (x * 0.9 + a * 0.42 + seed) / 0.98;
    let p2 = (x * 0.9 - a * 0.5 + seed + 0.3) / 1.06;
    let lap = |p: f64| (1.0 - modulo(p, 1.0)).min(modulo(p, 1.0) / 0.2); // a soft edge, then a long slope
    let (h1, h2) = (lap(p1), lap(p2));
    let sw = (x * 1.05 + 0.5 * a + seed).sin();
    let t = (sw / 0.4 * 0.5 + 0.5).clamp(0.0, 1.0);
    0.24 * (h1 * t + h2 * (1.0 - t))
}

fn mummy(cfg: &Cfg, f: &mut Field) -> V3 {
    let kx = vec![-5.2, -4.6, -3.9, -2.4, -0.2, 1.8, 4.6, 7.4, 8.8, 9.3];
    let kw = vec![0.8, 1.35, 2.15, 2.1, 1.6, 1.75, 1.35, 1.0, 1.0, 0.8];
    let kh = vec![0.75, 0.95, 1.15, 1.42, 1.12, 1.25, 1.1, 0.92, 0.95, 0.8];
    let xs = linspace(-5.2, 9.3, 200).collect::<Vec<_>>();
    let [ww, hh] = [kw, kh].map(|k| {
        let curve = Pchip::new(kx.clone(), k);
        xs.iter().map(|&t| curve.at(t)).collect::<Vec<_>>()
    });
    let body = move |p: V3| {
        let (x, w, h) = (p[0], interp(p[0], &xs, &ww), interp(p[0], &xs, &hh));
        let (y, z) = (p[1] - BY, p[2] - (BZ + h - 0.25));
        let q = ((y / w).abs().powf(2.3) + (z / h).abs().powf(2.3)).powf(1.0 / 2.3) + 1e-6;
        let d = (q - 1.0) * w.min(h);
        // between the legs
        let d = d + 0.35 * (-(y / 0.3).powi(2)).exp() * f64::from(u8::from(z > 0.0)) * ((x - 2.6) / 1.5).clamp(0.0, 1.0) * 0.6;
        let a = z.atan2(y) * 1.5;
        let strap = [0.6, 4.4, 7.2].map(|x0| ((0.36 - (x - x0).abs()) / 0.08).clamp(0.0, 1.0)).into_iter().fold(0.0, f64::max);
        let d = d - windings(x, a, 0.0).max(0.27 * strap);
        smax(d, (-5.3 - x).max(x - 9.35), 0.4) * 0.85
    };
    f.add(Func(body, v(-5.4, BY - 2.7, BZ - 0.6), v(9.5, BY + 2.7, BZ + 3.2)), 0.0);
    // feet, wrapped together and pointing up
    for sg in [-1.0, 1.0] {
        let pts = [v(8.75, BY + sg * 0.5, BZ + 0.75), v(9.05, BY + sg * 0.56, BZ + 1.8), v(8.75, BY + sg * 0.6, BZ + 3.0)];
        f.add(limb(&pts, &[0.78, 0.66, 0.5], 6), 0.12);
    }
    for (j, z) in [1.25, 1.85, 2.45].into_iter().enumerate() {
        let tilt = v(0.1, 0.16 * (-1.0_f64).powi(j as i32), 1.0).unit();
        let ring = Ring(V3::splat(0.0), tilt, 0.62 - 0.05 * j as f64, 0.22);
        f.add(Stretched::new(ring, v(8.98 - 0.1 * j as f64, BY, BZ + z), M3::ID, v(1.0, 1.85, 1.0)), 0.06);
    }
    // the left arm, still bound across the chest
    let arm =
        [v(-3.9, BY + 1.7, BZ + 1.7), v(-1.1, BY + 1.75, BZ + 1.7), v(-1.3, BY + 0.3, BZ + 2.45), v(-2.0, BY - 0.9, BZ + 2.55)];
    f.add(limb(&arm, &[0.75, 0.62, 0.52, 0.5], 6), 0.2);
    // head on a pillow, chin toward +x, face up
    let c = v(-6.75, BY, BZ + 1.75);
    f.add(Cuboid(v(-6.95, BY, BZ + 0.2), v(1.35, 1.75, 0.5), 0.35, M3::ID), 0.05);
    f.add(limb(&[v(-5.9, BY, BZ + 1.35), v(-4.5, BY, BZ + 1.1)], &[0.8, 0.9], 2), 0.2);
    let skull = move |p: V3| {
        let (x, y, z) = (p[0] - c[0], p[1] - c[1], p[2] - c[2]);
        let w = 1.24 - 0.2 * ((x + 0.2) / 1.4).clamp(0.0, 1.0);
        let d = (((x / 1.62).powi(2) + (y / w).powi(2) + (z / 1.38).powi(2)).sqrt() - 1.0) * 1.2;
        let face =
            ((z - 0.55) / 0.3).clamp(0.0, 1.0) * ((0.95 - y.abs()) / 0.2).clamp(0.0, 1.0) * ((x + 1.0) / 0.2).clamp(0.0, 1.0);
        d - windings(x * 1.0, z.atan2(y) * 1.4, 0.4) * (1.0 - face)
    };
    f.add(Func(skull, c - V3::splat(1.9), c + V3::splat(1.9)), 0.05);
    let ff = |x: f64, y: f64, z: f64| c + v(x, y, z);
    for sg in [-1.0, 1.0] {
        f.sub(Ellipsoid(ff(-0.42, sg * 0.48, 1.32), v(0.34, 0.33, 0.36), M3::ID), 0.08); // sunken eye
        let brow = [ff(-0.8, sg * 0.12, 1.24), ff(-0.88, sg * 0.6, 1.1), ff(-0.55, sg * 0.98, 0.8)];
        f.add(limb(&brow, &[0.2, 0.2, 0.18], 3), 0.08);
        f.add(limb(&[ff(0.0, sg * 0.95, 0.75), ff(0.18, sg * 0.5, 1.22)], &[0.24, 0.22], 1), 0.12); // cheekbone
    }
    f.add(limb(&[ff(-0.6, 0.0, 1.3), ff(0.05, 0.0, 1.58)], &[0.2, 0.24], 1), 0.08); // nose
    f.add(Ellipsoid(ff(0.78, 0.0, 1.02), v(0.62, 0.66, 0.34), M3::ID), 0.12);
    f.sub(Ellipsoid(ff(0.72, 0.0, 1.45), v(0.36, 0.42, 0.55), M3::ID), 0.06); // the mouth, open
    // heart scarab
    let s = v(1.9, BY, BZ + 2.35);
    f.add(Ellipsoid(s, v(0.85, 0.66, 0.42), M3::ID), 0.05);
    f.add(Ellipsoid(s + v(-0.78, 0.0, -0.02), v(0.36, 0.46, 0.32), M3::ID), 0.04);
    f.sub(limb(&[s + v(-0.35, 0.0, 0.42), s + v(0.9, 0.0, 0.32)], &[0.09, 0.09], 1), 0.03);
    f.sub(limb(&[s + v(-0.38, -0.6, 0.25), s + v(-0.36, 0.0, 0.44), s + v(-0.38, 0.6, 0.25)], &[0.09; 3], 3), 0.03);
    for sg in [-1.0, 1.0] {
        for x in [-0.55, 0.05, 0.6] {
            let pts = [s + v(x, sg * 0.5, -0.05), s + v(x * 1.35, sg * 0.98, -0.18)];
            f.add(limb(&pts, &[cfg.r_feature(0.2), cfg.r_feature(0.18)], 1), 0.04);
        }
    }
    c + v(0.72, 0.0, 0.9)
}

/// The arm that has torn loose, its hand round the god's forearm; ax: along his forearm.
fn free_arm(cfg: &Cfg, f: &mut Field, grip: V3, ax: V3) {
    let (sh, el) = (v(-3.7, BY - 1.75, BZ + 1.55), v(-1.0, BY - 3.0, BZ + 3.6));
    let back = v(0.25, -1.0, -0.35).unit();
    let wr = grip + back * 0.75 - v(0.75, 0.0, 0.35);
    f.add(limb(&[sh, el], &[0.72, 0.56], 3), 0.25);
    f.add(Sphere(el, 0.6), 0.12);
    f.add(limb(&[el, el + (wr - el) * 0.4, wr], &[0.56, 0.58, 0.42], 4), 0.1);
    for (a, b, n, q) in [(sh, el, 5, 0.66), (el, wr, 5, 0.55)] {
        // bandages still wound round it
        let u = (b - a).unit();
        for i in 0..n {
            let t = (f64::from(i) + 0.7) / (f64::from(n) + 0.3);
            f.add(Ring(a + (b - a) * t, (u + v(0.0, 0.28 * (-1.0_f64).powi(i), 0.12)).unit(), q - 0.12 * t - 0.12, 0.23), 0.05);
        }
    }
    let (body, detail) = fist(cfg, grip, ax, back, 0.9);
    f.apply_each(&body);
    f.apply_each(&detail);
    // torn ends: one hanging from the elbow over the rail, one across the edge of the mattress
    let t = cfg.pick(0.31, 0.5);
    let end = [
        el + v(0.0, 0.0, -0.3),
        el + v(0.15, -0.35, -1.8),
        el + v(-0.15, -0.1, -3.6),
        el + v(0.2, -0.35, -5.2),
        el + v(0.05, -0.2, -6.4),
    ];
    f.add(ribbon(&end, &[0.42, 0.5, 0.5, 0.52, 0.4], &[t; 5], v(1.0, 0.25, 0.0)), 0.08);
    let y = BY - 2.95;
    let end = [
        v(4.4, BY - 1.2, BZ + 0.9),
        v(4.5, BY - 2.2, BZ + 0.25),
        v(4.6, y - 0.25, 6.7),
        v(4.4, y - 0.3, 5.2),
        v(4.8, y - 0.35, 3.6),
    ];
    f.add(ribbon(&end, &[0.5; 5], &[t; 5], v(1.0, 0.0, 0.0)), 0.06);
}

fn bier(cfg: &Cfg, f: &mut Field) {
    f.add(Cuboid(v(0.2, BY, 6.55), v(9.0, 2.35, 0.75), 0.22, M3::ID), 0.0);
    for y in [BY - 2.5, BY + 2.5] {
        lion(cfg, f, y);
    }
    for x in [-8.3, 8.1] {
        // stretchers between the legs
        f.add(limb(&[v(x, BY - 2.5, 4.2), v(x, BY + 2.5, 4.2)], &[0.42, 0.42], 1), 0.08);
    }
}

// ------------------------------------------------------------------ the embalmer's hall
/// The jackal of the tombs lying on a gilded chest, as it lay before Tutankhamun's treasury.
fn shrine(cfg: &Cfg, f: &mut Field, x: f64, y: f64, turn: f64) {
    let m = rot(0.0, 0.0, turn);
    let p = |a: f64, b: f64, z: f64| v(x, y, 0.0) + m * v(a, b, z);
    let lim = |pts: &[[f64; 3]], rs: &[f64], n: usize| limb(&pts.iter().map(|q| p(q[0], q[1], q[2])).collect::<Vec<_>>(), rs, n);
    let block = |q: V3, e: V3, rd: f64| Cuboid(p(q[0], q[1], q[2]), e, rd, m);
    f.add(block(v(0.0, 0.0, 0.35), v(1.75, 2.95, 0.4), 0.08), 0.0);
    f.add(block(v(0.0, 0.0, 1.6), v(1.4, 2.6, 1.4), 0.05), 0.0);
    f.add(block(v(0.0, 0.0, 3.05), v(1.5, 2.7, 0.2), 0.05), 0.0);
    f.add(Stretched::new(Sphere(V3::splat(0.0), 1.0), p(0.0, 0.0, 3.05), m, v(1.4, 2.6, 0.5)), 0.05);
    f.add(block(v(0.0, 0.0, 3.45), v(1.72, 2.92, 0.24), 0.06), 0.0); // cornice
    for i in 0..6 {
        // pairs of djed pillars and knots, reduced to pierced panels
        for sg in [-1.0, 1.0] {
            f.sub(block(v(sg * 1.45, -2.0 + 0.8 * f64::from(i), 1.75), v(0.16, 0.13, 0.75), 0.0), 0.0);
            f.sub(block(v(sg * 1.45, -2.0 + 0.8 * f64::from(i), 1.95), v(0.16, 0.27, 0.12), 0.0), 0.0);
        }
    }
    for i in 0..3 {
        for sg in [-1.0, 1.0] {
            f.sub(block(v(-0.8 + 0.8 * f64::from(i), sg * 2.65, 1.75), v(0.13, 0.16, 0.75), 0.0), 0.0);
            f.sub(block(v(-0.8 + 0.8 * f64::from(i), sg * 2.65, 1.95), v(0.27, 0.16, 0.12), 0.0), 0.0);
        }
    }
    let z = 3.6;
    f.add(lim(&[[0.0, 1.7, z + 0.6], [0.0, 0.4, z + 0.62], [0.0, -0.7, z + 0.85]], &[0.72, 0.62, 0.78], 5), 0.0);
    f.add(lim(&[[0.0, -0.8, z + 0.9], [0.0, -1.05, z + 1.8], [0.0, -1.15, z + 2.55]], &[0.7, 0.5, 0.46], 5), 0.2);
    f.add(lim(&[[0.0, -1.05, z + 2.75], [0.0, -1.75, z + 2.6], [0.0, -2.45, z + 2.48]], &[0.6, 0.42, 0.33], 5), 0.12);
    f.add(Ring(p(0.0, -1.05, z + 1.75), m * v(0.0, -0.2, 1.0).unit(), 0.56, 0.18), 0.05); // scarf
    for sg in [-1.0, 1.0] {
        let ear = [[sg * 0.3, -0.85, z + 3.0], [sg * 0.44, -0.8, z + 3.5], [sg * 0.55, -0.75, z + 4.25]];
        f.add(lim(&ear, &[0.42, 0.4, cfg.pick(0.16, 0.42)], 3), 0.08);
        f.sub(Sphere(p(sg * 0.42, -1.42, z + 2.9), 0.13), 0.04);
        let paw = [[sg * 0.5, -0.6, z + 0.7], [sg * 0.55, -1.0, z + 0.32], [sg * 0.52, -2.4, z + 0.3]];
        f.add(lim(&paw, &[0.42, 0.34, 0.33], 5), 0.1);
        f.add(Ellipsoid(p(sg * 0.6, 1.5, z + 0.6), v(0.45, 0.85, 0.66), m), 0.12);
        f.add(lim(&[[sg * 0.68, 1.7, z + 0.25], [sg * 0.72, 0.5, z + 0.26]], &[0.34, 0.32], 2), 0.08);
    }
    let tail = [[0.0, 2.2, z + 0.6], [0.0, 2.95, z + 0.1], [0.0, 3.15, z - 1.2], [0.0, 3.1, z - 2.5]];
    f.add(lim(&tail, &[0.4, 0.38, 0.42, cfg.r_feature(0.34)], 5), 0.12);
}

/// A roll of linen along ax.
fn roll(c: V3, ax: V3, r: f64, l: f64) -> impl Prim {
    let m = basis(ax.unit(), v(0.0, 0.0, 1.0));
    let func = move |p: V3| {
        let d = m.inv(p - c);
        let (u, vv, w) = (d[0], d[1], d[2]);
        let (q, th) = (u.hypot(vv), vv.atan2(u));
        let spiral = (modulo(q / 0.42 - th / (2.0 * PI), 1.0) - 0.5).abs(); // turns on the end faces
        let end = l + 0.11 * ((spiral - 0.14) / 0.12).clamp(0.0, 1.0);
        smax(q - r - 0.05 * (3.0 * w + th).sin(), w.abs() - end, 0.1) * 0.8
    };
    Func(func, c - V3::splat(r + l + 0.2), c + V3::splat(r + l + 0.2))
}

/// Three rolls of linen, one running out over the floor, and an unguent jar.
fn linen(cfg: &Cfg, f: &mut Field, x: f64, y: f64) {
    let a = v(0.75, 0.66, 0.0);
    let o = v(-0.66, 0.75, 0.0);
    let c = v(x, y, 0.0);
    f.add(roll(c - o * 1.05 + v(0.0, 0.0, 1.2), a, 1.1, 1.5), 0.03);
    f.add(roll(c + o * 1.05 + v(0.0, 0.0, 1.2), a, 1.1, 1.5), 0.03);
    f.add(roll(c + v(0.0, 0.0, 2.95), a + o * 0.15, 1.0, 1.4), 0.03);
    let t = cfg.pick(0.35, 0.45);
    let e = c - o * 1.9;
    let pts =
        [c - o * 1.05 + v(0.0, 0.0, 0.45), e + v(0.0, 0.0, 0.42), e - o * 1.4 + v(0.3, 0.0, 0.5), e - o * 2.6 + v(0.9, 0.3, 0.4)];
    f.add(ribbon(&pts, &[1.3, 1.3, 1.2, 1.0], &[t; 4], a), 0.05);
}

fn unguent(f: &mut Field, x: f64, y: f64) {
    let p = |z: f64| v(x, y, z);
    f.add(limb(&[p(0.7), p(1.7), p(2.8), p(3.7)], &[0.8, 1.15, 0.85, 0.55], 5), 0.0);
    f.add(Ring(p(4.15), UP, 0.58, 0.27), 0.05);
    f.add(Sphere(p(4.3), 0.55), 0.05);
    f.add(Ring(p(2.75), UP, 0.86, 0.17), 0.04);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 7301;
    let (_, h, r_top) = base_dims(DIAM);
    let mut f = Field::new(v(-12.4, -8.8, -0.7), v(12.4, 11.4, 35.0), cfg.vox(cfg.pick(0.105, 0.108)));
    let b = Bend::new(36.0, -7.0, -4.0);
    bier(cfg, &mut f);
    let mouth = mummy(cfg, &mut f);
    // hands first, then the elbows that reach them
    let (hr, hl) = (v(-3.9, BY + 0.5, 14.3), v(-0.55, BY + 0.05, BZ + 3.0));
    let el = Pair([v(-7.0, 0.6, 17.6), v(5.6, -0.6, 17.2)]);
    let j = Joints {
        sh: Pair([b.at(-3.7, 0.05, 23.0), b.at(3.7, 0.05, 23.0)]),
        el,
        wr: Pair([hr + (el[-1.0] - hr).unit() * 1.05, v(1.35, BY + 0.5, 12.2)]),
        hip: Pair([v(-1.45, PY + 0.2, 13.9), v(1.45, PY - 0.1, 13.9)]),
        kn: Pair([v(-1.85, PY + 0.7, 7.9), v(1.75, PY - 2.0, 8.0)]),
        an: Pair([v(-2.0, PY + 3.1, 1.4), v(1.75, PY - 1.9, 1.4)]),
    };
    god(cfg, &mut f, &b, &j);
    adze(cfg, &mut f, hr, mouth);
    flat_hand(cfg, &mut f, j.wr[1.0], hl, v(-1.0, -0.12, -0.28), v(0.0, 0.0, -1.0), 1.0);
    let vv = (j.wr[1.0] - j.el[1.0]).unit();
    free_arm(cfg, &mut f, j.wr[1.0] - vv * 2.5, vv);
    // head
    let (m, s) = (rot(0.0, 0.0, -27.0) * rot(30.0, 0.0, 0.0), 1.08);
    let c = b.at(0.0, -1.3, 27.0);
    let wig = wig(&b, c, m, s);
    f.apply_ops(&wig);
    let chest = b.chest();
    stripes(&mut f, &wig, |p| chest(p)[2], 0.84);
    head(cfg, &mut f, c, m, s);
    let head_top = (c + m * v(0.0, 0.5, 1.75) * s)[2];
    for (x, kind) in [(-5.0, "man"), (-1.65, "baboon"), (1.7, "jackal"), (5.05, "falcon")] {
        // the jars made at the origin, shrunk and stood under the bier
        let shrink = 0.68;
        for o in jar(cfg, 0.0, 0.0, 0.0, 0.0, kind) {
            let part = Stretched::new(o.prim, v(x, BY - 0.2, 0.0), M3::ID, V3::splat(shrink));
            if o.cut {
                f.sub(part, o.k * shrink);
            } else {
                f.add(part, o.k * shrink);
            }
        }
    }
    shrine(cfg, &mut f, 7.1, 4.5, 8.0);
    linen(cfg, &mut f, -6.6, 4.4);
    unguent(&mut f, -3.9, 9.0);

    let grow = cfg.pick(0.03, 0.1);
    f.map(|_, d| d - grow);
    f.floor(-0.6);
    f.map(|p, d| {
        let rr = p[0].hypot(p[1]);
        d.max(if p[2] < 0.4 { rr - (r_top - 0.2) } else { rr - (DIAM / 2.0 - 0.05) })
    });
    f.fill_voids();
    let fig = f.to_solid()?.translate(0.0, 0.0, h);
    let base = textured_base(DIAM, Style::Flagstone, seed, cfg)?;
    figure(base.union(&fig), &[("head_top", head_top)])
}

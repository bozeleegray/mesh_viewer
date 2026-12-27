//! Kamikiri, Small, 25 mm base: the hair-cutter of Japanese folklore. It slips into a house at night and shears off a
//! sleeper's hair, who notices nothing until morning. The old picture scrolls draw it with a long beak and scissors for hands.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{interp, linspace, modulo, rot, v, M3, V3};
use crate::kits::limbs::limb;
use crate::kits::monster::num::{arange, arclen, interp3, largest};
use crate::kits::place::Local;
use crate::kits::undead::spline;
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Cuboid, Ellipsoid, Field, Func, Op, Prim, Ring, Sphere};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::LazyLock;

const DIAM: f64 = 25.0;
const CHEST: V3 = v(-0.1, 0.4, 12.0);
static FACE: LazyLock<Local> = LazyLock::new(|| {
    Local::new(v(-3.6, -5.6, 3.55), M3([v(0.0, -0.84, -0.54).unit(), v(0.0, -0.54, 0.84).unit() * -1.0, v(-1.0, 0.0, 0.0)]), 1.0)
});
static HEAD: LazyLock<Local> = LazyLock::new(|| Local::new(v(-0.5, -2.9, 15.6), rot(12.0, 0.0, -40.0), 1.0));
const MAT: f64 = 0.35;
const PELVIS: V3 = v(0.0, 3.6, 8.7);
const QY: f64 = -5.5;

/// Curved scissor blade from the rivet pv along d in the plane with normal n. edge = +1/-1: side of its cutting edge
/// along cross(n, d). off: shift along n, so that the two blades pass each other.
fn blade(cfg: &Cfg, pv: V3, d: V3, n: V3, edge: f64, l: f64, off: f64) -> impl Prim {
    let cfg = *cfg;
    let (d, n) = (d.unit(), n.unit());
    let vv = n.cross(d) * edge;
    let th = cfg.pick(0.42, 0.62);
    let the = cfg.pick(0.34, 0.56);
    let c = pv + n * off;
    let func_ = move |p: V3| {
        let q = v(p[0] - c[0], p[1] - c[1], p[2] - c[2]);
        let a = d[0] * q[0] + d[1] * q[1] + d[2] * q[2];
        let b = vv[0] * q[0] + vv[1] * q[1] + vv[2] * q[2];
        let w = n[0] * q[0] + n[1] * q[1] + n[2] * q[2];
        let t = (a / l).clamp(0.0, 1.0);
        let spine = -0.85 - 0.5 * (PI * (t * 1.05).clamp(0.0, 1.0)).sin() + 1.35 * t.powi(3); // back, bowed and swept in to the tip
        let cut = 0.62 + 0.1 * (PI * t).sin() - 0.02 * t;
        let mid = 0.45 * cut + 0.55 * spine;
        let bev = ((b - mid) / (cut - mid).max(0.05)).clamp(0.0, 1.0);
        let half = th - (th - the) * bev;
        let g = smax(smax(b - cut, spine - b, 0.1), a - l * cfg.pick(0.97, 0.9), 0.15);
        let g = g.max(-a - 1.2);
        smax(g * 0.85, w.abs() - half, 0.08)
    };
    let m = l + 1.0;
    Func(func_, (c - V3::splat(2.6)).min(c + d * m - V3::splat(1.9)), (c + V3::splat(2.6)).max(c + d * m + V3::splat(1.9)))
}

/// Two blades crossing at a rivet, their tangs running back into a horny knuckled wrist.
fn shears(cfg: &Cfg, pv: V3, d: V3, n: V3, half: f64, l: f64, wrist: V3) -> Vec<Op> {
    let d = d.unit();
    let n = (n - d * n.dot(d)).unit();
    let s = n.cross(d);
    let h = half.to_radians();
    let o = cfg.pick(0.36, 0.52);
    let mut ops = Vec::new();
    for e in [-1.0, 1.0] {
        let dd = d * h.cos() + s * e * h.sin();
        ops.push(add(blade(cfg, pv, dd, n, -e, l, e * o), 0.0));
        let tang = [pv + n * e * o - dd * 0.4, pv - dd * 1.5 + n * e * o * 0.8 - s * e * 0.25, wrist + s * -e * 0.35];
        ops.push(add(limb(&tang, &[0.72, 0.62, 0.62], 5), 0.12));
    }
    for e in [-1.0, 1.0] {
        ops.push(add(Cone(pv, pv + n * e * (o + cfg.pick(0.62, 0.85)), 0.58, 0.5), 0.03));
        ops.push(sub(Sphere(pv + n * e * (o + cfg.pick(0.62, 0.85) + 0.5), 0.3), 0.03));
    }
    ops
}

fn body(cfg: &Cfg, f: &mut Field) {
    let pp = vec![
        PELVIS + v(0.0, 0.5, -0.5),
        PELVIS,
        PELVIS + v(0.0, -0.4, 1.6),
        CHEST + v(0.0, 0.5, -0.4),
        CHEST + v(0.0, -0.9, 1.3),
        HEAD.p(0.0, 0.9, -0.6),
    ];
    f.add(Ellipsoid(PELVIS, v(1.75, 1.3, 1.2), rot(30.0, 0.0, 0.0)), 0.0);
    f.add(limb(&pp[1..4], &[1.15, 1.0, 1.3], 6), 0.4); // hollow belly
    let r = rot(38.0, 0.0, 0.0);
    let tt = Local::new(CHEST, r, 1.0);
    f.add(tt.ell([0.0, 0.0, 0.0], [2.05, 1.6, 2.2]), 0.5);
    for s in [-1.0, 1.0] {
        f.add(tt.ell_r([s * 1.35, 0.75, 1.0], [0.95, 0.6, 1.2], rot(0.0, s * 18.0, 0.0)), 0.25); // shoulder blade
        f.add(tt.cone([s * 0.2, -1.35, 1.35], [s * 2.1, -0.5, 1.75], cfg.pick(0.32, 0.46), cfg.pick(0.32, 0.46)), 0.2); // collar bone
        for i in 0..4 {
            // ribs, sloping down to the front
            let z = 0.95 - 0.55 * i as f64;
            let mut pts = Vec::new();
            for a in linspace(0.35, 2.7, 9) {
                let q = 1.98 * (1.0 - (z / 2.3).powi(2)).max(0.05).sqrt();
                pts.push(tt.p(s * q * a.sin(), -0.79 * q * a.cos(), z - 0.28 * a.cos() - 0.1));
            }
            f.add(limb(&pts, &[[vec![0.2], vec![cfg.pick(0.24, 0.28); 5]].concat(), vec![0.2]].concat(), 3), 0.12);
        }
    }
    // neck, with two tendons
    f.add(limb(&pp[3..], &[1.2, 0.95, 0.82], 6), 0.4);
    // spine: knobs from the neck to the short tail
    let ss = spline(
        &[
            CHEST + v(0.0, 0.5, 2.0),
            tt.p(0.0, 1.5, 0.6),
            tt.p(0.0, 1.45, -1.0),
            PELVIS + v(0.0, 1.0, 1.4),
            PELVIS + v(0.0, 1.35, 0.3),
            PELVIS + v(0.0, 1.8, -0.7),
        ],
        8,
    );
    let ln = arclen(&ss);
    for q in arange(0.2, ln[ln.len() - 1], 0.92) {
        let p = interp3(q, &ln, &ss);
        let t = (interp3(q + 0.1, &ln, &ss) - p + V3::splat(1e-9)).unit();
        let b = v(1.0, 0.0, 0.0).cross(t).unit();
        let b = if b[1] > 0.0 { b } else { -b };
        f.add(Cone(p - b * 0.2, p + b * 0.45 - t * 0.0 + v(0.0, 0.0, -0.05), 0.42, cfg.pick(0.3, 0.5)), 0.1);
    }
    f.add(
        limb(&[PELVIS + v(0.0, 0.9, -0.2), PELVIS + v(0.2, 2.6, -1.4), PELVIS + v(0.6, 3.9, -1.2)], &[0.85, 0.6, cfg.pick(0.36, 0.55)], 6),
        0.25,
    ); // tail stub
}

/// Coat of overlapping pointed tufts lying along a limb, each row staggered against the one above.
fn plumes(cfg: &Cfg, f: &mut Field, pts: &[V3], rs: &[f64], ln: f64, step: f64, n: f64, q0: f64, q1: f64, away: Option<V3>, lift: f64) {
    let qq = spline(pts, 10);
    let l = arclen(&qq);
    let rad = linspace(0.0, 1.0, qq.len()).map(|a| interp(a, &linspace(0.0, 1.0, rs.len()).collect::<Vec<_>>(), rs)).collect::<Vec<_>>();
    let at = |q: f64| interp3(q, &l, &qq);
    for (j, q) in arange(q1 * l[l.len() - 1], q0 * l[l.len() - 1], -step).enumerate() {
        let (c, d) = (at(q), (at(q + 0.1) - at(q - 0.1)).unit());
        let u = d.cross(if d[2].abs() < 0.9 { v(0.1, 0.2, 1.0) } else { v(1.0, 0.0, 0.0) }).unit();
        let vv = d.cross(u);
        let r = interp(q, &l, &rad);
        for i in 0..n as usize {
            let a = 2.0 * PI * (i as f64 + 0.5 * (j % 2) as f64) / n;
            let o = u * a.cos() + vv * a.sin();
            if let Some(away) = away {
                if o.dot(away) > 0.55 {
                    continue;
                }
            }
            let l1 = ln * (1.0 + 0.2 * (2.3 * i as f64 + 1.7 * j as f64).sin());
            let b = c + o * (r - 0.12);
            f.add(
                limb(
                    &[b, b + d * l1 * 0.55 + o * lift * 0.7, b + d * l1 + o * lift * 0.75],
                    &[0.36, cfg.pick(0.42, 0.52), cfg.pick(0.3, 0.5)],
                    3,
                ),
                0.05,
            );
        }
    }
}

fn arm(cfg: &Cfg, f: &mut Field, s: f64, el: V3, wr: V3) {
    let sh = CHEST + v(s * 2.15, -0.35, 1.35);
    f.add(Sphere(sh, 0.95), 0.35);
    let ax = (el - sh).unit();
    f.add(limb(&[sh, sh * 0.6 + el * 0.4 + v(0.0, -0.1, 0.12), el], &[0.82, 0.74, 0.5], 6), 0.25);
    f.add(limb(&[el, el * 0.68 + wr * 0.32, wr], &[0.55, 0.74, cfg.pick(0.44, 0.56)], 6), 0.12);
    plumes(cfg, f, &[sh, sh * 0.6 + el * 0.4, el], &[0.85, 0.76, 0.52], 1.9, 0.95, cfg.pick(6.0, 4.0), 0.0, 0.72, None, 0.1);
    let out = (ax - (wr - el).unit()).unit();
    f.add(Cone(el, el + out * 1.5, 0.48, cfg.pick(0.3, 0.5)), 0.12); // elbow spur
    f.add(Sphere(wr, 0.78), 0.15);
    let d = (wr - el).unit();
    for q in [0.72, 0.84] {
        // horny rings above the wrist
        f.add(Ring(el + (wr - el) * q, d.unit(), cfg.pick(0.5, 0.52), cfg.pick(0.2, 0.24)), 0.06);
    }
}

/// Bird leg: lean thigh, knee, scaled shank and three long hooked toes with a spur behind.
fn leg(cfg: &Cfg, f: &mut Field, _s: f64, hip: V3, kn: V3, hk: V3, ft: V3, yaw: f64, slope: f64) {
    f.add(limb(&[hip, hip * 0.55 + kn * 0.45 + v(0.0, 0.1, 0.25), kn], &[1.15, 1.05, 0.62], 6), 0.35);
    plumes(
        cfg,
        f,
        &[hip, hip * 0.55 + kn * 0.45 + v(0.0, 0.1, 0.25), kn],
        &[1.15, 1.05, 0.62],
        2.3,
        1.05,
        cfg.pick(8.0, 5.0),
        0.0,
        0.72,
        None,
        0.1,
    );
    f.add(Sphere(kn, 0.7), 0.15);
    f.add(limb(&[kn, kn * 0.6 + hk * 0.4 + v(0.0, 0.25, 0.0), hk], &[0.62, 0.68, cfg.pick(0.44, 0.56)], 6), 0.12);
    f.add(Sphere(hk, 0.62), 0.12);
    f.add(limb(&[hk, ft], &[cfg.pick(0.44, 0.58), cfg.pick(0.46, 0.58)], 6), 0.1);
    let d = (ft - hk).unit();
    for q in arange(0.2, 0.95, cfg.pick(0.15, 0.24)) {
        // overlapping scutes on the shank
        let p = hk + (ft - hk) * q;
        f.add(Cone(p + v(0.0, -0.12, 0.0), p + d * 0.34 + v(0.0, -0.17, 0.0), 0.4, 0.52), 0.02);
    }
    f.add(Sphere(ft, 0.68), 0.12);
    for (a, ln) in [(-34.0, 2.3), (0.0, 2.75), (34.0, 2.3), (180.0, 1.2)] {
        let r = (a + yaw).to_radians();
        let u = v(r.sin(), -r.cos(), 0.0);
        let g = |t: f64, z: f64| ft + u * t + v(0.0, 0.0, z + slope * u[1] * t);
        let w = cfg.pick(0.4, 0.56);
        f.add(limb(&[ft, g(ln * 0.45, 0.22), g(ln * 0.85, -0.22)], &[w * 1.1, w, w], 4), 0.06);
        for q in (if ln > 2.0 { &[0.35, 0.6, 0.85][..] } else { &[0.7][..] }).iter().copied() {
            f.add(Sphere(g(ln * q, 0.16 - 0.35 * (q - 0.5).max(0.0)), w * 1.12), 0.05);
        }
        f.add(limb(&[g(ln * 0.85, -0.1), g(ln + 0.35, 0.0), g(ln + 0.95, -0.42)], &[w, w * 0.85, cfg.pick(0.28, 0.48)], 4), 0.04);
    }
}

/// Ragged loincloth: a rolled waist cord and a flap front and back.
fn cloth(cfg: &Cfg, f: &mut Field) {
    let r = rot(-22.0, 0.0, 0.0);
    let c = PELVIS + v(0.0, -0.1, 0.55);
    let ring = linspace(0.0, 2.0 * PI, 33).map(|a| c + r * v(1.72 * a.sin(), -1.32 * a.cos(), 0.12 * (3.0 * a).sin())).collect::<Vec<_>>();
    f.add(limb(&ring, &vec![cfg.pick(0.34, 0.46); 33], 2), 0.06);
    for (y0, y1, z1, w) in [(-1.45, -2.0, 4.7, 1.25), (1.35, 1.5, 5.2, 1.2)] {
        let zt = c[2] - y0 * 0.38;
        let func_ = |p: V3| {
            let t = ((zt - p[2]) / (zt - z1)).clamp(0.0, 1.0);
            let x = p[0] - c[0] - 0.25 * t;
            let yy = c[1] + y0 + (y1 - y0) * t + cfg.pick(1.0, 0.6) * (0.1 + 0.18 * t) * (3.3 * x + 1.5 * t).sin();
            let hem = z1 + 0.5 * (modulo(x * 0.9 + 0.2, 1.0) * 2.0 - 1.0).abs();
            let g = smax(x.abs() - w * (0.8 + 0.35 * t), smax(hem - p[2], p[2] - zt, 0.1), 0.45);
            smax(g * 0.8, ((p[1] - yy).abs() - cfg.pick(0.48, 0.78)) * 0.75, 0.1)
        };
        f.add(Func(func_, v(-2.1, c[1] + y0.min(y1) - 1.0, z1 - 0.2), v(2.4, c[1] + y0.max(y1) + 1.0, zt + 0.1)), 0.1);
    }
}

fn head_ops(cfg: &Cfg) -> Vec<Op> {
    let l = *HEAD;
    let mut ops = vec![add(l.ell([0.0, 0.35, 0.3], [1.45, 1.75, 1.4]), 0.0), add(l.ell([0.0, -0.75, -0.1], [1.12, 1.1, 1.0]), 0.35)];
    // beak: upper bill arched and hooked, lower bill dropped, a ridge along the top
    let up = [v(0.0, -1.2, 0.15), v(0.0, -2.8, 0.32), v(0.0, -4.6, 0.05), v(0.0, -6.1, -0.65), v(0.0, -6.75, -1.45)]
        .into_iter()
        .map(|q| l.at(q))
        .collect::<Vec<_>>();
    let lo = [v(0.0, -1.0, -0.75), v(0.0, -2.6, -1.35), v(0.0, -4.2, -1.85), v(0.0, -5.5, -2.2)]
        .into_iter()
        .map(|q| l.at(q))
        .collect::<Vec<_>>();
    ops.push(add(limb(&up, &[0.98, 0.76, 0.6, 0.48, cfg.pick(0.3, 0.5)], 6), 0.2));
    ops.push(add(limb(&lo, &[0.72, 0.56, 0.46, cfg.pick(0.33, 0.5)], 6), 0.15));
    ops.push(add(
        limb(
            &up.iter().copied().zip([0.8, 0.62, 0.45, 0.3, 0.05]).map(|(q, z)| q + l.r * v(0.0, 0.0, z)).collect::<Vec<_>>(),
            &[cfg.pick(0.3, 0.4), cfg.pick(0.24, 0.36), cfg.pick(0.24, 0.36), cfg.pick(0.24, 0.36), cfg.pick(0.2, 0.34)],
            6,
        ),
        0.1,
    ));
    for s in [-1.0, 1.0] {
        ops.push(add(
            limb(
                &[l.p(s * 0.95, -0.9, -0.35), l.p(s * 0.62, -2.7, -0.18), l.p(s * 0.45, -4.6, -0.36), l.p(s * 0.25, -6.0, -0.98)],
                &[0.26, 0.25, 0.24, 0.2],
                6,
            ),
            0.08,
        )); // bill edge
        if !cfg.fdm {
            ops.push(sub(l.ell_r([s * 0.78, -2.35, 0.42], [0.26, 0.48, 0.17], rot(-8.0, 0.0, s * -6.0)), 0.05));
        } // nostril
        ops.push(sub(l.ell([s * 1.25, -0.85, 0.42], [0.5, 0.72, 0.68]), 0.12));
        ops.push(add(l.sphere([s * 1.12, -0.78, 0.42], 0.74), 0.03)); // eye
        ops.push(sub(l.sphere([s * 1.72, -1.28, 0.42], cfg.pick(0.27, 0.3)), 0.03));
        ops.push(add(
            limb(
                &[l.p(s * 0.55, -1.6, 0.85), l.p(s * 1.05, -1.3, 1.2), l.p(s * 1.6, -0.6, 1.2), l.p(s * 1.65, 0.25, 0.6)],
                &[cfg.pick(0.27, 0.4), cfg.pick(0.31, 0.46), cfg.pick(0.33, 0.46), cfg.pick(0.26, 0.4)],
                6,
            ),
            0.08,
        )); // heavy lid
        ops.push(add(
            limb(
                &[l.p(s * 0.85, -1.5, -0.12), l.p(s * 1.45, -1.05, -0.32), l.p(s * 1.62, -0.2, -0.2)],
                &[cfg.pick(0.2, 0.34), cfg.pick(0.24, 0.38), cfg.pick(0.2, 0.34)],
                6,
            ),
            0.08,
        ));
        for i in 0..3 {
            // wrinkles from the gape over the cheek
            ops.push(sub(
                limb(
                    &[
                        l.p(s * 1.0, -0.75, -0.5 - 0.2 * i as f64),
                        l.p(s * 1.38, 0.1, -0.35 - 0.3 * i as f64),
                        l.p(s * 1.3, 0.8, -0.2 - 0.35 * i as f64),
                    ],
                    &[0.09, 0.1, 0.07],
                    6,
                ),
                0.05,
            ));
        }
    }
    ops
}

/// Stiff hair in separate pointed locks, swept back from the brow over the neck.
fn mane(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let l = *HEAD;
    f.add(l.ell([0.0, 0.75, 0.55], [1.45, 1.55, 1.4]), 0.15);
    for (row, n) in [cfg.pick(9.0, 6.0), cfg.pick(10.0, 6.0), cfg.pick(8.0, 5.0)].into_iter().enumerate() {
        for i in 0..n as usize {
            let b = (i as f64 / (n - 1.0) - 0.5) * [2.4, 2.9, 2.5][row] + rng.uniform(-0.07, 0.07);
            let (sb, cb) = (b.sin(), b.cos());
            let y0 = [-0.6, 0.6, 1.5][row] + 0.4 * b.abs();
            let ln = rng.uniform([3.6, 3.8, 3.8][row], [4.8, 5.2, 5.4][row]) * (1.0 - 0.12 * b.abs());
            let rise = [0.95, 0.15, -0.7][row];
            let z0 = [1.35, 1.2, 0.5][row];
            let p0 = v(1.25 * sb, y0, z0 * cb + 0.25);
            let u = v(0.55 * sb, 1.0, rise * cb).unit();
            let am = rng.uniform(-0.25, 0.25);
            let p = vec![
                p0,
                p0 + u * ln * 0.35 + v(0.15 * sb, 0.0, 0.3 * cb),
                p0 + u * ln * 0.7 + v(am, 0.0, 0.12 * cb),
                p0 + u * ln + v(am * 2.0, 0.0, -0.55),
            ];
            f.add(
                limb(
                    &p.iter().copied().map(|q| l.at(q)).collect::<Vec<_>>(),
                    &[0.42, cfg.pick(0.52, 0.62), cfg.pick(0.44, 0.58), cfg.pick(0.31, 0.5)],
                    5,
                ),
                0.05,
            );
        }
    }
}

/// Top of the quilt over the futon: her body under it, creases and quilted flowers.
fn quilt_h(x: f64, y: f64) -> f64 {
    let vv = (y - QY) / 3.95;
    let prof = (1.0 - vv.abs().powf(2.6)).clamp(0.0, 1.0).sqrt();
    let body = (-((y - QY) / 2.1).powi(2)).exp();
    let h = 0.55 + prof * (1.05 + body * (1.55 - 0.05 * x + 0.25 * (0.7 * x + 0.4).sin()));
    let h = h + prof * 0.17 * (1.5 * x + 0.9 * y + 1.2 * (0.8 * y).sin()).sin() * ((x - 0.6) / 2.0).clamp(0.0, 1.0);
    let h = h + prof * 0.12 * (2.6 * (x * 0.5 - y)).sin() * ((x - 0.6) / 2.0).clamp(0.0, 1.0);
    let h = h + 0.3 / (1.0 + ((x - 1.55 - 0.12 * (1.7 * y).sin()) / 0.07).exp()); // border folded back at her chest
    let q = ((11.45 - (x * x + y * y).sqrt()) / 2.6).clamp(0.0, 1.0);
    let h = 0.2 + (h - 0.2) * (1.0 - (1.0 - q).powi(2)).sqrt(); // hanging over the edge of the bed
    let (fx, fy) = (3.0, -2.7); // sinking under the foot
    let r = ((x - fx).powi(2) + (y - fy).powi(2)).sqrt();
    h - 0.3 * (-(r / 1.6).powi(2)).exp() + 0.12 * (-((r - 2.6) / 0.5).powi(2)).exp() * (5.0 * (y - fy).atan2(x - fx)).cos()
}

fn quilt(cfg: &Cfg, rm: f64) -> impl Prim {
    let cfg = *cfg;
    let fl = vec![[3.3, -7.1], [6.5, -5.4], [5.6, -8.2], [8.6, -3.4], [5.9, -2.9], [3.6, -4.9], [8.5, -5.9]];
    let func_ = {
        let fl = fl.clone();
        move |p: V3| {
            let mut h = quilt_h(p[0], p[1]);
            for (i, [x, y]) in fl.iter().copied().enumerate() {
                // five-petalled blossoms, printed on the cloth
                let r = ((p[0] - x).powi(2) + (p[1] - y).powi(2)).sqrt();
                let a = (p[1] - y).atan2(p[0] - x);
                let q = 0.62 + 0.3 * (2.5 * a + i as f64).cos().abs();
                h = h + 0.16 * ((q - r) / 0.12).clamp(0.0, 1.0) - 0.2 * (-(r / cfg.pick(0.17, 0.25)).powi(2)).exp();
            }
            let side = (p[1] - QY).abs() - 3.95 - 0.12 * (1.9 * p[0]).sin();
            smax(smax((p[2] + 0.0 - h) * 0.62, side * 0.8, 0.3), -0.1 - p[0], 0.25)
        }
    };
    Func(func_, v(-0.3, QY - 4.2, -0.6), v(rm, QY + 4.2, 4.2))
}

fn sleeper(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    // futon and box pillow
    f.add(Cuboid(v(-1.6, QY, 0.5), v(5.8, 3.5, 0.5), 0.4, M3::ID), 0.0);
    for x in arange(-6.8, 0.0, cfg.pick(1.1, 1.6)) {
        f.sub(Cone(v(x, QY - 4.0, 1.06), v(x, QY + 4.0, 1.06), 0.1, 0.1), 0.08);
    }
    f.add(Cuboid(v(-3.9, QY, 1.25), v(0.95, 2.1, 0.65), 0.12, M3::ID), 0.0);
    for y in [-1.2, 0.0, 1.2] {
        // lattice panels on the box
        f.sub(Cuboid(v(-4.9, QY + y, 1.35), v(0.12, 0.42, 0.26), 0.03, M3::ID), 0.0);
    }
    f.add(limb(&[v(-3.8, QY - 1.9, 2.1), v(-3.8, QY, 2.0), v(-3.8, QY + 1.9, 2.1)], &[0.62, 0.68, 0.62], 6), 0.08);
    // neck, shoulders under the collar, the face asleep
    let l = *FACE;
    f.add(Cone(l.p(0.0, 0.3, -1.2), v(-0.3, QY, 2.6), 0.68, 0.85), 0.1);
    f.add(Ellipsoid(v(0.3, QY, 2.15), v(1.15, 2.3, 1.05), M3::ID), 0.35); // shoulders
    for s in [-1.0, 1.0] {
        // crossed collar of her night robe
        f.add(
            limb(
                &[v(-0.95, QY + s * 1.0, 2.6), v(-0.75, QY + s * 0.75, 3.15), v(0.0, QY + s * 0.1, 3.4), v(0.5, QY - s * 0.4, 3.3)],
                &[0.34, 0.36, 0.36, 0.36],
                4,
            ),
            0.05,
        );
    }
    let mut ops = vec![
        add(l.ell([0.0, 0.35, 0.25], [1.42, 1.6, 1.5]), 0.0),
        add(l.ell([0.0, -0.3, -0.55], [1.15, 1.12, 1.25]), 0.4),
        add(l.cone([0.0, -1.28, 0.15], [0.0, -1.62, -0.42], 0.16, 0.24), 0.14),
        add(l.ell([0.0, -1.27, -1.0], [0.42, 0.2, 0.13]), 0.04),
        add(l.ell([0.0, -1.2, -1.27], [0.34, 0.2, 0.14]), 0.04),
        add(l.ell([0.0, -0.95, -1.6], [0.42, 0.35, 0.3]), 0.2),
    ];
    for s in [-1.0, 1.0] {
        ops.push(sub(l.ell([s * 0.58, -1.6, 0.1], [0.45, 0.3, 0.28]), 0.15));
        ops.push(add(l.ell([s * 0.58, -1.08, -0.02], [0.42, 0.3, 0.27]), 0.06));
        if !cfg.fdm {
            // lash line of the closed eye
            ops.push(sub(
                limb(&[l.p(s * 0.2, -1.38, -0.05), l.p(s * 0.58, -1.42, -0.2), l.p(s * 0.98, -1.2, -0.06)], &vec![0.09; 3], 6),
                0.02,
            ));
        }
    }
    f.apply_ops(&ops);
    // hair: parted in the middle, long on the far side and spread over the mat, cropped blunt on the near side
    f.add(l.ell([0.0, 0.75, 0.4], [1.42, 1.4, 1.5]), 0.04);
    for s in [-1.0, 1.0] {
        let n = if s < 0.0 {
            if cfg.fdm {
                6
            } else {
                11
            }
        } else {
            if cfg.fdm {
                5
            } else {
                6
            }
        };
        for i in 0..n {
            let t = i as f64 / (n as f64 - 1.0);
            let ph = 0.42 + 1.85 * t;
            let top = l.p(s * 0.13, 0.35 - 1.62 * ph.cos(), 0.25 + 1.55 * ph.sin());
            let mid = l.p(s * 1.05, 0.3 - 1.3 * ph.cos(), 0.35 + 1.15 * ph.sin());
            let side = l.p(s * 1.55, 0.45 - 0.9 * ph.cos(), -0.55 + 0.75 * ph.sin() + 0.25 * t);
            let r = cfg.pick(if s < 0.0 { 0.27 } else { 0.3 }, 0.4);
            if s < 0.0 {
                let e = v(-5.7 - 0.5 * t, QY + 2.5 - 0.7 * t, 1.75 - 0.3 * t);
                let g = v(-7.0 - 0.9 * t, QY + 3.2 - 1.6 * t, 0.62);
                let p = vec![top, mid, side, e, g, g + v(-1.1 - rng.uniform(0.0, 0.8), 1.3 - 1.6 * t + rng.uniform(-0.3, 0.3), -0.05)];
                f.add(limb(&p, &[0.27, r, r * 1.1, r * 1.25, r * 1.25, cfg.pick(0.27, 0.43)], 5), 0.04);
            } else {
                let e = v(-3.35 - 2.0 * t, QY - 1.72 - 0.3 * (PI * t).sin(), 2.75);
                f.add(limb(&[top, mid, e, e + v(-0.12 * t, -0.38, -0.95)], &[0.27, r, r * 1.1, r * 1.15], 5), 0.04);
            }
        }
    }
    let hd = v(0.9, QY - 1.7, quilt_h(0.9, QY - 1.7) + 0.55);
    f.add(Ellipsoid(hd + v(0.35, 0.0, 0.05), v(0.75, 0.62, cfg.pick(0.38, 0.55)), rot(18.0, 0.0, 0.0)), 0.1);
    for i in 0..4 {
        let o = (i as f64 - 1.5) * cfg.pick(0.33, 0.36);
        f.add(
            limb(
                &[hd + v(0.0, o, 0.1), hd + v(-0.75, o * 1.1, 0.02), hd + v(-1.05, o * 1.1, -0.4)],
                &[cfg.pick(0.29, 0.4), cfg.pick(0.28, 0.42), cfg.pick(0.29, 0.45)],
                4,
            ),
            0.03,
        );
    }
}

/// Hank of hair: n strands twisted round a path, drawn to a point where it ends (and also where it starts if tail).
fn bundle(cfg: &Cfg, f: &mut Field, path: &[V3], n: f64, sp: f64, r: f64, twist: f64, tip: f64, tail: bool) {
    let q = spline(path, 6);
    let nn = q.len() - 1;
    for j in 0..n as usize {
        let end = nn - j * 2 % 3 * (if nn > 24 { 2 } else { 1 });
        let mut pts = Vec::new();
        for i in 0..end + 1 {
            let (u, vv) = (i as f64 / end as f64, twist * i as f64 + 2.0 * PI * j as f64 / n);
            let w =
                sp * (1.0 - ((u - tip).max(0.0) / (1.0 - tip)).powi(2) * 0.65) * (if tail { 0.4 + 0.6 * (u / 0.25).min(1.0) } else { 1.0 });
            let t = (q[(i + 1).min(nn)] - q[i.saturating_sub(1)]).unit();
            let a = t.cross(v(0.3, 1.0, 0.2)).unit();
            pts.push(q[i] + (a * vv.cos() + t.cross(a) * vv.sin()) * w);
        }
        let rs = [[vec![if !tail { r } else { cfg.pick(0.28, 0.46) }], vec![r; 5]].concat(), vec![cfg.pick(0.3, 0.46)]].concat();
        f.add(
            limb(
                &[pts.iter().step_by(2).copied().collect::<Vec<_>>(), if end % 2 != 0 { vec![pts[pts.len() - 1]] } else { vec![] }]
                    .concat(),
                &rs,
                3,
            ),
            0.04,
        );
    }
}

/// Lock drawn up from her crown through the right shears, its loose end curling over.
fn tress(cfg: &Cfg, f: &mut Field, top: V3) {
    let root = FACE.p(0.1, 0.1, 1.35);
    let p = vec![
        root,
        root + v(-0.75, 0.05, 1.0),
        top + v(0.15, 0.0, -1.1),
        top,
        top + v(-0.35, -0.15, 1.6),
        top + v(0.3, -0.7, 2.5),
        top + v(1.15, -1.3, 2.0),
        top + v(1.6, -1.5, 1.0),
    ];
    bundle(cfg, f, &p, cfg.pick(6.0, 4.0), cfg.pick(0.42, 0.44), cfg.pick(0.31, 0.44), 0.13, 0.75, false);
}

/// A severed lock gripped in the beak and tied with a paper cord, both ends hanging.
fn beak_lock(cfg: &Cfg, f: &mut Field) {
    let l = *HEAD;
    let c = l.p(0.0, -4.0, -0.9);
    let s = l.r.0[0];
    let dn = v(0.0, 0.0, -1.0);
    let p = vec![
        c + s * -1.9 + dn * 3.0,
        c + s * -1.5 + dn * 1.6,
        c + s * -1.0 + dn * 0.3,
        c,
        c + s * 1.0 + dn * 0.3,
        c + s * 1.5 + dn * 1.8,
        c + s * 1.25 + dn * 3.4,
        c + s * 1.8 + dn * 5.0,
    ];
    bundle(cfg, f, &p, cfg.pick(6.0, 4.0), cfg.pick(0.44, 0.46), cfg.pick(0.32, 0.46), 0.13, 0.75, true);
    f.add(Ellipsoid(c + s * 1.42 + dn * 1.35, v(0.95, 0.95, 0.36), rot(0.0, 14.0, 0.0)), 0.04);
}

fn tatami(cfg: &Cfg, r: f64) -> impl Prim {
    let cfg = *cfg;
    let func_ = move |p: V3| {
        let mut h = 0.0;
        let seam = p[1] - 1.6;
        if !cfg.fdm {
            // rush weave: fine ribs broken by the warp
            h = h + 0.05 * (2.0 * PI * p[1] / 0.62).sin() + 0.05 * f64::from((PI * p[0] / 1.9).sin().abs() < 0.12);
        } else {
            h = h + 0.05 * (2.0 * PI * p[1] / 1.5).sin();
        }
        let b = (seam.abs() - 0.75).abs() < 0.66; // cloth borders of the two mats
        let pat = (modulo(p[0] / 1.3, 1.0) - 0.5).abs() * 1.3 + (seam.abs() - 0.75).abs() < 0.4;
        let h = if b { 0.1 + cfg.pick(0.12, 0.14) * f64::from(pat) } else { h };
        let h = h - 0.4 * (-(seam / 0.11).powi(2)).exp();
        let h = MAT + h * ((r - 0.25 - (p[0] * p[0] + p[1] * p[1]).sqrt()) / 0.4).clamp(0.0, 1.0);
        (p[2] - h) * 0.75
    };
    Func(func_, v(-r, -r, -0.7), v(r, r, 0.9))
}

/// Standing paper lantern: lacquered frame, bellied paper, drawer in the foot and a carrying loop.
fn andon(cfg: &Cfg) -> Vec<Op> {
    let l = Local::new(v(5.6, 5.9, MAT), rot(0.0, 0.0, -22.0), 0.88);
    let (w, p) = (1.75, cfg.pick(0.38, 0.62));
    let mut ops = vec![
        add(l.cuboid([0.0, 0.0, 0.55], [2.1, 2.1, 0.75], 0.12), 0.0),
        add(l.cuboid([0.0, 0.0, 1.35], [2.3, 2.3, if !cfg.fdm { 0.2 } else { 0.35 }], 0.08), 0.0),
        sub(l.cuboid([0.0, -2.15, 0.62], [1.35, 0.16, 0.42], 0.02), 0.0),
        add(l.cuboid([0.0, -1.99, 0.62], [1.22, 0.14, 0.32], 0.03), 0.0),
        add(l.sphere([0.0, -2.14, 0.62], cfg.pick(0.26, 0.34)), 0.03),
        add(l.cuboid([0.0, 0.0, 4.7], [1.6, 1.6, 3.3], 0.1), 0.0),
    ];
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            ops.push(add(l.cuboid([sx * w, sy * w, 4.8], [p, p, 3.6], 0.05), 0.0));
        }
    }
    for z in [1.75, 4.05, 6.1, 8.1] {
        for q in [[0.0, -w], [0.0, w], [-w, 0.0], [w, 0.0]] {
            let t = if [4.05, 6.1].contains(&z) { cfg.pick(0.34, 0.58) } else { p };
            ops.push(add(l.cuboid([q[0], q[1], z], [if q[0] == 0.0 { w } else { t }, if q[1] == 0.0 { w } else { t }, t], 0.04), 0.0));
        }
    }
    for q in [[0.0, -w], [0.0, w], [-w, 0.0], [w, 0.0]] {
        ops.push(add(l.cuboid([q[0], q[1], 5.0], [cfg.pick(0.34, 0.56), cfg.pick(0.34, 0.56), 3.2], 0.04), 0.0));
    }
    ops.push(add(l.cuboid([0.0, 0.0, 8.05], [1.7, 1.7, 0.25], 0.05), 0.0));
    ops.push(sub(l.cone([0.0, 0.0, 7.6], [0.0, 0.0, 9.5], 1.05, 1.05), 0.05));
    ops.push(add(
        limb(
            &[v(-w, 0.0, 8.0), v(-1.55, 0.0, 9.5), v(0.0, 0.0, 10.4), v(1.55, 0.0, 9.5), v(w, 0.0, 8.0)]
                .into_iter()
                .map(|q| l.at(q))
                .collect::<Vec<_>>(),
            &vec![cfg.pick(0.36, 0.52); 5],
            6,
        ),
        0.05,
    ));
    ops
}

/// Round bronze mirror leaning on a lacquer stand; cranes' roundel and rim on its back.
fn mirror(cfg: &Cfg) -> Vec<Op> {
    let l = Local::new(v(-6.4, 6.3, MAT), rot(0.0, 0.0, 26.0), 1.0);
    let m = Local::new(l.p(0.0, 0.1, 3.75), l.r * rot(-14.0, 0.0, 0.0), 1.0);
    let mut ops = vec![add(l.cuboid([0.0, 0.3, 0.3], [1.9, 1.35, 0.4], 0.1), 0.0)];
    let disc = {
        let (cfg, m) = (*cfg, m);
        move |p: V3| {
            let q = v(p[0] - m.c[0], p[1] - m.c[1], p[2] - m.c[2]);
            let x = m.r.0[0][0] * q[0] + m.r.0[0][1] * q[1] + m.r.0[0][2] * q[2];
            let y = m.r.0[1][0] * q[0] + m.r.0[1][1] * q[1] + m.r.0[1][2] * q[2];
            let z = m.r.0[2][0] * q[0] + m.r.0[2][1] * q[1] + m.r.0[2][2] * q[2];
            let r = (x * x + z * z).sqrt();
            let a = z.atan2(x);
            let half = if r > 1.85 { cfg.pick(0.56, 0.74) } else { cfg.pick(0.44, 0.74) };
            let back = cfg.pick(0.15, 0.0) * f64::from((r - 1.15 - 0.22 * (6.0 * a).cos()).abs() < 0.17) + 0.18 * f64::from(r < 0.36);
            smax((r - 2.25) * 0.9, (y - half - back).max(-y - half) * 0.75, 0.08)
        }
    };
    ops.push(add(Func(disc, m.c - V3::splat(2.6), m.c + V3::splat(2.6)), 0.0));
    ops.push(add(m.cone([0.0, 0.0, -2.0], [0.0, 0.0, -3.5], cfg.pick(0.5, 0.6), cfg.pick(0.5, 0.6)), 0.05)); // handle
    for s in [-1.0, 1.0] {
        // stand: two curled arms
        ops.push(add(
            limb(
                &[l.p(s * 1.45, 0.9, 0.4), l.p(s * 1.3, 0.85, 1.6), l.p(s * 1.5, 0.35, 2.6), l.p(s * 1.75, -0.35, 2.5)],
                &[0.42, cfg.pick(0.38, 0.6), cfg.pick(0.38, 0.6), cfg.pick(0.38, 0.6)],
                6,
            ),
            0.05,
        ));
    }
    ops.push(add(l.cone([-1.35, 0.85, 1.5], [1.35, 0.85, 1.5], cfg.pick(0.36, 0.52), cfg.pick(0.36, 0.52)), 0.05));
    ops
}

/// Comb and clipped locks on the mats.
fn litter(cfg: &Cfg, f: &mut Field, _rng: &mut Rng) {
    let l = Local::new(v(-1.2, 8.6, MAT + 0.12), rot(0.0, 0.0, 14.0), 1.0);
    f.add(l.ell([0.0, 0.35, 0.0], [1.75, 0.85, 0.42]), 0.0);
    f.sub(l.cuboid([0.0, -0.55, 0.6], [2.0, 0.5, 0.6], 0.0), 0.0); // above the mat only
    f.add(l.cuboid([0.0, -0.42, -0.06], [1.62, 0.68, 0.3], 0.06), 0.0);
    let n = if cfg.fdm { 2 } else { 7 };
    for i in 0..n {
        // gaps between the teeth
        let x = cfg.pick(1.35, 0.66) * (2.0 * i as f64 / (n as f64 - 1.0) - 1.0);
        f.sub(l.cuboid([x, -0.7, 0.36], [cfg.pick(0.09, 0.14), 0.62, 0.24], 0.02), 0.0);
    }
    f.add(Cone(l.p(-1.55, 0.02, 0.0), l.p(1.55, 0.02, 0.0), 0.3, 0.3), 0.03);
    for (x, y, a, ln) in [
        (-8.3, -1.0, 40.0, 1.5),
        (-1.7, 5.7, 200.0, 1.4),
        (2.3, 6.6, 100.0, 1.2),
        (-9.3, 2.2, 95.0, 1.2),
        (8.8, 0.6, 100.0, 1.2),
        (2.6, 9.4, 170.0, 1.3),
    ] {
        let t = f64::to_radians(a);
        let (u, vv) = (v(t.cos(), t.sin(), 0.0), v(-t.sin(), t.cos(), 0.0));
        let c = v(x, y, MAT + 0.12);
        let c = c + v(0.0, 0.0, 0.14);
        bundle(
            cfg,
            f,
            &[c - u * ln * 1.2, c - u * ln * 0.4 + vv * 0.45, c + u * ln * 0.4 - vv * 0.1, c + u * ln * 1.3 + vv * 0.55],
            cfg.pick(4.0, 3.0),
            cfg.pick(0.3, 0.36),
            cfg.pick(0.29, 0.42),
            0.13,
            0.75,
            true,
        );
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 6464;
    let (r, h, r_top) = base_dims(DIAM);
    let mut rng = Rng::new(seed);
    let mut f = Field::new(v(-r, -r, -0.7), v(r, r, 27.0), cfg.vox(0.085));
    // ---- the creature
    body(cfg, &mut f);
    let zf = quilt_h(3.2, -2.5);
    leg(cfg, &mut f, -1.0, PELVIS + v(-1.1, 0.0, -0.2), v(-4.9, 0.6, 7.7), v(-4.6, 4.0, 3.9), v(-5.0, 2.1, MAT + 0.5), -14.0, 0.0);
    leg(cfg, &mut f, 1.0, PELVIS + v(1.1, 0.0, -0.2), v(4.7, -0.4, 9.0), v(4.2, 2.0, 5.6), v(3.2, -1.9, zf + 0.42), 12.0, 0.0);
    cloth(cfg, &mut f);
    let (elr, wrr) = (v(-7.1, 2.6, 12.6), v(-9.1, -0.2, 10.4));
    let (ell, wrl) = (v(6.7, 1.2, 13.4), v(7.0, -0.8, 17.0));
    arm(cfg, &mut f, -1.0, elr, wrr);
    arm(cfg, &mut f, 1.0, ell, wrl);
    mane(cfg, &mut f, &mut rng);
    f.apply_ops(&head_ops(cfg));
    // ---- the sleeper and the room
    let mut g = Field::new(v(-r, -r, -0.7), v(r, r, 12.0), f.h);
    g.add(tatami(cfg, r_top), 0.0);
    g.apply_ops(&andon(cfg));
    g.apply_ops(&mirror(cfg));
    litter(cfg, &mut g, &mut rng);
    sleeper(cfg, &mut g, &mut rng);
    g.add(quilt(cfg, r), 0.05);
    // the room's grid is the lower part of the figure's
    let (fz, gz) = (f.n[2], g.n[2]);
    for (a, b) in f.d.chunks_mut(fz).zip(g.d.chunks(gz)) {
        for (d, e) in a.iter_mut().zip(b) {
            *d = -smax(-f64::from(*d), -f64::from(*e), 0.1) as f32;
        }
    }
    // ---- shears, and the hair they cut
    let dr = v(0.62, -0.72, -0.42).unit();
    let pr = wrr + dr * 2.0;
    f.apply_ops(&shears(cfg, pr, dr, v(0.1, -0.45, 0.9), 17.0, 6.0, wrr));
    let dl = v(0.0, -0.22, 1.0).unit();
    f.apply_ops(&shears(cfg, wrl + dl * 2.0, dl, v(0.1, -1.0, -0.1), 27.0, 6.4, wrl));
    tress(cfg, &mut f, pr + dr * 2.7);
    beak_lock(cfg, &mut f);
    // ---- trim to the base
    f.map(|p, d| d.max(-0.55 - p[2]));
    f.map(|p, d| {
        let q = (p[0] * p[0] + p[1] * p[1]).sqrt();
        smax(d, q - (if p[2] < 4.5 { r_top - 0.12 } else { r - 0.1 }), 0.12)
    });
    f.fill_voids();
    let mut m = bevel_base(DIAM, cfg).union(&f.to_solid()?.translate(v(0.0, 0.0, h)[0], v(0.0, 0.0, h)[1], v(0.0, 0.0, h)[2]));
    let head_top = HEAD.p(0.0, 0.3, 1.75)[2]; // -> info
    let parts = m.decompose();
    if parts.len() > 1 {
        m = largest(m);
    }
    let solid = m.simplify(cfg.vox(0.004));
    Ok(Built { pieces: vec![("", solid)], info: vec![("head_top", head_top)] })
}

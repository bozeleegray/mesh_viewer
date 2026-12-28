//! Sazae-oni, Medium, 25 mm base: the turban-shell demon of Japanese folklore, a horned turban snail (sazae) that has
//! lived so long it became a monster. She drifts at sea as a drowning woman, waits to be hauled aboard, and then shows the
//! sailors what they have rescued.
use crate::bases::base_dims;
use crate::geom::{interp, linspace, modulo, rot, v, M3, V3};
use crate::kits::limbs::limb;
use crate::kits::monster::num::{sign, FieldExt};
use crate::kits::monster::yokai::{axes, finish, fist, kelp, merge, rock, Cloth, SKEW};
use crate::kits::place::Local;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Ellipsoid, Field, Func, Ring, Sphere};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::Arc;
use std::sync::LazyLock;

const DIAM: f64 = 25.0;
const A0: f64 = 3.75;
static B: LazyLock<f64> = LazyLock::new(|| -0.6f64.ln() / (2.0 * PI));
const ELB_L: V3 = v(5.9, -2.2, 12.0);
const ELB_R: V3 = v(-6.3, -1.6, 15.3);
static FACE: LazyLock<Local> = LazyLock::new(|| Local::new(HAND_L + v(0.0, -0.5, -3.7), rot(4.0, 6.0, -6.0), 1.0));
const HAND_L: V3 = v(7.3, -5.4, 14.8);
const HAND_R: V3 = v(-7.7, -3.6, 19.4);
static HEAD: LazyLock<Local> = LazyLock::new(|| Local::new(v(-0.3, -4.0, 18.7), rot(8.0, -5.0, -8.0), 1.28));
const MOUTH: V3 = v(1.1, 1.3, 7.3);
const R0: f64 = 3.3;
const T0: f64 = 11.5;
static TORSO: LazyLock<Local> = LazyLock::new(|| Local::new(v(-0.1, -2.3, 13.6), rot(6.0, -4.0, -8.0), 1.1));
/// Axes of the shell, the last one along its spire, and its center.
static SHELL: LazyLock<[V3; 4]> = LazyLock::new(|| {
    let w = v(-0.12, 0.45, 0.88).unit();
    let y = (v(0.0, 1.0, 0.0) - w * w[1]).unit();
    let x = y.cross(w);
    [x, y, w, MOUTH - x * R0]
});

/// Centre of the tube, its outward direction and its radius at angle t (0 at the mouth).
fn spiral(t: f64) -> (V3, V3, f64) {
    let [su, sv, sw, sc] = *SHELL;
    let s = (-*B * t).exp();
    let o = su * t.cos() + sv * t.sin();
    (sc + o * R0 * s + sw * T0 * (1.0 - s), o, A0 * s)
}

fn shell(cfg: &Cfg, f: &mut Field) {
    let [su, sv, sw, sc] = *SHELL;
    let nz = Arc::new(Noise3::new(1.1, 31));
    let func_ = |p: V3| {
        let q = v(p[0] - sc[0], p[1] - sc[1], p[2] - sc[2]);
        let x = su[0] * q[0] + su[1] * q[1] + su[2] * q[2];
        let y = sv[0] * q[0] + sv[1] * q[1] + sv[2] * q[2];
        let h = sw[0] * q[0] + sw[1] * q[1] + sw[2] * q[2];
        let (rho, ph) = ((x * x + y * y).sqrt(), modulo(y.atan2(x), 2.0 * PI));
        let n = nz.at(p);
        let mut best = (((x - R0).powi(2) + h * h).sqrt() - A0).max(y.abs()); // in front of the mouth's plane
        for k in 0..6 {
            let t = ph + 2.0 * PI * k as f64;
            let s = (-*B * t).exp();
            let (a, b) = (rho - R0 * s, h - T0 * (1.0 - s));
            let be = b.atan2(a);
            let w = (1.9 - (be + 0.15).abs()).clamp(0.0, 1.0) * (s * 1.6).clamp(0.0, 1.0);
            let cord = cfg.pick(0.1, 0.07) * (be * 15.0).cos() * w;
            let keel = 0.05 * ((-((be - 0.62) / 0.13).powi(2)).exp() + (-((be + 0.35) / 0.13).powi(2)).exp()) * A0 * s;
            let grow = cfg.pick(0.055, 0.0) * (t * 17.0 + 0.8 * n + 0.5 * be).sin().abs() * w;
            best = best.min((a * a + b * b).sqrt() - A0 * s - cord - keel - grow + 0.05 * n);
        }
        best * 0.85
    };
    // a box round spheres a little larger than the tube
    let far = V3::splat(f64::INFINITY);
    let (lo, hi) = linspace(0.0, 8.0 * PI, 120).map(spiral).fold((far, -far), |(lo, hi), (c, _, r)| {
        let r = V3::splat(1.15 * r + 0.3);
        (lo.min(c - r), hi.max(c + r))
    });
    f.add(Func(func_, lo, hi), 0.0);
    f.add(Sphere(spiral(7.2 * PI).0, 0.55), 0.3); // worn apex
}

/// Hollow curved horns, two rows on each whorl, each open along the side that faces the mouth.
fn spines(cfg: &Cfg, f: &mut Field) {
    let [su, sv, sw, _] = *SHELL;
    let mut cuts = Vec::new();
    for (be, sz, off) in [(0.62, 1.0, 0.0), (-0.35, 0.72, 0.5)] {
        for i in 0..cfg.pick(23.0, 19.0) as usize {
            let t = (i as f64 + off + 0.35) * 2.0 * PI / cfg.pick(9.0, 7.5);
            let (c, o, r) = spiral(t);
            let s = r / A0;
            let d = o * f64::cos(be) + sw * f64::sin(be);
            let p = c + d * r * 0.93;
            if t > 4.6 * PI || be < 0.0 && t > 2.0 * PI || p[2] < 3.4 {
                continue;
            }
            let tan = -(-su * t.sin() + sv * t.cos()); // toward the mouth
            let l = (0.7 + 2.5 * s) * sz;
            let pp = vec![
                p,
                p + d * l * 0.5 + tan * 0.12 * l,
                p + d * l * 0.88 + sw * l * 0.24 + tan * 0.18 * l,
                p + d * l * 1.02 + sw * l * 0.62 + tan * 0.16 * l,
            ];
            let rr = vec![0.45 + 0.55 * s * sz, 0.34 + 0.36 * s * sz, cfg.pick(0.34, 0.56), cfg.pick(0.31, 0.56)];
            f.add(limb(&pp, &rr, 5), 0.3);
            if s > 0.4 {
                let n1 = (tan + sw * 0.25).unit();
                cuts.push((
                    [pp[0] + d * 0.35 + n1 * rr[0] * 0.95, pp[1] + n1 * rr[1] * 0.95, pp[2] + n1 * 0.36],
                    [0.16 + 0.14 * s, 0.13 + 0.1 * s, 0.08],
                ));
            }
        }
    }
    if !cfg.fdm {
        for (pp, rr) in &cuts {
            f.sub(limb(pp, rr, 5), 0.08);
        }
    }
}

/// Opens the tube and gives it a flared outer lip, a smooth inner one and, on resin, a thin nacre flange just inside them.
fn mouth(cfg: &Cfg, f: &mut Field) {
    let [su, sv, sw, _] = *SHELL;
    let p =
        [0.0, 0.35, 0.8, 1.2].into_iter().map(|t| spiral(t).0 + (if t == 0.0 { sv * -0.9 } else { V3::splat(0.0) })).collect::<Vec<_>>();
    f.sub(limb(&p, &[A0 - cfg.pick(0.75, 1.5), A0 - cfg.pick(0.9, 1.6), A0 - 1.2, 1.2], 5), 0.1);
    let n = 64;
    for (r, z, th) in [(A0 + 0.12, -0.05, cfg.pick(0.48, 0.65)), (A0 - 0.45, -0.25, cfg.pick(0.38, 0.7))] {
        let mut ring = Vec::new();
        for i in 0..n + 1 {
            let a = 2.0 * PI * i as f64 / n as f64;
            let q = r + (if th > 0.4 { 0.14 * (4.5 * a).sin().abs() } else { 0.0 });
            ring.push(MOUTH + (su * a.cos() + sw * a.sin()) * q - sv * (z + 0.25 * a.cos()));
        }
        f.add(limb(&ring, &vec![th; n + 1], 2), 0.12);
    }
    if !cfg.fdm {
        // detail pass 3 (#72): the pearly inner lip, a thin flange of nacre set just inside the rim, tilted so that
        // its edge catches the light; too thin for FDM
        let mut ring = Vec::new();
        for i in 0..n + 1 {
            let a = 2.0 * PI * i as f64 / n as f64;
            ring.push(MOUTH + (su * a.cos() + sw * a.sin()) * (A0 - 0.7) - sv * (-0.45 + 0.2 * a.cos()));
        }
        f.add(limb(&ring, &vec![0.22; n + 1], 2), 0.12);
    }
}

fn body(cfg: &Cfg, f: &mut Field) {
    let [_, sv, _, _] = *SHELL;
    let t = *TORSO;
    // neck of the snail: out of the mouth, up into the chest
    let root = vec![MOUTH + sv * 1.5 + v(0.2, 0.0, -0.4), MOUTH - sv * 1.4 + v(-0.1, -0.6, 0.1), v(0.35, -2.7, 10.6), t.p(0.0, 0.1, -0.6)];
    f.add(limb(&root, &[2.5, 2.4, 1.95, 2.1], 8), 0.0);
    // foot spilling over the lip and down on to the rock
    f.add(limb(&[MOUTH + v(0.0, -0.5, -0.9), v(0.9, -2.4, 5.2), v(0.7, -3.4, 3.6)], &[2.3, 2.2, 1.9], 6), 0.8);
    let frill = |p: V3| {
        let (x, y) = (p[0] - 0.6, (p[1] + 2.6) / 0.88);
        let (r, a) = ((x * x + y * y).sqrt(), y.atan2(x));
        let rim = 4.5 + 0.32 * (9.0 * a + 0.6 * (2.0 * a).sin()).sin() + 0.15 * (23.0 * a).sin();
        let u = (r / rim).clamp(0.0, 1.2);
        let top = 3.05 - 0.75 * (-p[1] - 5.4).clamp(0.0, 3.0)
            + 2.7 * (1.0 - u).clamp(0.0, 1.0).powf(1.4)
            + 0.34 * (9.0 * a + 0.6 * (2.0 * a).sin()).sin() * u.powi(3)
            + cfg.pick(0.05, 0.0) * (27.0 * a).sin() * (u * u);
        smax((r - rim) * 0.8, (p[2] - top) * 0.7, 0.45)
    };
    f.add(Func(frill, v(-5.2, -7.8, 0.2), v(6.4, 2.6, 6.4)), 0.9);
    // chest
    f.add(t.ell([0.0, 0.2, 0.2], [2.45, 1.7, 2.1]), 0.6);
    f.add(t.ell([0.0, 0.5, 1.35], [2.75, 1.15, 0.95]), 0.5);
    f.add(limb(&[t.p(0.0, 0.4, 1.4), HEAD.p(0.0, 0.7, -0.7)], &[1.75, 1.6], 6), 0.5);
    for s in [-1.0, 1.0] {
        f.add(t.ell_r([s * 1.12, -1.15, 0.75], [1.2, 0.62, 0.88], rot(0.0, s * 14.0, -s * 16.0)), 0.22); // chest
        f.add(limb(&[t.p(s * 0.6, -0.6, 1.95), HEAD.p(s * 0.9, 0.2, -1.0)], &[0.42, 0.4], 6), 0.2); // neck cord
        f.add(t.ell_r([s * 1.3, 1.35, 0.8], [0.95, 0.5, 1.2], rot(0.0, -s * 16.0, s * 14.0)), 0.25); // shoulder blade
        f.sub(limb(&[t.p(s * 0.25, -1.75, -0.12), t.p(s * 1.2, -1.75, -0.2), t.p(s * 2.2, -1.1, 0.35)], &[0.08, 0.17, 0.08], 6), 0.15);
        for i in 0..cfg.pick(3.0, 0.0) as usize {
            // flank muscles
            f.add(
                t.ell_r([s * (2.0 - 0.12 * i as f64), -0.75, -0.35 - 0.55 * i as f64], [0.32, 0.62, 0.26], rot(-25.0, 0.0, -s * 40.0)),
                0.16,
            );
        }
    }
    f.sub(limb(&[t.p(0.0, -1.85, 1.5), t.p(0.0, -1.8, 0.7), t.p(0.0, -1.75, -0.1)], &[0.1, 0.16, 0.12], 6), 0.15);
    // belly rings down to the foot
    let cc =
        vec![t.p(0.0, -1.35, -0.75), v(0.2, -4.15, 11.3), v(0.45, -4.2, 9.9), v(0.7, -4.0, 8.5), v(0.8, -4.0, 7.1), v(0.75, -4.5, 5.8)];
    for (i, z) in linspace(0.02, 0.98, 9).enumerate() {
        let j = ((z * 5.0) as usize).min(4);
        let c = cc[j] + (cc[j + 1] - cc[j]) * (z * 5.0 - j as f64);
        let p0 = f.surface_point(c + v(0.0, 2.6, 0.0), v(0.0, -1.0, 0.0), 6.0);
        if let Some(p0) = p0 {
            f.add(Ellipsoid(p0 + v(0.0, 0.32, 0.0), v(1.55 - 0.02 * (i as f64 - 4.0).abs().powi(2), 0.62, 0.44), rot(12.0, 0.0, 0.0)), 0.1);
        }
    }
}

/// Warty snail skin on the flanks, the shoulders and the back.
fn tubercles(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    if cfg.fdm {
        return;
    }
    let mut n = 0.0;
    while n < 95.0 {
        let z = rng.uniform(4.8, 16.2);
        let a = rng.uniform(-62.0, 242.0).to_radians();
        let c = v(
            interp(z, &[4.0, 10.6, 13.6, 17.0], &[0.8, 0.35, -0.1, -0.3]),
            interp(z, &[4.0, 10.6, 13.6, 17.0], &[-1.8, -2.6, -2.1, -3.2]),
            z,
        );
        let p = f.surface_point(c, v(a.cos(), a.sin(), rng.uniform(-0.2, 0.3)), 5.0);
        n += 1.0;
        if let Some(p) = p {
            f.add(Sphere(p - (p - c).unit() * 0.1, rng.uniform(0.2, 0.36)), 0.1);
        }
    }
}

fn arm(cfg: &Cfg, f: &mut Field, s: f64, sh: V3, el: V3, hd: V3) -> V3 {
    let (d, u) = ((hd - el).unit(), (el - sh).unit());
    let wr = hd - d * 0.9;
    let bend = u.cross(d).cross(u).unit();
    f.add(Ellipsoid(sh, v(1.35, 1.3, 1.45), M3::ID), 0.55);
    f.add(limb(&[sh + v(-s * 0.3, 0.2, 0.7), HEAD.p(s * 0.7, 0.7, -0.9)], &[0.75, 0.8], 6), 0.6); // neck muscle
    f.add(limb(&[sh, sh * 0.5 + el * 0.5, el], &[1.15, 0.98, 0.78], 6), 0.3);
    f.add(Ellipsoid(sh * 0.5 + el * 0.5 + bend * 0.35, v(0.8, 0.8, 1.35), axes(u, SKEW)), 0.2); // biceps
    f.add(Ellipsoid(sh * 0.45 + el * 0.55 - bend * 0.35, v(0.72, 0.72, 1.3), axes(u, SKEW)), 0.2);
    f.add(limb(&[el, el * 0.68 + wr * 0.32, wr], &[0.8, 0.98, 0.62], 6), 0.2);
    let o = (u - d).unit(); // spur of the elbow
    f.add(limb(&[el - o * 0.2, el + o * 1.1, el + o * 1.9 - d * 0.5], &[0.72, 0.5, cfg.pick(0.31, 0.56)], 6), 0.25);
    for t in [0.35, 0.6, 0.82] {
        // tendons and warts of the forearm
        let p = el + (wr - el) * t;
        let q = f.surface_point(p, -bend + v(0.0, -0.4 + t, 0.0), 3.0);
        if let Some(q) = q {
            f.add(Sphere(q, 0.3), 0.12);
        }
    }
    wr
}

/// Right hand flung open, four fingers and a thumb hooked into claws.
fn claws(cfg: &Cfg, f: &mut Field, wr: V3, up: V3, palm: V3) {
    let up = up.unit();
    let pn = (palm - up * palm.dot(up)).unit();
    let x = up.cross(pn);
    let h = Local::new(wr, M3([x, -pn, up]), 1.12);
    f.add(h.ell([0.0, 0.0, 1.0], [1.12, 0.6, 1.15]), 0.2);
    f.add(h.ell([0.6, -0.4, 0.7], [0.5, 0.42, 0.7]), 0.15);
    let r = cfg.pick(0.37, 0.56);
    for i in 0..4 {
        let x0 = -0.93 + 0.62 * i as f64;
        let a = (-27.0 + 18.0 * i as f64).to_radians();
        let l = [1.7, 2.1, 2.15, 1.8][i];
        let vv = v(a.sin(), 0.0, a.cos());
        let p0 = v(x0, 0.0, 1.75);
        let (k1, k2) = (p0 + vv * l * 0.5 + v(0.0, 0.28, 0.0), p0 + vv * l * 0.95 + v(0.0, -0.2, 0.0));
        f.add(limb(&[h.at(p0 - vv * 0.4), h.at(k1), h.at(k2)], &[r * 1.1, r * 1.12, r], 5), 0.05);
        f.add(Sphere(h.at(k1), r * 1.22), 0.08);
        f.add(Sphere(h.at(k2), r * 1.18), 0.05);
        f.add(
            limb(
                &[h.at(k2 + vv * 0.1), h.at(k2 + vv * 0.75 + v(0.0, -0.3, 0.0)), h.at(k2 + vv * 1.05 + v(0.0, -1.2, 0.0))],
                &[r * 0.95, cfg.pick(0.33, 0.56), cfg.pick(0.31, 0.56)],
                6,
            ),
            0.02,
        );
    }
    let t = vec![v(0.6, -0.1, 0.4), v(1.5, -0.35, 0.95), v(1.9, -0.75, 1.65)];
    f.add(limb(&t.iter().copied().map(|q| h.at(q)).collect::<Vec<_>>(), &[0.46, r * 1.2, r * 1.05], 5), 0.1);
    f.add(limb(&[h.at(t[2]), h.p(2.0, -1.2, 2.1), h.p(1.75, -1.8, 2.3)], &[r, cfg.pick(0.36, 0.56), cfg.pick(0.31, 0.56)], 5), 0.04);
}

fn head(cfg: &Cfg, f: &mut Field) {
    let l = *HEAD;
    f.add(l.ell([0.0, 0.25, 0.35], [1.75, 1.75, 1.5]), 0.4);
    f.add(l.ell([0.0, -0.75, 0.0], [1.55, 1.15, 1.0]), 0.35);
    let mut ops = Vec::new();
    // lower jaw dropped wide
    ops.push(add(
        limb(
            &[l.p(-1.45, 0.0, -0.5), l.p(-1.25, -1.0, -1.7), l.p(0.0, -1.75, -2.15), l.p(1.25, -1.0, -1.7), l.p(1.45, 0.0, -0.5)],
            &[0.62, 0.55, 0.62, 0.55, 0.62],
            6,
        ),
        0.3,
    ));
    ops.push(add(l.ell([0.0, -0.65, -1.7], [1.3, 1.25, 0.75]), 0.35));
    ops.push(add(l.ell([0.0, -1.6, -2.2], [0.6, 0.45, 0.45]), 0.25)); // chin
    ops.push(sub(l.ell_r([0.0, -1.45, -0.98], [1.14, cfg.pick(1.35, 0.95), 0.8], rot(16.0, 0.0, 0.0)), 0.12));
    for s in [-1.0, 1.0] {
        ops.push(add(l.ell_r([s * 1.32, -0.35, -0.95], [0.42, 0.85, 0.95], rot(20.0, 0.0, 0.0)), 0.3));
        // cheek stretched by the roar
    }
    // tongue
    ops.push(add(
        limb(
            &[l.p(0.0, -0.3, -1.45), l.p(0.05, -1.2, -1.35), l.p(0.15, -2.1, -1.5), l.p(0.3, -2.65, -2.15), l.p(0.3, -2.6, -2.75)],
            &[cfg.pick(0.5, 0.65), cfg.pick(0.46, 0.65), cfg.pick(0.42, 0.62), cfg.pick(0.36, 0.58), cfg.pick(0.31, 0.56)],
            6,
        ),
        cfg.pick(0.06, 0.2),
    ));
    // snout: nose, flared nostrils, wrinkled bridge, upper lip
    ops.push(add(l.ell([0.0, -1.85, 0.12], [0.52, 0.46, 0.4]), 0.15));
    for s in [-1.0, 1.0] {
        ops.push(add(l.ell([s * 0.46, -1.75, 0.0], [0.36, 0.34, 0.3]), 0.1));
        ops.push(add(
            limb(
                &[l.p(0.0, -1.85, -0.28), l.p(s * 0.75, -1.7, -0.22), l.p(s * 1.35, -1.05, -0.45), l.p(s * 1.5, -0.4, -0.75)],
                &[0.26, 0.28, 0.27, 0.25],
                6,
            ),
            0.12,
        ));
        ops.push(add(l.ell([s * 1.3, -0.8, 0.15], [0.52, 0.5, 0.42]), 0.2)); // cheekbone
        ops.push(add(limb(&[l.p(s * 0.1, -1.6, 0.62), l.p(s * 0.75, -1.6, 0.85), l.p(s * 1.5, -0.95, 1.2)], &[0.32, 0.42, 0.3], 6), 0.14)); // brow
        if !cfg.fdm {
            ops.push(sub(l.sphere([s * 0.4, -2.08, -0.05], 0.15), 0.05));
            ops.push(sub(
                limb(&[l.p(s * 0.62, -1.85, 0.25), l.p(s * 1.15, -1.45, -0.05), l.p(s * 1.5, -0.9, -0.3)], &[0.07, 0.12, 0.07], 5),
                0.08,
            ));
            for z in [0.42, 0.62] {
                ops.push(sub(limb(&[l.p(0.0, -2.1, z), l.p(s * 0.4, -2.0, z + 0.12)], &[0.09, 0.06], 4), 0.06));
            }
        }
        let st = [l.p(s * 0.75, -0.9, 1.1), l.p(s * 1.05, -1.2, 2.0), l.p(s * 1.25, -1.6, 2.75)];
        ops.push(add(limb(&st, &[0.7, 0.52, 0.46], 7), 0.2));
        for t in cfg.choose(&[0.3, 0.52, 0.74][..], &[]).iter().copied() {
            let q = st[0] * (1.0 - t) + st[2] * t + (st[1] - (st[0] + st[2]) / 2.0) * 4.0 * t * (1.0 - t) * 0.5;
            ops.push(add(Ring(q, (st[2] - st[0]).unit(), (0.56 - 0.14 * t) * l.s, 0.1), 0.16));
        }
        let e = l.p(s * 1.3, -1.75, 3.1);
        let ee = Local::new(e, l.r * rot(8.0, 0.0, s * 12.0), l.s);
        ops.push(add(ee.sphere([0.0, 0.0, 0.0], 0.72), 0.12));
        ops.push(add(
            limb(
                &[
                    ee.p(-0.6, -0.2, 0.36 + s * 0.2),
                    ee.p(-0.36, -0.6, 0.47 + s * 0.12),
                    ee.p(0.36, -0.6, 0.47 - s * 0.12),
                    ee.p(0.6, -0.2, 0.36 - s * 0.2),
                ],
                &[0.24, 0.29, 0.29, 0.24],
                6,
            ),
            cfg.pick(0.12, 0.25),
        )); // angry lid
        ops.push(sub(ee.ell([0.0, -0.8, -0.08], [cfg.pick(0.19, 0.26), 0.36, cfg.pick(0.36, 0.38)]), 0.04));
        // swept horn, ringed
        let hp = [v(s * 1.2, 0.2, 1.2), v(s * 2.1, 0.5, 1.9), v(s * 2.6, 0.9, 2.9), v(s * 2.35, 1.0, 3.9)]
            .into_iter()
            .map(|q| l.at(q))
            .collect::<Vec<_>>();
        ops.push(add(limb(&hp, &[0.68, 0.55, 0.42, cfg.pick(0.31, 0.56)], 8), 0.15));
        for t in cfg.choose(&[0.12, 0.24, 0.36, 0.48][..], &[]).iter().copied() {
            let i = t * 3.0;
            let j = i as usize;
            let q = hp[j] + (hp[j + 1] - hp[j]) * (i - j as f64);
            ops.push(add(Ring(q, (hp[j + 1] - hp[j]).unit(), 0.6 - 0.16 * i, 0.15), 0.08));
        }
        // ear fin of three rays
        for a in cfg.choose(&[-20.0, 8.0, 36.0][..], &[-14.0, 34.0]).iter().copied() {
            let b = f64::to_radians(a);
            ops.push(add(
                limb(
                    &[
                        l.p(s * 1.45, 0.2, -0.1),
                        l.p(s * (1.5 + 0.9 * b.cos()), 0.5, -0.1 + 0.9 * b.sin()),
                        l.p(s * (1.5 + 1.5 * b.cos()), 0.75, -0.1 + 1.6 * b.sin()),
                    ],
                    &[cfg.pick(0.42, 0.6), cfg.pick(0.34, 0.6), cfg.pick(0.31, 0.6)],
                    5,
                ),
                0.2,
            ));
        }
    }
    // teeth: two big tusks from below, fangs above, small ones between
    let tr = cfg.pick(0.24, 0.48);
    let big = cfg.pick(1.0, 1.9);
    for (x, y, ln, r) in [(0.32, -1.78, 0.42, 0.26), (0.8, -1.6, 0.75, 0.29), (1.12, -1.15, 0.45, 0.26)] {
        for s in [-1.0, 1.0] {
            if cfg.fdm && ln < 0.7 {
                continue;
            }
            ops.push(add(
                limb(&[l.p(s * x, y + 0.1, -0.36), l.p(s * x * 0.98, y + 0.02, -0.5 - ln)], &[r * big, tr], 3),
                cfg.pick(0.04, 0.15),
            ));
        }
    }
    for (x, y, ln, r) in [(0.45, -1.72, 0.38, 0.26), (0.95, -1.5, 1.15, 0.34)] {
        for s in [-1.0, 1.0] {
            if cfg.fdm && ln < 0.7 {
                continue;
            }
            ops.push(add(
                limb(
                    &[l.p(s * x, y, -1.8), l.p(s * x * 1.2, y - 0.15, -1.75 + ln * 0.6), l.p(s * x * 1.15, y - 0.02, -1.75 + ln)],
                    &[r * big, r * 0.95 * big, tr],
                    4,
                ),
                cfg.pick(0.05, 0.15),
            ));
        }
    }
    f.apply_ops(&ops);
    // beard of feelers
    for (i, x) in cfg.choose(&[-1.25, -0.75, -0.25, 0.3, 0.8, 1.25][..], &[-1.0, 0.0, 1.0]).iter().copied().enumerate() {
        let y = -1.55 + 0.45 * x * x;
        let n = if !cfg.fdm { [1.4, 2.0, 2.4, 2.2, 1.9, 1.4][i] } else { 1.5 };
        let c = 0.35 * f64::powf(-1.0, i as f64);
        f.add(
            limb(
                &[
                    l.p(x, y + 0.2, -2.25),
                    l.p(x + c * 0.5, y - 0.25, -2.4 - n * 0.4),
                    l.p(x - c * 0.3, y + 0.05, -2.4 - n * 0.75),
                    l.p(x + c, y - 0.2, -2.4 - n),
                ],
                &[cfg.pick(0.36, 0.6), cfg.pick(0.32, 0.58), cfg.pick(0.31, 0.56), cfg.pick(0.31, 0.56)],
                6,
            ),
            0.08,
        );
    }
}

/// Kelp for hair: straps from the crown back over the nape and shoulders.
fn mane(cfg: &Cfg, f: &mut Field) {
    let l = *HEAD;
    let h = cfg.pick(0.37, 0.58);
    for (i, (x, dx, dn, back, w)) in [
        (-1.25, -1.5, 5.2, 1.5, 0.6),
        (-0.65, -0.6, 6.0, 2.0, 0.7),
        (0.0, 0.1, 5.4, 2.3, 0.75),
        (0.65, 0.8, 6.2, 2.0, 0.7),
        (1.25, 1.5, 5.0, 1.5, 0.6),
    ]
    .into_iter()
    .enumerate()
    {
        let p = vec![
            l.p(x * 0.6, -0.4, 1.75),
            l.p(x, 0.9, 1.75),
            l.p(x + dx * 0.3, 1.9, 0.5),
            l.p(x + dx * 0.7, 1.7 + 0.3 * back, -1.4),
            l.p(x + dx, 1.4 + 0.5 * back, -1.0 - dn * 0.4),
        ];
        f.add(kelp(&p, l.r.0[0], w, 0.2, h, i as f64 * 1.3), 0.1);
        f.add(limb(&p, &vec![cfg.pick(0.36, 0.56); 5], 5), 0.1);
    }
}

/// The disguise: a hollow woman's face with closed eyes, hanging by its wet hair.
fn face(cfg: &Cfg, f: &mut Field) {
    let m = *FACE;
    f.add(m.ell([0.0, 0.35, 0.0], [1.5, 1.0, 1.95]), 0.0);
    f.add(m.ell([0.0, -0.1, -0.95], [0.95, 0.75, 0.95]), 0.35);
    f.sub(m.ell([0.0, 1.35, -0.1], [1.1, 1.2, 1.5]), 0.1); // hollow behind
    let mut ops = vec![add(limb(&[m.p(0.0, -0.55, 0.45), m.p(0.0, -0.85, -0.12), m.p(0.0, -0.95, -0.35)], &[0.16, 0.2, 0.25], 5), 0.12)];
    for s in [-1.0, 1.0] {
        ops.push(sub(m.ell([s * 0.62, -0.72, 0.28], [0.46, 0.2, 0.28]), 0.15));
        ops.push(add(m.ell([s * 0.62, -0.42, 0.24], [0.4, 0.28, 0.24]), 0.05));
        ops.push(add(
            limb(&[m.p(s * 0.24, -0.68, 0.72), m.p(s * 0.65, -0.62, 0.86), m.p(s * 1.05, -0.4, 0.7)], &[0.12, 0.13, 0.1], 5),
            0.08,
        ));
        if !cfg.fdm {
            ops.push(sub(
                limb(&[m.p(s * 0.26, -0.66, 0.16), m.p(s * 0.62, -0.74, 0.04), m.p(s * 1.0, -0.56, 0.16)], &[0.05, 0.07, 0.05], 5),
                0.03,
            ));
        }
    }
    ops.push(add(m.ell([0.0, -0.78, -0.92], [0.42, 0.24, 0.26]), 0.08));
    f.apply_ops(&ops);
    if !cfg.fdm {
        f.sub(limb(&[m.p(-0.4, -0.86, -0.88), m.p(0.0, -1.04, -0.93), m.p(0.4, -0.86, -0.88)], &[0.05, 0.08, 0.05], 4), 0.03);
    }
    // hair: gathered in the fist, parted over the brow, hanging in wet locks
    let top = HAND_L;
    let r = cfg.pick(0.36, 0.56);
    for (i, (x, y, z1, w)) in [
        (-1.0, -0.35, -3.4, 0.5),
        (1.0, -0.35, -3.9, 0.5),
        (-1.35, 0.25, -4.6, 0.5),
        (1.35, 0.25, -5.0, 0.5),
        (-0.75, 0.9, -4.0, 0.5),
        (0.75, 0.9, -4.4, 0.5),
        (0.0, 1.1, -5.2, 0.5),
    ]
    .into_iter()
    .enumerate()
    {
        let s = sign(x);
        let p = vec![
            top + v(0.12 * s, 0.0, 0.7),
            top + v(0.2 * s, 0.1, -0.8),
            m.p(x * 0.75, y, 1.65),
            m.p(x * 1.35 + 0.05 * s, y + 0.25, 0.3),
            m.p(x * 1.2, y + 0.3, -1.6),
            m.p(x * 1.3, y + 0.2 + 0.2 * (i as f64).sin(), z1 * 0.75),
            m.p(x * 1.05, y + 0.1, z1),
        ];
        if cfg.fdm && [4, 5].contains(&i) {
            continue;
        }
        f.add(limb(&p, &[r, r, w, w, w * 0.95, r * 1.05, cfg.pick(0.31, 0.56)], 6), 0.08);
    }
    for i in 0..5 {
        // the bunch above the fist
        let a = i as f64 * 1.257;
        f.add(
            limb(
                &[
                    top,
                    top + v(0.25 * a.cos(), 0.25 * a.sin(), 0.9),
                    top + v(1.1 * a.cos(), 0.9 * a.sin(), 1.15 + 0.2 * (3.0 * a).sin()),
                    top + v(1.6 * a.cos(), 1.3 * a.sin(), 0.5),
                ],
                &[0.4, r, r, cfg.pick(0.31, 0.56)],
                5,
            ),
            0.06,
        );
    }
}

/// Swell running in from the front left, its crests breaking round the rock.
fn sea(cfg: &Cfg, f: &mut Field, rm: f64, seed: u64) {
    let (n1, n2) = (Arc::new(Noise3::new(3.2, seed)), Arc::new(Noise3::new(0.9, seed + 1)));
    let func_ = |p: V3| {
        let r = (p[0] * p[0] + p[1] * p[1]).sqrt();
        let a = (p[1] - 0.5).atan2(p[0]);
        let q = ((rm - 0.25 - r) / 0.9).clamp(0.0, 1.0);
        let n = n1.at(v(p[0], p[1], 0.0 * p[2]));
        let w = modulo((r + 0.9 * n + 0.5 * (3.0 * a).sin()) / 2.1, 1.0);
        let crest = w.powf(2.2) * ((1.0 - w) / 0.16).clamp(0.0, 1.0);
        let h = 0.3 + 0.75 * crest + 0.12 * n + cfg.pick(0.05, 0.0) * (14.0 * w + 4.0 * n2.at(v(p[0], p[1], 0.0 * p[2]))).sin() * (1.0 - w);
        (p[2] - 0.05 - h * q) * 0.65
    };
    f.add(Func(func_, v(-rm, -rm, -0.7), v(rm, rm, 1.6)), 0.0);
}

/// Breakers curling over where the swell meets the rock.
fn foam(cfg: &Cfg, f: &mut Field) {
    let half = cfg.pick(0.4, 0.6);
    for (a0, r0, h, w) in
        [(192.0, 10.2, 3.6, 22.0), (150.0, 10.1, 2.7, 20.0), (17.0, 10.3, 3.0, 22.0), (62.0, 10.3, 2.5, 18.0), (112.0, 10.4, 2.9, 22.0)]
    {
        let func = |u: f64, vv: f64| {
            let b = (vv - 0.5) * 2.0;
            let a = f64::to_radians(a0 + w * b * (1.0 - 0.25 * u));
            let k = (1.0 - 0.75 * b.abs().powf(2.2)) * (1.0 + 0.13 * f64::sin(8.0 * b + a0) * u);
            let t = u * 3.5; // climbs, then rolls over toward the rock
            let c = h * 0.36 * k;
            let z = if t < 1.6 { -0.4 + (h * 0.62 * k + 0.4) * t / 1.6 } else { h * 0.62 * k + c * (t - 1.6).clamp(0.0, 3.0).sin() };
            let y = if t < 1.6 { 0.35 * (1.6 - t) } else { -c * (1.0 - (t - 1.6).clamp(0.0, 3.0).cos()) };
            let r = r0 + y + 0.1 * f64::sin(13.0 * b);
            v(r * a.cos(), r * a.sin(), z)
        };
        f.add(Cloth::new(&func, half, 11.0), 0.35);
        for j in 0..6 {
            // spume at its foot
            let t = (a0 + w * (j as f64 - 2.5) / 2.6).to_radians();
            f.add(
                Sphere(
                    v(t.cos(), t.sin(), 0.0) * (r0 + 0.25 * f64::powf(-1.0, j as f64)) + v(0.0, 0.0, 0.6),
                    0.55 + 0.1 * (3.0 * j as f64 + a0).sin(),
                ),
                0.15,
            );
        }
    }
}

fn at(f: &Field, x: f64, y: f64) -> V3 {
    let p = f.surface_point(v(x, y, -0.5), v(0.0, 0.0, 1.0), 9.0);
    p.map_or(v(x, y, 0.3), |p| p)
}

/// The rower's conical straw hat, washed up on the rock.
fn hat(cfg: &Cfg, f: &mut Field) {
    let h = Local::new(v(-6.6, -5.6, 2.15), rot(24.0, -16.0, 0.0), 1.0);
    let rm: f64 = 2.7;
    let func_ = |p: V3| {
        let q = v(p[0] - h.c[0], p[1] - h.c[1], p[2] - h.c[2]);
        let x = (0..3).map(|j| h.r.0[0][j] * q[j]).sum::<f64>();
        let y = (0..3).map(|j| h.r.0[1][j] * q[j]).sum::<f64>();
        let z = (0..3).map(|j| h.r.0[2][j] * q[j]).sum::<f64>();
        let (r, a) = ((x * x + y * y).sqrt(), y.atan2(x));
        let top = 1.5 - 1.5 * (r / rm).powf(0.92)
            + cfg.pick(0.07, 0.0) * (r * 11.0).sin()
            + cfg.pick(0.05, 0.0) * (24.0 * a).sin() * r.clamp(0.0, 1.0);
        smax((z - top).max(-z - cfg.pick(0.7, 1.15)) * 0.8, r - rm - 0.08 * (17.0 * a).sin(), 0.12)
    };
    f.add(Func(func_, h.c - V3::splat(3.3), h.c + V3::splat(3.3)), 0.08);
    f.add(h.sphere([0.0, 0.0, 1.45], 0.42), 0.1);
}

/// An oar snapped in two: the blade end jammed upright in the rock, the loom afloat.
fn oar(cfg: &Cfg, f: &mut Field) {
    let r = cfg.r_haft(0.46);
    let (a, b) = (v(8.6, -4.0, 0.0), v(9.4, -1.2, 9.6));
    let d = (b - a).unit();
    let e = a + d * 5.2;
    f.add(Cone(a, e, r, r), 0.08);
    let k = Local::new(e + d * 2.0, M3([d.cross(v(0.45, 1.0, 0.0)).unit(), d.cross(d.cross(v(0.45, 1.0, 0.0)).unit()), d]), 1.0);
    let blade = |p: V3| {
        let q = v(p[0] - k.c[0], p[1] - k.c[1], p[2] - k.c[2]);
        let x = (0..3).map(|j| k.r.0[0][j] * q[j]).sum::<f64>();
        let y = (0..3).map(|j| k.r.0[1][j] * q[j]).sum::<f64>();
        let z = (0..3).map(|j| k.r.0[2][j] * q[j]).sum::<f64>();
        let hw = 1.0 * ((z + 2.9) / 1.6).clamp(0.3, 1.0).powf(0.7);
        let end = z - (2.1 - 0.5 * (2.6 * x + 0.7).sin().abs() - 0.35 * x);
        let half = cfg.pick(0.38, 0.6) + 0.12 * (-(x / 0.25).powi(2)).exp() - cfg.pick(0.05, 0.0) * (7.0 * x + 0.5 * z.sin()).sin().abs();
        smax(smax(x.abs() - hw, end.max(-z - 2.2), 0.1), y.abs() - half, 0.12) * 0.8
    };
    f.add(Func(blade, k.c - V3::splat(2.9), k.c + V3::splat(2.9)), 0.1);
    // the other half with its splintered end
    let (a, b) = (v(-1.6, -10.6, 0.75), v(5.6, -8.7, 1.15));
    let d = (b - a).unit();
    f.add(Cone(a, b, r, r), 0.05);
    f.add(Cone(b - d * 0.3, b + d * 0.35, r * 1.3, r * 1.3), 0.1); // grip
    for (q, l) in [(v(0.0, 0.2, 0.15), 1.0), (v(0.0, -0.2, 0.05), 0.7), (v(0.0, 0.0, -0.15), 1.3)] {
        f.add(limb(&[a + d * 0.3 + q, a + q * 1.3 - d * l], &[0.33, cfg.pick(0.31, 0.56)], 3), 0.04);
    }
}

/// Her front door: a thick limy disc with a spiral, propped against the rock.
fn operculum(f: &mut Field) {
    let c = v(3.3, -8.4, 2.35);
    let n = v(0.18, -0.85, 0.62).unit();
    let u = v(0.0, 0.0, 1.0).cross(n).unit();
    let vv = n.cross(u);
    f.add(Ellipsoid(c, v(2.0, 1.9, 0.62), M3([u, vv, n])), 0.05);
    let mut p = Vec::new();
    for t in linspace(0.3, 4.6 * PI, 60) {
        let r = 0.12 * t;
        p.push(c + (u * t.cos() + vv * t.sin()) * r + n * (0.62 * (1.0 - (r / 1.95).powi(2)).max(0.02).sqrt() + 0.02));
    }
    f.add(limb(&p, &[0.2, 0.24, 0.26], 2), 0.08);
}

/// Life on the rock: barnacles, limpets, a starfish and straps of kelp.
fn shore(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    for (x, y) in [
        (-6.9, 0.2),
        (-7.6, -0.9),
        (-6.3, -1.3),
        (-7.4, 1.4),
        (6.2, 5.6),
        (7.2, 5.2),
        (6.8, 6.6),
        (6.7, -6.0),
        (7.4, -5.4),
        (-1.6, -7.6),
        (-2.6, -7.8),
        (-0.6, -7.9),
    ] {
        let p = at(f, x, y);
        let s = rng.uniform(0.62, 0.85);
        f.add(Cone(p - v(0.0, 0.0, 0.3), p + v(0.0, 0.0, 0.55 * s), 0.95 * s, 0.62 * s), 0.06);
        for j in 0..cfg.pick(6.0, 0.0) as usize {
            let a = j as f64 * PI / 3.0 + x;
            let o = v(a.cos(), a.sin(), 0.0);
            f.add(limb(&[p + o * 0.95 * s, p + o * 0.52 * s + v(0.0, 0.0, 0.72 * s)], &[0.28, 0.26], 3), 0.1);
        }
        if !cfg.fdm {
            f.sub(Cone(p + v(0.0, 0.0, 0.62 * s), p + v(0.0, 0.0, 1.6 * s), 0.2 * s, 0.45 * s), 0.05);
        }
    }
    for (x, y, s) in [(7.6, 0.8, 1.0), (-4.6, 7.8, 1.1), (1.8, 9.0, 0.95)] {
        let p = at(f, x, y);
        f.add(Cone(p - v(0.0, 0.0, 0.35), p + v(0.15, 0.0, 0.7 * s), 1.15 * s, 0.24), 0.06);
        for j in 0..cfg.pick(8.0, 0.0) as usize {
            let a = j as f64 * PI / 4.0;
            let o = v(a.cos(), a.sin(), 0.0);
            f.add(limb(&[p + o * 1.05 * s - v(0.0, 0.0, 0.1), p + o * 0.3 + v(0.12, 0.0, 0.72 * s)], &[0.3, 0.24], 3), 0.12);
        }
    }
    let c = at(f, 6.4, -2.6) + v(0.0, 0.0, 0.1); // starfish
    for j in 0..5 {
        let a = j as f64 * 2.0 * PI / 5.0 + 0.3;
        let o = v(a.cos(), a.sin(), 0.0);
        let q = at(f, [(c + o * 1.75)[0], (c + o * 1.75)[1]][0], [(c + o * 1.75)[0], (c + o * 1.75)[1]][1]);
        f.add(
            limb(&[c + v(0.0, 0.0, 0.12), (c + q) / 2.0 + v(0.0, 0.0, 0.2), q + v(0.0, 0.0, 0.05)], &[0.6, 0.48, cfg.pick(0.32, 0.56)], 5),
            0.12,
        );
    }
    let h = cfg.pick(0.37, 0.58);
    for (i, (pp, w)) in [
        ([[-8.8, 3.2], [-7.4, 4.6], [-5.6, 5.4], [-4.6, 7.0]], 0.75),
        ([[4.4, 8.6], [5.4, 7.6], [7.6, 7.2], [8.9, 5.4]], 0.8),
        ([[-3.4, -5.6], [-3.9, -7.0], [-3.3, -8.6], [-4.4, -10.0]], 0.7),
        ([[-1.5, 9.8], [-0.6, 8.4], [0.4, 7.4], [0.2, 6.2]], 0.75),
    ]
    .into_iter()
    .enumerate()
    {
        let qq =
            pp.iter().copied().enumerate().map(|(j, [x, y])| at(f, x, y) + v(0.0, 0.0, 0.12 + 0.3 * (j % 2) as f64)).collect::<Vec<_>>();
        let t = qq[qq.len() - 1] - qq[0];
        f.add(kelp(&qq, v(0.0, 0.0, 1.0).cross(t), w, 0.24, h, i as f64), 0.08);
        f.add(limb(&qq, &vec![cfg.pick(0.38, 0.56); 4], 5), 0.1);
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 7711;
    let (r, _, r_top) = base_dims(DIAM);
    let mut rng = Rng::new(seed);
    let mut f = Field::new(v(-r, -r, -0.7), v(r, r, 25.5), cfg.vox(0.085));
    // ---- sea, rock and wreck
    let mut g = Field::new(v(-r, -r, -0.7), v(r, r, 11.5), f.h);
    sea(cfg, &mut g, r_top, seed);
    g.add(rock(v(0.2, 0.6, 0.4), v(8.4, 7.6, 1.5), seed + 1, 18), 0.08);
    g.add(rock(v(0.4, -2.0, 0.6), v(6.2, 5.2, 2.2), seed + 2, 16), 0.08);
    g.add(rock(v(-1.6, 4.4, 0.6), v(6.6, 4.8, 3.6), seed + 3, 16), 0.08);
    g.add(rock(v(-7.2, 1.0, 0.3), v(2.6, 3.2, 2.2), seed + 4, 12), 0.08);
    g.add(rock(v(7.2, -4.2, 0.2), v(2.4, 2.4, 1.5), seed + 5, 12), 0.08);
    g.add(rock(v(6.8, 5.6, 0.3), v(2.8, 2.6, 2.1), seed + 6, 12), 0.08);
    foam(cfg, &mut g);
    shore(cfg, &mut g, &mut rng);
    operculum(&mut g);
    hat(cfg, &mut g);
    oar(cfg, &mut g);
    // ---- shell and demon
    shell(cfg, &mut f);
    spines(cfg, &mut f);
    mouth(cfg, &mut f);
    let mut b = Field::new(v(-r, -r, -0.7), v(r, r, 25.5), f.h);
    body(cfg, &mut b);
    let t = *TORSO;
    let wr = arm(cfg, &mut b, -1.0, t.p(-2.6, 0.25, 1.15), ELB_R, HAND_R);
    arm(cfg, &mut b, 1.0, t.p(2.6, 0.25, 1.15), ELB_L, HAND_L);
    tubercles(cfg, &mut b, &mut rng);
    head(cfg, &mut b);
    mane(cfg, &mut b);
    claws(cfg, &mut b, wr, (HAND_R - ELB_R).unit() + v(-0.05, -0.1, 0.5), v(0.45, -1.0, -0.1));
    face(cfg, &mut b);
    fist(cfg, &mut b, HAND_L, v(0.05, 0.05, 1.0), HAND_L.zip(v(-0.4, 0.0, 0.0), |a, b| a * b) + v(0.0, 2.6, 0.0), cfg.pick(0.5, 0.55), 1.0);
    f.zip(&b, |_, d, e| -smax(-d, -e, 0.1));
    merge(&mut f, &g, 0.08);
    let head_top = HEAD.p(0.0, 0.3, 1.85)[2];
    Ok(Built { pieces: vec![("", finish(cfg, &mut f, DIAM, 0.0)?)], info: vec![("head_top", head_top)] })
}

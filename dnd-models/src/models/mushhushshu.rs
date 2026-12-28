//! Mušḫuššu, Large, 50 mm base: the scaly dragon of Mesopotamian myth, beast of Marduk, which strides
//! along the walls of the Ishtar Gate of Babylon: a slim scaly body, the forelegs of a lion, hind legs like
//! the talons of an eagle, a long neck and tail, a horned viper's head with a snake's tongue and a curled
//! crest. It paces down the processional way as on the gate, neck upright, tail carried high, the left
//! foreleg leading, past a broken stretch of the glazed wall it belongs to.
use crate::Manifold;
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, Pair, UP, V3, frame, linspace, modulo, rot, smoothstep, v};
use crate::kits::common::{arange, grounded};
use crate::kits::fur::paw_ops;
use crate::kits::monster::mushhushshu::{Swept, scale_height};
use crate::kits::{loft, monster};
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Op, Prim, Sphere, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const BODY: [[f64; 6]; 20] = [
    [0.0, -13.6, 29.6, 1.15, 1.15, 1.15],
    [0.0, -12.6, 27.6, 1.2, 1.2, 1.25],
    [0.0, -11.7, 24.6, 1.35, 1.35, 1.45],
    [0.0, -10.6, 21.4, 1.7, 1.7, 1.95],
    [0.0, -8.4, 18.2, 2.3, 2.2, 2.9],
    [0.0, -5.0, 16.4, 2.75, 2.2, 3.7],
    [0.0, -1.0, 15.9, 2.75, 2.1, 3.5],
    [0.0, 3.2, 15.9, 2.45, 2.0, 2.6],
    [0.0, 7.2, 16.0, 2.45, 2.1, 2.3],
    [0.0, 10.4, 15.8, 1.95, 1.8, 1.9],
    [0.1, 13.4, 15.9, 1.4, 1.35, 1.35],
    [0.4, 16.4, 17.9, 1.15, 1.15, 1.15],
    [0.8, 18.1, 21.4, 1.0, 1.0, 1.0],
    [1.1, 18.2, 25.2, 0.88, 0.88, 0.88],
    [1.2, 16.6, 28.4, 0.78, 0.78, 0.78],
    [1.1, 13.9, 29.4, 0.68, 0.68, 0.68],
    [1.0, 11.6, 27.9, 0.6, 0.6, 0.6],
    [0.9, 11.5, 26.0, 0.54, 0.54, 0.54],
    [0.85, 13.0, 25.2, 0.46, 0.46, 0.46],
    [0.8, 14.1, 26.1, 0.38, 0.38, 0.38],
];
const HEAD_C: V3 = v(0.0, -14.2, 30.6);
const HEAD_TILT: f64 = 9.0;
const HEAD_S: f64 = 1.12;
const FORE: Pair<[V3; 4]> = Pair([
    [v(-2.1, -5.6, 16.0), v(-3.1, -2.9, 10.6), v(-3.2, -3.5, 4.8), v(-3.2, -4.4, 1.3)],
    [v(2.1, -7.0, 16.0), v(3.1, -5.9, 10.8), v(3.2, -10.2, 5.0), v(3.2, -11.3, 1.3)],
]);
const HIND: Pair<[V3; 4]> = Pair([
    [v(-1.8, 7.6, 15.6), v(-3.2, 3.4, 10.7), v(-3.1, 7.6, 6.2), v(-3.1, 5.4, 1.0)],
    [v(1.8, 8.6, 15.6), v(3.2, 6.8, 10.6), v(3.1, 12.4, 6.8), v(3.1, 11.4, 1.0)],
]);
const WALL_X: f64 = -9.6;
const WALL_T: f64 = 1.7;
const COURSE: f64 = 1.95;
const BRICK: f64 = 4.3;

/// Viper's head with the mouth a little open. Returns (sweep of the upper skull, body ops, detail ops, eye seats, crown).
#[allow(clippy::type_complexity)]
fn head_ops(cfg: &Cfg, cc: V3, rrr: M3, s: f64) -> (Swept, Vec<Op>, Vec<Op>, Vec<(V3, V3)>, V3) {
    let pp = |q: V3| cc + rrr * q * s;
    let ee = |q: V3, rad: V3, rr: Option<M3>| Ellipsoid(pp(q), rad * s, rr.map_or(rrr, |rr| rrr * rr));
    let hinge = v(0.0, 0.5, -0.55);
    let rj = rot(11.0, 0.0, 0.0);
    let jt = |q: V3| hinge + rj * (q - hinge);
    let up = vec![
        [0.0, 1.3, 0.0, 1.15, 0.9, 0.8],
        [0.0, 0.2, 0.15, 1.6, 0.95, 0.75],
        [0.0, -1.5, 0.15, 1.45, 0.9, 0.6],
        [0.0, -3.0, 0.05, 1.15, 0.8, 0.5],
        [0.0, -4.3, -0.05, 1.0, 0.72, 0.45],
        [0.0, -5.0, -0.12, 0.78, 0.52, 0.4],
    ];
    let lo = vec![
        [0.0, 0.9, -0.7, 1.15, 0.4, 0.55],
        [0.0, -1.0, -0.8, 1.25, 0.32, 0.62],
        [0.0, -2.9, -0.85, 1.0, 0.3, 0.58],
        [0.0, -4.5, -0.8, 0.72, 0.28, 0.48],
    ];
    let place = |r: &[f64; 6], p: V3| {
        let c = pp(p);
        [c[0], c[1], c[2], r[3] * s, r[4] * s, r[5] * s]
    };
    let up = up.iter().map(|r| place(r, v(r[0], r[1], r[2]))).collect::<Vec<_>>();
    let lo = lo.iter().map(|r| place(r, jt(v(r[0], r[1], r[2])))).collect::<Vec<_>>();
    let skull = Swept::new(&up, Some(rrr * v(0.0, 0.0, 1.0)));
    let mut body = vec![add(skull.clone(), 0.5), add(Swept::new(&lo, Some(rrr * rj * v(0.0, 0.0, 1.0))), 0.2)];
    let (mut det, mut eyes) = (Vec::new(), Vec::new());
    for sx in [-1.0, 1.0] {
        // venom gland and jaw angle brow nostril
        body.push(add(ee(v(sx * 1.1, 0.35, -0.35), v(0.75, 1.15, 0.8), Some(rot(0.0, 0.0, sx * 12.0))), 0.45));
        body.push(add(ee(v(sx * 0.85, -1.35, 0.8), v(0.42, 1.25, 0.32), Some(rot(-6.0, sx * 14.0, sx * 10.0))), 0.25));
        body.push(add(ee(v(sx * 0.5, -4.5, 0.42), v(0.34, 0.5, 0.3), None), 0.2));
        det.push(sub(Sphere(pp(v(sx * 0.66, -4.92, 0.46)), 0.17 * s), 0.05));
        eyes.push((pp(v(sx * 0.4, -1.55, 0.35)), rrr * v(sx * 1.0, -0.22, 0.16).unit()));
        // straight upright horns, ringed at the foot
        let [a, b, c] = [v(0.62, 0.15, 0.7), v(0.8, 0.45, 3.0), v(0.72, 1.35, 5.5)].map(|V3([x, y, z])| pp(v(sx * x, y, z)));
        let h = monster::loft::curve(&[(a, 0.62), (b, 0.5), (c, 0.24)].map(|(q, r)| [q[0], q[1], q[2], r]), 12);
        let line = h.iter().map(|q| v(q[0], q[1], q[2])).collect::<Vec<_>>();
        det.push(add(loft::cord(&line, &h.iter().map(|q| q[3].max(cfg.pick(0.24, 0.5))).collect::<Vec<_>>()), 0.2));
        for i in 2..6 {
            let (u, vv, w) = frame(line[i + 1] - line[i - 1], UP);
            det.push(add(Ellipsoid(line[i], v(h[i][3] + 0.13, h[i][3] + 0.13, 0.15), M3([u, vv, w])), 0.06));
        }
        // fangs
        for (y, ll) in [(-4.1, 0.75), (-3.3, 0.5), (-2.6, 0.4)] {
            let q = v(sx * (0.86 + 0.12 * (y + 4.1)), y, -0.3);
            det.push(add(Cone(pp(q), pp(q + v(0.0, 0.05, -ll)), cfg.r_feature(0.2), cfg.r_feature(0.1) * 0.6), 0.05));
        }
    }
    // forked tongue, out over the lower lip
    let tg = vec![pp(jt(v(0.0, -2.2, -0.45))), pp(jt(v(0.0, -4.4, -0.35))), pp(jt(v(0.0, -6.0, -0.55)))];
    det.push(add(loft::cord(&tg, &[cfg.r_feature(0.36), cfg.r_feature(0.34), cfg.r_feature(0.3)]), 0.08));
    for sx in [-1.0, 1.0] {
        det.push(add(
            loft::cord(
                &[tg[2], pp(jt(v(sx * 0.4, -6.9, -0.5))), pp(jt(v(sx * 0.95, -7.6, -0.05)))],
                &[cfg.r_feature(0.3), cfg.r_feature(0.27), cfg.r_feature(0.2)],
            ),
            0.06,
        ));
    }
    (skull, body, det, eyes, pp(v(0.0, 0.0, 1.05)))
}

/// Spiral curl centred on c in the plane of a (start direction) and b, r0 across the outside.
fn curl(c: V3, a: V3, b: V3, r0: f64, t: f64, lift: V3) -> impl Prim {
    let n = 26;
    let mut pts = Vec::new();
    for u in linspace(0.0, 1.0, n) {
        let w = 2.0 * PI * 1.45 * u;
        pts.push(c + (a * w.cos() + b * w.sin()) * r0 * (1.0 - 0.86 * u) + lift * u);
    }
    loft::cord(&pts, &linspace(t, t * 0.95, n).collect::<Vec<_>>())
}

/// Curls behind the horns and down the nape.
fn crest_ops(cfg: &Cfg, body: &Swept) -> Vec<Op> {
    let mut ops = Vec::new();
    let t = cfg.pick(0.31, 0.42);
    for [s, r0] in [[0.0, 1.25], [2.1, 1.2], [4.1, 1.1], [6.0, 1.0], [7.8, 0.9]] {
        let j = body.len.partition_point(|&q| q < s);
        let (tt, uu, ss) = (body.t[j], body.u[j], body.s[j]);
        let c = body.c[j] + uu * (body.r[j][1] + r0 * 0.5);
        ops.push(add(Ellipsoid(c - uu * 0.1, v(cfg.pick(0.42, 0.6), r0 * 0.95, r0 * 0.95), M3([ss, uu, tt])), 0.2));
        for sx in [-1.0, 1.0] {
            // the coil shows on both faces of the lock
            ops.push(add(curl(c + ss * sx * cfg.pick(0.3, 0.45), -tt, uu, r0 - t * 0.4, t, ss * sx * 0.12), 0.04));
        }
    }
    ops
}

/// Eagle's foot: three splayed jointed toes and a hind toe, knuckled, with hooked talons.
fn talon_foot(cfg: &Cfg, c: V3, ground: f64, yaw: f64) -> Vec<Op> {
    let mut ops = vec![add(Ellipsoid(c, v(0.95, 1.0, 0.8), M3::ID), 0.3)];
    for (ang, ll) in [(-34.0_f64, 2.6), (0.0, 3.0), (34.0, 2.6), (180.0, 1.7)] {
        let a = (ang + yaw).to_radians();
        let d = v(a.sin(), -a.cos(), 0.0);
        let flat = |q: V3, z: f64| v(q[0], q[1], ground + z);
        let p = [c - v(0.0, 0.0, 0.1), flat(c + d * ll * 0.5, 0.95), flat(c + d * ll, 0.5)];
        ops.push(add(loft::cord(&p, &[0.6, 0.55, 0.5]), 0.2));
        for q in [p[1], p[2]] {
            ops.push(add(Sphere(q, 0.62), 0.12));
        }
        let k = p[2] + v(0.0, 0.0, 0.12);
        ops.push(add(
            loft::cord(
                &[k, k + d * 0.95 + v(0.0, 0.0, 0.22), k + d * 1.7 + v(0.0, 0.0, -0.4)],
                &[0.45, 0.38, cfg.pick(0.2, 0.42)],
            ),
            0.06,
        ));
    }
    ops
}

/// (body ops, detail ops, forelimb sweeps, hind limb sweeps).
fn leg_parts(cfg: &Cfg, hh: f64) -> (Vec<Op>, Vec<Op>, Vec<Swept>, Vec<Swept>) {
    let z_at = |jt: &[V3; 4]| jt.map(|q| q + v(0.0, 0.0, hh));
    let row = |c: V3, r: [f64; 3]| [c[0], c[1], c[2], r[0], r[1], r[2]];
    let (mut ops, mut det, mut fores, mut hinds) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for sx in [1.0, -1.0] {
        let [sh, el, wr, pw] = z_at(&FORE[sx]);
        let lim = Swept::new(
            &[
                row(sh, [1.6, 1.9, 1.9]),
                row(el, [1.25, 1.35, 1.4]),
                row(el * 0.62 + wr * 0.38 + v(0.0, -0.1, 0.0), [1.2, 1.35, 1.3]),
                row(wr, [0.95, 0.95, 0.95]),
                row(pw, [1.0, 1.0, 1.0]),
            ],
            Some(v(0.0, -1.0, 0.0)),
        );
        fores.push(lim.clone());
        // shoulder and upper arm elbow
        ops.push(add(loft::muscle(sh + v(sx * 0.35, 0.3, 1.0), el + v(0.0, -0.3, 0.8), 1.5, 2.0, 0.5), 0.8));
        ops.push(add(lim.clone(), 0.6));
        ops.push(add(Sphere(el + v(0.0, 0.55, 0.1), 0.95), 0.5));
        for (i, (u, ll)) in [(0.0, 1.9), (0.22, 1.7), (0.45, 1.4)].into_iter().enumerate() {
            // feathering behind the elbow
            let q = el * (1.0 - u) + wr * u;
            det.push(add(
                loft::lock(
                    cfg,
                    q + v(sx * 0.1, 0.85 - 0.1 * i as f64, 0.3),
                    v(0.0, 0.8, -0.6),
                    ll,
                    0.5,
                    v(0.0, 0.5, 0.6),
                    v(0.0, 0.1, -1.0),
                    0.4,
                    0.1,
                ),
                0.15,
            ));
        }
        let (pb, pd) = paw_ops(
            cfg,
            v(pw[0], pw[1] - 1.15, hh - 0.05),
            v(sx * 0.06, -1.0, 0.0),
            v(0.0, 0.0, 1.0),
            1.85,
            false,
            sx,
            false,
            1.0,
        );
        ops.extend(pb);
        det.extend(pd);
        let [hp, kn, hk, ft] = z_at(&HIND[sx]);
        let lim = Swept::new(
            &[
                row(hp, [1.7, 2.2, 2.2]),
                row(kn, [1.3, 1.5, 1.5]),
                row(kn * 0.4 + hk * 0.6, [0.95, 1.05, 1.05]),
                row(hk, [0.8, 0.85, 0.85]),
                row(hk * 0.5 + ft * 0.5, [0.68, 0.7, 0.7]),
                row(ft, [0.78, 0.8, 0.8]),
            ],
            Some(v(0.0, -1.0, 0.25)),
        );
        hinds.push(lim.clone());
        // drumstick
        ops.push(add(loft::muscle(hp + v(sx * 0.5, 0.2, 0.8), kn + v(0.0, 0.5, -0.2), 1.6, 2.6, 0.5), 0.9));
        ops.push(add(lim.clone(), 0.5));
        ops.push(add(loft::muscle(kn + v(0.0, 0.5, 0.4), hk + v(0.0, -0.9, 0.7), 0.95, 1.35, 0.55), 0.6));
        ops.extend(talon_foot(cfg, ft, hh, sx * 6.0));
        // feathers fringing the back of the drumstick, over the hock
        for (i, u) in [0.1, 0.32, 0.54, 0.76, 0.95].into_iter().enumerate() {
            let q = kn * (1.0 - u) + hk * u;
            for side in [-1.0, 1.0] {
                det.push(add(
                    loft::lock(
                        cfg,
                        q + v(side * 0.55, 0.35, -0.35 + 0.1 * i as f64),
                        v(side * 0.12, 0.75, -0.75),
                        2.5 - 0.22 * i as f64,
                        0.55,
                        v(0.0, 0.5, 0.5),
                        v(0.0, 0.25, -1.0),
                        0.36,
                        0.1,
                    ),
                    0.1,
                ));
            }
        }
        for k in linspace(0.12, 0.86, cfg.choose(9, 6)) {
            // scutes down the front of the shank
            let q = hk * (1.0 - k) + ft * k;
            det.push(add(Ellipsoid(q + v(0.0, -0.38, 0.0), v(0.62, 0.5, 0.3), rot(-22.0, 0.0, 0.0)), 0.05));
        }
    }
    (ops, det, fores, hinds)
}

/// Lapped scales on the body and thighs, belly scutes, short hair on the lion's forelegs.
/// `parts`: the body, the hind limbs and the forelimbs.
fn skin(cfg: &Cfg, f: &mut Field, parts: &[Swept; 5], hh: f64, seed: u64) {
    let rounds = cfg.choose([18.0, 14.0, 14.0, 14.0, 14.0], [14.0, 11.0, 11.0, 11.0, 11.0]);
    let (gain, hair, noise) = (cfg.pick(1.0, 1.15), cfg.pick(0.2, 0.17), Noise3::new(1.6, seed));
    f.ripple(0.45, |p: V3| {
        let (mut own, mut best) = (0, (f64::INFINITY, 0, 0.0));
        for (i, q) in parts.iter().enumerate() {
            let mut c = q.coords(p);
            c.0 -= if i == 0 { 0.25 } else { 0.0 };
            if c.0 < best.0 {
                (own, best) = (i, c);
            }
        }
        let (q, (_, j, th), z) = (&parts[own], best, p[2]);
        let mean = (q.r[j][0] + q.r[j][1] + q.r[j][2]) / 3.0;
        let t = q.turns[j] + (p - q.c[j]).dot(q.t[j]) / mean;
        let (mut belly, mut fade) = (0.0, 1.0);
        if own == 0 {
            belly = smoothstep(128.0_f64.to_radians(), 142.0_f64.to_radians(), th.abs()) * smoothstep(42.0, 38.0, q.len[j]);
        } else if own > 2 {
            fade = smoothstep(hh + 10.2, hh + 11.6, z); // the lion's forearm is furred, not scaled
        } else {
            fade = smoothstep(hh + 6.2, hh + 7.2, z); // bare shank below the hock
        }
        let amp = (0.105 * mean).clamp(0.13, 0.26) * gain;
        let mut out = -amp * fade * (scale_height(t, th, rounds[own], belly) - 0.45);
        if own > 2 {
            // short pointed tufts, lying down the leg in staggered rows
            let wob = 0.35 * noise.at(p);
            let row = q.len[j] / 1.5 + wob;
            let k = row.floor();
            let x = row - k;
            let y = modulo(th / (2.0 * PI) * 9.0 + 0.5 * modulo(k, 2.0) + wob, 1.0) - 0.5;
            let tuft = (0.25 + 0.75 * x) * (1.0 - y.abs() / (0.56 - 0.42 * x * x)).clamp(0.0, 1.0).powf(0.6);
            let w = smoothstep(hh + 11.6, hh + 10.2, z) * smoothstep(hh + 1.9, hh + 2.8, z);
            out -= hair * (tuft - 0.4) * w;
        }
        out
    });
}

/// Small scales over the crown and cheeks, fading out toward the bare snout.
fn skull_scales(cfg: &Cfg, f: &mut Field, skull: &Swept, cc: V3, rr: M3) {
    let (amp, round) = (cfg.pick(0.13, 0.15), cfg.pick(17.0, 12.0));
    f.ripple(0.35, |p: V3| {
        let V3([x, y, z]) = rr.inv(p - cc) / HEAD_S; // head frame: -y is forward
        if y <= -4.0 || y >= 2.2 || x.abs() >= 2.4 || z <= -1.6 || z >= 1.6 {
            return 0.0;
        }
        let (_, j, th) = skull.coords(p);
        let w = smoothstep(-3.6, -1.6, y) * smoothstep(2.2, 1.2, y) * smoothstep(-1.5, -0.9, z);
        // the skull is swept from the nape to the snout: negate the length so the scale tips point back
        -amp * w * (scale_height(-skull.turns[j], th, round, 0.0) - 0.45)
    });
}

fn eyes_on(f: &mut Field, eyes: &[(V3, V3)]) {
    for &(o, d) in eyes {
        let Some(p) = f.surface_point(o, d, 3.0) else { continue };
        let (u, vv, w) = frame(d, UP);
        let mm = M3([u, vv, w]);
        f.sub(Ellipsoid(p, v(0.72, 0.5, 0.36), mm), 0.08);
        f.add(Ellipsoid(p - w * 0.16, v(0.56, 0.38, 0.38), mm), 0.03);
        f.sub(Ellipsoid(p + w * 0.24, v(0.1, 0.3, 0.14), mm), 0.03);
    }
}

/// Whether the broken wall still stands at y in the given course (0 at the ground).
fn wall_top(y: f64, course: f64) -> bool {
    let prof = vec![
        [-10.6, 1.0],
        [-8.4, 2.0],
        [-5.6, 4.0],
        [-3.0, 5.0],
        [-0.6, 8.0],
        [1.8, 11.0],
        [9.6, 12.0],
        [12.2, 9.0],
        [14.4, 6.0],
        [17.2, 3.0],
    ];
    let mut n = 0.0;
    for [y0, k] in prof.iter().copied() {
        if y >= y0 {
            n = k;
        }
    }
    course < n && y < 18.6
}

/// Glazed rosette on the +x wall face: petals round a boss, in a ring.
fn rosette(c: V3, r: f64, h: f64) -> Vec<Op> {
    let mut ops = vec![add(Ellipsoid(c, v(h * 1.3, r * 0.3, r * 0.3), M3::ID), 0.03)];
    for i in 0..8 {
        let a = 2.0 * PI * (i as f64 + 0.5) / 8.0;
        let d = v(0.0, a.cos(), a.sin());
        ops.push(add(
            Ellipsoid(c + d * r * 0.63, v(h, r * 0.42, r * 0.245), M3([v(1.0, 0.0, 0.0), d, v(1.0, 0.0, 0.0).cross(d)])),
            0.02,
        ));
    }
    ops
}

fn wall(cfg: &Cfg, hh: f64, seed: u64) -> Result<Manifold> {
    let (lo, hi) = (v(WALL_X - 2.0 * WALL_T - 0.6, -12.0, hh - 0.7), v(WALL_X + 1.0, 19.4, hh + 12.0 * COURSE + 0.8));
    let mut f = Field::new(lo, hi, cfg.vox(0.1));
    let mut rng = Rng::new(seed);
    let g = cfg.pick(0.13, 0.22); // half the joint
    let xc = WALL_X - WALL_T;
    for k in 0..12 {
        let z0 = hh + k as f64 * COURSE;
        let mut y = -12.9 + (if k % 2 == 1 { BRICK / 2.0 } else { 0.0 });
        while y < 19.0 {
            let (ys, ye) = (y.max(-10.8), (y + BRICK).min(18.4));
            y += BRICK;
            let mid = (ys + ye) / 2.0;
            if (ye - ys) < 1.2 || !(wall_top(mid, k as f64)) {
                continue;
            }
            let edge = !(wall_top(mid, k as f64 + 1.0));
            let half = (ye - ys) / 2.0;
            let j = rng.uniform(-0.07, 0.07);
            f.add(
                Cuboid(
                    v(xc + j, mid, z0 + COURSE / 2.0),
                    v(WALL_T, half - g, COURSE / 2.0 - g),
                    0.14,
                    rot(0.0, 0.0, if edge { rng.uniform(-3.0, 3.0) } else { 0.0 }),
                ),
                0.0,
            );
            // mortar bed, a little behind the faces and tying each brick to the one under it and beside it
            f.add(Cuboid(v(xc, mid, z0 + COURSE / 2.0 - 0.25), v(WALL_T - 0.3, half + 0.1, COURSE / 2.0), 0.05, M3::ID), 0.0);
            if edge {
                // chipped upper corners
                for _ in 0..2 {
                    f.sub(
                        Sphere(
                            v(xc + rng.choice(&[-1.0, 1.0]) * WALL_T, mid + rng.uniform(-half, half), z0 + COURSE),
                            rng.uniform(0.45, 0.85),
                        ),
                        0.1,
                    );
                }
            }
        }
    }
    // frieze: rosettes between two raised fillets
    let face = WALL_X;
    for z in [2.0 * COURSE - 0.05, 4.0 * COURSE + 0.05] {
        let y1 = 14.2;
        f.add(
            Cuboid(
                v(face, (-5.2 + y1) / 2.0, hh + z),
                v(cfg.pick(0.3, 0.45), (y1 + 5.2) / 2.0, cfg.pick(0.3, 0.5)),
                0.12,
                M3::ID,
            ),
            0.05,
        );
    }
    for y in arange(-3.4, 14.0, 4.1).collect::<Vec<_>>() {
        f.apply_ops(&rosette(v(face, y, hh + 3.0 * COURSE), 1.65, cfg.pick(0.42, 0.55)));
    }
    // the spade of Marduk, his emblem, on a shaft
    let sp = [6.3, hh + 9.3 * COURSE];
    f.add(Cone(v(face, sp[0], sp[1] - 1.8), v(face, sp[0], sp[1] + 0.4), 0.42, 0.42), 0.05);
    f.add(Cuboid(v(face, sp[0], sp[1] - 0.1), v(0.5, 1.0, 0.3), 0.12, M3::ID), 0.05);
    let blade = move |p: V3| {
        let (u, vv) = ((p[1] - sp[0]).abs(), p[2] - sp[1] - 0.2);
        (0.83 * u + 0.55 * (vv - 3.9)).max(-vv).max((p[0] - face).abs() - 0.48)
    };
    f.add(Func(blade, v(face - 0.5, sp[0] - 2.8, sp[1]), v(face + 0.5, sp[0] + 2.8, sp[1] + 4.4)), 0.08);
    f.floor(hh - 0.6);
    f.to_solid()
}

/// Fallen glazed bricks, crumbs, and a square brick stamped with cuneiform.
fn rubble(cfg: &Cfg, hh: f64, seed: u64) -> Result<Manifold> {
    let mut rng = Rng::new(seed);
    let mut ops = Vec::new();
    for [x, y, z, yaw, tilt, ll] in [
        [-6.6, -14.6, 0.75, 28.0, 10.0, 2.0],
        [-10.6, -14.6, 0.8, -40.0, -8.0, 1.5],
        [13.6, 12.8, 0.75, 62.0, 9.0, 2.0],
        [-8.2, -12.4, 1.7, 75.0, 16.0, 1.7],
    ] {
        let mm = rot(tilt, 0.0, yaw);
        let c = v(x, y, hh + z);
        ops.push(add(Cuboid(c, v(ll, 1.45, 0.86), 0.16, mm), 0.05));
        if ll == 2.0 {
            // a rosette on its face
            let (n, u, vv) = (mm.0[2], mm.0[0], mm.0[1]);
            for i in 0..8 {
                let a = 2.0 * PI * i as f64 / 8.0;
                let d = u * a.cos() + vv * a.sin();
                ops.push(add(Ellipsoid(c + n * 0.86 + d * 0.72, v(0.42, 0.21, 0.24), M3([d, n.cross(d), n])), 0.02));
            }
            ops.push(add(Sphere(c + n * 0.86, 0.34), 0.02));
        }
    }
    for (x, y) in [(-7.0, 17.0), (-5.6, -17.6), (-13.4, -11.6), (9.4, 17.0), (16.6, 8.6), (-6.2, 13.6), (15.8, -3.0)] {
        let r = rng.uniform(0.55, 1.0);
        ops.push(add(
            Cuboid(
                v(x, y, hh + r * 0.35),
                v(r, r * 0.8, r * 0.6),
                0.2,
                rot(rng.uniform(-20.0, 20.0), 0.0, rng.uniform(0.0, 90.0)),
            ),
            0.05,
        ));
    }
    // the stamped brick, propped on a broken one
    let mm = rot(24.0, 0.0, 32.0);
    let c = v(12.6, -12.4, hh + 1.9);
    ops.push(add(Cuboid(c + mm * v(0.3, 1.9, -1.9), v(1.9, 1.3, 1.0), 0.15, rot(0.0, 0.0, 32.0)), 0.05));
    ops.push(add(Cuboid(c, v(3.5, 3.5, 0.8), 0.18, mm), 0.05));
    ops.push(sub(Cuboid(c + mm * v(0.0, 0.0, 0.86), v(2.75, 2.45, 0.18), 0.1, mm), 0.05)); // the stamp's sunk panel
    let w = cfg.pick(0.17, 0.26);
    let rows = cfg.choose(4, 3);
    for i in 0..rows {
        // wedges: a triangular head and a tail, upright, level or slanting, standing in the panel
        let vv = 1.75 - 3.5 * i as f64 / (rows as f64 - 1.0);
        let mut u = -2.3;
        while u < 2.2 {
            let kind = rng.integers(0, 3) as usize;
            let d = vec![v(0.0, -1.0, 0.0), v(1.0, 0.0, 0.0), v(0.7, -0.7, 0.0)][kind];
            let ll = cfg.pick(0.72, 0.85);
            let q = v(u, vv + (if kind == 0 { 0.35 } else { 0.0 }), 0.66);
            ops.push(add(Cone(c + mm * q, c + mm * (q + d * ll), w * 1.75, w * 0.8), 0.02));
            u += v(0.62, 1.2, 0.95)[kind] * cfg.pick(1.0, 1.35);
        }
    }
    let mut f = Field::new(v(-20.0, -21.0, hh - 0.7), v(20.0, 20.0, hh + 5.2), cfg.vox(0.1));
    f.apply_ops(&ops);
    f.floor(hh - 0.6);
    f.within(23.3);
    f.to_solid()
}

/// The animal alone, standing on the base top, and the height of its crown.
fn beast(cfg: &Cfg, hh: f64, seed: u64) -> Result<(Manifold, f64)> {
    let body = Swept::new(&BODY.map(|[x, y, z, a, b, c]| [x, y, hh + z, a, b, c]), None);
    let mut f = Field::new(v(-7.0, -24.5, hh - 0.8), v(7.0, 20.5, hh + 38.5), cfg.vox(0.1));
    let (legs, mut det, fores, hinds) = leg_parts(cfg, hh);
    let mut ops = vec![add(body.clone(), 0.0)];
    ops.extend(legs);
    f.apply_ops(&ops);
    let [f0, f1] = [&fores[0], &fores[1]];
    skin(cfg, &mut f, &[body.clone(), hinds[0].clone(), hinds[1].clone(), f0.clone(), f1.clone()], hh, seed);
    let (cc, rr) = (HEAD_C + v(0.0, 0.0, hh), rot(HEAD_TILT, 0.0, 0.0));
    let (skull, hb, hd, eyes, crown) = head_ops(cfg, cc, rr, HEAD_S);
    f.apply_ops(&hb);
    skull_scales(cfg, &mut f, &skull, cc, rr);
    eyes_on(&mut f, &eyes);
    let mut ops = crest_ops(cfg, &body);
    ops.extend(hd);
    ops.append(&mut det);
    f.apply_ops(&ops);
    f.floor(hh - 0.6);
    Ok((largest(f.to_solid()?), crown[2] - hh))
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 6767;
    let (diam, hh) = (50.0, base_dims(50.0).1);
    let (beast, head_top) = beast(cfg, hh, seed)?;
    let base = textured_base(diam, Style::Flagstone, seed, cfg)?;
    let whole = base.union(&wall(cfg, hh, seed)?).union(&rubble(cfg, hh, seed)?).union(&beast);
    figure(grounded(whole, 1.0, f64::INFINITY), &[("head_top", head_top)])
}

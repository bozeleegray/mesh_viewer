//! The sahuagin of #1075 (Priest, Baron; no Python original) in any pose and size: scaly body, shark's head, webbed feet, tail with its fin,
//! and a trident. The Sahuagin itself is a model of its own.
use crate::geom::{rot, v, UP, V3};
use crate::kits::folk::{curve, Local};
use crate::kits::kuo_toa::{fin, Swept};
use crate::kits::legends::{eye, toes};
use crate::kits::membrane::Sheet;
use crate::kits::pose::Joints;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Ring, Sphere};
use crate::Cfg;

/// Trunk, arms, legs and webbed feet, without hands and head. The soles lie 1.2 (times the scale) below the ankles.
pub fn body(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let s = j.s;
    let front = j.rc * v(0.0, -1.0, 0.0);
    let (len, amp) = (cfg.pick(1.15, 1.6) * s.sqrt(), cfg.pick(0.16, 0.2) * s.sqrt());
    let c = |y: f64, z: f64| j.chest + j.rc * (v(0.0, y, z) * s);
    let p = |z: f64| j.pelvis + j.rp * (v(0.0, 0.0, z) * s);
    let wide = |r: &[(f64, f64)]| r.iter().map(|q| (q.0 * s, q.1 * s)).collect::<Vec<_>>();
    let trunk = Swept::new(
        &[p(-1.4), p(0.4), p(2.6), c(0.0, 0.2), c(0.2, 1.9), c(0.2, 3.2), j.on_head(v(0.0, 0.7, -0.5))],
        &wide(&[(1.9, 1.7), (2.75, 2.05), (2.6, 1.9), (3.3, 2.35), (3.6, 2.3), (2.4, 2.0), (1.7, 1.7)]),
        front,
        (len, 20.0, 0.75, amp),
    );
    let mut o = vec![add(trunk, 0.0)];
    for sx in [-1.0, 1.0] {
        let (h, k, a) = (j.hip[sx], j.knee[sx], j.ankle[sx]);
        let out = j.rp * v(sx * 0.35, 0.0, 0.0) * s;
        let leg = Swept::new(
            &[h, h.lerp(k, 0.45) + out, k, k.lerp(a, 0.35) + v(0.0, 0.35 * s, 0.0), a],
            &wide(&[(1.75, 1.85), (1.7, 1.8), (1.12, 1.2), (1.1, 1.25), (0.72, 0.8)]),
            v(0.0, -1.0, 0.3),
            (0.9 * len, 9.0, 0.0, 0.9 * amp),
        );
        o.push(add(leg, 0.45 * s));
        let (e, w, sh) = (j.elbow[sx], j.wrist[sx], j.sh[sx]);
        o.push(add(Sphere(sh, 1.5 * s), 0.6 * s));
        let arm = Swept::new(
            &[sh, sh.lerp(e, 0.45), e, e.lerp(w, 0.4), w],
            &wide(&[(1.35, 1.35), (1.2, 1.2), (0.9, 0.9), (1.0, 0.95), (0.62, 0.62)]),
            front,
            (0.85 * len, 8.0, 0.0, 0.85 * amp),
        );
        o.push(add(arm, 0.4 * s));
        o.push(add(Cone(w, j.hand[sx], 0.62 * s, 0.7 * s), 0.2 * s));
        o.extend(foot(cfg, a, j.toe[sx], s));
        // fins on the forearm and the calf
        let q = |t: f64| e.lerp(w, t);
        let d = ((e - sh).unit() - (w - e).unit()).unit() * s;
        o.extend(fin(cfg, &[(q(0.02), q(0.02) + d * 2.5), (q(0.3), q(0.3) + d * 2.3), (q(0.6), q(0.6) + d * 1.4)], 0.25, 0.12));
        let q = |t: f64| k.lerp(a, t);
        let d = |y: f64, z: f64| v(0.3 * sx, y, z) * s;
        o.extend(fin(cfg, &[(q(0.2), q(0.2) + d(2.5, 0.9)), (q(0.5), q(0.5) + d(2.6, 0.1)), (q(0.75), q(0.75) + d(1.6, -0.4))], 0.25, 0.12));
    }
    o
}

/// Webbed foot under the ankle a: heel, four clawed toes, skin between them.
pub fn foot(cfg: &Cfg, a: V3, fwd: V3, s: f64) -> Vec<Op> {
    let f = v(fwd[0], fwd[1], 0.0).unit();
    let g = a - UP * (0.72 * s);
    let ball = g + f * (1.2 * s);
    let mut o = vec![
        add(Ellipsoid(g + f * (0.2 * s), v(1.0, 1.5, 0.62) * s, rot(0.0, 0.0, f[0].atan2(-f[1]).to_degrees())), 0.4 * s),
        add(Cone(a, ball, 0.75 * s, 0.6 * s), 0.35 * s),
    ];
    let turn = [-34.0, -11.0, 11.0, 34.0];
    toes(cfg, &mut o, ball - UP * (0.08 * s), f, &turn, 2.3 * s, 0.42 * s, 0.9 * s);
    let ray = |deg: f64| {
        let d = rot(0.0, 0.0, deg) * f;
        [ball, ball + d * (1.0 * s) - UP * (0.1 * s), ball + d * (1.95 * s) - UP * (0.2 * s)]
    };
    o.extend(turn.windows(2).map(|w| add(Sheet::new(&ray(w[0]), &ray(w[1]), 0.25, V3::default(), cfg.pick(0.34, 0.52)), 0.08)));
    o
}

/// Tail from the pelvis on along these points, with a fin like a shark's: up, the way its long lobe points, and its height.
pub fn tail(cfg: &Cfg, j: &Joints, on: &[V3], up: V3, h: f64) -> Vec<Op> {
    let mut p = vec![j.pelvis + j.rp * (v(0.0, 0.6, -0.6) * j.s)];
    p.extend_from_slice(on);
    let r: Vec<(f64, f64)> = (0..p.len()).map(|i| (2.0 - 1.35 * i as f64 / (p.len() - 1) as f64) * j.s).map(|r| (r, r)).collect();
    let (e, b) = (p[p.len() - 1], p[p.len() - 2]);
    let d = (e - b).unit();
    let mut o = vec![add(Swept::new(&p, &r, -UP, (1.1 * j.s.sqrt(), 11.0, 0.7, cfg.pick(0.13, 0.17))), 0.6 * j.s)];
    let q = |t: f64| e - d * (t * h);
    o.extend(fin(cfg, &[(q(0.35), q(0.0) + up * h), (q(0.15), q(-0.25) + up * (0.75 * h)), (q(0.0), q(-0.35) + up * (0.25 * h)), (q(0.1), q(-0.25) - up * (0.2 * h))], 0.2, 0.12));
    o
}

/// Shark's head in the frame l: the origin in the middle of the skull, the snout 5 units in front of it (-y). gape: how far the lower jaw
/// is dropped, in units.
pub fn head(cfg: &Cfg, l: &Local, gape: f64) -> Vec<Op> {
    let k = l.s;
    let mut o = vec![
        add(l.ell([0.0, 0.6, 0.25], [2.05, 2.6, 1.6]), 0.4 * k),
        add(l.cone([0.0, -1.0, 0.25], [0.0, -4.35, 0.4], 1.55, 0.6), 0.6 * k),
        add(l.ell([0.0, -2.0, -0.1], [1.5, 2.2, 0.75]), 0.4 * k),
        add(l.cone([0.0, 0.3, -1.0], [0.0, -2.3, -1.5 - gape], 1.35, 0.85), 0.35 * k), // lower jaw
        sub(l.ell([0.0, -2.3, -0.85 - 0.45 * gape], [1.2, 2.0, 0.2 + 0.4 * gape]), 0.1 * k),
    ];
    let t = |r: f64, fdm: f64| r.max(cfg.pick(0.15, fdm) / k);
    let n = cfg.choose(9, 5);
    for i in 0..n {
        let u = -1.0 + 2.0 * f64::from(i) / f64::from(n - 1);
        let (x, y) = (1.18 * (1.25 * u).sin(), -3.45 + 2.0 * u * u);
        let len = 0.75 - 0.25 * u.abs();
        o.push(add(l.cone([x, y, -0.3], [x, y - 0.05, -0.55 - len], t(0.25, 0.42), t(0.08, 0.3)), 0.03));
        let y = y + 0.65;
        o.push(add(l.cone([0.82 * x, y, -1.45 - gape], [0.86 * x, y - 0.05, -1.05 - gape + len], t(0.24, 0.42), t(0.08, 0.3)), 0.03));
    }
    for s in [-1.0, 1.0] {
        o.push(add(l.ell([s * 1.45, 0.4, -0.7], [0.75, 1.3, 0.95]), 0.4 * k)); // jaw muscle
        o.push(add(l.tube(&[[s * 0.7, -2.5, 1.0], [s * 1.35, -1.5, 1.25], [s * 1.75, -0.3, 1.2]], &[0.25, 0.4, 0.4]), 0.25 * k)); // brow
        o.extend(eye(cfg, l, [s * 1.4, -1.6, 0.65], 0.42, [s, -0.5, 0.0], [0.2, 0.6]));
        o.push(sub(l.ell([s * 0.55, -4.2, -0.12], [0.16, 0.3, 0.22]), 0.05));
        for i in 0..4 {
            // gills
            let y = 1.2 + 0.55 * f64::from(i);
            let x = s * (2.12 - 0.13 * f64::from(i));
            o.push(sub(l.tube(&[[x, y, 0.75], [x, y - 0.22, -0.1], [0.9 * x, y, -1.0]], &[t(0.12, 0.17)]), 0.06));
        }
        let r = |y: f64, z: f64| l.p(s * 1.5, y, z);
        o.extend(fin(cfg, &[(r(1.0, 0.8), l.p(s * 3.3, 2.9, 2.6)), (r(1.4, 0.2), l.p(s * 3.9, 3.4, 0.9)), (r(1.4, -0.5), l.p(s * 3.3, 3.2, -0.8))], 0.25, 0.12));
    }
    let r = |y: f64| l.p(0.0, y, 1.0);
    o.extend(fin(cfg, &[(r(-1.0), l.p(0.0, 0.2, 2.9)), (r(0.1), l.p(0.0, 1.8, 3.9)), (r(1.2), l.p(0.0, 3.3, 3.6)), (r(2.0), l.p(0.0, 4.0, 2.2))], 0.25, 0.12));
    o
}

/// Trident: a shaft from a to b, three barbed tines on a crossbar beyond b, spread along `side`. s: its size.
pub fn trident(cfg: &Cfg, a: V3, b: V3, side: V3, s: f64) -> Vec<Op> {
    let d = (b - a).unit();
    let w = side.perp(d);
    let r = cfg.r_haft(0.42 * s);
    let mut o = vec![add(Cone(a, b + d * (0.5 * s), r, r), 0.0), add(Sphere(a, 1.35 * r), 0.06)];
    for i in 0..4 {
        o.push(add(Ring(b - d * ((0.5 + 0.55 * f64::from(i)) * s), d, r + 0.06, cfg.pick(0.27, 0.4)), 0.04));
    }
    let q = |x: f64, z: f64| b + w * (x * s) + d * (z * s);
    o.push(add(curve(&[q(-2.0, 1.6), q(-1.5, 0.5), q(0.0, 0.2), q(1.5, 0.5), q(2.0, 1.6)], &[0.42 * s, 0.5 * s, 0.6 * s, 0.5 * s, 0.42 * s]), 0.1));
    let tip = cfg.pick(0.18, 0.45);
    let t = (0.42 * s).max(cfg.pick(0.3, 0.52));
    for (x, z0, z1) in [(-2.0, 1.3, 4.9), (0.0, 0.0, 6.3), (2.0, 1.3, 4.9)] {
        o.push(add(Cone(q(x, z0), q(x, z1), t, tip), 0.08));
        for k in [-1.0, 1.0] {
            if x * k >= 0.0 {
                o.push(add(Cone(q(x, z1 - 0.9), q(x + 0.75 * k, z1 - 2.0), 0.75 * t, tip), 0.06)); // barb
            }
        }
    }
    o
}

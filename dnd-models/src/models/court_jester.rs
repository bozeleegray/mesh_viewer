//! Court Jester (#1725), Small NPC, 25 mm base: a halfling woman balanced on one toe on a striped ball, the other leg
//! kicked out, arms wide, a marotte with the king's face thrust at the audience.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, interp, linspace, rot, v};
use crate::kits::place::two_bone;
use crate::kits::undead::spline;
use crate::kits::{
    bandit, figure,
    human::Pchip,
    place::Union,
    pose::{Joints, Pose},
};
use crate::mesh::largest;
use crate::noise::Noise2;
use crate::rng::Rng;
use crate::sdf::{Cone, Displace, Ellipsoid, Field, Func, Local, Op, Prim, Ring, Sphere, Tube, add, smax, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::LazyLock;

/// Top of the base.
const H: f64 = 3.2;
const FLOOR: f64 = 0.4;
const BALL_C: V3 = above(-0.6, 0.4, 3.3);
const BALL_R: f64 = 3.2;
const HEAD_C: V3 = above(-1.25, -0.75, 23.0);
static HEAD_R: LazyLock<M3> = LazyLock::new(|| rot(-4.0, -9.0, 10.0));
const HS: f64 = 1.06;
/// Height, the two half axes and the center of the tunic.
const TUNIC: [[f64; 5]; 7] = [
    [12.6, 3.25, 2.95, 0.25, 0.35],
    [14.2, 2.75, 2.4, 0.15, 0.3],
    [15.9, 2.0, 1.75, -0.05, 0.25],
    [17.7, 2.4, 2.05, -0.35, 0.05],
    [19.2, 2.5, 1.95, -0.65, 0.0],
    [20.3, 1.8, 1.55, -0.85, -0.1],
    [21.3, 1.0, 1.0, -0.95, -0.25],
];
/// Point z above the base.
const fn above(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, H + z)
}

fn axis_at(z: f64) -> V3 {
    let column = |i: usize| TUNIC.map(|row| row[i]);
    above(interp(z, &column(0), &column(3)), interp(z, &column(0), &column(4)), z)
}

/// Harlequin check: +1 on alternate lozenges, -1 between; p and q count lozenges across and along.
fn lozenge(p: f64, q: f64) -> f64 {
    (5.0 * (PI * (p + q)).sin() * (PI * (p - q)).sin()).clamp(-1.0, 1.0)
}

/// Triangle wave, 0 at whole numbers and 1 half way.
fn tri(t: f64) -> f64 {
    1.0 - 2.0 * (t - t.floor() - 0.5).abs()
}

fn tunic(cfg: &Cfg) -> impl Prim + 'static {
    let p: [Pchip; 4] =
        std::array::from_fn(|i| Pchip::new(TUNIC.iter().map(|r| r[0]).collect(), TUNIC.iter().map(|r| r[i + 1]).collect()));
    let dag = cfg.pick(1.5, 1.0);
    let d = move |q: V3| {
        let z = (q[2] - H).clamp(TUNIC[0][0], TUNIC[6][0]);
        let [rx, ry, cx, cy] = [0, 1, 2, 3].map(|i| p[i].at(z));
        let (x, y) = (q[0] - cx, q[1] - cy);
        let (th, r) = (x.atan2(-y), x.hypot(y));
        let rc = 1.0 / ((th.sin() / rx).powi(2) + (th.cos() / ry).powi(2)).sqrt();
        let low = ((15.6 - z) / 2.8).clamp(0.0, 1.0);
        let rc = rc + 0.3 * low * (9.0 * th).cos(); // one fluted fold to each point of the hem
        let rc = rc + 0.11 * lozenge(th * 7.0 / (2.0 * PI), (z - 15.9) / 2.5) * ((r - 0.8) / 0.4).clamp(0.0, 1.0);
        let zb = 13.9 - dag * tri(th * 9.0 / (2.0 * PI) + 0.5).min(0.8);
        let zb = zb + 0.6 * (-((th - 1.5) / 0.6).powi(2)).exp(); // lifted by the kicking thigh
        smax(0.85 * (r - rc), (0.6 * (zb + H - q[2])).max(q[2] - H - TUNIC[6][0]), 0.3)
    };
    Func(d, above(-4.4, -4.2, 11.0), above(5.0, 4.6, 21.8))
}

/// Round bell hanging along d: a waist band and, on resin, a slot with a round hole at each end.
fn bell_ops(cfg: &Cfg, c: V3, d: V3, r: f64) -> Vec<Op> {
    let (c, d) = (c, d.unit());
    let r = r.max(cfg.pick(0.0, 0.62));
    let mut ops = vec![add(Sphere(c, r), cfg.pick(0.06, 0.2))];
    if !cfg.fdm || r > 0.65 {
        ops.push(add(Ring(c, d.unit(), r * 0.96, cfg.pick(0.13, 0.17)), 0.04));
    }
    if !cfg.fdm && r > 0.52 {
        let side = d.cross(v(0.31, -0.9, 0.2)).unit();
        let tip = c + d * r;
        ops.push(sub(Cone(tip - side * r * 0.6 - d * 0.2 * r, tip + side * r * 0.6 - d * 0.2 * r, 0.1, 0.1), 0.03));
    }
    ops
}

/// Soft shoe from the ankle to the ball of the foot at `toe`, its point curling over toward `up`, with a bell.
fn shoe_ops(cfg: &Cfg, ankle: V3, toe: V3, up: V3) -> Vec<Op> {
    let (d, up) = ((toe - ankle).unit(), up.unit());
    let heel = ankle - up * 0.35 - d * 0.55;
    let mut ops = vec![add(Union(vec![Box::new(Cone(ankle, toe, 0.95, 0.85)), Box::new(Cone(heel, toe, 0.75, 0.8))], 0.4), 0.15)];
    let fwd = if up.dot(d).abs() < 0.99 { up.cross(d).cross(up).unit() } else { d };
    let qq = spline(
        &[
            toe,
            toe + fwd * 1.25 + up * 0.1,
            toe + fwd * 2.0 + up * 0.85,
            toe + fwd * 1.75 + up * 1.75,
            toe + fwd * 1.05 + up * 1.85,
        ],
        6,
    );
    ops.push(add(Tube::new(&qq, &linspace(0.78, cfg.pick(0.34, 0.54), qq.len()).collect::<Vec<_>>(), false), 0.2));
    [ops, bell_ops(cfg, qq[qq.len() - 1] - fwd * 0.45 - up * 0.1, -fwd, 0.55)].into_iter().flatten().collect::<Vec<_>>()
}

fn legs(cfg: &Cfg, f: &mut Field) {
    // standing leg: up on the toe, hooped stocking
    let (hip, knee, ankle, toe) =
        (above(-0.75, 0.3, 14.0), above(-1.05, -0.95, 10.9), above(-0.75, 0.85, 8.3), above(-0.6, -0.05, 6.95));
    let hoop = |p: V3| -0.1 * (3.0 * ((p[2] - H) * 2.0 * PI / 1.35).sin()).clamp(-1.0, 1.0);
    let leg = Union(
        vec![
            Box::new(Cone(hip, knee, 1.55, 1.12)),
            Box::new(Cone(knee, ankle, 1.05, 0.82)),
            Box::new(Ellipsoid(knee * 0.6 + ankle * 0.4 + v(0.0, 0.45, 0.0), v(1.05, 1.0, 1.45), M3::ID)),
        ],
        0.4,
    );
    f.add(Displace(leg, hoop, 0.1), 0.1);
    f.apply_ops(&shoe_ops(cfg, ankle, toe, v(0.0, -0.35, 1.0)));
    f.add(Cone(toe, toe - UP * 0.75, 0.85, 1.0), 0.25); // the toe pressed into the ball
    f.add(Ring(ankle + UP * 0.45, (knee - ankle).unit(), 0.9, cfg.pick(0.28, 0.36)), 0.05);
    // kicking leg: thrown out to her left, lozenged stocking
    let (hip, knee, ankle) = (above(1.2, 0.3, 14.0), above(4.4, -1.5, 13.6), above(7.4, -2.7, 14.3));
    let ax = (ankle - hip).unit();
    let u = ax.cross(UP).unit();
    let vv = u.cross(ax);
    let check = move |p: V3| {
        let [s, a, b] = [ax, u, vv].map(|w| (p - hip).dot(w));
        -0.1 * lozenge(a.atan2(b) * 4.0 / (2.0 * PI), s / 2.1)
    };
    let leg = Union(
        vec![
            Box::new(Cone(hip, knee, 1.6, 1.15)),
            Box::new(Cone(knee, ankle, 1.08, 0.8)),
            Box::new(Ellipsoid(knee * 0.6 + ankle * 0.4 - UP * 0.3, v(1.5, 1.0, 1.0), rot(0.0, -13.0, -22.0))),
        ],
        0.4,
    );
    f.add(Displace(leg, check, 0.1), 0.1);
    f.apply_ops(&shoe_ops(cfg, ankle + ax * 0.2, ankle + v(0.62, -0.45, 0.72).unit() * 1.9, v(-0.62, 0.15, 0.75)));
    f.add(Ring(ankle - ax * 0.45, (ankle - knee).unit(), 0.86, cfg.pick(0.28, 0.36)), 0.05);
}

/// Both arms, right and left; returns each wrist and hand.
fn arms(cfg: &Cfg, f: &mut Field) -> [(V3, V3); 2] {
    [
        (above(-2.75, -0.1, 19.4), above(-7.0, -3.8, 19.3), v(-0.3, 0.6, -0.8)),
        (above(1.45, 0.0, 19.4), above(7.1, 0.0, 21.6), v(0.1, 0.5, -0.9)),
    ]
    .map(|(ss, hand, pole)| {
        let (ee, ww) = two_bone(ss, hand, 3.3, 3.5, pole);
        let (d, e) = ((ww - ee).unit(), (ee - ss).unit());
        let ww = ww - d * 0.85;

        f.add(Union(vec![Box::new(Cone(ss, ee, 1.2, 0.95)), Box::new(Cone(ee, ww, 0.95, 0.72))], 0.3), 0.35);
        f.add(Cone(ww - d * 0.2, hand - d * 0.2, 0.6, 0.6), 0.12);
        // puffed upper sleeve: a ribbed ball of cloth, gathered above the elbow
        let c = ss + e * 1.35;
        let u = e.cross(UP).unit();
        let w = u.cross(e);
        let puff = move |p: V3| {
            let [s, a, b] = [e, u, w].map(|k| (p - c).dot(k));
            let r = (a * a + b * b).sqrt();
            let rib = 0.13 * (9.0 * a.atan2(b)).cos() * (r / 0.8).clamp(0.0, 1.0);
            (((s / 1.6).powi(2) + (r / 1.7).powi(2)).sqrt() - 1.0) * 1.6 - rib
        };
        f.add(Func(puff, c - V3::splat(2.0), c + V3::splat(2.0)), 0.12);
        // turned-back cuff: a flare opening toward the hand
        let cu = d.cross(v(0.2, 1.0, 0.1)).unit();
        let cv = d.cross(cu);
        let o0 = ww - d * 1.15;
        let cuff = move |p: V3| {
            let [s, a, b] = [d, cu, cv].map(|k| (p - o0).dot(k));
            let r = (a * a + b * b).sqrt();
            let end = 0.85;
            smax((r - 0.88 - 0.35 * s.clamp(0.0, 1.2)) * 0.85, (-s).max(s - end) * 0.9, 0.2)
        };
        f.add(Func(cuff, o0 - V3::splat(1.9), o0 + V3::splat(1.9)), 0.05);
        f.add(Ring(ww - d * 1.1, d.unit(), 0.84, cfg.pick(0.27, 0.36)), 0.05);
        (ww, hand)
    })
}

/// Dagged collar lying over the shoulders: eight points, each tipped with a bell.
fn collar(cfg: &Cfg, f: &mut Field) {
    let c = above(-0.9, -0.15, 0.0);
    let t = cfg.pick(0.41, 0.72);
    let n = 8;
    let drop = |r: f64| 21.35 - 0.5 * r - 0.04 * r * r;
    let (r0, dag) = (cfg.pick(2.35, 2.75), cfg.pick(1.75, 1.15));
    let rim = move |th: f64| r0 + dag * tri(th * n as f64 / (2.0 * PI) + 0.5);
    let fn_ = move |p: V3| {
        let (x, y) = (p[0] - c[0], (p[1] - c[1]) * 1.12);
        let (r, th) = (x.hypot(y), x.atan2(-y));
        let ridge = 0.12 * tri(th * n as f64 / (2.0 * PI) + 0.5);
        smax(((p[2] - H - drop(r) - ridge).abs() - t) * 0.85, (r - rim(th)) * 0.62, 0.2)
    };
    f.add(Func(fn_, above(-5.4, -4.4, 18.0), above(3.6, 4.2, 22.2)), 0.05);
    for i in 0..n {
        let th = 2.0 * PI * i as f64 / n as f64;
        let r = 3.75;
        let p = above(c[0] + r * th.sin(), c[1] - r * th.cos() / 1.12, drop(r) - 0.45);
        f.apply_ops(&bell_ops(cfg, p, v(0.35 * th.sin(), -0.35 * th.cos(), -1.0), 0.5));
    }
    f.add(Ring(above(-0.98, -0.3, 21.15), (HEAD_C - axis_at(19.0)).unit(), 1.2, cfg.pick(0.36, 0.45)), 0.08);
}

/// Sash with a knot and three juggling balls hanging in a net at her front left.
fn belt(cfg: &Cfg, f: &mut Field) {
    let z = 15.85;
    let aa = linspace(0.0, 2.0 * PI, 49).collect::<Vec<_>>();
    let c = axis_at(z);
    let qq = aa.iter().copied().map(|a| c + v(2.12 * a.sin(), -1.87 * a.cos(), 0.12 * a.sin())).collect::<Vec<_>>();
    for dz in [-0.22, 0.22] {
        f.add(Tube::new(&qq.iter().copied().map(|q| q + UP * dz).collect::<Vec<_>>(), &vec![0.36; qq.len()], false), 0.08);
    }
    let b = c + v(1.05, -1.9, -0.1);
    f.add(Sphere(b, 0.55), 0.1);
    let rr = 0.78;
    for q in [v(0.1, -0.75, -1.0), v(1.2, -0.35, -1.35), v(0.5, -0.8, -2.3)] {
        let p = b + q;
        f.add(Sphere(p, rr), 0.06);
        let ax = (q + v(0.6, -0.3, 0.2)).unit();
        if !cfg.fdm {
            f.add(Ring(p, ax.unit(), rr, 0.1), 0.03);
            f.add(Ring(p, ax.cross(v(0.3, 1.0, 0.2)).unit(), rr, 0.1), 0.03);
        }
        f.add(Cone(b, p, 0.36, 0.45), 0.1);
    }
}

/// Head and cap; returns the height of the top of the cap above the base.
fn head(cfg: &Cfg, f: &mut Field) -> f64 {
    let ll = Local { c: HEAD_C, r: *HEAD_R, s: HS };
    let jt = Joints { hs: HS, rh: *HEAD_R, head: HEAD_C, ..Pose::default().solve() };
    f.add(Cone(axis_at(20.4), ll.p(v(0.0, 0.35, -1.2)), 1.05, 1.0), 0.3);
    let (body, mut det) = bandit::head_ops(cfg, &jt, false, false, 0.86, 0.0, false);
    // her own mouth replaces the kit's closed lips
    det.retain(|o| o.prim.bbox().1[2] > ll.p(v(0.0, 0.0, -0.75))[2]);
    f.apply_ops(&body);
    for sx in [-1.0, 1.0] {
        // round halfling cheeks, pushed up by the grin
        f.add(ll.ell(v(sx * 0.98, -1.5, -0.85), v(0.68, 0.62, 0.6), M3::ID), 0.3);
        f.add(ll.ell(v(sx * 0.85, -1.1, -1.5), v(0.75, 0.8, 0.7), M3::ID), 0.3);
    }
    f.apply_ops(&det);
    f.add(ll.sphere(v(0.0, -2.62, -0.7), 0.36), 0.12);
    // open grin: a crescent under a row of teeth
    f.add(ll.ell(v(0.0, -1.95, -1.5), v(0.95, 0.42, 0.55), M3::ID), 0.2);
    let lips = linspace(-0.95, 0.95, 13).map(|x| ll.p(v(x, -2.3 + 0.42 * x * x, -1.6 + 0.4 * x * x))).collect::<Vec<_>>();
    let w = (0..13).map(|i| 1.0 - (i as f64 / 6.0 - 1.0).powi(2)).collect::<Vec<_>>();
    f.add(Tube::new(&lips, &w.iter().copied().map(|q| 0.2 + 0.22 * q).collect::<Vec<_>>(), false), 0.12);
    f.sub(
        Tube::new(
            &lips.iter().copied().map(|q| q - ll.r.0[1] * 0.32).collect::<Vec<_>>(),
            &w.iter().copied().map(|q| 0.13 + cfg.pick(0.23, 0.22) * q).collect::<Vec<_>>(),
            false,
        ),
        0.04,
    );
    if !cfg.fdm {
        // upper teeth
        f.add(
            Tube::new(
                &linspace(-0.55, 0.55, 7).map(|x| ll.p(v(x, -2.3 + 0.42 * x * x, -1.42 + 0.4 * x * x))).collect::<Vec<_>>(),
                &vec![0.13; 7],
                false,
            ),
            0.02,
        );
    }
    for sx in [-1.0, 1.0] {
        // arched brows
        let qq = spline(&[ll.p(v(sx * 0.3, -2.24, 0.68)), ll.p(v(sx * 0.72, -2.12, 0.88)), ll.p(v(sx * 1.2, -1.75, 0.5))], 4);
        f.add(
            Tube::new(&qq, &linspace(cfg.pick(0.2, 0.3), cfg.pick(0.13, 0.26), qq.len()).collect::<Vec<_>>(), false),
            cfg.pick(0.08, 0.2),
        );
        // leaf-pointed ears standing out through the curls
        let t = cfg.pick(0.32, 0.52);
        f.add(ll.cone(v(sx * 1.7, 0.0, -0.55), v(sx * 2.45, 0.45, 0.25), 0.55, t), 0.15);
        f.add(ll.cone(v(sx * 2.45, 0.45, 0.25), v(sx * 2.85, 0.65, 0.75), t, cfg.r_feature(0.24)), 0.08);
        if !cfg.fdm {
            f.sub(ll.cone(v(sx * 1.95, -0.5, -0.45), v(sx * 2.45, 0.05, 0.2), 0.2, 0.1), 0.06);
        }
    }
    // curls round the nape and in front of the ears
    let mut rng = Rng::new(1725);
    f.add(ll.ell(v(0.0, 0.9, -0.5), v(1.75, 1.5, 1.6), M3::ID), 0.2);
    f.add(ll.ell(v(0.0, 0.45, 0.65), v(2.0, 2.1, 1.75), M3::ID), 0.15); // hair filling the cap
    for a in linspace(-150.0, 150.0, 13) {
        let t = a.to_radians();
        for z in [0.0, -0.85, -1.6] {
            if (a.abs() > 100.0 && z < -0.5) || ((60.0 < a.abs() && a.abs() < 102.0) && z > -1.2) {
                continue;
            }
            let p = v(1.78 * t.sin(), 0.45 + 1.95 * t.cos(), z + rng.uniform(-0.15, 0.15));
            let r = 0.58 + rng.uniform(-0.06, 0.08);
            f.add(ll.sphere(p, r), 0.08);
            if !cfg.fdm {
                // a coil groove on each curl
                let n = (ll.r * v(t.sin(), t.cos(), rng.uniform(-0.3, 0.5))).unit();
                f.sub(Ring(ll.p(p) + n * r * 0.95, n.unit(), 0.27, 0.09), 0.05);
            }
        }
    }
    // cap: a crown, a rolled band and three horns
    let kk = Local { c: ll.p(v(0.0, 0.3, 1.15)), r: *HEAD_R * rot(-13.0, 0.0, 0.0), s: HS };
    let horns = [
        vec![v(1.0, 0.0, 0.7), v(2.3, -0.1, 2.0), v(3.7, 0.0, 2.2), v(4.7, 0.2, 1.0)],
        vec![v(-1.0, 0.0, 0.7), v(-2.2, 0.0, 2.3), v(-3.3, 0.1, 3.4), v(-4.6, 0.3, 3.0)],
        vec![v(0.0, 0.4, 0.9), v(0.15, 0.9, 2.7), v(0.35, 2.3, 3.7), v(0.5, 3.9, 2.9)],
    ];
    let (mut tubes, mut bells) = (Vec::new(), Vec::new());
    for pts in horns {
        let qq = spline(&pts.iter().copied().map(|p| kk.p(p)).collect::<Vec<_>>(), 7);
        let s = linspace(0.0, 1.0, qq.len()).collect::<Vec<_>>();
        let d = (qq[qq.len() - 1] - qq[qq.len() - 3]).unit();
        bells.push((qq[qq.len() - 1] + d * 0.7, d));
        tubes.push((qq, s.iter().map(|tt| 1.35 + (cfg.pick(0.42, 0.55) - 1.35) * tt.powf(0.9)).collect::<Vec<_>>()));
    }
    let lo = Local { c: kk.c, r: kk.r, s: 1.0 };
    let mut parts: Vec<Box<dyn Prim>> = vec![Box::new(kk.ell(v(0.0, 0.0, 0.0), v(2.05, 2.3, 1.5), M3::ID))];
    parts.extend(tubes.iter().map(|(qq, r)| Box::new(Tube::new(qq, r, false)) as Box<dyn Prim>));
    let crown = Union(parts, 0.35);
    let (b0, b1) = crown.bbox();
    let cap = move |p: V3| {
        let dz = (p - kk.c).dot(kk.r.0[2]);
        smax(crown.at(p), -dz, 0.08)
    };
    f.add(Func(cap, b0, b1), 0.05);
    for (qq, r) in &tubes {
        // raised hoops: the horns are striped like the ball
        for j in (8..qq.len() - 3).step_by(4) {
            f.add(Ring(qq[j], (qq[j + 1] - qq[j - 1]).unit(), r[j] - 0.06, cfg.pick(0.17, 0.2)), 0.06);
        }
    }
    let aa = linspace(0.0, 2.0 * PI, 73).collect::<Vec<_>>();
    f.add(
        Tube::new(
            &aa.iter().copied().map(|a| lo.p(v(2.12 * HS * a.sin(), -2.36 * HS * a.cos(), 0.0))).collect::<Vec<_>>(),
            &vec![cfg.pick(0.46, 0.56); 73],
            false,
        ),
        0.05,
    );
    for (c, d) in bells.iter().copied() {
        f.apply_ops(&bell_ops(cfg, c, d, 0.72));
    }
    tubes.iter().flat_map(|t| &t.0).map(|q| q[2]).fold(0.0, f64::max) - H + 0.9
}

fn marotte(cfg: &Cfg, f: &mut Field, ww: V3, hand: V3) {
    let a = v(-0.22, -0.52, 0.83).unit();
    let r = cfg.r_haft(0.45);
    f.add(Cone(hand - a * 2.6, hand + a * 3.2, r, r), 0.04);
    f.add(Sphere(hand - a * 2.9, 0.75), 0.08);
    f.apply_ops(&figure::grip_ops(cfg, hand, a, (ww - hand).unit(), r, 0.95));
    // the king: a scowling, bearded head in a crown, on a dagged ruff
    let c = hand + a * 4.5;
    let face = v(0.15, -1.0, 0.0).unit();
    let z = (a * 0.5 + UP * 0.6).unit();
    let z = (z - face * z.dot(face)).unit();
    let ll = Local { c: c, r: M3([(-face).cross(z), -face, z]), s: 1.3 };
    f.add(Cone(hand + a * 2.4, ll.p(v(0.0, 0.0, -0.7)), 0.55, 0.8), 0.1);
    for i in 0..7 {
        let t = 2.0 * PI * (i as f64 + 0.5) / 7.0;
        f.add(ll.cone(v(0.0, 0.0, -1.25), v(1.3 * t.sin(), -1.3 * t.cos(), -1.6), 0.42, cfg.pick(0.26, 0.42)), 0.15);
    }
    f.add(ll.ell(v(0.0, 0.0, 0.0), v(0.98, 1.0, 1.15), M3::ID), 0.06);
    f.add(ll.ell(v(0.0, -0.72, -0.8), v(0.72, 0.42, 0.62), M3::ID), 0.1); // beard, coming to a point
    f.add(ll.cone(v(0.0, -0.95, -1.0), v(0.0, -1.15, -1.75), 0.36, cfg.pick(0.23, 0.4)), 0.15);
    f.add(ll.cone(v(0.0, -0.95, 0.25), v(0.0, -1.22, -0.12), 0.15, 0.24), 0.06); // nose
    for sx in [-1.0, 1.0] {
        f.add(ll.ell(v(sx * 0.88, 0.15, -0.35), v(0.3, 0.55, 0.7), M3::ID), 0.1); // side hair
        f.add(ll.cone(v(sx * 0.1, -1.12, -0.42), v(sx * 0.72, -0.98, -0.62), 0.2, 0.12), 0.04); // moustache
        f.add(ll.cone(v(sx * 0.16, -0.97, 0.27), v(sx * 0.68, -0.78, 0.42), 0.13, 0.13), 0.03); // frown
        if !cfg.fdm {
            f.sub(ll.ell(v(sx * 0.42, -0.97, 0.08), v(0.24, 0.16, 0.14), M3::ID), 0.05);
            f.add(ll.sphere(v(sx * 0.41, -0.82, 0.07), 0.15), 0.02);
        }
    }
    f.add(ll.ell(v(0.0, 0.0, 0.75), v(1.05, 1.05, 0.5), M3::ID), 0.05);
    for z0 in [0.62, 0.98] {
        f.add(Ring(ll.p(v(0.0, 0.0, z0)), ll.r.0[2].unit(), 1.36, cfg.pick(0.24, 0.32)), 0.06);
    }
    let n = 5;
    for i in 0..n {
        let t = 2.0 * PI * i as f64 / n as f64;
        let o = v(t.sin(), -t.cos(), 0.0);
        f.add(ll.cone(o * 1.0 + v(0.0, 0.0, 0.8), o * 1.15 + v(0.0, 0.0, 1.6), 0.42, cfg.pick(0.2, 0.36)), 0.06);
        f.add(ll.sphere(o * 1.17 + v(0.0, 0.0, 1.75), cfg.pick(0.27, 0.42)), 0.04);
    }
}

fn ball_hand(cfg: &Cfg, f: &mut Field, hand: V3) {
    let (fwd, palm) = (v(0.85, -0.35, 0.25).unit(), v(-0.25, 0.0, 1.0).unit());
    f.apply_ops(&figure::open_hand_ops(cfg, hand, fwd, palm, cfg.pick(1.28, 1.18), 0.25, 0.12));
    if cfg.fdm {
        // closes the gaps between the fingers
        let mm = M3([palm.cross(fwd), palm, fwd]);
        f.add(Ellipsoid(hand + fwd * 1.5 + palm * 0.3, v(1.15, 0.62, 1.2), mm), 0.25);
    }
    let c = hand + palm * 1.35 + fwd * 0.85;
    f.apply_ops(&juggling_ball(cfg, c, 1.15, v(0.5, -0.5, 0.7)));
}

/// Leather ball sewn from panels: two crossing seams.
fn juggling_ball(cfg: &Cfg, c: V3, r: f64, ax: V3) -> Vec<Op> {
    let ax = ax.unit();
    let mut ops = vec![add(Sphere(c, r), 0.05)];
    if !cfg.fdm {
        for n in [ax, ax.cross(v(1.0, 0.3, 0.2)).unit()] {
            ops.push(sub(Ring(c, n.unit(), r, 0.1), 0.05));
        }
    }
    ops
}

/// The ball: twelve gores, alternate ones raised, round a tilted axis with a button at each pole.
fn striped_ball() -> Vec<Op> {
    let rr = rot(28.0, 38.0, 0.0);
    let ax = rr.0[2];
    let fn_ = move |p: V3| {
        let d = p - BALL_C;
        let (x, y) = (d.dot(rr.0[0]), d.dot(rr.0[1]));
        let r = d.len();
        let rho = (x * x + y * y).sqrt();
        let w = ((6.0 * y.atan2(x)).sin() * rho * 1.2).clamp(-1.0, 1.0);
        (r - BALL_R - 0.11 * w) * 0.95
    };
    let mut ops = vec![add(Func(fn_, BALL_C - V3::splat(BALL_R + 0.2), BALL_C + V3::splat(BALL_R + 0.2)), 0.0)];
    for s in [-1.0, 1.0] {
        let p = BALL_C + ax * s * BALL_R;
        ops.push(add(Ellipsoid(p, v(0.75, 0.75, 0.28), rr), 0.05));
    }
    ops
}

/// Stage boards running front to back, with butt joints, grain and nail heads.
fn planks(cfg: &Cfg, r_top: f64, seed: u64) -> Vec<Op> {
    let (n1, n2) = (Noise2::new(0.55, seed), Noise2::new(3.0, seed + 1));
    let w = 3.5;
    let lev = Rng::new(seed).uniforms(-0.08, 0.08, 40);
    let joints = [-2.0, 5.0, -6.5, 6.2, -5.6, 3.8, -1.0]; // of the boards -3 to 3
    let rough = cfg.pick(0.05, 0.0);
    let fn_ = move |p: V3| {
        let (xx, yy) = (p[0], p[1]);
        let k = (xx / w + 0.5).floor();
        let e = w / 2.0 - (xx - k * w).abs();
        let jy = if k.abs() <= 3.0 { joints[(k + 3.0) as usize] } else { 30.0 };
        let e = e.min((yy - jy).abs());
        let s = (e / 0.35).clamp(0.0, 1.0);
        let grain = rough * n1.at(xx + 0.25 * n2.at(xx, yy), yy * 0.12 + 7.0 * k);
        let nail = 0.12 * ((0.42 - ((xx - k * w).abs() - 0.95).hypot((yy - jy).abs() - 0.8)) / 0.12).clamp(0.0, 1.0);
        let top = H + FLOOR - 0.42 * (1.0 - s).powi(2) + (lev[(k + 10.0) as usize] + grain) * s + nail;
        let r = xx.hypot(yy);
        let top = top - 0.55 * ((r - r_top + 1.0) / 0.9).clamp(0.0, 1.0).powi(2);
        (0.75 * (p[2] - top)).max(r - r_top - 1.0)
    };
    vec![add(Func(fn_, above(-r_top - 1.0, -r_top - 1.0, -0.7), above(r_top + 1.0, r_top + 1.0, 1.0)), 0.0)]
}

/// The king's crown lying on its side: a jewelled band and six points with pearls.
fn crown_ops(cfg: &Cfg, c: V3) -> Vec<Op> {
    let ll = Local { c: c, r: rot(0.0, 0.0, 32.0) * rot(68.0, 0.0, 0.0), s: 1.0 };
    let (r0, t) = (2.0, cfg.pick(0.36, 0.56));
    let n = 6;
    let fn_ = move |p: V3| {
        let [x, y, z] = ll.r.0.map(|e| (p - ll.c).dot(e));
        let (r, th) = ((x * x + y * y).sqrt(), y.atan2(x));
        let top = 0.55 + 1.75 * tri(th * n as f64 / (2.0 * PI) + 0.5);
        smax((r - r0 - 0.12 * z).abs() - t, ((z - top) * 0.6).max(-1.0 - z), 0.12) * 0.95
    };
    let mut ops = vec![add(Func(fn_, ll.c - V3::splat(3.6), ll.c + V3::splat(3.6)), 0.04)];
    for z in [-0.85, 0.35] {
        ops.push(add(Ring(ll.p(v(0.0, 0.0, z)), ll.r.0[2].unit(), r0 + 0.3 + 0.12 * z, 0.22), 0.05));
    }
    for i in 0..n {
        let a = 2.0 * PI * i as f64 / n as f64;
        let o = v(a.cos(), a.sin(), 0.0);
        ops.push(add(ll.sphere(o * (r0 + 0.27) + v(0.0, 0.0, 2.3), cfg.pick(0.46, 0.62)), 0.08));
        let b = v(a.cos(), a.sin(), 0.0) * (r0 + 0.32) + v(0.0, 0.0, -0.25);
        ops.push(add(ll.sphere(b, 0.34), 0.03));
    }
    ops
}

/// Playing card, a little curled, with one large pip (resin) in relief.
fn card_ops(cfg: &Cfg, c: V3, yaw: f64, tilt: [f64; 2], pip: &str) -> Vec<Op> {
    let t = cfg.pick(0.31, 0.52);
    let ll = Local { c: c, r: rot(0.0, 0.0, yaw) * rot(tilt[0], tilt[1], 0.0), s: 1.0 };
    let mut ops = vec![add(ll.cuboid(v(0.0, 0.0, 0.0), v(1.15, 1.6, t), 0.15, M3::ID), 0.03)];
    let z = t;
    if pip == "diamond" {
        ops.push(add(ll.cuboid(v(0.0, 0.0, z), v(0.42, 0.42, 0.14), 0.04, rot(0.0, 0.0, 45.0)), 0.02));
    } else if pip == "heart" {
        for s in [-1.0, 1.0] {
            ops.push(add(ll.cone(v(s * 0.27, 0.22, z - 0.12), v(0.0, -0.5, z - 0.12), 0.33, 0.2), 0.02));
        }
    } else {
        for [x, y] in [[-0.3, -0.1], [0.3, -0.1], [0.0, 0.38]] {
            ops.push(add(ll.ell(v(x, y, z), v(0.31, 0.31, 0.15), M3::ID), 0.02));
        }
        ops.push(add(ll.cone(v(0.0, 0.0, z - 0.06), v(0.0, -0.62, z - 0.06), 0.18, 0.22), 0.02));
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1725;
    let (rr, _, r_top) = base_dims(25.0);
    let mut f = Field::new(above(-rr, -rr, -0.7), above(rr, rr, 30.5), cfg.vox(0.112));
    f.apply_ops(&striped_ball());
    legs(cfg, &mut f);
    f.add(tunic(cfg), 0.08);
    belt(cfg, &mut f);
    let [(wrist, right), (_, left)] = arms(cfg, &mut f);
    collar(cfg, &mut f);
    let top = head(cfg, &mut f);
    marotte(cfg, &mut f, wrist, right);
    ball_hand(cfg, &mut f, left);
    f.floor(H - 0.6);
    f.fill_voids();
    let m = f.to_solid()?;
    let z = FLOOR + 0.18;
    let mut gops = [
        planks(cfg, r_top, seed),
        crown_ops(cfg, above(6.6, -5.0, 2.35)),
        juggling_ball(cfg, above(6.6, 5.6, 1.4), 1.15, v(0.4, -0.6, 0.6)),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>();
    gops.extend(card_ops(cfg, above(-1.2, -7.6, z), 24.0, [2.0, -3.0], "heart"));
    gops.extend(card_ops(cfg, above(-3.4, -6.7, z + 0.22), -38.0, [4.0, 6.0], "club"));
    gops.extend(card_ops(cfg, above(-8.3, 0.4, z), 65.0, [0.0, 0.0], "diamond"));
    gops.extend(card_ops(cfg, above(-3.5, 7.4, z), -20.0, [0.0, 0.0], "heart"));
    gops.push(add(Cone(above(-0.6, 0.4, 0.0), above(-0.6, 0.4, 0.75), 1.9, 1.5), 0.1));
    let mut ground = Field::from_ops(&gops, cfg.vox(0.112), 0.6);
    ground.floor(H - 0.6);
    let rim = |p: V3| p[0].hypot(p[1]) - (if p[2] < H + 1.2 { r_top - 0.2 } else { rr - 0.1 });
    ground.map(|p, d| d.max(rim(p)));
    ground.fill_voids();
    let base = textured_base(25.0, Style::Rocky, seed, cfg)?;
    let out = base.union(&ground.to_solid()?).union(&m);
    let out = largest(out);
    figure(out, &[("crown", top)])
}

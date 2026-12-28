//! Merfolk, Medium, 25 mm base: a merman warrior holding a sunken ship's anchor against a moray eel.
//! His tail winds once round the leaning shank; he twists out from it with a barbed trident in both hands, levelled past
//! his left shoulder at the moray that has shot up out of a broken amphora with its jaws wide open.
use crate::Built;
use crate::Cfg;
use crate::Result;
use crate::bases::base_dims;
use crate::bases::bevel_base;
use crate::figure;
use crate::geom::M3;
use crate::geom::Pair;
use crate::geom::UP;
use crate::geom::V3;
use crate::geom::frame;
use crate::geom::interp;
use crate::geom::linspace;
use crate::geom::modulo;
use crate::geom::rot;
use crate::geom::v;
use crate::kits::bandit;
use crate::kits::common;
use crate::kits::human;
use crate::kits::limbs;
use crate::kits::monster::thunderbird::shard;
use crate::kits::parts::Slab;
use crate::kits::place;
use crate::kits::pose::Joints;
use crate::kits::undead;
use crate::noise::Noise2;
use crate::rng::Rng;
use crate::sdf::Cone;
use crate::sdf::Cuboid;
use crate::sdf::Ellipsoid;
use crate::sdf::Field;
use crate::sdf::Func;
use crate::sdf::Local;
use crate::sdf::Op;
use crate::sdf::Prim;
use crate::sdf::Ring;
use crate::sdf::Sphere;
use crate::sdf::add;
use crate::sdf::sub;
use std::f64::consts::PI;
use std::sync::LazyLock;

const DIAM: f64 = 25.0;
const H: f64 = 3.2;
static T: LazyLock<Local> = LazyLock::new(|| Local { c: at(0.2, 0.6, 10.6), r: rot(9.0, 0.0, -22.0), s: 1.0 });
const HEAD_C: V3 = v(-0.39173663862486413, -1.7989130818390557, 24.44847706370683);
const HEAD_R: M3 = M3([
    v(0.8270180786955802, 0.5578307376628292, -0.0697564737441253),
    v(-0.5349495104285646, 0.8190311914263949, 0.20740522838853231),
    v(0.17282973934745752, -0.13421168201465916, 0.9757648823399446),
]);
const HS: f64 = 0.92;
const HAND: Pair<V3> = Pair([v(-4.3, -1.9, 19.9), v(1.8, -5.0, 16.6)]);
const AIM: V3 = v(0.8029792040574119, -0.40807139878327486, -0.43439858580155033);
const CROWN: V3 = v(1.0, 2.2, 3.5);
const TOP: V3 = v(-6.0, 6.0, 17.8);
const SHANK: V3 = v(-0.42764890856533955, 0.23215226464975575, 0.8736256274977651);
const TAIL: [V3; 13] = [
    v(0.25, 0.5, 14.100000000000001),
    v(0.5, 0.2, 12.399999999999999),
    v(1.2, 0.8, 10.2),
    v(1.4, 3.4, 8.5),
    v(-1.0, 6.3, 7.2),
    v(-4.6, 5.2, 6.1),
    v(-5.6, 1.4, 5.2),
    v(-3.2, -2.1, 4.9),
    v(1.2, -2.9, 4.800000000000001),
    v(5.6, -1.6, 4.800000000000001),
    v(8.4, 1.6, 5.9),
    v(8.8, 4.4, 8.600000000000001),
    v(8.3, 5.2, 11.2),
];
const TAIL_R: [f64; 13] = [1.5, 2.45, 2.4, 2.25, 2.1, 1.95, 1.8, 1.62, 1.42, 1.2, 0.98, 0.8, 0.68];
const ROCKS: ([f64; 6], [f64; 6]) = ([-7.4, -4.6, 2.5, 2.7, 6.0, -6.0], [5.6, 8.0, 2.2, 1.7, -6.0, 4.0]);
const EEL: [V3; 7] = [
    v(3.6, -7.3, 5.1),
    v(5.2, -7.0, 5.1),
    v(7.2, -6.0, 5.2),
    v(8.9, -4.6, 6.300000000000001),
    v(9.7, -4.2, 8.2),
    v(9.6, -5.0, 9.9),
    v(8.8, -5.9, 10.7),
];
const EEL_D: V3 = v(-0.7998400479840055, -0.29994001799400205, 0.5198960311896036);
fn at(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, H + z)
}

fn fp(cfg: &Cfg, resin: f64, fdm: f64) -> f64 {
    cfg.pick(resin, fdm)
}

/// Points on a circle of radius r (or (r1, r2)) about axis, starting toward ref.
fn ring(c: V3, axis: V3, ref_: V3, r: (f64, f64), t0: f64, t1: f64, n: usize) -> Vec<V3> {
    let axis = axis.unit();
    let u = (ref_ - axis * axis.dot(ref_)).unit();
    let vv = axis.cross(u);
    let (a, b) = r;
    linspace(t0, t1, n).map(|t| c + u * a * t.cos() + vv * b * t.sin()).collect::<Vec<_>>()
}

fn sand(r: f64, seed: u64) -> impl Prim {
    let (n1, n2) = (Noise2::new(3.4, seed), Noise2::new(0.9, seed + 1));
    let q = undead::spline(&TAIL[5..11], 6);
    let fn_ = move |p: V3| {
        let (x, y) = (p[0], p[1]);
        let s = (0.35 * x + 0.94 * y) / 1.9 + 0.55 * n1.at(x, y);
        let s = s - s.floor();
        let rip = if s < 0.68 { s / 0.68 } else { (1.0 - s) / 0.32 }; // asymmetric current ripples
        let h = 0.3 + 0.42 * rip * rip * (3.0 - 2.0 * rip) + 0.22 * n1.at(x * 0.7, y * 0.7) + 0.05 * n2.at(x, y);
        let d = q.iter().map(|c| (x - c[0]).hypot(y - c[1])).fold(f64::MAX, f64::min);
        let h = h + 0.5 * (-((d - 1.9) / 0.7).powi(2)).exp(); // sand pushed up along the tail
        let t = ((r - 1.1 - x.hypot(y)) / 1.6).clamp(0.0, 1.0);
        (p[2] - H - (-0.12 + (h + 0.12) * t * t * (3.0 - 2.0 * t))) * 0.75
    };
    Func(fn_, v(-r, -r, H - 0.6), v(r, r, H + 2.0))
}

/// A rayed fin: rays from roots to tips, webbed; the web's free edge dips between the rays.
fn fin(roots: &[V3], tips: &[V3], r_ray: f64, r_web: f64, scallop: f64) -> Vec<Op> {
    let k = 0.05;
    let mut ops = Vec::new();
    for (i, (a, b)) in roots.iter().copied().zip(tips.iter().copied()).enumerate() {
        ops.push(add(limbs::limb(&[a, (a + b) / 2.0, b], &[r_ray * 1.25, r_ray * 1.05, r_ray], 2), k));
        if i + 1 < roots.len() {
            let (a2, b2) = (roots[i + 1], tips[i + 1]);
            let m = (a + a2) / 2.0 * (1.0 - scallop) + (b + b2) / 2.0 * scallop;
            for t in [[a, a2, m], [a, m, a + (b - a) * 0.93], [a2, m, a2 + (b2 - a2) * 0.93]] {
                if (t[1] - t[0]).cross(t[2] - t[0]).len() > 0.001 {
                    ops.push(add(Slab(t, 2.0 * r_web), k));
                }
            }
        }
    }
    ops
}

fn anchor(cfg: &Cfg, f: &mut Field) {
    f.add(limbs::limb(&[CROWN, CROWN + (TOP - CROWN) * 0.5, TOP], &[1.0, 0.85, 0.72], 2), 0.1);
    // raised arm with a spade-shaped palm; the other one is under the sand
    let arm = vec![CROWN + v(0.0, 0.0, 0.1), at(3.0, 3.6, 0.7), at(4.6, 4.6, 2.4), at(5.2, 5.0, 4.6)];
    f.add(limbs::limb(&arm, &[1.0, 0.95, 0.78, 0.5], 6), 0.25);
    let d = (arm[3] - arm[2]).unit();
    let inn = d.cross((arm[3] - CROWN).cross(v(0.0, 0.0, 1.0)).unit()).unit();
    let m = M3([d.cross(inn).unit(), d, inn]);
    f.add(Ellipsoid(arm[2] + d * 1.1 + inn * 0.35, v(1.35, 1.75, fp(cfg, 0.5, 0.65)), m), 0.08);
    f.add(limbs::limb(&[at(-0.4, 1.2, 0.2), at(-2.4, 0.4, 0.5), at(-3.9, -0.2, -0.3)], &[0.95, 0.8, 0.6], 6), 0.25);
    // wooden stock, banded with iron, across the top of the shank
    let (c, ax) = (CROWN + (TOP - CROWN) * 0.86, v(0.22, 0.95, -0.12).unit());
    let ax = (ax - SHANK * ax.dot(SHANK)).unit();
    let b = M3([ax.cross(SHANK).unit(), ax, SHANK]);
    for (s, e) in [(-1.0, 4.1), (1.0, 4.1)] {
        f.add(limbs::limb(&[c, c + ax * s * e], &[1.05, 0.66], 1), 0.06);
        for t in [0.75, 2.5] {
            f.add(Ring(c + ax * s * t, ax.unit(), 1.02 - 0.09 * t, fp(cfg, 0.24, 0.34)), 0.04);
        }
        if !cfg.fdm {
            // wood grain
            for a in linspace(0.0, 2.0 * PI, 7).take(6).map(|w| w + 0.3) {
                let o = b.0[0] * a.cos() + b.0[2] * a.sin();
                f.sub(limbs::limb(&[c + ax * s * 1.1 + o * 1.0, c + ax * s * 2.1 + o * 0.9], &[0.1, 0.1], 1), 0.03);
                f.sub(limbs::limb(&[c + ax * s * 2.9 + o * 0.84, c + ax * s * 4.0 + o * 0.72], &[0.1, 0.1], 1), 0.03);
            }
        }
    }
    // ring, and the chain hanging down to the sand behind
    let r = fp(cfg, 0.36, 0.52);
    let rc = TOP + SHANK * 1.0;
    f.add(Sphere(TOP, 0.92), 0.1);
    f.add(limbs::limb(&ring(rc, b.0[1], SHANK, (1.25, 1.25), 0.0, 2.0 * PI, 25), &vec![r; 25], 1), 0.04);
    let path = undead::spline(
        &[
            rc + v(-0.95, 0.2, -0.5),
            at(-8.1, 6.4, 11.4),
            at(-8.2, 6.6, 7.0),
            at(-7.9, 6.6, 3.2),
            at(-7.4, 7.2, 1.0),
            at(-5.2, 8.7, 0.9),
            at(-2.4, 9.8, 0.9),
            at(0.4, 9.7, 0.7),
            at(2.4, 9.0, 0.3),
        ],
        12,
    );
    let p = path.clone();
    let l = common::arclen(&p);
    let at = |s: f64| V3(std::array::from_fn(|i| interp(s, &l, &p.iter().map(|r| r[i]).collect::<Vec<_>>())));
    let (step, mut i, mut s) = (fp(cfg, 1.62, 1.75), 0.0, 0.5);
    while s < l[l.len() - 1] - 0.5 {
        let (q, d_new) = (at(s), (at(s + 0.4) - at(s - 0.4)).unit());
        let d = d_new;
        let (u, vv, _) = frame(d, v(0.3, 1.0, 0.4));
        let side = if modulo(i, 2.0) != 0.0 { u } else { vv };
        f.add(limbs::limb(&ring(q, d.cross(side), d, (1.12, 0.68), 0.0, 2.0 * PI, 17), &vec![r * 0.92; 17], 1), 0.05);
        s += step;
        i += 1.0;
    }
}

/// Rows of overlapping scales, each tilted so that its tip stands over the next row.
fn scales(cfg: &Cfg, f: &mut Field, cc: &[V3], tr: &[f64], s0: f64, s1: f64, mut ref_: V3) {
    let l = common::arclen(cc);
    let at = |s: f64| V3(std::array::from_fn(|i| interp(s, &l, &cc.iter().map(|r| r[i]).collect::<Vec<_>>())));
    let (mut s, mut row) = (s0, 0.0);
    while s < s1 {
        let (c, d) = (at(s), (at(s + 0.3) - at(s - 0.3)).unit());
        ref_ = (ref_ - d * ref_.dot(d)).unit();
        let vv = d.cross(ref_);
        let r = interp(s, &l, tr);
        let w = fp(cfg, 0.47, 0.6).max(0.29 * r + 0.1);
        let m = 6.max((2.0 * PI * r / (1.6 * w)).round_ties_even() as usize);
        for j in 0..m {
            let a = 2.0 * PI * (j as f64 + 0.5 * modulo(row, 2.0)) / m as f64;
            let nr = ref_ * a.cos() + vv * a.sin();
            let y = (d * 0.97 + nr * 0.25).unit();
            let z = (nr - y * nr.dot(y)).unit();
            f.add(Ellipsoid(c + nr * (r + 0.02), v(w, w * 1.15, fp(cfg, 0.29, 0.34)), M3([y.cross(z), y, z])), 0.04);
        }
        s += w * 1.15;
        row += 1.0;
    }
}

fn tail(cfg: &Cfg, f: &mut Field) {
    let cc = undead::spline(&TAIL, 8);
    let tr = linspace(0.0, 1.0, cc.len())
        .map(|t| interp(t, &linspace(0.0, 1.0, TAIL_R.len()).collect::<Vec<_>>(), &TAIL_R))
        .collect::<Vec<_>>();
    for q in (0..cc.len() - 1).step_by(16) {
        let e = (q + 16).min(cc.len() - 1);
        f.add(limbs::limb(&cc[q..e + 1], &tr[q..e + 1], 1), 0.05);
    }
    let l = common::arclen(&cc);
    scales(cfg, f, &cc, &tr, 0.75, l[l.len() - 1] - 0.4, v(1.0, 0.0, 0.0));
    let (r, w) = (fp(cfg, 0.34, 0.52), fp(cfg, 0.31, 0.5));
    let fin_along = |f: &mut Field, u0: f64, u1: f64, n: usize, height: f64, out: &dyn Fn(V3) -> V3| {
        let (mut roots, mut tips) = (vec![], vec![]);
        for u in linspace(u0, u1, n) {
            let i = (u * (cc.len() as f64 - 2.0)) as usize;
            let d = (cc[i + 1] - cc[i]).unit();
            let o = (out(cc[i]) - d * out(cc[i]).dot(d)).unit();
            roots.push(cc[i] + o * tr[i] * 0.8);
            tips.push(cc[i] + o * (tr[i] + height * (PI * (0.16 + 0.8 * (u - u0) / (u1 - u0))).sin().powf(0.8)) + d * 0.9);
        }
        f.apply_ops(&fin(&roots, &tips, r, w, 0.8));
    };
    let up = |c: V3| v(c[0] * 0.05, c[1] * 0.05, 1.0).unit();
    fin_along(f, 0.5, 0.8, fp(cfg, 10.0, 8.0) as usize, 1.7, &up);
    for sx in [-1.0, 1.0] {
        // hip fins
        let o = at(0.4 + sx * 2.1, 0.5, 10.0);
        let roots = (0..5).map(|i| o + v(0.0, 0.15 * i as f64, -0.42 * i as f64)).collect::<Vec<_>>();
        let tips = [(1.8, 0.7, 0.5), (2.5, 1.1, -0.7), (2.5, 1.4, -2.0), (1.9, 1.5, -3.1), (1.0, 1.4, -3.8)]
            .into_iter()
            .map(|(x, y, z)| o + v(sx * x, y, z))
            .collect::<Vec<_>>();
        f.apply_ops(&fin(&roots, &tips, r, w, 0.8));
    }
    let (e, u) = (cc[cc.len() - 1], (cc[cc.len() - 1] - cc[cc.len() - 5]).unit()); // fluke
    let ac = v(0.55, -0.83, 0.0).unit();
    let bk = ac.cross(u).unit();
    for sg in [-1.0, 1.0] {
        let (mut roots, mut tips) = (vec![], vec![]);
        for (j, (an, ln)) in [(7.0_f64, 2.1), (22.0, 3.2), (37.0, 4.3), (52.0, 4.8), (68.0, 4.1)].into_iter().enumerate() {
            let an = an.to_radians();
            roots.push(e - u * 0.1 + ac * sg * 0.09 * j as f64);
            tips.push(e + (u * an.cos() + ac * sg * an.sin()) * ln + bk * sg * 0.9 * (ln / 4.8).powi(2));
        }
        f.apply_ops(&fin(&roots, &tips, fp(cfg, 0.36, 0.52), fp(cfg, 0.33, 0.5), 0.86));
    }
    f.add(Ellipsoid(e, v(0.9, 0.8, 0.9), M3::ID), 0.2);
}

fn amphora(cfg: &Cfg, f: &mut Field) {
    let c = at(0.9, -7.7, 1.75);
    let d = v(0.97, 0.16, 0.1).unit();
    let q = |t: f64| c + d * t;
    f.add(
        limbs::limb(&[q(-4.2), q(-3.4), q(-1.6), q(0.4), q(1.8), q(2.7), q(3.7)], &[0.55, 0.85, 1.65, 2.0, 1.6, 0.98, 0.95], 5),
        0.1,
    );
    f.add(Ring(q(3.75), d.unit(), 1.05, fp(cfg, 0.36, 0.5)), 0.06);
    for (t, r) in [(1.25, 1.84), (-0.7, 1.91)] {
        f.add(Ring(q(t), d.unit(), r, fp(cfg, 0.2, 0.3)), 0.05);
    }
    let side = d.cross(v(0.0, 0.0, 1.0)).unit();
    for s in [-1.0, 1.0] {
        // handles from the neck to the shoulder
        let o = (side * s + v(0.0, 0.0, 0.75)).unit();
        f.add(
            limbs::limb(
                &[q(3.2) + o * 0.9, q(3.0) + o * 1.75, q(2.1) + o * 2.1, q(1.3) + o * 1.65],
                &vec![fp(cfg, 0.36, 0.52); 4],
                6,
            ),
            0.08,
        );
    }
    // hole knocked in the front, with a jagged edge
    let o = (side + v(0.0, 0.0, 0.55)).unit();
    let h = q(-0.1) + o * 2.0;
    let (e1, e2, _) = frame(o, UP);
    f.sub(Ellipsoid(h, v(0.95, 0.95, 0.95), M3::ID), 0.04);
    for a in [0.4_f64, 1.9, 3.1, 4.4, 5.4] {
        let w = e1 * a.cos() + e2 * a.sin();
        f.sub(Cone(h + w * 0.5, h + w * 1.35, 0.42, 0.14), 0.03);
    }
    for (x, y, a) in [(-1.9, -10.0, 20.0), (3.4, -10.2, -35.0)] {
        // shards
        f.add(Cuboid(at(x, y, 0.75), v(0.85, 0.6, fp(cfg, 0.32, 0.5)), 0.15, rot(14.0, -10.0, a)), 0.06);
    }
}

fn moray(cfg: &Cfg, f: &mut Field) {
    let q = undead::spline(&EEL, 8);
    let rr = linspace(0.0, 1.0, q.len())
        .map(|t| interp(t, &[0.0, 0.3, 0.7, 0.9, 1.0], &[0.8, 0.95, 1.1, 1.2, 1.1]))
        .collect::<Vec<_>>();
    f.add(limbs::limb(&q, &rr, 1), 0.08);
    // dorsal fin, one frill along the outside of the curve
    let mid = at(6.6, -6.6, 5.0);
    let (mut roots, mut tips) = (vec![], vec![]);
    for i in linspace(12.0, q.len() as f64 - 4.0, fp(cfg, 13.0, 9.0) as usize).collect::<Vec<_>>().into_iter() {
        let d = (q[(i + 1.0) as usize] - q[i as usize]).unit();
        let o = q[i as usize] - mid;
        let o = (o - d * o.dot(d)).unit();
        roots.push(q[i as usize] + o * rr[i as usize] * 0.8);
        tips.push(q[i as usize] + o * (rr[i as usize] + 0.75) - d * 0.25);
    }
    f.apply_ops(&fin(&roots, &tips, fp(cfg, 0.32, 0.5), fp(cfg, 0.31, 0.5), 0.9));
    if !cfg.fdm {
        // spotted skin: shallow pits in staggered rings
        for (j, i) in (9..q.len() - 3).step_by(2).enumerate() {
            let (u, vv, _) = frame(q[i + 1] - q[i], UP);
            for t in 0..6 {
                let a = 2.0 * PI * (t as f64 + 0.5 * (j % 2) as f64) / 6.0;
                f.sub(Sphere(q[i] + (u * a.cos() + vv * a.sin()) * (rr[i] + 0.12), 0.26), 0.08);
            }
        }
    }
    // head: domed skull, jaws gaping 50 degrees, needle teeth
    let w = EEL_D.cross(v(0.0, 0.0, 1.0)).unit();
    let m = M3([w, EEL_D, w.cross(EEL_D)]);
    let e = Local { c: q[q.len() - 1] + EEL_D * 0.2, r: m, s: 1.0 };
    f.add(e.ball(v(0.0, 0.1, 0.35), v(1.12, 1.5, 1.2)), 0.25);
    let th = 26.0_f64.to_radians();
    let (up, lo) = (v(0.0, th.cos(), th.sin()), v(0.0, th.cos(), -th.sin()));
    let n = v(0.0, -th.sin(), th.cos());
    f.add(e.cone(v(0.0, 0.5, 0.55), v(0.0, 0.5, 0.4) + up * 2.5, 0.92, 0.5), 0.2);
    f.add(e.cone(v(0.0, 0.4, -0.5), v(0.0, 0.4, -0.4) + lo * 2.2, 0.78, 0.45), 0.2);
    f.sub(e.cone(v(0.0, 1.1, 0.0), v(0.0, 3.6, 0.0), 0.36, 0.75), 0.12);
    if !cfg.fdm {
        for s in [-1.0, 1.0] {
            for t in [1.2, 1.75, 2.3] {
                let p = v(s * (0.62 - 0.16 * t), 0.5, 0.3) + up * t;
                f.add(e.cone(p, p - n * 0.72, 0.24, 0.12), 0.04);
                let p = v(s * (0.55 - 0.14 * t), 0.4, -0.3) + lo * (t - 0.2);
                f.add(e.cone(p, p + v(0.0, 0.25, 0.62), 0.24, 0.12), 0.04);
            }
        }
    }
    for s in [-1.0, 1.0] {
        f.add(e.sphere(v(s * 0.72, 1.15, 1.35), 0.34), 0.06);
        if !cfg.fdm {
            f.sub(e.sphere(v(s * 1.04, 1.3, 1.45), 0.13), 0.03);
            f.sub(e.sphere(v(s * 1.15, -1.1, 0.1), 0.24), 0.06); // gill hole
        }
    }
}

fn body_ops(cfg: &Cfg) -> Vec<Op> {
    let l = *T;
    let mut ops = vec![
        add(
            limbs::limb(
                &[at(0.3, 0.4, 9.6), l.p(v(0.0, 0.0, 0.6)), l.p(v(0.0, -0.1, 2.6)), l.p(v(0.0, 0.0, 4.4))],
                &[2.3, 2.05, 1.75, 1.9],
                6,
            ),
            0.0,
        ),
        add(l.ball(v(0.0, 0.05, 5.3), v(2.65, 1.75, 2.2)), 0.6),
        add(l.cone(v(-2.3, 0.15, 6.9), v(2.3, 0.15, 6.9), 1.0, 1.0), 0.6),
        add(l.cone(v(0.0, 0.25, 7.0), v(0.2, -0.3, 9.6), 1.35, 1.05), 0.5),
    ];
    for s in [-1.0, 1.0] {
        // chest
        // back muscle
        // trapezius
        ops.push(add(l.ell(v(s * 1.2, -1.2, 5.75), v(1.3, 0.8, 0.95), rot(0.0, 0.0, s * 14.0)), 0.18));
        ops.push(add(l.ell(v(s * 1.95, 0.7, 4.7), v(0.95, 1.15, 2.1), rot(0.0, s * 12.0, 0.0)), 0.35));
        ops.push(add(l.cone(v(s * 0.5, 0.45, 9.0), v(s * 2.5, 0.35, 7.5), 0.55, 0.65), 0.45));
        for (z, w) in [(1.35, 0.5), (2.45, 0.54), (3.55, 0.56)] {
            ops.push(add(l.ball(v(s * 0.6, -1.5 - 0.03 * z, z), v(w, 0.42, 0.5)), 0.12));
        }
        for i in 0..3 {
            // ribs and serratus
            ops.push(add(
                l.cone(v(s * 1.55, -1.25, 4.35 - 0.7 * i as f64), v(s * 2.15, -0.45, 4.75 - 0.7 * i as f64), 0.24, 0.3),
                0.15,
            ));
        }
        if !cfg.fdm {
            for i in 0..3 {
                // gill slits on the neck
                ops.push(sub(
                    l.cone(v(s * 1.12, -0.75, 8.75 - 0.36 * i as f64), v(s * 1.35, 0.15, 8.95 - 0.36 * i as f64), 0.1, 0.1),
                    0.05,
                ));
            }
        }
    }
    ops.push(sub(l.cone(v(0.0, -2.2, 6.4), v(0.0, -2.05, 1.0), 0.17, 0.17), 0.2));
    ops.push(sub(l.sphere(v(0.0, -1.98, 1.85), 0.17), 0.1));
    ops.push(sub(l.cone(v(0.0, 1.95, 7.0), v(0.0, 2.1, 1.0), 0.22, 0.22), 0.35));
    ops
}

fn arm_ops(cfg: &Cfg) -> Vec<Op> {
    let mut ops: Vec<Op> = Vec::new();
    for (s, pole) in [(-1.0, v(-0.75, 0.75, -0.35)), (1.0, v(0.95, 0.1, -0.5))] {
        let ss = T.p(v(s * 3.0, 0.1, 6.75));
        let (e, w) = place::two_bone(ss, HAND[s], 4.5, 4.7, pole);
        let (b, d) = ((e - ss).unit(), (w - e).unit());
        let w = w - d * 1.0;
        let (f, inn) = (place::frame(b, UP), ((ss - e).unit() + d).unit());
        ops.push(add(Ellipsoid(ss + b * 0.4, v(1.35, 1.35, 1.7), f), 0.35));
        ops.push(add(Cone(ss, e, 1.05, 0.76), 0.3));
        ops.push(add(Ellipsoid(ss + b * 2.5 + inn * 0.4, v(0.85, 0.85, 1.35), f), 0.15));
        ops.push(add(Ellipsoid(ss + b * 2.3 - inn * 0.4, v(0.8, 0.8, 1.45), f), 0.15));
        ops.push(add(Sphere(e - inn * 0.1, 0.76), 0.15));
        ops.push(add(Cone(e, w, 0.8, 0.52), 0.15));
        ops.push(add(Ellipsoid(e + d * 1.3 + inn * 0.12, v(0.95, 0.88, 1.4), place::frame(d, UP)), 0.2));
        ops.push(add(Cone(w, HAND[s] - d * 0.3, 0.52, 0.55), 0.12));
        for t in (if !cfg.fdm { vec![0.15, 0.6] } else { vec![0.35] }).into_iter() {
            // cord bracelet
            ops.push(add(Ring(w - d * t, d.unit(), 0.56, fp(cfg, 0.24, 0.36)), 0.04));
        }
        let o = (d.cross(inn) * 0.3 - inn).unit(); // forearm fin off the outside of the arm
        let o = (o - d * o.dot(d)).unit();
        let n = (w - e).len();
        let roots = [0.05, 0.28, 0.5, 0.7].into_iter().map(|t| e + d * n * t + o * 0.35).collect::<Vec<_>>();
        let tips = [(0.0, 1.7), (0.22, 2.1), (0.45, 1.8), (0.68, 1.25)]
            .into_iter()
            .map(|(t, ln)| e + d * n * t + o * ln - d * 0.8)
            .collect::<Vec<_>>();
        ops.extend(fin(&roots, &tips, fp(cfg, 0.32, 0.5), fp(cfg, 0.3, 0.5), 0.78));
        ops.extend(human::grip_ops(cfg, HAND[s], AIM, (w - HAND[s]).unit(), cfg.r_haft(0.45), 1.0, 1.0, 245.0, true));
    }
    ops
}

fn trident_ops(cfg: &Cfg) -> Vec<Op> {
    let r = cfg.r_haft(0.45);
    let (a, b) = (HAND[-1.0] - AIM * 4.6, HAND[1.0] + AIM * 2.7);
    let up = (v(0.0, 0.0, 1.0) - AIM * AIM[2]).unit();
    let mut ops = vec![
        add(Cone(a, b, r, r), 0.03),
        add(limbs::limb(&[a - AIM * 0.9, a - AIM * 0.3, a + AIM * 0.3], &[0.32, 0.72, 0.5], 6), 0.05),
    ];
    for t in (if !cfg.fdm { vec![0.0, 0.5, 1.0] } else { vec![0.2] }).into_iter() {
        ops.push(add(Ring(b - AIM * (0.5 + t), AIM.unit(), r + 0.02, fp(cfg, 0.22, 0.3)), 0.04));
    }
    ops.push(add(Sphere(b, 0.75), 0.1));
    let rt = fp(cfg, 0.4, 0.54);
    for s in [-1.0, 1.0] {
        // outer tines curve out of the socket
        ops.push(add(
            limbs::limb(
                &[b, b + up * s * 1.0 + AIM * 0.15, b + up * s * 1.6 + AIM * 1.1, b + up * s * 1.6 + AIM * 3.1],
                &[0.55, 0.5, rt * 1.05, rt * 0.85],
                6,
            ),
            0.08,
        ));
        let q = b + up * s * 1.6 + AIM * 3.2;
        ops.push(add(Cone(q - AIM * 0.7 - up * s * 0.1, q + AIM * 0.6, rt * 1.3, fp(cfg, 0.2, 0.5)), 0.05));
        ops.push(add(Cone(q - AIM * 0.2, q - AIM * 1.0 - up * s * 0.6, rt, fp(cfg, 0.3, 0.5)), 0.05)); // barb
    }
    let q = b + AIM * 4.0;
    ops.push(add(Cone(b, q, 0.48, rt), 0.05));
    ops.push(add(Cone(q - AIM * 0.7, q + AIM * 0.8, rt * 1.4, fp(cfg, 0.2, 0.5)), 0.05));
    ops.extend(
        [-1.0, 1.0].into_iter().map(|s| add(Cone(q - AIM * 0.2, q - AIM * 1.0 + up * s * 0.62, rt, fp(cfg, 0.3, 0.5)), 0.05)),
    );
    ops
}

/// Pauldron, its strap, the girdle with its fronds, the knife.
fn gear(cfg: &Cfg, g: &mut Field) {
    let mut pts: Vec<V3> = Vec::new();
    for (q, d) in [
        (v(1.9, 0.0, 7.0), v(0.1, -1.0, 0.4)),
        (v(1.2, 0.0, 6.2), v(0.0, -1.0, 0.0)),
        (v(0.2, 0.0, 5.2), v(0.0, -1.0, 0.0)),
        (v(-0.8, 0.0, 4.2), v(-0.2, -1.0, 0.0)),
        (v(-1.0, 0.0, 3.6), v(-1.0, -0.6, 0.0)),
        (v(-1.0, 0.0, 3.5), v(-1.0, 0.4, 0.0)),
        (v(-0.6, 0.0, 4.0), v(-0.3, 1.0, 0.0)),
        (v(0.4, 0.0, 5.2), v(0.0, 1.0, 0.0)),
        (v(1.4, 0.0, 6.4), v(0.0, 1.0, 0.0)),
        (v(1.9, 0.0, 7.0), v(0.1, 1.0, 0.5)),
    ] {
        if let Some(p) = g.surface_point(T.p(q), T.r * d.unit(), 3.6) {
            pts.push(p);
        }
    }
    g.add(limbs::limb(&pts, &vec![fp(cfg, 0.3, 0.42); pts.len()], 6), 0.05);
    // scallop pauldron over the left shoulder: ribs fan out from the hinge at the neck
    let c = T.p(v(3.2, 0.0, 7.0));
    let n = (T.r * v(0.62, -0.25, 0.75)).unit();
    let y = (T.r * v(0.75, -0.1, -0.65)).unit();
    let x = y.cross(n);
    let m = M3([x, y, n]);
    let ss = Local { c: c + n * 0.35, r: m, s: 1.0 };
    let rad = v(1.95, 1.8, 1.35);
    g.add(ss.ball(v(0.0, 0.0, 0.0), rad), 0.05);
    let h = v(0.0, -1.55, 0.35);
    for a in linspace(-62.0, 62.0, fp(cfg, 9.0, 5.0) as usize).map(|t| t.to_radians()) {
        let mut q: Vec<V3> = Vec::new();
        for t in linspace(0.3, 3.35, 8) {
            let p = [a.sin() * t, h[1] + a.cos() * t];
            let e = 1.0 - (p[0] / rad[0]).powi(2) - (p[1] / rad[1]).powi(2);
            if e > 0.02 {
                q.push(ss.p(v(p[0], p[1], rad[2] * e.sqrt())));
            }
        }
        if q.len() > 2 {
            g.add(limbs::limb(&q, &[0.14, fp(cfg, 0.26, 0.4)], 3), 0.05);
        }
    }
    g.add(ss.cone(v(-0.75, -1.5, 0.75), v(0.75, -1.5, 0.75), fp(cfg, 0.34, 0.5), fp(cfg, 0.34, 0.5)), 0.08);
    // girdle: twisted kelp cord
    let (gc, ga) = (at(0.22, 0.45, 11.0), v(0.0, 0.05, 1.0).unit());
    for j in [0.0, 1.0] {
        let base = ring(gc, ga, v(0.0, -1.0, 0.0), (2.42, 2.42), 0.0, 2.0 * PI, 61);
        pts = vec![];
        for (i, p) in base.iter().copied().enumerate() {
            let t = 2.0 * PI * i as f64 / 60.0;
            let o = (p - gc).unit();
            pts.push(p + o * 0.2 * (9.0 * t + j * PI).cos() + ga * 0.24 * (9.0 * t + j * PI).sin());
        }
        g.add(limbs::limb(&pts, &vec![fp(cfg, 0.34, 0.42); 2], 1), 0.06);
    }
    for (t, ln) in [(-0.75_f64, 2.5), (-0.3, 3.4), (0.15, 2.7), (0.6, 3.1), (2.4, 2.8), (3.0, 3.5), (3.6, 2.6)] {
        // fronds
        let o = v(t.sin(), -t.cos(), 0.0);
        let sd = v(t.cos(), t.sin(), 0.0);
        let q = [
            gc + o * 2.4,
            gc + o * 2.75 + sd * 0.2 - v(0.0, 0.0, 0.35 * ln),
            gc + o * 2.65 - sd * 0.2 - v(0.0, 0.0, 0.7 * ln),
            gc + o * 2.75 + sd * 0.25 - v(0.0, 0.0, ln),
        ];
        g.add(limbs::limb(&q, &[0.34, fp(cfg, 0.46, 0.56), 0.5, fp(cfg, 0.3, 0.5)], 5), 0.05);
    }
    let sc = gc + v(0.15, -2.75, -0.1); // scallop clasp
    g.add(Ellipsoid(sc, v(0.8, 0.42, 0.75), M3::ID), 0.05);
    for a in [-0.8_f64, -0.27, 0.27, 0.8] {
        g.add(
            Cone(sc + v(0.0, -0.38, -0.45), sc + v(a.sin() * 0.75, -0.2, -0.45 + a.cos() * 1.05), 0.12, fp(cfg, 0.2, 0.28)),
            0.03,
        );
    }
    // bone knife through the girdle at the right hip
    let (k0, kd) = (gc + v(-1.7, -1.95, 0.3), v(-0.35, -0.25, 1.0).unit());
    g.add(limbs::limb(&[k0 - kd * 2.3, k0 - kd * 0.4, k0], &[fp(cfg, 0.3, 0.5), 0.5, 0.42], 6), 0.05);
    g.add(limbs::limb(&[k0, k0 + kd * 1.4], &[0.4, 0.36], 1), 0.04);
    for s in [-1.0, 1.0] {
        g.add(Sphere(k0 + kd * 1.6 + v(s * 0.28, -s * 0.2, 0.0), 0.4), 0.05);
    }
}

fn head(cfg: &Cfg, g: &mut Field) -> f64 {
    let l = Local { c: HEAD_C, r: HEAD_R, s: HS };
    let (body, det) =
        bandit::head_ops(cfg, &Joints { hs: HS, head: HEAD_C, rh: HEAD_R, ..Joints::default() }, false, false, 1.1, 0.0, false);
    g.apply_ops(&{
        let mut all: Vec<Op> = body;
        all.extend(det);
        all
    });
    for s in [-1.0, 1.0] {
        // scowl
        g.add(
            limbs::limb(
                &[l.p(v(s * 0.2, -2.32, 0.36)), l.p(v(s * 0.75, -2.24, 0.72)), l.p(v(s * 1.3, -1.72, 0.62))],
                &[cfg.r_feature(0.3), cfg.r_feature(0.3), 0.2],
                6,
            ),
            0.08,
        );
        let roots = (0..4).map(|i| l.p(v(s * 1.7, 0.0 + 0.14 * i as f64, 0.75 - 0.42 * i as f64))).collect::<Vec<_>>(); // fin ears
        let tips = [(2.6, 1.1, 2.3), (3.2, 1.5, 1.05), (3.1, 1.6, -0.2), (2.3, 1.3, -1.2)]
            .into_iter()
            .map(|(a, b, c)| l.p(v(s * a, b, c)))
            .collect::<Vec<_>>();
        g.apply_ops(&fin(&roots, &tips, fp(cfg, 0.32, 0.5), fp(cfg, 0.3, 0.5), 0.74));
        // moustache and forked beard
        g.add(
            limbs::limb(
                &[l.p(v(s * 0.12, -2.45, -1.12)), l.p(v(s * 0.75, -2.25, -1.35)), l.p(v(s * 1.05, -1.85, -2.2))],
                &[0.2, 0.3, 0.24],
                6,
            ),
            0.06,
        );
        for (x0, x1, z1, y1) in [(0.25, 0.4, -4.1, -2.75), (0.7, 0.95, -3.7, -2.4), (1.1, 1.35, -3.1, -1.7)] {
            g.add(
                limbs::limb(
                    &[
                        l.p(v(s * x0, -1.95 + 0.4 * x0, -1.85)),
                        l.p(v(s * (x0 + 0.15), -2.4 + 0.5 * x0, -2.8)),
                        l.p(v(s * x1, y1, z1)),
                    ],
                    &[0.42, 0.46, fp(cfg, 0.25, 0.5)],
                    6,
                ),
                0.1,
            );
        }
    }
    // wet locks: from the crest down behind the ears, streaming back past the shoulders
    let n = fp(cfg, 9.0, 7.0) as usize;
    for i in 0..n {
        let u = -1.0 + 2.0 * i as f64 / (n as f64 - 1.0);
        let a = 1.55 * u;
        let (x, y) = (1.85 * a.sin(), 0.35 + 2.0 * a.cos());
        let mut q = vec![
            l.p(v(x * 0.3, 0.3 + 0.4 * y, 1.95)),
            l.p(v(x * 0.95, 0.15 + 0.85 * y, 1.3)),
            l.p(v(x * 1.05, 0.2 + y, -0.3)),
            l.p(v(x * 0.95, 0.35 + y, -1.8)),
        ];
        let e = q[q.len() - 1];
        for t in [0.35, 0.7, 1.0] {
            let w = 0.3 * (5.0 * t + 1.9 * i as f64).sin();
            q.push(e + v(-1.3 * t * t + w, 1.2 * t + 0.3 * t * t * (i % 2) as f64, -3.1 * t + 0.35 * (i % 3) as f64 * t));
        }
        g.add(limbs::limb(&q, &[0.3, 0.5, 0.56, 0.6, 0.56, 0.48, fp(cfg, 0.3, 0.5)], 5), 0.08);
    }
    g.add(limbs::limb(&[l.p(v(0.0, 1.5, -0.4)), l.p(v(0.0, 2.0, -2.0)), l.p(v(0.0, 2.6, -4.0))], &[1.3, 1.1, 0.7], 6), 0.1);
    // crest from the brow over the crown to the nape
    let (mut roots, mut tips) = (vec![], vec![]);
    for (a, ln) in linspace(-52.0, 128.0, fp(cfg, 9.0, 7.0) as usize)
        .map(|b| b.to_radians())
        .zip(linspace(0.0, 1.0, fp(cfg, 9.0, 7.0) as usize).map(|b| interp(b, &[0.0, 0.35, 0.7, 1.0], &[1.0, 2.3, 2.2, 1.1])))
    {
        let o = v(0.0, a.sin(), a.cos());
        let b = v(0.0, 0.3, 0.2) + o.zip(v(0.0, 2.2, 2.15), |a, b| a * b) * 0.93;
        roots.push(l.p(b));
        tips.push(l.p(b + (o + v(0.0, 0.45, 0.1)).unit() * ln));
    }
    g.apply_ops(&fin(&roots, &tips, fp(cfg, 0.36, 0.52), fp(cfg, 0.33, 0.5), 0.8));
    l.p(v(0.0, 0.3, 2.35))[2] - H
}

fn shore(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let c = at(-9.3, 0.7, 0.7);
    for j in 0..5 {
        // starfish
        let a = 2.0 * PI * j as f64 / 5.0 + 0.5;
        let d = v(a.cos(), a.sin(), 0.0);
        f.add(limbs::limb(&[c + v(0.0, 0.0, 0.15), c + d * 0.9, c + d * 1.75 - v(0.0, 0.0, 0.25)], &[0.62, 0.52, 0.36], 3), 0.12);
    }
    for [x, y, r, h, ..] in [ROCKS.0, ROCKS.1] {
        // barnacles
        for i in 0..9 {
            let a = 2.0 * PI * i as f64 / 9.0 + rng.uniform(-0.2, 0.2);
            let d = v(a.cos(), a.sin(), 0.35);
            let from = at(x, y, rng.uniform(0.7, h * 0.7));
            if let Some(p) = f.surface_point(from, d, r * 1.4).filter(|p| p[0].hypot(p[1]) < 10.8) {
                let d = d.unit();
                f.add(limbs::limb(&[p - d * 0.2, p + d * 0.35], &[0.55, 0.42], 2), 0.05);
                if !cfg.fdm {
                    f.sub(Sphere(p + d * 0.75, 0.25), 0.03);
                }
            }
        }
    }
    let b = at(ROCKS.0[0], ROCKS.0[1], 2.3); // branching coral on the front rock
    for (a, ln, tw) in [(0.2_f64, 3.6, 0.5), (2.2, 3.0, -0.5), (4.1, 3.3, 0.6)] {
        let d = v(a.cos() * 0.45, a.sin() * 0.45, 1.0).unit();
        let sd = v(-a.sin(), a.cos(), 0.2);
        let r = fp(cfg, 0.42, 0.54);
        f.add(limbs::limb(&[b, b + d * ln * 0.5 + sd * 0.15, b + d * ln], &[0.62, 0.5, r], 6), 0.15);
        for (t, s) in [(0.5, 1.0), (0.72, -1.0)] {
            let p = b + d * ln * t;
            f.add(
                limbs::limb(&[p, p + sd * s * tw * 1.3 + d * 0.5, p + sd * s * tw * 1.7 + d * 1.2], &[0.45, r, r * 0.95], 6),
                0.08,
            );
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1691;
    let d = DIAM;
    let (rr, _, r_top) = base_dims(d);
    let mut rng = Rng::new(seed);
    let mut f = Field::new(v(-12.6, -12.6, H - 0.6), v(12.6, 12.6, H + 19.0), cfg.vox(0.142));
    for (i, [x, y, r, h, lx, ly]) in [ROCKS.0, ROCKS.1].into_iter().enumerate() {
        f.add(shard(&[x, y], H, r, h, &[lx, ly], seed + (7 * i) as u64, 5 + i, 0.25), 0.08);
    }
    f.add(sand(rr, seed + 90), 0.12);
    anchor(cfg, &mut f);
    tail(cfg, &mut f);
    amphora(cfg, &mut f);
    moray(cfg, &mut f);
    shore(cfg, &mut f, &mut rng);
    let mut g = Field::new(v(-12.2, -11.8, H + 5.6), v(12.2, 8.0, H + 27.5), cfg.vox(0.105));
    g.apply_ops(&{
        let mut all: Vec<Op> = body_ops(cfg);
        all.extend(arm_ops(cfg));
        all
    });
    gear(cfg, &mut g);
    g.apply_ops(&trident_ops(cfg));
    let head_top = head(cfg, &mut g);
    if cfg.fdm {
        f.map(|_, d| d.clamp(-1.0, 1.0));
        f.blur(0.8);
        f.map(|_, d| d - 0.1);
        g.map(|_, d| d.clamp(-1.0, 1.0));
        g.blur(0.5);
        g.map(|_, d| d - 0.05);
    }
    f.map(|p, dist| dist.max(H - 0.5 - p[2]));
    f.map(|p, dist| dist.max((p[0].powi(2) + p[1].powi(2)).sqrt() - (if p[2] < H + 0.4 { r_top - 0.2 } else { rr - 0.1 })));
    for q in [&mut f, &mut g] {
        q.fill_voids();
        q.map(|_, dist| if dist == 0.0 { 1e-4 } else { dist });
    }
    let m = f.to_solid()?.union(&g.to_solid()?);
    let mut out = bevel_base(d, cfg);
    for q in m.decompose() {
        let Some(b) = q.bounding_box() else { continue };
        if b.min()[2] < H - 0.05 {
            out = out.union(&q);
        } else if q.volume() > 0.02 {
            eprintln!("loose piece {:.2} {b:?}", q.volume());
        }
    }
    figure(out, &[("head_top", head_top)])
}

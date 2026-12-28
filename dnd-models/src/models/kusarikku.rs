//! Kusarikku (bull-man), Medium, 25 mm base: the bull-man of Mesopotamian myth, a protective spirit of doorways, locked
//! in the lion contest that Akkadian cylinder seals show him in.
use crate::bases::{Style, base_dims};
use crate::geom::{M3, Pair, V3, basis, linspace, rot, v};
use crate::kits::bull::{curl, rosette, standing_hoof};
use crate::kits::fur::{Cap, Coat, LockFur, fur_pass, paw_ops};
use crate::kits::limbs::{FlatCone, limb};
use crate::kits::monster::lion;
use crate::kits::monster::nemean_lion;
use crate::kits::monster::yokai;
use crate::kits::monster::yokai::lay;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Local, Op, Ring, Sphere, add, smax, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::LazyLock;

static PEL: LazyLock<Local> = LazyLock::new(|| Local { c: v(-4.7, 1.1, 10.9), r: rot(6.0, 0.0, 58.0), s: 1.0 });
static CH: LazyLock<Local> = LazyLock::new(|| Local { c: v(-3.9, 0.6, 15.9), r: rot(15.0, 4.0, 40.0), s: 1.0 });
static HD: LazyLock<Local> = LazyLock::new(|| Local { c: v(-3.0, -0.9, 22.5), r: rot(9.0, 7.0, 14.0), s: 1.04 });
static SH_R: LazyLock<V3> = LazyLock::new(|| CH.p(v(-3.3, 0.2, 2.4)));
const EL_R: V3 = v(-7.0, -5.5, 14.4);
const WR_R: V3 = v(-2.7, -6.0, 13.2);
static SH_L: LazyLock<V3> = LazyLock::new(|| CH.p(v(3.3, 0.2, 2.4)));
const EL_L: V3 = v(1.3, 4.2, 15.0);
const WR_L: V3 = v(1.7, 0.9, 15.3);
const L_PEL: V3 = v(7.4, 1.8, 6.4);
const L_CH: V3 = v(5.0, 1.0, 12.4);
static LH: LazyLock<Local> = LazyLock::new(|| Local { c: v(4.0, -0.7, 17.9), r: rot(-22.0, -8.0, -38.0), s: 1.12 });
const L_SH: V3 = v(4.5, -1.4, 12.6);
const L_EL: V3 = v(2.5, -4.4, 10.9);
const L_WR: V3 = v(-1.1, -6.0, 12.7);
static LEGS: LazyLock<Pair<(V3, V3, V3, V3, f64)>> = LazyLock::new(|| {
    Pair([
        (PEL.p(v(-1.5, 0.2, -0.3)), v(-4.6, -2.7, 7.0), v(-8.6, -2.6, 4.7), v(-7.7, -3.3, 2.35), 40.0),
        (PEL.p(v(1.5, 0.0, -0.3)), v(0.2, 2.1, 8.4), v(-1.4, 3.4, 4.6), v(-0.1, 2.5, 2.4), 62.0),
    ])
});
/// No fur: the skin everywhere else.
struct Skin;

impl Coat for Skin {
    fn caps(&self) -> &[Cap] {
        &[]
    }
    fn value(&self, _: V3) -> f64 {
        0.0
    }
}

fn trunk() -> Vec<Op> {
    let mut ops = Vec::new();
    let ee = |ops: &mut Vec<Op>, ll: &Local, c: V3, r: V3, k: f64, rr: M3| {
        ops.push(add(ll.ell(c, r, rr), k));
    };
    ee(&mut ops, &PEL, v(0.0, 0.2, 0.2), v(2.5, 2.0, 2.0), 0.0, M3::ID);
    ops.push(add(limb(&[PEL.p(v(0.0, 0.0, 0.6)), PEL.p(v(0.0, -0.1, 2.6)), CH.p(v(0.0, 0.1, -1.0))], &[2.1, 1.95, 2.1], 5), 0.9));
    ee(&mut ops, &CH, v(0.0, 0.1, 0.3), v(2.95, 1.95, 2.7), 0.9, M3::ID);
    ee(&mut ops, &CH, v(0.0, 0.5, 2.4), v(3.3, 1.35, 1.25), 0.8, M3::ID);
    ops.push(add(limb(&[CH.p(v(0.0, 0.7, 2.2)), CH.p(v(0.0, 0.1, 4.0)), HD.p(v(0.0, 0.7, -0.8))], &[1.8, 1.5, 1.35], 5), 0.7));
    for sx in [-1.0, 1.0] {
        ee(&mut ops, &CH, v(sx * 1.5, -1.2, 1.6), v(1.62, 0.85, 1.15), 0.3, rot(-14.0, sx * 16.0, 0.0)); // pectoral
        ee(&mut ops, &CH, v(sx * 2.35, 0.4, -0.4), v(0.9, 1.3, 2.3), 0.45, rot(0.0, sx * 12.0, 0.0)); // flank
        ee(&mut ops, &CH, v(sx * 1.6, 1.5, 1.0), v(1.1, 0.65, 1.6), 0.3, rot(0.0, sx * 18.0, 0.0)); // shoulder blade
        ee(&mut ops, &CH, v(sx * 0.8, 1.35, -2.2), v(0.75, 0.6, 2.4), 0.45, M3::ID); // along the spine
        ops.push(add(
            limb(&[CH.p(v(sx * 0.7, 0.6, 4.1)), CH.p(v(sx * 2.0, 0.5, 3.2)), CH.p(v(sx * 3.3, 0.3, 2.6))], &[0.8, 0.9, 0.8], 5),
            0.45,
        ));
    }
    ops
}

/// Belly muscles and the saw-tooth muscles of the flank, seated on the finished trunk.
fn belly(f: &mut Field) {
    let mut todo = Vec::new();
    for sx in [-1.0, 1.0] {
        for (z, _) in [(-0.75, 0.8), (-1.8, 0.78), (-2.85, 0.72)] {
            todo.push((v(sx * 0.72, 0.0, z), v(0.0, -1.0, 0.0), v(0.72, 0.42, 0.52), 0.16));
        }
        for i in 0..4 {
            todo.push((v(0.0, 0.0, 0.35 - 0.72 * i as f64), v(sx, -0.62 + 0.05 * i as f64, 0.0), v(0.42, 0.75, 0.27), 0.18));
        }
    }
    let seats = todo
        .iter()
        .copied()
        .map(|(c, d, rad, k)| (f.surface_point(CH.p(c), CH.r * (d).unit(), 4.0), CH.r * (d).unit(), rad, k))
        .collect::<Vec<_>>();
    for (p, d, rad, k) in seats.iter().copied() {
        let Some(p) = p else { continue };
        let up = CH.r * v(0.0, 0.0, 1.0);
        let mm = basis(up, d);
        if rad[1] > 0.5 {
            // slanting down and forward
            let a = up.cross(d);
            let a = a * (if CH.r.inv(a)[1] < 0.0 { 1.0 } else { -1.0 });
            f.add(limb(&[p - a * 0.55 + up * 0.3 - d * 0.12, p + a * 0.45 - up * 0.2 - d * 0.14], &[0.3, 0.34], 3), k);
        } else {
            f.add(Ellipsoid(p - d * 0.2, rad, mm), k);
        }
    }
}

fn arm(sh: V3, el: V3, wr: V3) -> Vec<Op> {
    let (u, vv) = ((el - sh).unit(), (wr - el).unit());
    let out = u.cross(vv).unit();
    let front = out.cross(u).unit();
    vec![
        add(Ellipsoid(sh + u * 0.5, v(1.35, 1.4, 1.85), basis(u, front)), 0.35),
        add(limb(&[sh, el], &[1.05, 0.76], 5), 0.4),
        add(Ellipsoid(sh + (el - sh) * 0.6 + front * 0.42, v(0.82, 0.82, 1.45), basis(u, front)), 0.18),
        add(Ellipsoid(sh + (el - sh) * 0.55 - front * 0.45, v(0.8, 0.7, 1.65), basis(u, front)), 0.2),
        add(Sphere(el - front * 0.12, 0.74), 0.2),
        add(limb(&[el, el + (wr - el) * 0.35, wr], &[0.8, 0.95, 0.6], 5), 0.3),
        add(Ellipsoid(el + vv * 1.3 + out * 0.3, v(0.78, 0.86, 1.45), basis(vv, front)), 0.2),
        add(Ellipsoid(el + vv * 1.4 - out * 0.38, v(0.6, 0.7, 1.4), basis(vv, front)), 0.2),
    ]
}

/// Radius at the point of a lock.
fn point(cfg: &Cfg) -> f64 {
    cfg.pick(0.31, 0.58)
}

fn bull_leg(hp: V3, st: V3, hk: V3, fl: V3) -> Vec<Op> {
    let (t, s) = ((st - hp).unit(), (hk - st).unit());
    let back = t.cross(s).cross(t).unit();
    let c = (fl - hk).unit();
    vec![
        add(limb(&[hp, (hp + st) / 2.0, st], &[2.1, 1.95, 1.2], 5), 0.6),
        add(Ellipsoid(hp * 0.55 + st * 0.45 + back * 0.55, v(1.55, 1.75, 2.7), basis(t, back)), 0.5),
        add(Sphere(st, 1.12), 0.3),
        add(limb(&[st, st * 0.6 + hk * 0.4, hk], &[1.2, 1.15, 0.72], 5), 0.4),
        add(Ellipsoid(st * 0.65 + hk * 0.35 - t * 0.1, v(0.85, 1.0, 1.6), basis(s, back)), 0.3),
        add(Sphere(hk - c * 0.25, 0.8), 0.2),
        add(limb(&[hk, fl], &[0.68, 0.6], 5), 0.3),
        add(Sphere(fl, 0.78), 0.25),
    ]
}

/// A fist round a limb of radius r at c: `palm` points from the palm to the limb, the fingers stack along `axis`.
fn wrap_hand(cfg: &Cfg, f: &mut Field, c: V3, axis: V3, palm: V3, r: f64, wr: V3, n: usize, thumb: f64) {
    let axis = axis.unit();
    let palm = (palm - axis * palm.dot(axis)).unit();
    let side = axis.cross(palm);
    let o = c - palm * (r + 0.35);
    f.add(limb(&[wr, o], &[0.6, 0.66], 2), 0.2);
    f.add(Ellipsoid(o, v(0.55, 1.05, 0.95), M3([palm, axis, palm.cross(axis)])), 0.2);
    let at = |a: f64, h: f64, e: f64| c + (-palm * a.cos() + side * a.sin()) * (r + e) + axis * h;
    for i in 0..n {
        let h = (i as f64 - (n as f64 - 1.0) / 2.0) * 0.55;
        f.add(
            limb(
                &[20.0_f64, 55.0, 85.0, 115.0, 165.0]
                    .into_iter()
                    .map(|a| at(a.to_radians(), h, 0.16 + (if [55.0, 115.0].contains(&a) { 0.08 } else { 0.0 })))
                    .collect::<Vec<_>>(),
                &[cfg.r_feature(0.33), cfg.r_feature(0.33), cfg.r_feature(0.31), cfg.r_feature(0.31), cfg.r_feature(0.27)],
                3,
            ),
            0.05,
        );
    }
    for (h, e) in [(0.95 * thumb, 0.2)] {
        f.add(
            limb(
                &[[10.0, 0.8], [50.0, 1.0], [100.0, 0.75]]
                    .into_iter()
                    .map(|[a, g]| at((-a as f64).to_radians(), h * g, e))
                    .collect::<Vec<_>>(),
                &[0.4, cfg.r_feature(0.35), cfg.r_feature(0.28)],
                3,
            ),
            0.08,
        );
    }
}

/// His left hand sunk in the mane under the lion's jaw, fingers spread round the near side of its throat.
fn throat_hand(cfg: &Cfg, f: &mut Field) {
    let o = v(4.6, 0.3, 15.2);
    let at = |a: f64, z: f64, e: f64| {
        f.surface_point(o + v(0.0, 0.0, z), v(-a.to_radians().cos(), -a.to_radians().sin(), 0.0), 4.5).expect("the throat")
            + v(-a.to_radians().cos(), -a.to_radians().sin(), 0.0) * e
    };
    let palm = at(-8.0, 0.0, 0.3);
    let fingers = [[0.75, 0.12], [0.22, 0.0], [-0.32, -0.08], [-0.85, -0.2]]
        .into_iter()
        .map(|[z0, dz]| {
            [[4.0, 0.35], [22.0, 0.42], [39.0, 0.3], [54.0, 0.02]]
                .into_iter()
                .enumerate()
                .map(|(i, [a, e])| at(a, z0 + dz * i as f64, e))
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    let thumb = [v(-8.0, 0.6, 0.3), v(2.0, 1.35, 0.4), v(16.0, 1.75, 0.2)]
        .into_iter()
        .map(|V3([a, z, e])| at(a, z, e))
        .collect::<Vec<_>>();
    f.add(limb(&[WR_L, palm], &[0.62, 0.7], 2), 0.2);
    f.add(Ellipsoid(palm, v(0.55, 0.95, 1.1), rot(0.0, 0.0, -8.0)), 0.45);
    for ff in fingers {
        f.add(limb(&ff, &[cfg.r_feature(0.34), cfg.r_feature(0.34), cfg.r_feature(0.32), cfg.r_feature(0.28)], 4), 0.05);
        f.add(Sphere(ff[1], cfg.r_feature(0.34) + 0.04), 0.05);
    }
    f.add(limb(&thumb, &[0.42, cfg.r_feature(0.36), cfg.r_feature(0.3)], 4), 0.06);
}

fn skull(cfg: &Cfg, f: &mut Field) {
    let ll = &*HD;
    let ee = |c: V3, r: V3, rr: M3| ll.ell(c, r, rr);
    let lim = |pts: &[V3], rs: &[f64]| {
        limb(
            &pts.iter().copied().map(|p| ll.p(p)).collect::<Vec<_>>(),
            &rs.iter().copied().map(|r| r * ll.s).collect::<Vec<_>>(),
            5,
        )
    };
    let mut ops = vec![
        add(ee(v(0.0, 0.3, 0.35), v(1.62, 1.75, 1.75), M3::ID), 0.3),
        add(ee(v(0.0, -0.65, -0.65), v(1.3, 1.15, 1.35), M3::ID), 0.35),
    ];
    for sx in [-1.0, 1.0] {
        ops.push(add(ee(v(sx * 0.8, -1.35, -0.55), v(0.52, 0.45, 0.45), M3::ID), 0.22));
        ops.push(sub(ee(v(sx * 0.64, -1.85, 0.1), v(0.5, 0.34, 0.3), M3::ID), 0.12));
    }
    ops.push(add(lim(&[v(0.0, -1.6, 0.4), v(0.0, -1.98, -0.15), v(0.0, -2.15, -0.52)], &[0.24, 0.26, 0.34]), 0.1));
    for sx in [-1.0, 1.0] {
        // brow
        ops.push(add(ee(v(sx * 0.27, -1.93, -0.58), v(0.22, 0.25, 0.2), M3::ID), 0.06));
        ops.push(add(ee(v(sx * 0.64, -1.52, 0.08), v(0.42, 0.34, 0.29), M3::ID), 0.02));
        ops.push(add(
            lim(&[v(sx * 0.24, -1.72, 0.05), v(sx * 0.62, -1.88, 0.32), v(sx * 1.1, -1.52, 0.08)], &[0.15, 0.16, 0.13]),
            0.04,
        ));
        ops.push(add(
            lim(&[v(sx * 0.24, -1.72, 0.02), v(sx * 0.64, -1.82, -0.2), v(sx * 1.1, -1.52, 0.06)], &[0.12, 0.13, 0.12]),
            0.04,
        ));
        ops.push(add(
            lim(&[v(sx * 0.08, -1.86, 0.4), v(sx * 0.55, -1.86, 0.66), v(sx * 1.25, -1.45, 0.52)], &[0.24, 0.25, 0.18]),
            0.06,
        ));
        ops.push(add(
            lim(
                &[v(sx * 0.05, -2.1, -0.95), v(sx * 0.6, -2.02, -1.06), v(sx * 1.15, -1.72, -1.12), v(sx * 1.3, -1.7, -0.8)],
                &[0.24, 0.27, 0.24, 0.17],
            ),
            0.05,
        ));
    }
    ops.push(add(lim(&[v(-0.4, -1.88, -1.32), v(0.0, -1.98, -1.36), v(0.4, -1.88, -1.32)], &[0.16, 0.2, 0.16]), 0.04));
    f.apply_ops(&ops);
    if !cfg.fdm {
        for sx in [-1.0, 1.0] {
            f.sub(ll.sphere(v(sx * 0.62, -1.9, 0.08), 0.12), 0.03);
        }
    }
    // squared beard on the chest, five rows of ringlets
    let beard = move |p: V3| {
        let V3([x, y, z]) = ll.r.inv(p - ll.c) / ll.s;
        let vv = -z - 1.35;
        let w = 1.35 + 0.1 * vv;
        smax(smax(x.abs() - w, (y + 1.15 + 0.12 * vv - 0.18 * x * x).abs() - 0.62, 0.35), (vv - 1.5).abs() - 1.95, 0.3)
            * 0.8
            * ll.s
    };
    f.add(Func(beard, ll.c - V3::splat(5.6), ll.c + V3::splat(4.0)), 0.12);
    let r = cfg.pick(0.4, 0.5);
    for i in 0..5 {
        let vv = -0.1 + 0.72 * i as f64;
        let n = cfg.choose(5, 4);
        for j in 0..n {
            let x = (j as f64 - (n as f64 - 1.0) / 2.0) * (0.6 + 0.045 * vv) * (4.0 / (n as f64 - 1.0));
            f.add(
                curl(
                    cfg,
                    ll.p(v(x, -1.8 - 0.12 * vv + 0.18 * x * x, -1.45 - vv)),
                    ll.r * v(0.25 * x, -1.0, -0.1),
                    r * ll.s,
                    if x > 0.0 { 1.0 } else { -1.0 },
                    (j + i) as f64,
                    0.75,
                ),
                0.04,
            );
        }
    }
    for sx in [-1.0, 1.0] {
        for (i, V3([x, y, z])) in [v(1.32, -1.25, -1.15), v(1.5, -0.9, -0.55)].into_iter().enumerate() {
            // whiskers up to the ears
            f.add(curl(cfg, ll.p(v(sx * x, y, z)), ll.r * v(sx, -0.8, 0.0), r * ll.s, sx, i as f64, 0.62), 0.05);
        }
        // the three big curls at each side of the face
        for [x, y, z, q] in [[2.0, -0.1, -0.75, 0.68], [2.3, -0.2, -1.95, 0.78], [2.5, -0.35, -3.25, 0.85]] {
            f.add(ll.cone(v(sx * 1.5, 0.4, z + 0.8), v(sx * x, y + 0.3, z), 0.55, 0.55), 0.2);
            f.add(curl(cfg, ll.p(v(sx * x, y, z)), ll.r * v(sx * 0.75, -1.0, 0.0), q * ll.s, sx, 0.0, 0.8), 0.06);
        }
    }
    // hair: a cap of waves, a fringe of small curls, a fall down the nape
    f.add(ee(v(0.0, 0.45, 0.6), v(1.78, 1.8, 1.72), M3::ID), 0.1);
    for sx in [-1.0, 1.0] {
        // the mass under the locks
        f.add(
            lim(
                &[v(sx * 0.6, 0.9, 1.2), v(sx * 0.72, 1.75, 0.2), v(sx * 0.78, 1.95, -1.6), v(sx * 0.7, 1.9, -3.5)],
                &[1.15, 1.2, 1.15, 0.75],
            ),
            0.3,
        );
    }
    for i in -3..4 {
        let x = i as f64 * 0.43;
        f.add(
            curl(
                cfg,
                ll.p(v(x, -1.5 + 0.22 * x * x, 1.05 - 0.05 * x * x)),
                ll.r * v(0.5 * x, -1.0, 0.35),
                cfg.pick(0.35, 0.45) * ll.s,
                if i > 0 { 1.0 } else { -1.0 },
                i as f64,
                0.62,
            ),
            0.12,
        );
    }
    for i in -5..6 {
        // locks combed back over the crown and down the nape
        let (x, u) = (0.33 * i as f64, (i as f64).abs() / 5.0);
        let qq = vec![
            v(x * 0.75, -1.15 + 0.5 * u, 2.0 - 0.35 * u),
            v(x * 1.1, 0.4, 2.5 - 0.65 * u * u),
            v(x * 1.2, 2.15 - 0.5 * u * u, 1.3),
            v(x * 1.1, 3.0 - 0.7 * u * u, -0.6),
            v(x * 1.1, 3.3 - 0.8 * u * u, -2.1),
            v(x * 1.0, 2.95 - 0.7 * u * u, -3.9 - 0.3 * ((i % 2) as i32).abs() as f64),
        ];
        f.add(lim(&qq, &[0.24, 0.3, 0.31, 0.33, 0.33, 0.24]), 0.05);
    }
    // fillet
    f.add(
        lim(
            &[v(-1.72, 0.3, 1.0), v(-1.3, -1.05, 1.32), v(0.0, -1.55, 1.42), v(1.3, -1.05, 1.32), v(1.72, 0.3, 1.0)],
            &vec![cfg.pick(0.32, 0.5); 5],
        ),
        0.1,
    );
    for sx in [-1.0, 1.0] {
        // ears and crescent horns
        let (b, t) = (ll.p(v(sx * 1.55, 0.1, 0.35)), ll.p(v(sx * 3.35, -0.15, 0.05)));
        let op = ll.r * v(sx * -0.1, -1.0, 0.2).unit();
        let sd = op.cross(t - b);
        let th = cfg.pick(0.85, 1.25);
        f.add(FlatCone::new(b, t, 0.55, 0.33, th, sd).rounded(0.25), 0.15);
        f.sub(
            FlatCone::new(b + (t - b) * 0.3 + op * th * 0.62, b + (t - b) * 0.85 + op * th * 0.62, 0.27, 0.1, 0.4, sd)
                .rounded(0.1),
            0.06,
        );
        let hh = vec![
            v(sx * 1.0, 0.0, 1.6),
            v(sx * 2.2, -0.15, 2.0),
            v(sx * 3.3, -0.45, 2.9),
            v(sx * 3.5, -0.75, 4.2),
            v(sx * 2.75, -0.95, 5.3),
        ];
        f.add(lim(&hh, &[0.72, 0.68, 0.58, cfg.pick(0.44, 0.55), cfg.pick(0.26, 0.53)]), 0.12);
        for q in [[1.45, -0.05, 1.72, 0.76], [1.85, -0.08, 1.84, 0.74], [2.25, -0.15, 2.02, 0.71]] {
            // rings at the root
            f.add(Ring(ll.p(v(sx * q[0], q[1], q[2])), (ll.r * v(sx, -0.1, 0.3)).unit(), (q[3] - 0.13) * ll.s, 0.17), 0.05);
        }
    }
}

fn lion_body() -> (Vec<Op>, Vec<(V3, V3, V3, f64, bool, f64)>) {
    let gg = v(-0.93, -0.36, 0.0).unit();
    let mut ops = vec![
        add(limb(&[L_PEL, L_PEL * 0.5 + L_CH * 0.5 + v(0.5, 0.2, 0.0), L_CH], &[2.0, 1.75, 2.2], 5), 0.0),
        add(Ellipsoid(L_CH + gg * 0.5, v(2.2, 2.0, 2.9), rot(0.0, -12.0, 20.0)), 0.8),
        add(limb(&[L_CH, v(4.8, 0.4, 15.6), LH.p(v(0.0, 0.6, 0.0))], &[2.2, 2.0, 1.6], 5), 0.8),
    ];
    let legs = [
        [v(7.0, 0.3, 6.0), v(4.7, -1.4, 5.2), v(8.3, -2.3, 3.0), v(6.9, -3.2, 0.9)],
        [v(7.6, 3.2, 6.0), v(5.6, 4.7, 4.8), v(9.0, 5.0, 2.9), v(7.7, 4.6, 0.9)],
    ];
    let mut paws = Vec::new();
    for (sx, [hp, st, hk, pw]) in [1.0, -1.0].into_iter().zip(legs.iter().copied()) {
        let (t, _) = ((st - hp).unit(), (hk - st).unit());
        ops.push(add(limb(&[hp, (hp + st) / 2.0, st], &[1.75, 1.7, 1.05], 5), 0.6));
        ops.push(add(Ellipsoid((hp + st) / 2.0 + v(0.5, 0.0, -0.3), v(1.25, 1.5, 2.0), basis(t, v(1.0, 0.0, 0.0))), 0.4));
        ops.push(add(limb(&[st, st * 0.6 + hk * 0.4, hk], &[1.05, 1.0, 0.62], 5), 0.35));
        ops.push(add(Sphere(hk, 0.68), 0.2));
        ops.push(add(limb(&[hk, pw], &[0.66, 0.66], 5), 0.25));
        paws.push((pw.zip(v(1.0, 1.0, 0.0), |a, b| a * b) + v(-0.3, -0.1, 0.15), gg, v(0.0, 0.0, 1.0), sx, false, 1.1));
    }
    // the caught foreleg, and the other hooked over his shoulder
    ops.push(add(Ellipsoid(L_SH + v(0.2, -0.1, 0.2), v(1.5, 1.2, 1.9), rot(0.0, 25.0, 0.0)), 0.5));
    ops.push(add(limb(&[L_SH, L_SH * 0.45 + L_EL * 0.55, L_EL], &[1.35, 1.25, 0.92], 5), 0.45));
    ops.push(add(limb(&[L_EL, L_EL * 0.6 + L_WR * 0.4, L_WR], &[0.95, 0.98, 0.7], 5), 0.35));
    let (s2, e2, w2) = (v(4.4, 2.6, 13.4), v(2.4, 5.4, 16.6), *SH_L + v(0.5, 0.5, 2.3));
    ops.push(add(limb(&[s2, (s2 + e2) / 2.0, e2], &[1.35, 1.2, 0.9], 5), 0.45));
    ops.push(add(limb(&[e2, w2], &[0.92, 0.7], 5), 0.35));
    paws.push((L_WR + (L_WR - L_EL).unit() * 1.5, v(-0.5, -0.45, 0.75).unit(), v(0.65, 0.35, 0.75).unit(), 1.0, true, 1.12));
    paws.push((w2 + v(-1.1, -0.35, -0.95), v(-0.8, -0.35, -0.45).unit(), v(-0.35, 0.1, 0.9).unit(), -1.0, true, 1.1));
    (ops, paws)
}

fn mane(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let (ax0, ax1) = (LH.p(v(0.0, 0.2, 0.0)), v(5.0, 0.8, 12.6));
    f.add(LH.ell(v(0.0, 0.9, 0.0), v(1.75, 1.3, 1.75), M3::ID), 0.5);
    f.add(Ellipsoid(v(4.5, 0.2, 15.0), v(2.5, 2.5, 2.7), M3::ID), 0.7);
    let (mut out, gg) = (Vec::new(), v(-0.86, -0.5, 0.0).unit());
    let side = v(-gg[1], gg[0], 0.0);
    let back = LH.r * v(0.0, 1.0, 0.0);
    for i in 0..6 {
        let q = i as f64 / 5.0;
        let o = ax0 * (1.0 - q) + ax1 * q;
        let ax = (back * (1.0 - q) + v(0.35, 0.25, -1.0) * q).unit();
        let u = v(0.1, 0.2, 1.0).cross(ax).unit();
        let vv = ax.cross(u);
        let n = cfg.choose(15, 11);
        for j in 0..n {
            let a = 2.0 * PI * (j as f64 + 0.5 * (i % 2) as f64) / n as f64 + rng.uniform(-0.1, 0.1);
            let rd = u * a.cos() + vv * a.sin();
            let Some(p) = f.surface_point(o, rd, 3.6) else { continue };
            if q > 0.2 && rd.dot(gg) > 0.55 {
                continue;
            }
            // the throat and chest get rows of their own
            let d = ax * 0.9 + rd * (0.5 - 0.3 * q) + v(0.1, 0.0, -0.55);
            out.push(nemean_lion::lock(
                cfg,
                p - rd * 0.3,
                d,
                v(rng.uniform(-0.3, 0.3), rng.uniform(-0.3, 0.3), -0.35),
                rng.uniform(1.7, 2.4),
                cfg.pick(0.52, 0.62),
                Some(point(cfg)),
            ));
        }
    }
    for (i, z) in linspace(15.4, 11.4, 5).enumerate() {
        for j in 0..4 + i % 2 {
            let x = (j as f64 - (3.0 + (i % 2) as f64) / 2.0) * 0.62;
            if let Some(p) = f.surface_point(v(4.9, 0.7, z), (gg + side * x * 0.75).unit(), 4.0) {
                out.push(nemean_lion::lock(
                    cfg,
                    p + v(0.0, 0.0, 0.2) - gg * 0.2,
                    v(0.0, 0.0, -1.0) + side * x * 0.15 + gg * 0.5,
                    gg * -0.3 + side * rng.uniform(-0.25, 0.25),
                    rng.uniform(1.7, 2.2),
                    cfg.pick(0.5, 0.6),
                    Some(point(cfg)),
                ));
            }
        }
    }
    for q in out.into_iter().rev() {
        f.add(q, 0.09);
    }
}

fn lion_head(cfg: &Cfg, f: &mut Field) {
    let (b, d, e) = lion::head_ops(cfg, LH.c, LH.r, LH.s, cfg.pick(40.0, 34.0), v(1.0, 1.0, 1.0));
    f.apply_ops(&b);
    f.apply_ops(&d);
    f.apply_ops(&e);
}

fn props(cfg: &Cfg, f: &mut Field, _rng: &mut Rng) {
    let rh = cfg.r_haft(0.4);
    // the snapped lance
    let (a, b) = (lay(f, -6.6, -8.4, 0.0, 9.0) + v(0.0, 0.0, 0.35), lay(f, 1.6, -10.0, 0.0, 9.0) + v(0.0, 0.0, 0.35));
    f.add(Cone(a, b, rh, rh), 0.05);
    let d = (b - a).unit();
    for i in 0..4 {
        f.add(
            Cone(
                a,
                a - d * (0.7 + 0.3 * (i % 2) as f64) + v(0.12 * (i as f64 - 1.5), 0.25 * (i as f64 - 1.5), 0.1 * i as f64),
                0.42,
                cfg.pick(0.26, 0.45),
            ),
            0.05,
        );
    }
    f.add(Ring(b, d.unit(), rh, cfg.r_feature(0.2)), 0.04);
    f.add(FlatCone::new(b + d * 0.5, b + d * 1.5, 0.45, 0.85, cfg.pick(0.8, 1.2), d.cross(v(0.0, 0.0, 1.0))).rounded(0.2), 0.08);
    f.add(FlatCone::new(b + d * 1.4, b + d * 3.6, 0.88, 0.3, cfg.pick(0.8, 1.2), d.cross(v(0.0, 0.0, 1.0))).rounded(0.2), 0.05);
}

/// A stone sill with a row of rosettes on its face, behind the fighters.
fn threshold(cfg: &Cfg, f: &mut Field) {
    let mm = rot(0.0, 0.0, 0.0);
    let c = v(0.4, 9.0, 0.55);
    f.add(Cuboid(c, v(6.6, 1.35, 1.0), 0.15, mm), 0.05);
    f.add(Cuboid(c + v(0.0, 0.1, 1.15), v(5.4, 1.1, 0.45), 0.12, mm), 0.05);
    f.sub(Cuboid(c + v(-6.4, -1.0, 1.2), v(1.3, 1.0, 0.9), 0.05, rot(18.0, 24.0, 35.0)), 0.08);
    let n = cfg.choose(6, 5);
    for i in 0..n {
        for sy in [-1.0, 1.0] {
            let x = (i as f64 - (n as f64 - 1.0) / 2.0) * 12.0 / n as f64;
            f.add(rosette(c + v(x, sy * 1.33, 0.12), v(0.0, sy, 0.0), cfg.pick(0.88, 0.95), 8.0, 0.36), 0.03);
        }
    }
}

/// Offering jar on its side, broken at the shoulder, grain spilling from it.
fn jar(cfg: &Cfg, f: &mut Field) {
    let (c, mm) = (v(2.2, -6.3, 1.15), rot(84.0, 0.0, -84.0));
    let ll = Local { c: c, r: mm, s: 1.0 };
    f.add(ll.ell(v(0.0, 0.0, 0.0), v(1.25, 1.25, 1.55), M3::ID), 0.08);
    f.add(ll.cone(v(0.0, 0.0, 1.1), v(0.0, 0.0, 2.0), 0.72, 0.7), 0.1);
    f.add(Ring(ll.p(v(0.0, 0.0, 2.1)), (mm * v(0.0, 0.0, 1.0)).unit(), 0.72, 0.3), 0.05);
    f.sub(ll.cone(v(0.0, 0.0, 2.35), v(0.0, 0.0, 3.4), cfg.pick(0.4, 0.3), 0.42), 0.05);
    for z in [-0.35, 0.35] {
        f.add(Ring(ll.p(v(0.0, 0.0, z)), (mm * v(0.0, 0.0, 1.0)).unit(), 1.22, 0.16), 0.06);
    }
    let m = ll.p(v(0.0, 0.0, 3.0)).zip(v(1.0, 1.0, 0.0), |a, b| a * b);
    f.add(Ellipsoid(m + v(0.0, 0.0, 0.15), v(1.3, 1.0, 0.5), rot(0.0, 0.0, 25.0)), 0.2);
    if !cfg.fdm {
        // grains
        for i in 0..26 {
            let (a, q) = (2.4 * i as f64, 0.27 * (i as f64).sqrt());
            let p = lay(f, m[0] + 1.25 * q * a.cos(), m[1] + q * a.sin(), -0.07, 9.0);
            if p[2] < 1.0 {
                f.add(Ellipsoid(p, v(0.36, 0.26, 0.26), rot(0.0, 0.0, 70.0 * i as f64)), 0.02);
            }
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 4848;
    let diam = 25.0;
    let (rr, _, _) = base_dims(diam);
    let mut rng = Rng::new(seed);
    let mut f = yokai::new_field(cfg, diam, 30.0, cfg.pick(0.088, 0.092));
    // figure masses, then the coats
    let mut pel = Vec::new();
    for (hp, st, hk, fl, _) in LEGS.0 {
        pel.extend(bull_leg(hp, st, hk, fl));
    }
    f.apply_ops(&trunk());
    f.apply_ops(&pel);
    belly(&mut f);
    let tail = vec![
        PEL.p(v(0.0, 1.6, 0.8)),
        PEL.p(v(0.2, 3.3, 0.9)),
        PEL.p(v(0.9, 4.6, -1.2)),
        PEL.p(v(0.3, 4.9, -4.0)),
        PEL.p(v(-0.9, 4.4, -5.6)),
    ];
    let [thighs, shins] =
        [LEGS.0.map(|(hip, stifle, _, _, _)| (hip, stifle, 2.4)), LEGS.0.map(|(_, stifle, hock, _, _)| (stifle, hock, 1.4))];
    let hips = [&[(PEL.p(v(0.0, 0.0, -0.9)), PEL.p(v(0.0, 0.0, -1.2)), 3.0)], &thighs[..]].concat();
    let coat = [
        LockFur::new(cfg, hips, v(-0.35, 0.2, -1.0), 0.75, 1.9, 0.24, seed),
        LockFur::new(cfg, shins.to_vec(), v(-0.5, 0.1, -0.9), 0.55, 1.5, 0.15, seed + 1),
    ];
    fur_pass(&mut f, &coat, &Skin, &[], 0.6);
    for (_, _, hk, fl, a) in LEGS.0 {
        let mm = rot(0.0, 0.0, a);
        let c = v(fl[0], fl[1], 0.1) + mm * v(0.0, -0.35, 0.0);
        f.add(standing_hoof(c, mm, 1.3, 1.75), 0.1);
        for i in 0..8 {
            // feathering over the coronet
            let t = 2.0 * PI * i as f64 / 8.0 + 0.3;
            let o = v(t.cos(), t.sin(), 0.0);
            f.add(
                nemean_lion::lock(
                    cfg,
                    fl + o * 0.55 + v(0.0, 0.0, 0.3),
                    o * 0.55 + v(0.0, 0.0, -1.0),
                    v(0.0, 0.0, 0.0),
                    1.0,
                    0.36,
                    Some(point(cfg)),
                ),
                0.08,
            );
        }
        for i in 0..4 {
            // tuft at the hock
            f.add(
                nemean_lion::lock(
                    cfg,
                    hk + v(0.0, 0.0, 0.2 - 0.3 * i as f64),
                    v(-0.55, 0.15, -1.0),
                    v(0.0, 0.0, -0.1),
                    1.0,
                    0.36,
                    Some(point(cfg)),
                ),
                0.1,
            );
        }
    }
    // belt, before the tail and arms so that it lies on the waist
    for dz in [-0.62, 0.0, 0.62] {
        let (o, _) = (PEL.p(v(0.0, 0.0, 2.0 + dz)), PEL.r * v(0.0, 0.0, 1.0));
        let pts =
            linspace(0.0, 2.0 * PI, 33).map(|t| f.surface_point(o, PEL.r * v(t.cos(), t.sin(), 0.0), 4.0)).collect::<Vec<_>>();
        f.add(limb(&pts.into_iter().flatten().collect::<Vec<_>>(), &vec![cfg.pick(0.34, 0.42); 2], 2), 0.05);
    }
    f.apply_ops(&arm(*SH_R, EL_R, WR_R));
    f.apply_ops(&arm(*SH_L, EL_L, WR_L));
    f.add(limb(&tail, &[0.75, cfg.pick(0.55, 0.62), cfg.pick(0.48, 0.62), cfg.pick(0.46, 0.62), cfg.pick(0.46, 0.62)], 5), 0.3);
    for i in 0..7 {
        let t = 2.0 * PI * i as f64 / 7.0;
        f.add(
            nemean_lion::lock(
                cfg,
                tail[tail.len() - 1] + v(t.cos(), t.sin(), 0.0) * 0.25,
                tail[tail.len() - 1] - tail[tail.len() - 2] + v(t.cos(), t.sin(), 0.0) * 0.5,
                v(0.3, -0.2, -0.2),
                2.0,
                0.5,
                Some(point(cfg)),
            ),
            0.08,
        );
    }
    // lion
    let mut g = yokai::new_field(cfg, diam, 30.0, cfg.pick(0.088, 0.092));
    let (ops, paws) = lion_body();
    g.apply_ops(&ops);
    let short = LockFur::new(cfg, Vec::new(), v(0.35, 0.1, -1.0), 0.5, 1.4, 0.11, seed + 3);
    fur_pass::<LockFur, _>(&mut g, &[], &short, &[], 0.5);
    for j in 0..4 {
        // ribs
        let pts = linspace(-125.0, -30.0, 7)
            .map(f64::to_radians)
            .map(|t| {
                g.surface_point(
                    L_CH + v(0.35 + 0.35 * j as f64, 0.0, 0.3 - 0.95 * j as f64),
                    v(t.cos(), t.sin(), -0.25).unit(),
                    5.0,
                )
            })
            .collect::<Vec<_>>();
        let pts = pts.into_iter().flatten().collect::<Vec<_>>();
        if pts.len() > 3 {
            g.sub(limb(&pts, &vec![0.2; 2], 5), 0.35);
        }
    }
    let lt = vec![L_PEL + v(1.4, 0.4, -0.2), v(10.2, 2.4, 6.4), v(11.1, 0.4, 8.6), v(10.6, -1.6, 11.0), v(9.6, -2.2, 12.6)];
    g.add(limb(&lt, &[0.8, cfg.pick(0.62, 0.64), cfg.pick(0.52, 0.64), cfg.pick(0.48, 0.64), cfg.pick(0.46, 0.64)], 5), 0.3);
    for i in 0..7 {
        let t = 2.0 * PI * i as f64 / 7.0;
        g.add(
            nemean_lion::lock(
                cfg,
                lt[lt.len() - 1] + v(t.cos(), t.sin(), 0.0) * 0.2,
                (lt[lt.len() - 1] - lt[lt.len() - 2]).unit() + v(t.cos(), t.sin(), 0.0) * 0.35,
                v(-0.4, 0.0, 0.1),
                1.9,
                0.5,
                Some(point(cfg)),
            ),
            0.08,
        );
    }
    mane(cfg, &mut g, &mut rng);
    lion_head(cfg, &mut g);
    f.merge(&g);
    let mut det = Vec::new();
    for (c, fw, up, sx, front, s) in paws.iter().copied() {
        let (b, d) = paw_ops(cfg, c, fw, up, s, front, sx, false, if front { 1.25 } else { 1.05 });
        f.apply_ops(&b);
        det.extend(d);
    }
    f.apply_ops(&det);
    // hands
    wrap_hand(cfg, &mut f, L_WR + (L_EL - L_WR) * 0.1, L_WR - L_EL, (L_WR - WR_R).unit(), 0.75, WR_R, 4, 1.0);
    throat_hand(cfg, &mut f);
    // bracelets
    for (el, wr) in [(EL_R, WR_R), (EL_L, WR_L)] {
        let d = (wr - el).unit();
        for q in [0.95, 0.45] {
            f.add(Ring(wr - d * q, d.unit(), 0.72, cfg.pick(0.3, 0.4)), 0.05);
        }
    }
    for (sh, el) in [(*SH_R, EL_R), (*SH_L, EL_L)] {
        let d = (el - sh).unit();
        f.add(Ring(sh + (el - sh) * 0.43, d.unit(), cfg.pick(1.1, 1.05), cfg.pick(0.32, 0.45)), 0.06);
    }
    skull(cfg, &mut f);
    let head_top = HD.p(v(0.0, 0.4, 2.35))[2];
    f.map(|_, d| d - cfg.pick(0.012, 0.075)); // both figures a little thicker all over
    // floor
    f.add(yokai::ground(rr, Style::Flagstone, seed, 0.0, 1.0), 0.12);
    props(cfg, &mut f, &mut rng);
    threshold(cfg, &mut f);
    jar(cfg, &mut f);
    if cfg.fdm {
        f.map(|_, d| d - 0.03);
    }
    figure(yokai::finish(cfg, &mut f, diam, 0.0)?, &[("head_top", head_top)])
}

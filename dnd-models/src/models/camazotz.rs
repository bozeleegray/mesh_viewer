//! Camazotz, Medium, 25 mm base: the "death bat" of Maya (Latin American) mythology, a bat spirit in the service of the
//! lords of the underworld, Xibalba. In the Popol Vuh the Hero Twins spend a night in the House of Bats squeezed into their
//! blowguns; when Hunahpu puts his head out to see whether the sun has risen, Camazotz snatches it off, and it is carried
//! to the ballcourt.
use crate::bases::{Style, base_dims, bevel_base, heightfield};
use crate::geom::{M3, Pair, V3, interp, linspace, modulo, rot, v};
use crate::kits::fur::{LockFur, fur_pass};
use crate::kits::limbs::limb;
use crate::kits::parts::{Panel, membrane, polyline, sheet};
use crate::kits::undead::spline;
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Local, Op, Prim, Ring, Sphere, add, smax, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::{Arc, LazyLock};

const TOP: f64 = 4.9;
const MID: f64 = 2.3;
const PC: [f64; 2] = [0.0, 1.3];
const UPPER: [f64; 2] = [6.0, 4.9];
const LOWER: [f64; 2] = [7.9, 6.7];
static HEAD: LazyLock<Local> = LazyLock::new(|| Local { c: v(0.0, -3.0, 18.3), r: rot(6.0, 0.0, 8.0), s: 1.2 });
static TROPHY: LazyLock<Local> = LazyLock::new(|| Local { c: v(6.1, -6.6, 10.5), r: rot(-4.0, 5.0, 16.0), s: 0.95 });
const SHO: Pair<V3> = Pair([v(-3.0, -0.4, 15.3), v(3.0, -0.5, 15.0)]);
const ELB: Pair<V3> = Pair([v(-6.7, 0.0, 16.6), v(6.3, -1.6, 13.6)]);
const WRI: Pair<V3> = Pair([v(-7.1, -3.0, 19.9), v(6.0, -5.4, 15.2)]);
const HIP: Pair<V3> = Pair([v(-1.5, 1.7, 9.0), v(1.5, 1.7, 9.0)]);
const KNE: Pair<V3> = Pair([v(-5.3, -2.6, 10.6), v(5.0, -2.8, 10.1)]);
const ANK: Pair<V3> = Pair([v(-3.9, -0.9, 6.0), v(3.7, -0.9, 6.0)]);
/// Columns (x, y, z): z along d, y as near to u as it can be.
fn frame_part(d: V3, u: V3) -> M3 {
    let d = d.unit();
    let mut u = u.unit();
    if u.dot(d).abs() > 0.97 {
        u = v(0.3, 1.0, 0.1).unit();
    }
    let y = (u - d * u.dot(d)).unit();
    M3([y.cross(d), y, d])
}

fn body(f: &mut Field) {
    f.add(Ellipsoid(v(0.0, 1.6, 9.0), v(2.2, 1.9, 1.7), M3::ID), 0.3);
    f.add(limb(&[v(0.0, 1.7, 9.2), v(0.0, 1.3, 11.3), v(0.0, 0.2, 13.8), v(0.0, -0.7, 15.6)], &[1.8, 1.75, 2.2, 1.7], 7), 0.5);
    f.add(Ellipsoid(v(0.0, -0.2, 14.0), v(2.75, 2.0, 2.0), rot(22.0, 0.0, 0.0)), 0.6);
    for s in [-1.0, 1.0] {
        f.add(Ellipsoid(v(s * 1.2, -1.6, 14.4), v(1.35, 0.8, 1.15), rot(18.0, 0.0, s * 14.0)), 0.35); // breast muscle
        // shoulder blade, root of the wing
        f.add(Ellipsoid(v(s * 1.7, 1.2, 14.6), v(1.25, 0.9, 1.7), rot(20.0, s * 14.0, 0.0)), 0.5);
        let (sh, el, wr) = (SHO[s], ELB[s], WRI[s]);
        f.add(Sphere(sh, 1.45), 0.5);
        f.add(limb(&[sh, sh * 0.5 + el * 0.5, el], &[1.3, 1.12, 0.8], 6), 0.35);
        f.add(limb(&[el, el * 0.68 + wr * 0.32, wr], &[0.8, 0.95, 0.56], 6), 0.15);
        f.add(Sphere(el + (el - (sh + wr) / 2.0).unit() * 0.35, 0.6), 0.2);
        for o in [-0.35, 0.35] {
            // sinews of the forearm
            let u = frame_part(wr - el, v(0.0, 0.0, 1.0)).0[0] * o;
            f.add(
                limb(&[el * 0.55 + wr * 0.45 + u * 1.5 + v(0.0, -0.3, 0.3), wr + u * 0.9 + v(0.0, -0.1, 0.2)], &[0.3, 0.26], 3),
                0.2,
            );
        }
        let (hp, kn, an) = (HIP[s], KNE[s], ANK[s]);
        f.add(limb(&[hp, hp * 0.5 + kn * 0.5 + v(0.0, 0.0, 0.35), kn], &[1.75, 1.6, 1.0], 6), 0.4);
        f.add(limb(&[kn, kn * 0.62 + an * 0.38 + v(s * 0.15, 0.45, 0.0), an], &[0.95, 1.0, 0.58], 6), 0.2);
        f.add(Sphere(kn + v(s * 0.15, -0.35, 0.25), 0.75), 0.25);
    }
}

fn fur(cfg: &Cfg, f: &mut Field, seed: u64) {
    let mut flow = vec![(
        v(0.0, 0.1, -1.0),
        vec![(v(0.0, 1.3, 10.0), v(0.0, -0.3, 15.6), 3.3), (v(0.0, -0.5, 16.0), HEAD.p(v(0.0, 0.9, 0.0)), 1.9)],
        0.62,
        1.7,
        0.36,
    )];
    for s in [-1.0, 1.0] {
        flow.push((ELB[s] - SHO[s], vec![(SHO[s], ELB[s] * 0.8 + SHO[s] * 0.2, 1.35)], 0.55, 1.5, 0.3));
        flow.push((KNE[s] - HIP[s], vec![(HIP[s], KNE[s] * 0.85 + HIP[s] * 0.15, 1.7)], 0.6, 1.6, 0.34));
    }
    let reg = flow
        .into_iter()
        .enumerate()
        .map(|(i, (d, c, w, ln, a))| {
            LockFur::new(cfg, c, d, w, ln, cfg.pick(a, a * 0.8), seed + (7 * i) as u64).strands(
                cfg,
                seed + (7 * i) as u64,
                0.8,
                0.3,
            )
        })
        .collect::<Vec<_>>();
    let mut bare = Vec::new();
    for s in [-1.0, 1.0] {
        bare.push((ELB[s] * 0.85 + WRI[s] * 0.15, WRI[s], 0.9));
        bare.push((KNE[s] * 0.75 + ANK[s] * 0.25, ANK[s], 0.9));
    }
    fur_pass(
        f,
        &reg,
        &LockFur::new(cfg, Vec::new(), v(0.0, 0.0, -1.0), 0.6, 1.6, 0.22, seed + 99).strands(cfg, seed + 99, 0.8, 0.3),
        &bare,
        0.9,
    );
}

/// Pointed lock of fur rooted at p, lying along `flow`, its tip lifted along n.
fn lock(cfg: &Cfg, f: &mut Field, p: V3, flow: V3, n: V3, ll: f64, r: f64) {
    let (flow, n) = (flow.unit(), n.unit());
    let t = cfg.pick(0.3, 0.56);
    f.add(
        limb(
            &[
                p - flow * 0.5 - n * 0.2,
                p + flow * ll * 0.35 + n * 0.16,
                p + flow * ll * 0.75 + n * 0.12,
                p + flow * ll + n * 0.08,
            ],
            &[r * 0.7, r, r * 0.78, t],
            4,
        ),
        0.12,
    );
}

/// Mane of separate locks round the neck, over the shoulders and down the back.
fn ruff(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    for (row, V3([z, n, ll])) in
        [v(13.4, 15.0, 1.9), v(14.7, 17.0, 1.9), v(16.0, 15.0, 1.9), v(17.2, 11.0, 1.8)].into_iter().enumerate()
    {
        let n = cfg.pick(n, n * 2.0 / 3.0);
        for i in 0..n as usize {
            // 0 = front; the chest is left to the collar
            let a = PI * (0.36 + 1.28 * (i as f64 + 0.5 * (row % 2) as f64) / (n - 0.5));
            let d = v(a.sin(), -a.cos(), 0.0);
            let o = v(0.0, 0.9 - 0.55 * row as f64, z);
            let Some(p) = f.surface_point(o, d, 3.6) else { continue };
            if p[0].abs() > 2.4 && p[1] < 0.6 {
                continue;
            }
            // not on the upper arms
            lock(cfg, f, p, v(0.35 * d[0], 0.35 * d[1] + 0.12, -1.0), d, ll * rng.uniform(0.85, 1.2), cfg.pick(0.52, 0.62));
        }
    }
}

/// Long bat's feet: five toes laid over the stone, the talons hooked down over its edge.
fn feet(cfg: &Cfg, f: &mut Field) {
    let edge = PC[1] - UPPER[1];
    for s in [-1.0, 1.0] {
        let an = ANK[s];
        let c = v(an[0] + s * 0.1, -2.0, TOP + 0.55);
        f.add(Cone(an, c + v(0.0, 0.5, 0.15), 0.6, 0.72), 0.25);
        f.add(Cone(an, v(an[0], an[1] + 0.9, TOP + 0.35), 0.6, 0.57), 0.2); // heel
        for i in 0..cfg.choose(5, 4) {
            let q = i as f64 - cfg.pick(2.0, 1.5);
            let x = c[0] + q * cfg.pick(0.62, 0.95);
            let k = c + v(q * 0.42, -0.45, 0.02);
            let b = v(x + q * 0.16, edge - 0.05, TOP + 0.38);
            let r = cfg.pick(0.37, 0.6);
            f.add(limb(&[k, (k + b) / 2.0 + v(0.0, 0.0, 0.42), b], &[r * 1.1, r * 1.12, r], 4), 0.06);
            f.add(Sphere((k + b) / 2.0 + v(0.0, 0.0, 0.42), r * 1.25), 0.08);
            f.add(
                limb(
                    &[
                        b + v(0.0, 0.1, 0.0),
                        b + v(0.0, -0.55, -0.15),
                        b + v(0.03 * q, -0.62, -0.85),
                        b + v(0.05 * q, -0.3, -1.45),
                    ],
                    &[r, r, r * 0.95, cfg.pick(0.32, 0.55)],
                    4,
                ),
                0.04,
            );
        }
    }
}

/// Fist closed round a haft of radius r0 (axis ax through c); back: from the haft to the back of the hand.
fn fist(cfg: &Cfg, wr: V3, c: V3, ax: V3, back: V3, s: f64, thumb: f64, r0: f64) -> Vec<Op> {
    let ax = ax.unit();
    let bk = (back - ax * back.dot(ax)).unit();
    let sd = ax.cross(bk) * thumb;
    let mut ops = vec![
        add(Ellipsoid(c + bk * (r0 + 0.42) * s, v(1.0 * s, 0.55 * s, 1.15 * s), M3([bk.cross(ax), bk, ax])), 0.15),
        add(Cone(wr, c + bk * (r0 + 0.4) * s, 0.56, 0.72), 0.2),
    ];
    let r = cfg.pick(0.36, 0.57);
    let n = cfg.choose(4, 3);
    for i in 0..n {
        let z = (i as f64 - (n as f64 - 1.0) / 2.0) * cfg.pick(0.62, 0.86) * s;
        let pp = [[0.5_f64, 1.25_f64], [1.35, 1.25], [2.2, 1.15], [3.1, 1.05], [4.0, 1.0]]
            .into_iter()
            .map(|[t, m]| c + ax * z + (bk * t.cos() + sd * t.sin()) * (r0 + r * 0.75) * s * m)
            .collect::<Vec<_>>();
        ops.push(add(limb(&pp, &[r, r * 1.08, r, r * 0.98, cfg.pick(0.32, 0.55)], 4), 0.03));
        ops.push(add(Sphere(pp[1], r * 1.25), 0.05));
    }
    let pp = vec![
        c + ax * 0.75 * s + bk * (r0 + 0.35) * s - sd * 0.5 * s,
        c + ax * 1.0 * s - sd * (r0 + 0.45) * s,
        c + ax * 0.95 * s - bk * (r0 + 0.4) * s,
        c + ax * 0.75 * s - bk * (r0 + 0.45) * s + sd * 0.6 * s,
    ];
    ops.push(add(limb(&pp, &[r * 1.15, r * 1.15, r * 1.05, cfg.pick(0.32, 0.55)], 4), 0.05));
    ops
}

/// Cupped ear: a curved leaf with a thick rim and cross ridges inside.
fn ear(cfg: &Cfg, ll: Local, s: f64) -> Vec<Op> {
    let cfg = *cfg;
    let ee = Local { c: ll.p(v(s * 1.05, 0.35, 1.0)), r: ll.r * rot(-4.0, s * 24.0, s * 24.0), s: ll.s };
    let (hh, ww) = (4.3, 1.42);
    let t = cfg.pick(0.32, 0.52);
    let grid = cfg.vox(0.08);
    // at (x, z): height in the ear, half width, depth of the cup, place across it
    let cup = move |x: f64, z: f64| {
        let u = ((z + 0.6) / (hh + 0.6)).clamp(0.0, 1.0);
        let w = ((0.2 + u * 0.8).clamp(0.0, 1.0) * PI).sin().powf(0.62) * ww * (1.0 - u * 0.12) + cfg.pick(0.14, 0.5);
        [u, w, w * 0.6, (x.abs() / w).clamp(0.0, 1.5)]
    };
    let mid_at = move |p: V3| {
        let V3([x, _, z]) = ee.r.inv(p - ee.c) / ee.s;
        let [u, _, c, q] = cup(x, z);
        0.55 - c * q.powi(2) + u.powi(2) * 0.5
    };
    let fn_ = move |p: V3| {
        let V3([x, y, z]) = ee.r.inv(p - ee.c) / ee.s;
        let [u, w, c, q] = cup(x, z);
        let mid = mid_at(p);
        // slope of the cup, so that t is the true half-thickness
        let slope = V3(std::array::from_fn(|i| {
            let mut e = V3::default();
            e[i] = grid;
            (mid_at(p + e) - mid_at(p - e)) / (2.0 * grid / ee.s)
        }));
        let g = (1.0 + slope.dot(slope)).sqrt();
        let rib = (((0.85 - q) / 0.15).clamp(0.0, 1.0)
            * (cfg.pick(0.12, 0.08) * (z * (2.0 * PI) / cfg.pick(0.62, 0.95)).sin().max(0.0)))
            * (((0.85 - u) / 0.1).clamp(0.0, 1.0));
        let front = (mid - y) / g - t - rib;
        let back = (y - mid) / g - t - ((-(x / 0.35).powi(2)).exp() * 0.25) * (1.0 - u);
        // the rim is cut square to the sheet (slope 1.2 there), not to x: a cut along x leaves a knife edge
        let rim = (x.abs() - w - (y - (0.55 - c + u.powi(2) * 0.5)) * 1.2) / 1.56;
        let rim = rim.max(x.abs() - w - cfg.pick(0.3, 0.45));
        smax(smax(front.max(back), rim, 0.1), (z - hh).max((-0.6) - z), 0.2) * 0.75 * ee.s
    };
    let ops = vec![
        add(Func(fn_, ee.c - V3::splat(5.8), ee.c + V3::splat(5.8)), 0.12),
        add(ee.ell(v(0.0, 0.15, -0.1), v(0.95, 0.8, 0.75), M3::ID), 0.35),
    ];
    ops
}

/// Sculpts the head into the field g: the masses first, then folds, teeth and leaf laid on their surface.
fn head(cfg: &Cfg, g: &mut Field) {
    let ll = *HEAD;
    // broad short muzzle throat
    let mut ops = vec![
        add(ll.ell(v(0.0, 0.4, 0.45), v(1.65, 1.6, 1.5), M3::ID), 0.0),
        add(ll.ell(v(0.0, -0.95, 0.0), v(1.3, 1.15, 0.82), M3::ID), 0.4),
        add(ll.ell(v(0.0, 0.1, -1.0), v(1.2, 0.9, 1.1), M3::ID), 0.3),
    ];
    for s in [-1.0, 1.0] {
        // cheek dropped jaw
        ops.push(add(ll.ell(v(s * 1.0, -0.6, -0.15), v(0.66, 0.85, 0.62), M3::ID), 0.3));
        ops.push(add(
            ll.cone(v(s * 1.25, 0.1, -0.7), v(s * 0.75, -1.4, -2.25), cfg.pick(0.48, 0.54), cfg.pick(0.46, 0.54)),
            0.25,
        ));
    }
    ops.push(add(ll.ell(v(0.0, -1.35, -2.3), v(0.98, 0.7, cfg.pick(0.45, 0.56)), rot(-24.0, 0.0, 0.0)), 0.2));
    ops.push(sub(ll.ell(v(0.0, -1.35, -1.32), v(0.98, 1.15, cfg.pick(0.72, 0.68)), rot(24.0, 0.0, 0.0)), 0.1));
    for s in [-1.0, 1.0] {
        ops.push(sub(ll.sphere(v(s * 0.9, -1.35, 0.85), 0.45), 0.2)); // socket
    }
    g.apply_ops(&ops);
    let masses = g.clone();
    let on = |x: f64, z: f64, o: f64| {
        let p = masses.surface_point(
            ll.p(v(x * 0.6, 0.2, if z > 0.0 { z * 0.8 } else { z })),
            ll.p(v(x, -1.6, z)) - ll.p(v(x * 0.6, 0.2, if z > 0.0 { z * 0.8 } else { z })),
            4.2,
        );
        p.map_or(ll.p(v(x, -1.6, z)), |p| p) + ll.r * v(0.0, -o, 0.0)
    };
    let (mut folds, mut balls) = (Vec::new(), Vec::new());
    for s in [-1.0, 1.0] {
        balls.push(ll.r.inv(on(s * 0.88, 0.72, 0.0) - ll.c) / ll.s);
        // scowl
        folds.push(add(
            limb(
                &[v(0.3, 0.6, 0.0), v(0.6, 0.95, 0.08), v(1.05, 1.25, 0.05), v(1.45, 1.35, -0.05)]
                    .into_iter()
                    .map(|V3([x, z, o])| on(s * x, z, o))
                    .collect::<Vec<_>>(),
                &[0.24, 0.42, 0.4, 0.22],
                5,
            ),
            0.2,
        ));
        folds.push(add(
            limb(
                &[[0.55, 0.36], [0.95, 0.27], [1.35, 0.5]].into_iter().map(|[x, z]| on(s * x, z, -0.03)).collect::<Vec<_>>(),
                &[0.18, 0.27, 0.18],
                5,
            ),
            0.15,
        ));
        for i in 0..cfg.choose(3, 2) {
            // snarl folds down the muzzle
            let q = i as f64 * 0.3;
            folds.push(add(
                limb(
                    &[
                        on(s * (0.55 + q * 0.9), 0.12 - 0.05 * i as f64, -0.06),
                        on(s * (0.72 + q), -0.18, -0.02),
                        on(s * (0.74 + q), -0.5, -0.08),
                    ],
                    &[0.16, 0.23, 0.16],
                    4,
                ),
                0.1,
            ));
        }
        // horseshoe pad
        folds.push(add(
            limb(
                &[[0.0, -0.42], [0.42, -0.34], [0.6, 0.0], [0.42, 0.34]]
                    .into_iter()
                    .map(|[x, z]| on(s * x, z, 0.0))
                    .collect::<Vec<_>>(),
                &[0.26, 0.27, 0.26, 0.2],
                5,
            ),
            0.08,
        ));
        folds.push(sub(Sphere(on(s * 0.24, -0.02, 0.1), 0.24), 0.05)); // nostril
    }
    for (s, b) in [-1.0, 1.0].into_iter().zip(balls.iter().copied()) {
        folds.push(add(ll.sphere(b + v(0.0, 0.12, 0.0), cfg.pick(0.36, 0.42)), 0.02));
        if !cfg.fdm {
            folds.push(sub(ll.sphere(b + v(0.0, -0.32, 0.0), 0.13), 0.03));
        }
        let fang = vec![ll.p(v(s * 0.62, -1.5, -0.4)), ll.p(v(s * 0.66, -1.75, -0.95)), ll.p(v(s * 0.62, -1.68, -1.5))];
        folds.push(add(limb(&fang, &[cfg.pick(0.5, 0.6), cfg.pick(0.45, 0.6), cfg.pick(0.29, 0.58)], 4), 0.05));
        folds.push(add(
            limb(
                &[ll.p(v(s * 0.4, -1.62, -2.1)), ll.p(v(s * 0.4, -1.8, -1.72)), ll.p(v(s * 0.42, -1.76, -1.38))],
                &[cfg.pick(0.42, 0.57), cfg.pick(0.38, 0.57), cfg.pick(0.29, 0.57)],
                4,
            ),
            0.05,
        ));
        if !cfg.fdm {
            for [x, y, z, ln] in [[0.2, -1.82, -0.5, 0.42], [1.02, -1.2, -0.45, 0.5], [0.8, -1.35, -2.0, -0.5]] {
                folds.push(add(ll.cone(v(s * x, y, z), v(s * x, y - 0.05, z - ln), 0.34, 0.25), 0.03));
            }
        }
    }
    // tongue
    folds.push(add(
        limb(
            &[ll.p(v(0.0, 0.0, -1.7)), ll.p(v(0.0, -0.95, -1.78)), ll.p(v(0.0, -1.8, -1.85)), ll.p(v(0.0, -2.35, -2.35))],
            &[cfg.pick(0.42, 0.6), cfg.pick(0.42, 0.6), cfg.pick(0.42, 0.6), cfg.pick(0.37, 0.6)],
            5,
        ),
        0.06,
    ));
    // nose leaf: a spearhead with a midrib, leaning back
    let nn = Local { c: on(0.0, 0.28, -0.2), r: ll.r * rot(-20.0, 0.0, 0.0), s: ll.s };
    let t = cfg.pick(0.31, 0.5);
    let cfg2 = *cfg;
    let leaf = move |p: V3| {
        let V3([x, y, z]) = nn.r.inv(p - nn.c) / nn.s;
        let w =
            interp(z, &[-0.3, 0.1, 0.6, 1.0, 1.5, 1.9, 2.1], &[0.3, 0.36, 0.56, 0.56, 0.4, 0.29, 0.27]) + cfg2.pick(0.02, 0.12);
        let q = x.abs();
        let ridge = ((-(x / 0.17).powi(2)).exp() * 0.17) * (((2.2 - z) / 0.9).clamp(0.0, 1.0));
        smax(
            smax(q - w, y.abs() - t - ridge + (-((q - 0.3) / 0.12).powi(2)).exp() * cfg2.pick(0.08, 0.0), 0.18),
            (z - 2.15).max((-0.3) - z),
            0.15,
        ) * 0.75
            * nn.s
    };
    folds.push(add(Func(leaf, nn.c - V3::splat(3.0), nn.c + V3::splat(3.0)), 0.06));
    for s in [-1.0, 1.0] {
        folds.extend(ear(cfg, ll, s));
    }
    g.apply_ops(&folds);
}

/// Mantled wing on side s: arm, wrist, thumb claw, three fingers, membranes with tension ridges and tears.
fn wing(cfg: &Cfg, s: f64, lift: f64) -> Vec<Op> {
    let vv = |x: f64, y: f64, z: f64| v(s * x, y, z + lift);
    let root = v(s * 1.7, 1.7, 15.2);
    let (el, wr) = (vv(5.3, 4.3, 19.9), vv(6.6, 4.0, 26.0));
    let tips = vec![vv(11.6, 0.4, 24.4), vv(11.5, 2.6, 16.6), vv(9.0, 6.6, 9.6)];
    let low = v(s * 1.5, 3.0, 9.4);
    let bow = vec![v(s * 0.9, 0.4, 1.7), v(s * 1.3, 1.1, 1.0), v(s * 0.9, 1.3, 0.4)];
    let fing =
        tips.iter().copied().zip(bow.iter().copied()).map(|(t, b)| spline(&[wr, (wr + t) / 2.0 + b, t], 8)).collect::<Vec<_>>();
    let arm = spline(&[wr, el, root + v(0.0, 0.5, 0.0), low], 6);
    let mut ops = vec![
        add(limb(&[root, (root + el) / 2.0 + v(0.0, 0.5, -0.4), el], &[1.1, 0.82, 0.66], 6), 0.35),
        add(limb(&[el, (el + wr) / 2.0 + v(s * 0.3, 0.2, 0.0), wr], &[0.66, 0.62, 0.52], 6), 0.1),
        add(Sphere(el, 0.78), 0.15),
        add(Sphere(wr, 0.72), 0.15),
        add(
            limb(
                &[wr, wr + v(-s * 0.15, -0.8, 0.9), wr + v(s * 0.1, -1.8, 0.9), wr + v(s * 0.2, -2.3, 0.2)],
                &[cfg.pick(0.46, 0.58), cfg.pick(0.44, 0.58), cfg.pick(0.38, 0.58), cfg.pick(0.31, 0.56)],
                6,
            ),
            0.1,
        ),
    ];
    for ff in fing.iter() {
        ops.push(add(
            limb(
                &ff.iter().step_by(4).copied().collect::<Vec<_>>(),
                &[cfg.pick(0.5, 0.6), cfg.pick(0.46, 0.6), cfg.pick(0.43, 0.6), cfg.pick(0.35, 0.58)],
                4,
            ),
            0.1,
        ));
        ops.push(add(Sphere(ff[ff.len() / 2], cfg.pick(0.55, 0.62)), 0.1));
    }
    let t = cfg.pick(0.76, 1.3);
    let ee = fing.iter().chain([&arm]).map(|ff| polyline(ff)).collect::<Vec<_>>();
    let tears = Pair([[[0.42, 0.28], [0.6, 0.26], [0.42, 0.3]], [[0.6, 0.24], [0.4, 0.3], [0.62, 0.26]]]);
    for i in 0..3 {
        let (depth, sag, [v0, dv]) = ([0.2, 0.22, 0.3][i], [0.8, 1.0, 1.1][i], tears[s][i]);
        let edge = |q: f64| 1.0 - depth * (PI * q).sin() - dv * (1.0 - (q - v0).abs() / 0.17).max(0.0);
        let (a, b) = (&ee[i], &ee[i + 1]);
        let n = (a(0.6) - a(0.0)).cross(b(0.6) - a(0.0)).unit();
        let n = if n[1] > 0.0 { n } else { -n };
        let at = |u: f64, v: f64| a(u) * (1.0 - v) + b(u) * v + n * sag * (PI * v).sin() * (0.5 * PI * (u * 1.3).min(1.0)).sin();
        // scallops and tears are part of the outline and keep the full thickness
        let net = (0..=14)
            .map(|i| (0..=24).map(|j| at(edge(j as f64 / 24.0) * i as f64 / 14.0, j as f64 / 24.0)).collect())
            .collect::<Vec<_>>();
        ops.extend(sheet(&net, t, 0.015));
        for &q in if i < 2 { &[0.33, 0.67][..] } else { &[0.25, 0.5, 0.78] } {
            ops.push(add(
                limb(
                    &linspace(0.3, edge(q) - 0.02, 9).map(|u| at(u, q)).collect::<Vec<_>>(),
                    &[vec![t * 0.5], vec![t * 0.66; 7], vec![t * 0.55]].concat(),
                    2,
                ),
                0.12,
            ));
        }
    }
    let sh = polyline(&[root, (root + wr) / 2.0 + v(s * 0.1, -0.5, 0.2), wr]);
    ops.extend(membrane(
        sh,
        polyline(&[root, el, wr]),
        Panel { t: t, nu: 10, nv: 3, sag: 0.15, hint: v(0.0, 1.0, 0.0), closed: true, k: 0.03, ..Panel::default() },
    ));
    ops
}

/// Torn-out eyes on a cord: each a ball with a sunk pupil.
fn collar(cfg: &Cfg, f: &mut Field) {
    let n = cfg.choose(9, 7);
    let mut pp = Vec::new();
    for i in 0..n {
        let a = (i as f64 / (n as f64 - 1.0) - 0.5) * 2.75;
        let o = v(0.0, -0.3 - 0.3 * a.cos(), 15.6 - 1.45 * a.cos().powi(2));
        if let Some(p) = f.surface_point(o, v(a.sin(), -a.cos(), 0.0), 4.0) {
            pp.push([p, v(a.sin(), -a.cos(), 0.12).unit()]);
        }
    }
    f.add(
        limb(
            &pp.iter().copied().map(|[p, d]| p + d * 0.1 + v(0.0, 0.0, 0.45)).collect::<Vec<_>>(),
            &vec![cfg.pick(0.33, 0.5); pp.len()],
            5,
        ),
        0.05,
    );
    let r = cfg.pick(0.62, 0.78);
    for [p, d] in pp.iter().copied() {
        let c = p + d * 0.32;
        f.add(Sphere(c, r), 0.03);
    }
    for [p, d] in pp.iter().copied() {
        let c = p + d * 0.32;
        f.sub(Ellipsoid(c + d * (r + 0.02), v(0.27, 0.27, 0.2), frame_part(d, v(0.0, 0.0, 1.0))), 0.04);
    }
}

fn loincloth(cfg: &Cfg, f: &mut Field) {
    let mut belt = Vec::new();
    for a in linspace(0.0, 2.0 * PI, 41) {
        let p = f.surface_point(v(0.0, 1.5, 10.2), v(a.sin(), -a.cos(), 0.0), 3.2);
        belt.push(p.map_or(v(2.2 * a.sin(), 1.5 - 2.0 * a.cos(), 10.2), |p| p));
    }
    for &o in cfg.choose(&[-0.36, 0.36][..], &[0.0][..]) {
        f.add(
            limb(&belt.iter().copied().map(|p| p + v(0.0, 0.0, o)).collect::<Vec<_>>(), &vec![cfg.pick(0.42, 0.66); 41], 2),
            0.05,
        );
    }
    // front panel, falling between the thighs onto the stone and over it
    let y0 = belt.iter().copied().map(|p| p[1]).collect::<Vec<_>>().iter().copied().fold(f64::MAX, f64::min) - 0.15;
    let pts = [[10.3, y0], [9.2, y0 - 0.45], [7.2, y0 - 0.65], [5.6, y0 - 1.0], [5.15, y0 - 1.7]];
    let cc = spline(&pts.map(|q| v(0.0, q[1], q[0])), 6);
    let t = cfg.pick(0.4, 0.58);
    for i in 0..cc.len() - 1 {
        let u = i as f64 / (cc.len() as f64 - 2.0);
        let d = cc[i + 1] - cc[i];
        let rr = frame_part(d, v(0.0, -1.0, 0.2));
        f.add(Cuboid((cc[i] + cc[i + 1]) / 2.0, v(1.15 + 0.3 * u, t, d.len() / 2.0 + 0.25), 0.2, rr), 0.12);
    }
    for s in [-1.0, 1.0] {
        // crossed bones, and the hem's fringe
        let c = v(0.0, y0 - 1.0, 7.9);
        let (a, b) = (c + v(-0.85, 0.12, -s * 0.85), c + v(0.85, 0.12, s * 0.85));
        f.add(Cone(a, b, cfg.pick(0.24, 0.34), cfg.pick(0.24, 0.34)), 0.03);
        for (e, q) in [(a, -1.0), (b, 1.0)] {
            for w in [-1.0, 1.0] {
                f.add(Sphere(e + v(q * 0.12 + w * 0.16 * s, 0.0, q * s * 0.12 - w * 0.16), cfg.pick(0.27, 0.34)), 0.04);
            }
        }
    }
    for i in 0..cfg.choose(6, 4) {
        let x = (i as f64 / (cfg.pick(6.0, 4.0) - 1.0) - 0.5) * 2.5;
        f.add(
            Cone(v(x, y0 - 1.5, TOP + 0.3), v(x * 1.15, y0 - 2.5, TOP + 0.12), cfg.pick(0.33, 0.45), cfg.pick(0.33, 0.45)),
            0.04,
        );
    }
    for s in [-1.0, 1.0] {
        // wristlets of two rows of beads
        let d = (ELB[s] - WRI[s]).unit();
        let rr = frame_part(d, v(0.0, 0.0, 1.0));
        for &o in cfg.choose(&[0.35, 0.95][..], &[0.6][..]) {
            let m = cfg.choose(9, 7);
            for i in 0..m {
                let a = 2.0 * PI * i as f64 / m as f64;
                f.add(Sphere(WRI[s] + d * o + (rr.0[0] * a.cos() + rr.0[1] * a.sin()) * 0.72, cfg.pick(0.33, 0.45)), 0.06);
            }
        }
    }
}

/// Sacrificial knife: a flint blade flaked in scallops, bound into a haft with a knob.
fn knife_ops(cfg: &Cfg) -> (Vec<Op>, V3, V3) {
    let ax = v(-0.42, -0.1, 1.0).unit();
    let c = WRI[-1.0] + v(0.0, -1.0, 0.55);
    let rr = frame_part(ax, v(0.35, -1.0, 0.0));
    let kk = Local { c: c, r: rr, s: 1.0 };
    let (l0, l1) = (1.6, 7.6);
    let cfg2 = *cfg;
    let blade = move |p: V3| {
        let V3([x, y, z]) = kk.r.inv(p - kk.c) / kk.s;
        let u = ((z - l0) / (l1 - l0)).clamp(0.0, 1.0);
        let w = interp(u, &[0.0, 0.12, 0.35, 0.6, 0.85, 1.0], &[0.6, 1.1, 1.5, 1.35, 0.8, 0.25]) + cfg2.pick(0.0, 0.1);
        let q = (x.abs() / w).clamp(0.0, 1.2);
        let nick = (z * PI / 0.75 + (if x > 0.0 { 1.3 } else { 0.0 })).sin().abs() * 0.07;
        let th = cfg2.pick(0.68, 0.88) - q * 0.26;
        let scar = (((z - x.abs() * 0.55) * PI / 0.95 + (if x > 0.0 { 1.1 } else { 0.0 }) + (if y > 0.0 { 0.8 } else { 0.0 }))
            .sin()
            .abs()
            * cfg2.pick(0.07, 0.04))
            * ((q * 2.5 - 0.4).clamp(0.0, 1.0));
        smax(smax(x.abs() - w + nick, y.abs() - th + scar, 0.12), (z - l1).max((l0 - 0.6) - z), 0.15) * 0.7
    };
    let mut ops = vec![
        add(kk.cone(v(0.0, 0.0, -1.7), v(0.0, 0.0, 1.6), 0.5, 0.58), 0.0),
        add(kk.sphere(v(0.0, 0.0, -1.95), 0.8), 0.1),
        add(Func(blade, kk.c - V3::splat(9.0), kk.c + V3::splat(9.0)), 0.08),
    ];
    for &z in cfg.choose(&[1.25, 1.65, 2.05][..], &[1.4, 2.0][..]) {
        ops.push(add(Ring(kk.p(v(0.0, 0.0, z)), ax.unit(), 0.5, cfg.pick(0.24, 0.32)), 0.05));
    }
    (ops, c, ax)
}

/// Hunahpu's head, hanging by its bound topknot.
fn trophy_ops(cfg: &Cfg) -> Vec<Op> {
    let ll = *TROPHY;
    // sloping, lengthened skull one line, brow to nose tip
    let mut ops = vec![
        add(ll.ell(v(0.0, 0.3, 0.35), v(1.3, 1.55, 1.4), M3::ID), 0.0),
        add(ll.ell(v(0.0, 0.35, 1.2), v(1.05, 1.1, 1.1), rot(20.0, 0.0, 0.0)), 0.35),
        add(ll.ell(v(0.0, -0.55, -0.75), v(1.0, 0.9, 1.05), M3::ID), 0.35),
        add(ll.ell(v(0.0, -1.15, -1.5), v(0.5, 0.45, 0.4), M3::ID), 0.2),
        add(ll.cone(v(0.0, 0.35, -0.7), v(0.0, 0.45, -2.35), 0.92, 0.85), 0.2),
        add(
            limb(&[ll.p(v(0.0, -1.0, 0.95)), ll.p(v(0.0, -1.5, 0.25)), ll.p(v(0.0, -1.75, -0.35))], &[0.25, 0.27, 0.36], 5),
            0.12,
        ),
        sub(ll.ell(v(0.0, -1.6, -0.98), v(0.42, 0.45, cfg.pick(0.2, 0.26)), M3::ID), 0.05),
    ];
    for s in [-1.0, 1.0] {
        // shut lid lashes
        ops.push(add(ll.sphere(v(s * 0.3, -1.4, -0.42), 0.24), 0.08));
        ops.push(sub(ll.ell(v(s * 0.55, -1.42, 0.1), v(0.42, 0.3, 0.32), M3::ID), 0.15));
        ops.push(add(ll.ell(v(s * 0.55, -1.12, 0.08), v(0.42, 0.3, 0.32), M3::ID), 0.04));
        ops.push(add(
            limb(
                &[ll.p(v(s * 0.22, -1.38, 0.45)), ll.p(v(s * 0.6, -1.35, 0.55)), ll.p(v(s * 1.0, -0.95, 0.35))],
                &[0.2, 0.22, 0.18],
                4,
            ),
            0.08,
        ));
        ops.push(add(
            limb(
                &[ll.p(v(s * 0.2, -1.4, -0.08)), ll.p(v(s * 0.55, -1.42, -0.17)), ll.p(v(s * 0.92, -1.05, -0.05))],
                &[0.15, 0.17, 0.14],
                4,
            ),
            0.03,
        ));
        ops.push(add(ll.ell(v(s * 0.72, -0.95, -0.55), v(0.42, 0.4, 0.36), M3::ID), 0.2));
        ops.push(add(
            limb(
                &[ll.p(v(s * 0.42, -1.32, -0.95)), ll.p(v(0.0, -1.52, -0.74)), ll.p(v(0.0, -1.52, -0.74)) + v(0.0, 0.0, 0.01)],
                &[0.2, 0.22, 0.22],
                3,
            ),
            0.05,
        ));
        ops.push(add(
            limb(
                &[ll.p(v(s * 0.42, -1.3, -1.0)), ll.p(v(0.0, -1.46, -1.24)), ll.p(v(0.0, -1.46, -1.24)) + v(0.0, 0.0, 0.01)],
                &[0.2, 0.24, 0.24],
                3,
            ),
            0.05,
        ));
        let ax = ll.r * v(s, -0.35, 0.0).unit();
        let e = ll.p(v(s * 1.35, -0.1, -0.45));
        // ear flare
        ops.push(add(ll.sphere(v(s * 1.2, 0.0, -0.4), 0.45), 0.1));
        ops.push(add(Ring(e, ax.unit(), 0.4, cfg.pick(0.33, 0.42)), 0.05));
        if !cfg.fdm {
            ops.push(sub(Sphere(e + ax * 0.4, 0.24), 0.04));
        }
    }
    // hair combed up into the topknot, a band round it
    for i in 0..cfg.choose(14, 9) {
        let a = 2.0 * PI * i as f64 / cfg.pick(14.0, 9.0) + 0.2;
        let front = (-a.cos() * -1.0).max(0.0);
        let z0 = if a.cos() > 0.0 { -0.6 + 1.75 * front.powf(0.6) } else { -0.7 };
        let pp = vec![
            ll.p(v(1.36 * a.sin(), 0.3 - 1.42 * a.cos(), z0)),
            ll.p(v(1.3 * a.sin(), 0.32 - 1.25 * a.cos(), 1.15 + 0.2 * front)),
            ll.p(v(0.75 * a.sin(), 0.4 - 0.7 * a.cos(), 2.15)),
            ll.p(v(0.3 * a.sin(), 0.4 - 0.3 * a.cos(), 2.75)),
        ];
        ops.push(add(
            limb(&pp, &[cfg.pick(0.32, 0.46), cfg.pick(0.36, 0.48), cfg.pick(0.36, 0.44), cfg.pick(0.34, 0.42)], 4),
            0.05,
        ));
    }
    ops.push(add(Ring(ll.p(v(0.0, 0.4, 2.55)), ll.r.0[2].unit(), 0.45, cfg.pick(0.32, 0.4)), 0.05));
    // torn neck
    ops.push(sub(ll.ell(v(0.0, 0.45, -3.0), v(0.62, 0.6, 0.42), M3::ID), 0.1));
    for i in 0..cfg.choose(8, 6) {
        let a = 2.0 * PI * i as f64 / cfg.pick(8.0, 6.0);
        let ln = [0.55, 0.95, 0.35, 0.75][i % 4];
        let p = ll.p(v(0.72 * a.sin(), 0.45 - 0.7 * a.cos(), -2.2));
        ops.push(add(Cone(p, p + v(0.06 * a.sin(), 0.0, -ln), cfg.pick(0.4, 0.57), cfg.pick(0.36, 0.56)), 0.08));
    }
    ops.push(add(ll.cone(v(0.0, 0.7, -2.0), v(0.0, 0.75, -3.15), 0.4, 0.38), 0.05)); // stub of the spine
    ops
}

/// Relief height of a carved skull at panel coordinates p, q in units of r (0 at its centre).
fn skull(cfg: &Cfg, p: f64, q: f64, r: f64) -> f64 {
    let (p, q) = (p / r, q / r);
    let d = ((p / 0.92).powi(2) + ((q - 0.18) / 0.8).powi(2)).sqrt();
    let h = 0.62 * (1.0 - d.powi(2)).clamp(0.0, 1.0).sqrt();
    let jaw = ((0.56 - p.abs()) / 0.12).clamp(0.0, 1.0) * ((q + 0.98) / 0.12).clamp(0.0, 1.0) * ((0.1 - q) / 0.1).clamp(0.0, 1.0);
    let mut h = h.max(0.44 * jaw);
    for s in [-1.0, 1.0] {
        h = h - 0.62 * (1.25 - (((p - s * 0.38) / 0.27).powi(2) + ((q - 0.12) / 0.27).powi(2)).sqrt()).clamp(0.0, 1.0).powf(0.6);
    }
    let mut h = h - 0.4 * (1.2 - p.abs() / 0.13 - (q + 0.27).abs() / 0.2).clamp(0.0, 1.0);
    if !cfg.fdm {
        let teeth =
            if p.abs() < 0.52 { (1.0 - (modulo(p / 0.22 + 0.5, 1.0) - 0.5).abs().abs() / 0.18).clamp(0.0, 1.0) } else { 0.0 };
        h = h - (if q < -0.45 { 0.16 * teeth } else { 0.0 });
    }
    (h - (if p.abs() < 0.55 { 0.3 * (-((q + 0.66) / 0.07).powi(2)).exp() } else { 0.0 })).max(0.0)
}

/// Stepped fret (xicalcoliuhqui): 1 where the stone is raised. w: length of one unit; hh: half height.
fn fret(p: f64, q: f64, w: f64, hh: f64) -> f64 {
    let n = 6.0;
    let c = (modulo(p / w, 1.0) * n).floor();
    let r = (((q + hh) / (2.0 * hh)).clamp(0.0, 0.999) * 4.0).floor();
    // rows from the bottom
    let mm = [
        [1.0, 1.0, 1.0, 1.0, 1.0, 0.0],
        [1.0, 0.0, 0.0, 0.0, 1.0, 0.0],
        [1.0, 0.0, 1.0, 1.0, 1.0, 0.0],
        [1.0, 0.0, 0.0, 0.0, 0.0, 0.0],
    ];
    mm[r as usize][c as usize]
}

fn platform(cfg: &Cfg, f: &mut Field, seed: u64) {
    let cfg = *cfg;
    let (nz, nf) = (Arc::new(Noise3::new(1.1, seed)), Arc::new(Noise3::new(0.45, seed + 1)));
    let step = |hx: f64, hy: f64, z0: f64, z1: f64, skulls: bool| {
        let (c, nz, nf) = (PC, nz.clone(), nf.clone());
        let fn_ = move |at: V3| {
            let (x, y) = (at[0] - c[0], at[1] - c[1]);
            let (m, hh) = ((z0 + z1) / 2.0, (z1 - z0) / 2.0);
            let q = at[2] - m;
            let top = q > hh - cfg.pick(0.76, 1.15); // plain moulding along the upper edge
            let (fx, fy) = (x.abs() - hx, y.abs() - hy);
            let p = if fy > fx { x } else { y }; // along the nearer face
            // four across the front and the back, three on each side
            let rel = if skulls {
                let n = if fy > fx { 4.0 } else { 3.0 };
                let half = (if fy > fx { hx } else { hy }) - 0.25;
                let w = 2.0 * half / n;
                let pp = modulo(p + half, w) - w / 2.0;
                if p.abs() < half { 0.85 * skull(&cfg, pp, q + 0.36, 1.05) } else { 0.0 }
            } else {
                let half = if fy > fx { hx } else { hy };
                let w = 2.0 * (half - 0.2) / (2.0 * half / 3.9).round_ties_even();
                if p.abs() < half - 0.2 { cfg.pick(0.3, 0.34) * fret(p + half - 0.2, q + 0.36, w, hh - 0.36) } else { 0.0 }
            };
            let inset = if top { 0.0 } else { 0.38 - rel };
            let d = fx.max(fy) + inset;
            let d = smax(d, q.abs() - hh, 0.25);
            let wear = 0.09 * nz.at(at) + cfg.pick(0.03, 0.0) * nf.at(at);
            (d + wear) * 0.7
        };
        Func(fn_, v(c[0] - hx - 0.4, c[1] - hy - 0.4, z0 - 0.3), v(c[0] + hx + 0.4, c[1] + hy + 0.4, z1 + 0.4))
    };
    f.add(step(LOWER[0], LOWER[1], -0.4, MID, false), 0.05);
    f.add(step(UPPER[0], UPPER[1], MID - 0.3, TOP, true), 0.05);
    // chipped corners and a crack across the top
    for [x, y, z, r] in [
        [-6.2, -3.7, 5.0, 0.95],
        [6.3, 6.3, 4.9, 1.3],
        [-8.2, -5.5, 2.4, 1.1],
        [8.2, 1.5, 2.6, 0.8],
        [2.6, -5.7, 2.6, 0.65],
        [3.0, 8.2, 2.4, 0.8],
    ] {
        f.sub(Ellipsoid(v(x, y, z), v(r, r * 0.8, r * 0.75), rot(20.0 * x, 15.0 * y, 40.0 * x)), 0.08);
    }
    for ppp in [
        vec![v(-6.4, 1.6, TOP), v(-4.4, 2.4, TOP), v(-3.2, 4.0, TOP), v(-3.6, 5.2, TOP), v(-3.0, 6.6, TOP), v(-3.2, 6.1, 3.6)],
        vec![v(6.4, 2.8, TOP), v(4.6, 3.4, TOP), v(3.6, 5.0, TOP), v(4.0, 6.5, TOP)],
    ] {
        f.sub(limb(&ppp, &vec![cfg.pick(0.17, 0.25); ppp.len()], 4), 0.05);
    }
}

fn ground(rr: f64, seed: u64) -> impl Prim {
    let flags = heightfield(Style::Flagstone, seed);
    let fn_ = move |p: V3| {
        let q = (p[0] * p[0] + p[1] * p[1]).sqrt();
        let h = 0.05 + 0.85 * flags(p[0], p[1]) * ((rr - q) / 0.9).clamp(0.0, 1.0);
        (p[2] - h.max(-0.2)) * 0.75
    };
    Func(fn_, v(-rr, -rr, -0.7), v(rr, rr, 1.0))
}

/// The twin's blowgun, dropped across the flags, and the rubber ball his head will replace.
fn props(cfg: &Cfg, f: &mut Field) {
    let (a, b) = (v(-9.6, -4.6, 0.95), v(1.9, -10.0, 0.95));
    let d = (b - a).unit();
    f.add(Cone(a, b, 0.66, 0.66), 0.08);
    for [q, w] in [[0.0, 0.55], [0.33, 0.35], [0.62, 0.35], [1.0, 0.55]] {
        // mouthpiece, cord bindings, muzzle
        let c = a + (b - a) * q;
        for &o in if w < 0.5 { &[-0.3, 0.05, 0.4][..] } else { &[0.0] } {
            f.add(Ring(c + d * o, d.unit(), 0.62, if w < 0.5 { cfg.pick(0.2, 0.28) } else { 0.3 }), 0.05);
        }
    }
    for (e, s) in [(a, -1.0), (b, 1.0)] {
        f.sub(Cone(e + d * s * cfg.pick(0.45, 0.6), e + d * s * 1.5, cfg.pick(0.32, 0.36), cfg.pick(0.32, 0.36)), 0.04);
    }
    let (c, r) = (v(5.9, -7.4, 1.65), 1.75);
    f.add(Sphere(c, r), 0.08);
    for &n in cfg.choose(
        &[v(1.0, 0.3, 0.4), v(-0.4, 1.0, 0.5), v(0.2, -0.5, 1.0), v(0.8, -0.8, 0.1)][..],
        &[v(1.0, 0.3, 0.4), v(-0.4, 1.0, 0.5)][..],
    ) {
        // wound strips of rubber
        f.sub(Ring(c, n.unit(), r + 0.02, cfg.pick(0.13, 0.18)), 0.05);
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1554;
    let (rr, hh, r_top) = base_dims(25.0);
    let mut f = Field::new(v(-rr, -rr, -0.7), v(rr, rr, 30.0), cfg.vox(0.08));
    let mut rng = Rng::new(seed);
    body(&mut f);
    f.add(Cone(v(0.0, -0.6, 15.6), HEAD.p(v(0.0, 0.5, -0.4)), 1.65, 1.5), 0.3);
    fur(cfg, &mut f, seed);
    ruff(cfg, &mut f, &mut rng);
    loincloth(cfg, &mut f);
    collar(cfg, &mut f);
    for [s, lift] in [[-1.0, 0.5], [1.0, 0.0]] {
        f.apply_ops(&wing(cfg, s, lift));
    }
    // Parts built on their own grid, so that their cuts do not reach the body.
    let merge = |f: &mut Field, sculpt: &dyn Fn(&mut Field), lo: V3, hi: V3, k: f64| {
        let mut g = Field::new(lo, hi, f.h);
        sculpt(&mut g);
        f.add(Func(|p: V3| g.sample(p), lo + V3::splat(0.2), hi - V3::splat(0.2)), k);
    };
    merge(&mut f, &|g| head(cfg, g), HEAD.c - v(6.2, 4.6, 4.2), HEAD.c + v(6.2, 4.0, 8.2), 0.08);
    let (mut kn, c, ax) = knife_ops(cfg);
    kn.extend(fist(cfg, WRI[-1.0], c, ax, v(0.1, 1.0, -0.3), 1.0, 1.0, 0.5));
    f.apply_ops(&kn);
    merge(&mut f, &|g| g.apply_ops(&trophy_ops(cfg)), TROPHY.c - V3::splat(4.0), TROPHY.c + V3::splat(4.0), 0.03);
    let top = TROPHY.p(v(0.0, 0.4, 2.5));
    let c = v(6.05, -6.35, 15.3);
    f.add(
        limb(
            &[top, (top + c) / 2.0, c, c + v(0.2, -0.2, 1.4), c + v(0.7, -0.9, 2.3), c + v(1.0, -1.5, 1.7)],
            &[0.5, 0.5, 0.5, 0.58, 0.58, cfg.pick(0.37, 0.58)],
            6,
        ),
        0.08,
    );
    f.apply_ops(&fist(cfg, WRI[1.0], c, v(0.05, 0.05, 1.0), v(0.0, 1.0, 0.1), 1.0, -1.0, 0.4));
    platform(cfg, &mut f, seed);
    feet(cfg, &mut f);
    f.add(ground(r_top, seed + 3), 0.05);
    props(cfg, &mut f);
    f.floor(-0.55);
    f.map(|p, d| d.max(p[0].hypot(p[1]) - (if p[2] < 0.6 { r_top - 0.12 } else { rr - 0.1 })));
    f.fill_voids();
    let head_top = HEAD.p(v(0.0, 0.35, 1.95))[2];
    let m = f.to_solid()?.simplify(cfg.vox(0.009));
    let m = bevel_base(25.0, cfg).union(&m.translate(0.0, 0.0, hh));
    let m = largest(m);
    figure(m, &[("head_top", head_top)])
}

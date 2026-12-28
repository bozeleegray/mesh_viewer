//! Solar, Large, 50 mm base: the greatest of the angels, treading a fiend back into the crack it climbed out of.
use crate::bases::Style;
use crate::geom::{basis, interp, linspace, rot, v, Pair, M3, V3};
use crate::kits::human;
use crate::kits::limbs::{limb, FlatCone};
use crate::kits::monster::num::{arclen, interp3, Cells};
use crate::kits::monster::yokai;
use crate::kits::monster::yokai::{lay, on, Drape};
use crate::kits::undead::spline;
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Cuboid, Ellipsoid, Field, Func, Local, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::LazyLock;

static PEL: LazyLock<Local> = LazyLock::new(|| Local { c: v(0.2, 0.6, 19.9), r: rot(8.0, -4.0, 6.0), s: 1.5 });
static CH: LazyLock<Local> = LazyLock::new(|| Local { c: v(-0.3, -0.7, 27.0), r: rot(9.0, 5.0, -20.0), s: 1.5 });
static HD: LazyLock<Local> = LazyLock::new(|| Local { c: v(0.1, -2.6, 36.0), r: rot(16.0, 4.0, 16.0), s: 1.26 });
static HIP: LazyLock<Pair<V3>> = LazyLock::new(|| Pair([PEL.p(v(-1.45, 0.1, -0.4)), PEL.p(v(1.45, -0.1, -0.4))]));
const KNEE: Pair<V3> = Pair([v(-4.6, 0.7, 10.6), v(4.4, -8.9, 17.6)]);
const ANK: Pair<V3> = Pair([v(-5.6, 5.4, 2.7), v(3.6, -6.9, 8.9)]);
const FOOT: Pair<V3> = Pair([v(-0.55, -1.0, 0.0), v(0.1, -1.0, 0.0)]);
const SOLE: Pair<f64> = Pair([0.95, 7.2]);
static SH: LazyLock<Pair<V3>> = LazyLock::new(|| Pair([CH.p(v(-3.35, 0.2, 2.35)), CH.p(v(3.35, 0.0, 2.2))]));
const ELB: Pair<V3> = Pair([v(-11.3, 1.4, 34.6), v(9.3, -4.6, 25.0)]);
const WR: Pair<V3> = Pair([v(-8.6, -2.6, 40.6), v(8.9, -11.0, 27.2)]);
const GRIP: V3 = v(-7.6, -3.0, 42.6);
static SWORD: LazyLock<V3> = LazyLock::new(|| v(0.62, 0.16, 0.77).unit());
const FIST: V3 = v(8.7, -12.9, 27.8);
static FH: LazyLock<Local> = LazyLock::new(|| Local { c: v(4.6, -14.6, 5.2), r: rot(-24.0, 6.0, 10.0), s: 1.55 });
const COLLAR: V3 = v(4.4, -11.4, 5.0);
fn floor(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    f.add(yokai::ground(25.0, Style::Flagstone, 1611, 0.6, 1.0), 0.0);
    // cracks running out from the pit
    let c = v(4.0, -6.0, 0.0);
    for (_, a) in [-160.0_f64, -128.0, -62.0, -12.0, 34.0, 78.0, 122.0, 172.0].into_iter().map(f64::to_radians).enumerate() {
        let (d, s) = (v(a.cos(), a.sin(), 0.0), v(-a.sin(), a.cos(), 0.0));
        let ll = (9.0 + rng.uniform(8.0, 13.0)).min(24.0);
        let pp = linspace(0.0, 1.0, 7)
            .map(|t| {
                c + d * (6.0 + (ll - 6.0) * t)
                    + s * (if t != 0.0 { rng.uniform(-1.1, 1.1) } else { 0.0 })
                    + v(0.0, 0.0, 0.55 + 0.3 * t)
            })
            .collect::<Vec<_>>();
        for i in 0..6 {
            f.sub(Cone(pp[i], pp[i + 1], 0.72 - 0.07 * i as f64, 0.65 - 0.07 * i as f64), cfg.pick(0.08, 0.35));
        }
    }
    // paving slabs heaved up round the rim
    for (_, [a, r, tilt, w]) in [
        [-172.0_f64, 10.4_f64, 26.0_f64, 2.7_f64],
        [150.0, 10.0, 34.0, 2.4],
        [104.0, 7.6, 30.0, 2.8],
        [62.0, 9.4, 38.0, 2.5],
        [22.0, 11.2, 28.0, 2.9],
        [-14.0, 13.0, 24.0, 2.3],
    ]
    .into_iter()
    .enumerate()
    {
        let q = a.to_radians();
        let p = c + v(q.cos(), q.sin(), 0.0) * r;
        if ((p[0] - ANK[-1.0][0]).abs() < 3.4 && (p[1] - 4.0).abs() < 4.0) || p[0].hypot(p[1]) > 21.0 {
            continue;
        }
        let mm = rot(0.0, 0.0, a) * rot(0.0, tilt, 0.0) * rot(0.0, 0.0, rng.uniform(-18.0, 18.0));
        f.add(Cuboid(p + v(0.0, 0.0, 1.45), v(2.1, w, 0.62), 0.12, mm), 0.06);
        if !cfg.fdm {
            f.sub(
                Cone(p + v(0.0, 0.0, 0.7) + mm * v(-2.2, -0.6, 0.72), p + v(0.0, 0.0, 0.7) + mm * v(2.2, 0.8, 0.72), 0.2, 0.2),
                0.06,
            );
        }
    }
    for _ in 0..26 {
        // rubble
        let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(7.0, 20.0));
        let p = c + v(a.cos(), a.sin(), 0.0) * r;
        if p[0].hypot(p[1]) < 21.5 {
            let e = rng.uniform(0.45, 1.0);
            f.add(
                Cuboid(lay(f, p[0], p[1], 0.05, 1.6), v(e, e * 0.8, e * 0.6), 0.1, {
                    let r = V3(std::array::from_fn(|_| rng.uniform(0.0, 90.0)));
                    rot(r[0], r[1], r[2])
                }),
                0.05,
            );
        }
    }
}

/// Tongues of hellfire licking up round the fiend's flanks: broad leaves of fire with a twisting point and a lesser tongue.
fn flames(cfg: &Cfg, f: &mut Field) {
    for [x, y, h, a, w] in [
        [-4.9_f64, -5.6_f64, 9.5_f64, 200.0_f64, 1.7_f64],
        [-2.2, -1.6, 7.0, 130.0, 1.5],
        [3.0, 0.9, 8.6, 95.0, 1.8],
        [8.6, -0.6, 10.5, 60.0, 1.8],
        [12.0, -4.4, 7.0, 15.0, 1.5],
    ] {
        let q = a.to_radians();
        let (o, e, t) = (v(x, y, 0.4), v(q.cos(), q.sin(), 0.0), v(-q.sin(), q.cos(), 0.0));
        for (sg, hh, ww) in [(1.0, 1.0, 1.0), (-1.0, 0.58, 0.72)] {
            let cc = spline(
                &[
                    o + t * sg * 0.3 * w,
                    o + t * sg * 1.05 * w + v(0.0, 0.0, 0.3 * h * hh) + e * 0.7,
                    o + t * sg * 0.45 * w + v(0.0, 0.0, 0.66 * h * hh) + e * 0.4,
                    o + t * sg * 1.25 * w + v(0.0, 0.0, h * hh) + e * 1.3,
                ],
                5,
            );
            for i in 0..cc.len() - 1 {
                let u = i as f64 / (cc.len() as f64 - 2.0);
                let r = (w * ww * (0.75 + 0.35 * (PI * (1.5 * u).min(1.0)).sin()) * (1.0 - u).powf(0.5)).max(cfg.pick(0.36, 0.6));
                let g = cc[i + 1] - cc[i];
                f.add(
                    Ellipsoid(
                        (cc[i] + cc[i + 1]) / 2.0,
                        v((0.55 * r).max(cfg.pick(0.38, 0.62)), r, g.len() * 0.8 + 0.3),
                        basis(g, t),
                    ),
                    0.2,
                );
            }
        }
    }
}

fn fiend(cfg: &Cfg, f: &mut Field) {
    let ll = *FH;
    // back and shoulders heaving out of the pit
    let mut ops = vec![
        add(Ellipsoid(v(3.8, -5.4, 1.8), v(6.2, 5.6, 4.6), M3::ID), 0.3),
        add(Ellipsoid(v(3.8, -7.6, 3.2), v(6.9, 3.4, 3.1), rot(0.0, 0.0, 4.0)), 0.8),
        add(limb(&[v(3.9, -8.0, 4.4), v(4.3, -11.0, 4.9), ll.p(v(0.0, 0.7, -0.1))], &[3.1, 2.7, 2.2], 6), 0.7),
    ];
    for sx in [-1.0, 1.0] {
        // shoulder blades
        ops.push(add(Ellipsoid(v(3.8 + sx * 3.0, -5.0, 4.0), v(2.0, 3.0, 2.2), rot(12.0, sx * 22.0, sx * 14.0)), 0.35));
        ops.push(add(
            limb(
                &[v(3.9 + sx * 1.2, -9.8, 5.9), v(3.8 + sx * 3.6, -8.4, 5.2), v(3.8 + sx * 6.0, -8.0, 3.8)],
                &[1.2, 1.5, 1.4],
                6,
            ),
            0.4,
        ));
    }
    // arms: the right flung forward, claws raking the floor; the left doubled up, heaving at the rim
    let arms = [
        [v(-2.4, -8.2, 3.5), v(-8.2, -8.6, 5.3), v(-10.4, -13.6, 2.0), v(-0.35, -0.94, 0.0)],
        [v(10.0, -8.2, 3.6), v(15.6, -5.6, 5.9), v(16.6, -10.4, 2.1), v(0.1, -1.0, 0.0)],
    ];
    for [sh, el, wr, fw] in arms.iter().copied() {
        let (u, vv) = ((el - sh).unit(), (wr - el).unit());
        let up = v(0.0, 0.0, 1.0);
        // elbow spur
        ops.push(add(Ellipsoid(sh + u * 0.6, v(2.0, 2.1, 2.6), basis(u, up)), 0.6));
        ops.push(add(limb(&[sh, el], &[1.6, 1.15], 6), 0.4));
        ops.push(add(Ellipsoid(sh * 0.45 + el * 0.55 + up * 0.55, v(1.15, 1.1, 2.1), basis(u, up)), 0.25));
        ops.push(add(Ellipsoid(sh * 0.45 + el * 0.55 - up * 0.6, v(1.1, 1.0, 2.2), basis(u, up)), 0.25));
        ops.push(add(limb(&[el, el * 0.65 + wr * 0.35, wr], &[1.2, 1.45, 0.85], 6), 0.35));
        ops.push(add(Cone(el, el - vv * 1.9 + up * 0.5, 0.75, cfg.pick(0.32, 0.55)), 0.15));
        let sd = fw.cross(up);
        ops.push(add(Ellipsoid(wr + fw * 1.1 - up * 0.35, v(1.35, 1.4, 0.72), basis(up, fw)), 0.4));
        for i in 0..4 {
            // knuckled fingers and claws dug into the stone
            let q = i as f64 - 1.5;
            let b = wr + fw * 1.9 + sd * q * 0.8 - up * 0.2;
            let g = (fw + sd * q * 0.24).unit();
            ops.push(add(limb(&[b, b + g * 1.2 + up * 0.55, b + g * 2.3 - up * 0.35], &[0.56, 0.6, 0.5], 4), 0.12));
            ops.push(add(Cone(b + g * 2.2 - up * 0.3, b + g * 3.3 - up * 1.05, 0.42, cfg.pick(0.3, 0.5)), 0.05));
        }
        let t = if sh[0] > 4.0 { -1.0 } else { 1.0 };
        let b = wr + fw * 0.7 - sd * t * 1.0;
        ops.push(add(
            limb(
                &[b, b - sd * t * 0.9 + fw * 0.8 + up * 0.1, b - sd * t * 1.2 + fw * 1.8 - up * 0.7],
                &[0.6, 0.55, cfg.pick(0.32, 0.5)],
                4,
            ),
            0.12,
        ));
    }
    let before = f.d.clone();
    f.apply_ops(&ops);
    hide(cfg, f, &before, 7);
    for i in 0..5 {
        // ribs through the hide
        for sx in [-1.0, 1.0] {
            let pp = [40.0_f64, 55.0, 70.0, 85.0]
                .into_iter()
                .map(f64::to_radians)
                .map(|t| {
                    f.surface_point(
                        v(3.8, -4.6 + 1.1 * i as f64 - 1.4, 1.2),
                        v(sx * t.sin(), 0.12 * i as f64, t.cos()).unit(),
                        9.0,
                    )
                })
                .collect::<Vec<_>>();
            if let Some(pp) = pp.into_iter().collect::<Option<Vec<_>>>() {
                f.add(limb(&pp, &[0.3, 0.34, 0.3], 3), 0.3);
            }
        }
    }
    // torn wing: arm, fingers and a ragged membrane folded down on the floor behind
    let (r0, w1) = (v(8.4, -3.2, 5.2), v(14.4, 3.4, 9.2));
    let tips = vec![v(18.8, 9.2, 1.0), v(13.8, 14.4, 0.7), v(8.8, 11.4, 0.7)];
    f.add(limb(&[r0, r0 * 0.45 + w1 * 0.55 + v(0.6, -0.6, 0.6), w1], &[1.15, 0.8, 0.75], 6), 0.4);
    f.add(Cone(w1, w1 + v(0.5, -0.8, 1.9), 0.55, cfg.pick(0.32, 0.55)), 0.15);
    let mut prev: Option<[V3; 2]> = None;
    for (_, t) in tips.iter().copied().enumerate() {
        let mid = (w1 + t) / 2.0 + v(0.5, 0.7, 1.3);
        f.add(limb(&[w1, mid, t], &[0.62, 0.52, cfg.pick(0.42, 0.55)], 6), 0.15);
        if let Some(prev) = prev {
            f.add(
                yokai::cloth(
                    cfg,
                    &[w1 + (prev[1] - w1) * 0.02, (w1 + prev[0]) / 2.0, prev[0], (prev[0] + prev[1]) / 2.0, prev[1]],
                    &[w1 + (t - w1) * 0.02, (w1 + mid) / 2.0, mid, (mid + t) / 2.0, t],
                    &Drape {
                        wave: 0.25,
                        n: 2.0,
                        rag: 0.0,
                        belly: -0.7,
                        out: v(-0.6, 0.6, -0.3),
                        size: 13.0,
                        half: Some(cfg.pick(0.4, 0.58)),
                        ..Drape::default()
                    },
                ),
                0.12,
            );
        }
        prev = Some([mid, t]);
    }
    for (q, a) in [(v(15.6, 8.6, 2.6), 40.0), (v(12.2, 9.6, 3.4), 10.0), (v(11.2, 12.8, 0.7), 60.0)] {
        // rents
        f.sub(Ellipsoid(q, v(0.55, 2.4, 1.7), rot(0.0, 0.0, a)), 0.1);
    }
    // head: snarling, ram-horned
    let ee = |c: V3, r: V3| ll.ell(c, r, M3::ID);
    let er = |c: V3, r: V3, rr: M3| ll.ell(c, r, rr);
    let lim = |pp: &[V3], r: &[f64], n: f64| {
        limb(
            &pp.iter().copied().map(|p| ll.p(p)).collect::<Vec<_>>(),
            &r.iter().copied().map(|q| q * ll.s).collect::<Vec<_>>(),
            n as usize,
        )
    };
    let mut h = vec![
        add(ee(v(0.0, 0.2, 0.3), v(1.6, 1.75, 1.45)), 0.3),
        add(ee(v(0.0, -1.2, 0.0), v(1.12, 1.3, 0.8)), 0.4),
        add(er(v(0.0, -0.75, -1.75), v(1.0, 1.45, 0.42), rot(26.0, 0.0, 0.0)), 0.3),
    ];
    for sx in [-1.0, 1.0] {
        // cheekbone jaw
        h.push(add(ee(v(sx * 1.05, -0.75, -0.15), v(0.6, 0.7, 0.5)), 0.25));
        h.push(add(
            lim(&[v(sx * 1.25, 0.3, -0.2), v(sx * 1.15, -0.1, -1.2), v(sx * 0.8, -1.1, -1.95)], &[0.55, 0.5, 0.4], 6.0),
            0.25,
        ));
        h.push(sub(er(v(sx * 0.66, -1.55, 0.52), v(0.42, 0.4, 0.27), rot(0.0, sx * 24.0, 0.0)), 0.08));
        h.push(add(ee(v(sx * 0.64, -1.3, 0.5), v(0.34, 0.34, 0.27)), 0.03));
        h.push(add(
            lim(&[v(sx * 0.12, -1.95, 0.55), v(sx * 0.7, -1.75, 0.95), v(sx * 1.4, -0.95, 1.15)], &[0.3, 0.34, 0.24], 6.0),
            0.1,
        ));
    }
    // tongue
    h.push(sub(er(v(0.0, -1.75, -1.05), v(0.85, 1.3, 0.62), rot(14.0, 0.0, 0.0)), 0.1));
    h.push(add(er(v(0.0, -1.15, -1.5), v(0.42, 1.05, 0.22), rot(20.0, 0.0, 0.0)), 0.05));
    h.push(add(ee(v(0.0, -2.3, 0.12), v(0.5, 0.35, 0.33)), 0.15));
    for sx in [-1.0, 1.0] {
        // snarl fold tusks
        h.push(sub(ll.sphere(v(sx * 0.24, -2.62, 0.06), 0.13), 0.04));
        h.push(add(
            lim(&[v(sx * 0.2, -2.35, 0.36), v(sx * 0.62, -1.95, 0.12), v(sx * 1.0, -1.35, -0.3)], &[0.13, 0.16, 0.14], 6.0),
            0.05,
        ));
        h.push(add(ll.cone(v(sx * 0.72, -1.75, -2.1), v(sx * 0.95, -2.15, -0.9), 0.27, cfg.pick(0.2, 0.34)), 0.04));
        h.push(add(ll.cone(v(sx * 0.52, -2.1, -0.3), v(sx * 0.5, -2.16, -1.0), 0.23, cfg.pick(0.2, 0.32)), 0.03));
        if !cfg.fdm {
            h.extend(
                [[0.17, -2.2], [0.78, -1.6]]
                    .into_iter()
                    .map(|[x, y]| add(ll.cone(v(sx * x, y, -0.35), v(sx * x, y, -0.7), 0.2, 0.19), 0.03))
                    .collect::<Vec<_>>(),
            );
            h.extend(
                [[0.22, -1.85]]
                    .into_iter()
                    .map(|[x, y]| add(ll.cone(v(sx * x, y, -2.15), v(sx * x, y - 0.05, -1.8), 0.2, 0.19), 0.03))
                    .collect::<Vec<_>>(),
            );
        }
        let hh = vec![
            v(sx * 0.95, -0.1, 1.2),
            v(sx * 1.9, 0.6, 2.1),
            v(sx * 2.9, 1.1, 1.7),
            v(sx * 3.2, 0.7, 0.4),
            v(sx * 2.9, -0.4, -0.3),
            v(sx * 2.75, -1.35, 0.25),
        ];
        h.push(add(lim(&hh, &[0.72, 0.68, 0.6, 0.5, 0.38, cfg.pick(0.22, 0.36)], 7.0), 0.12));
        h.push(add(
            FlatCone::new(
                ll.p(v(sx * 1.4, 0.1, 0.1)),
                ll.p(v(sx * 2.4, 0.5, -0.9)),
                0.62,
                0.3,
                cfg.pick(0.9, 1.2),
                ll.r * v(0.0, 0.6, 1.0),
            )
            .rounded(0.25),
            0.12,
        ));
    }
    f.apply_ops(&h);
    for sx in [-1.0, 1.0] {
        // growth rings on the horns
        let hh = [
            v(sx * 0.95, -0.1, 1.2),
            v(sx * 1.9, 0.6, 2.1),
            v(sx * 2.9, 1.1, 1.7),
            v(sx * 3.2, 0.7, 0.4),
            v(sx * 2.9, -0.4, -0.3),
            v(sx * 2.75, -1.35, 0.25),
        ]
        .into_iter()
        .map(|q| ll.p(q))
        .collect::<Vec<_>>();
        let qq = spline(&hh, 7);
        let r = linspace(0.0, 1.0, qq.len())
            .map(|tt| interp(tt, &linspace(0.0, 1.0, 6).collect::<Vec<_>>(), &[0.72, 0.68, 0.6, 0.5, 0.38, 0.25]) * ll.s)
            .collect::<Vec<_>>();
        for i in (3..qq.len() - 9).step_by(2) {
            f.add(Ring(qq[i], (qq[i + 1] - qq[i - 1]).unit(), r[i] - 0.1, 0.24), 0.08);
        }
    }
    // spikes down the nape and spine, beside the foot
    for i in 0..cfg.choose(6, 4) {
        let t = i as f64 / cfg.pick(5.0, 3.0);
        let p = on(f, v(3.9, -12.2 + 10.6 * t, 2.0), v(0.0, 0.1, 1.0), -0.3, 9.0);
        if (p[1] - ANK[1.0][1] + 1.2).abs() > 3.4 {
            f.add(Cone(p, p + v(0.0, 0.8, 1.7), 0.75, cfg.pick(0.32, 0.55)), 0.15);
        }
    }
    let n = v(0.0, -1.0, 0.25).unit();
    f.add(Ring(COLLAR, n.unit(), 2.75, cfg.pick(0.62, 0.7)), 0.05); // iron collar
    for a in linspace(0.0, 2.0 * PI, 9).take(8) {
        let mm = basis(n, v(0.0, 0.0, 1.0));
        f.add(Sphere(COLLAR + mm * v(a.cos(), a.sin(), 0.0) * 3.3, 0.45), 0.05);
    }
}

/// Scaly hide over what the fiend added to the field: cells of a random lattice with creases between them.
fn hide(cfg: &Cfg, f: &mut Field, before: &[f32], seed: u64) {
    let [_, ny, nz] = f.n;
    let mut skin = Vec::new();
    for (i, (d, b)) in f.d.iter().zip(before).enumerate() {
        if *d < b - 0.02 && d.abs() < 0.45 {
            skin.push((i, f.lo + v((i / nz / ny) as f64, (i / nz % ny) as f64, (i % nz) as f64) * f.h));
        }
    }
    let mut rng = Rng::new(seed);
    let one = V3::splat(1.0);
    let lo = skin.iter().fold(V3::splat(f64::MAX), |m, q| m.min(q.1)) - one;
    let hi = skin.iter().fold(V3::splat(f64::MIN), |m, q| m.max(q.1)) + one;
    let e = hi - lo;
    let seeds = (0..(e[0] * e[1] * e[2] / 1.15_f64.powi(3)) as usize)
        .map(|_| v(rng.uniform(lo[0], hi[0]), rng.uniform(lo[1], hi[1]), rng.uniform(lo[2], hi[2])))
        .collect::<Vec<_>>();
    let cells = Cells::new(&seeds, 1.15);
    for (i, p) in skin {
        let near = cells.nearest::<2>(p);
        let q = ((near[1].1 - near[0].1) / 0.42).clamp(0.0, 1.0);
        f.d[i] += (cfg.pick(0.17, 0.12) * (1.0 - q * q * (3.0 - 2.0 * q)) - 0.05) as f32;
    }
}

/// From the collar to the solar's fist, and a loose end swinging below the fist.
fn chain(cfg: &Cfg, f: &mut Field) {
    let mut run = |pp: &[V3], first: usize| {
        let s = arclen(pp);
        let total = s[s.len() - 1];
        let (pitch, r) = (cfg.pick(1.75, 2.9), cfg.pick(0.4, 0.52));
        let n = (total / pitch).round_ties_even() as usize;
        for i in 0..n {
            let [a, c, b] = [0.0, 0.5, 1.0].map(|t| interp3((i as f64 + t) * total / n as f64, &s, pp));
            let d = (b - a).unit();
            let u = d.cross(v(0.55, 0.83, 0.05));
            let w = (if (i + first) % 2 == 1 { u } else { d.cross(u) }).unit();
            let (hl, hw) = (pitch * 0.5, cfg.pick(0.58, 0.92));
            for sg in [-1.0, 1.0] {
                f.add(Cone(c - d * hl * 0.55 + w * hw * sg, c + d * hl * 0.55 + w * hw * sg, r, r), 0.0);
                f.add(Cone(c + d * hl * 1.0 * sg - w * hw * 0.35, c + d * hl * 0.98 * sg + w * hw * 0.35, r, r), 0.12);
            }
        }
    };
    let a = COLLAR + v(2.6, -0.8, 2.2);
    run(&[a, (a + FIST) / 2.0 + v(0.2, -0.1, -0.25), FIST + v(0.0, 0.0, -0.6)], 0);
    run(
        &[
            FIST + v(0.3, 0.0, 0.6),
            FIST + v(1.5, 0.2, 1.3),
            FIST + v(2.7, 0.5, 0.0),
            FIST + v(3.1, 0.7, -2.6),
            FIST + v(2.9, 0.9, -5.0),
        ],
        1,
    );
}

fn trunk() -> Vec<Op> {
    let mut ops = Vec::new();
    ops.push(add(PEL.ell(v(0.0, 0.2, 0.0), v(2.3, 1.85, 1.8), M3::ID), 0.0));
    ops.push(add(limb(&[PEL.p(v(0.0, 0.0, 0.6)), PEL.p(v(0.0, -0.1, 2.2)), CH.p(v(0.0, 0.1, -1.4))], &[2.9, 2.65, 2.9], 6), 1.2));
    ops.push(add(CH.ell(v(0.0, 0.1, 0.3), v(2.75, 1.8, 2.6), M3::ID), 1.2));
    ops.push(add(CH.ell(v(0.0, 0.4, 2.2), v(3.05, 1.3, 1.2), M3::ID), 1.0));
    ops.push(add(limb(&[CH.p(v(0.0, 0.5, 2.4)), CH.p(v(0.0, 0.0, 4.0)), HD.p(v(0.0, 0.5, -0.9))], &[2.2, 1.55, 1.5], 6), 0.6));
    for sx in [-1.0, 1.0] {
        ops.push(add(
            limb(&[CH.p(v(sx * 0.6, 0.5, 4.0)), CH.p(v(sx * 1.9, 0.4, 3.15)), CH.p(v(sx * 3.1, 0.2, 2.6))], &[0.95, 1.2, 1.1], 6),
            0.5,
        ));
    }
    ops
}

/// Muscled plate: breast, belly, shoulder blades; rims at neck, arms and waist; a sun on the breast.
fn cuirass(cfg: &Cfg, f: &mut Field) {
    let mut ops = Vec::new();
    for sx in [-1.0, 1.0] {
        ops.push(add(CH.ell(v(sx * 1.4, -1.2, 1.35), v(1.55, 0.92, 1.2), rot(-12.0, sx * 14.0, 0.0)), 0.22));
        ops.push(add(CH.ell(v(sx * 1.5, 1.35, 1.0), v(1.2, 0.7, 1.7), rot(0.0, sx * 18.0, 0.0)), 0.35));
        ops.push(add(CH.ell(v(sx * 2.1, 0.2, -0.7), v(0.9, 1.35, 2.2), rot(0.0, sx * 13.0, 0.0)), 0.6));
    }
    f.apply_ops(&ops);
    for sx in [-1.0, 1.0] {
        for [z, w] in [[-0.55, 0.78], [-1.55, 0.76], [-2.5, 0.7]] {
            let p = on(f, CH.p(v(sx * 0.72, 0.0, z)), CH.r * v(0.0, -1.0, 0.0), 0.0, 9.0);
            f.add(Ellipsoid(p + CH.r * v(0.0, 0.35, 0.0), v(w, 0.55, 0.5) * 1.5, CH.r), 0.18);
        }
        for i in 0..3 {
            let p = on(f, CH.p(v(sx * 0.3, 0.0, -0.2 - 0.8 * i as f64)), CH.r * v(sx, -0.75, 0.0), 0.0, 9.0);
            f.add(limb(&[p + CH.r * v(sx * 0.7, 0.5, 0.45), p + CH.r * v(-sx * 0.6, -0.1, -0.3)], &[0.38, 0.45], 3), 0.25);
        }
    }
    // neck rim and waist rim
    for (o, ll, rad, n) in [
        (CH.p(v(0.0_f64, 0.1_f64, 3.05_f64)), *CH, 0.42_f64, 30),
        (PEL.p(v(0.0, 0.0, 1.55)), *PEL, 0.62, 36),
        (PEL.p(v(0.0, 0.0, 0.95)), *PEL, 0.5, 36),
    ] {
        let pp = linspace(0.0, 2.0 * PI, n + 1).map(|t| on(f, o, ll.r * v(t.cos(), t.sin(), 0.0), 0.02, 7.0)).collect::<Vec<_>>();
        f.add(limb(&pp, &vec![rad.max(cfg.pick(0.3, 0.55)); 2], 2), 0.08);
    }
    // sun on the breast
    let fw = CH.r * v(0.0, -1.0, 0.08).unit();
    let top =
        [-1.2, 1.2].into_iter().map(|x| (on(f, CH.p(v(x, 0.0, 1.45)), fw, 0.0, 9.0) - CH.c).dot(fw)).fold(f64::MIN, f64::max);
    let c = CH.p(v(0.0, 0.0, 1.45));
    let c = c + fw * (top - (c - CH.c).dot(fw)); // level with the fullest part of the breast
    let mm = basis(fw, CH.r * v(0.0, 0.0, 1.0));
    f.add(Cone(c - fw * 1.6, c - fw * 0.5, 1.5, 1.5), 0.15);
    for i in 0..12 {
        let d = mm * v((i as f64 * PI / 6.0).cos(), (i as f64 * PI / 6.0).sin(), 0.0);
        let e = c + d * (if i % 2 == 0 { 3.1 } else { 2.3 });
        let g = on(f, e - fw * 3.0, fw, 0.05, 5.0);
        f.add(Cone(c + d * 1.1, if (c - g).dot(fw) < 1.6 { g } else { e - fw * 0.8 }, 0.45, cfg.pick(0.32, 0.45)), 0.06);
    }
    f.add(Ellipsoid(c, v(1.45, 1.45, 0.6), mm), 0.05);
    f.add(Ring(c + fw * 0.25, fw.unit(), 1.3, cfg.pick(0.27, 0.36)), 0.05);
    // buckle
    let b = on(f, PEL.p(v(0.0, 0.0, 1.25)), PEL.r * v(0.0, -1.0, 0.0), 0.0, 9.0);
    f.add(Ellipsoid(b, v(1.05, 0.55, 0.95), PEL.r), 0.06);
    f.sub(Ring(b + PEL.r * v(0.0, -0.5, 0.0), (PEL.r * v(0.0, 1.0, 0.0)).unit(), 0.6, 0.16), 0.05);
}

fn legs(cfg: &Cfg, f: &mut Field) {
    for sx in [-1.0, 1.0] {
        let (h, k, a, ff) = (HIP[sx], KNEE[sx], ANK[sx], FOOT[sx].unit());
        let (u, vv) = ((k - h).unit(), (a - k).unit());
        let fr = if sx < 0.0 { (ff - u * ff.dot(u)).unit() } else { v(0.1, -0.6, 0.8).unit() };
        let fv = (ff - vv * ff.dot(vv)).unit();
        let s = 1.4;
        let mut ops = vec![
            add(limb(&[h, (h + k) / 2.0, k], &[2.75, 2.35, 1.6], 6), 0.8),
            add(Ellipsoid(h * 0.45 + k * 0.55 + fr * 0.75, v(1.35, 1.2, 3.4), basis(u, fr)), 0.5),
            add(limb(&[k, k * 0.65 + a * 0.35 - fv * 0.55, a], &[1.5, 1.75, 0.98], 6), 0.4),
            add(Ellipsoid(k * 0.68 + a * 0.32 - fv * 0.95, v(1.3, 1.1, 2.3), basis(vv, fv)), 0.4),
        ];
        let (body, det) = human::bare_foot_ops(cfg, a, ff, SOLE[sx], s * 1.08, 1.0);
        ops.extend(body);
        ops.extend(det);
        f.apply_ops(&ops);
        // greave: shell over the shin with a ridge, rims, and a knee-cop with a sun boss
        f.add(
            limb(&[k + vv * 1.5 + fv * 0.28, k * 0.6 + a * 0.4 + fv * 0.32, a - vv * 0.9 + fv * 0.22], &[1.72, 1.65, 1.22], 6),
            0.05,
        );
        f.add(
            limb(&[k + vv * 1.6 + fv * 1.75, k * 0.5 + a * 0.5 + fv * 1.68, a - vv * 1.0 + fv * 1.2], &[0.42, 0.42, 0.36], 6),
            0.2,
        );
        for (o, r) in [(k + vv * 1.7, 1.75), (a - vv * 0.95, 1.25)] {
            f.add(Ring(o + fv * 0.2, vv.unit(), r, cfg.pick(0.36, 0.5)), 0.06);
        }
        let kc = k + (fr + fv).unit() * 0.75;
        let kn = (fr + fv).unit();
        f.add(Ellipsoid(kc, v(1.75, 1.75, 1.15), basis(kn, vv)), 0.1);
        f.add(Ring(kc + kn * 0.35, kn.unit(), 1.5, cfg.pick(0.3, 0.45)), 0.08);
        f.add(Sphere(kc + kn * 1.05, 0.62), 0.08);
        // sandal: sole and straps
        let up = v(0.0, 0.0, 1.0);
        let g = v(a[0], a[1], SOLE[sx]);
        f.add(Cuboid(g + ff * 1.55 * s + up * 0.05, v(1.15 * s, 2.55 * s, 0.36), 0.33, basis(up, ff)), 0.1);
        for [q, rr] in [[0.75, 1.15], [1.75, 1.2]] {
            f.add(Ring(g + ff * q * s + up * 0.55, (ff + up * 0.35).unit(), rr, cfg.pick(0.34, 0.5)), 0.08);
        }
    }
}

/// Tunic blown back between the legs, two tiers of studded leather straps over it.
fn skirt(cfg: &Cfg, f: &mut Field) {
    let ring = |t: f64, r: f64, z: f64| PEL.p(v(r * 1.12 * t.sin(), -r * t.cos(), z));
    // the tunic: panels hanging from the belt, out over the raised thigh, streaming to the back
    let mut panel = |t0: f64, t1: f64, ln: f64, blow: V3, seed: f64, flare: f64| {
        let tt = linspace(t0, t1, 7).collect::<Vec<_>>();
        let top = tt.iter().copied().map(|t| ring(t, 1.75, 0.6)).collect::<Vec<_>>();
        let bot = tt.iter().copied().map(|t| ring(t, 1.75 + 1.55 * flare, 0.6 - ln) + blow).collect::<Vec<_>>();
        f.add(
            yokai::cloth(
                cfg,
                &top,
                &bot,
                &Drape {
                    wave: 0.62,
                    n: 2.6,
                    rag: 0.35,
                    seed: seed,
                    belly: 0.5,
                    out: PEL.r * v(((t0 + t1) / 2.0).sin(), -((t0 + t1) / 2.0).cos(), 0.0),
                    size: 13.0,
                    half: Some(cfg.pick(0.42, 0.6)),
                },
            ),
            0.12,
        );
    };
    panel(78.0_f64.to_radians(), 182.0_f64.to_radians(), 5.6, v(2.3, 2.2, 0.6), 0.4, 1.25);
    panel(168.0_f64.to_radians(), 262.0_f64.to_radians(), 5.9, v(1.4, 2.4, 0.0), 2.2, 1.1);
    panel((-104.0_f64).to_radians(), (-28.0_f64).to_radians(), 5.4, v(0.2, -0.6, 0.0), 3.9, 0.9);
    let n = cfg.choose(17, 13);
    for (tier, V3([ln, w, off])) in [v(3.9, 0.98, 0.0), v(2.2, 0.95, 0.5)].into_iter().enumerate() {
        for i in 0..n {
            let t = 2.0 * PI * (i as f64 + off) / n as f64;
            let o = PEL.p(v(0.0, 0.0, 0.75));
            let d = PEL.r * v(t.sin(), -t.cos(), 0.0);
            let p = on(f, o, d, 0.0, 6.0);
            let mut pp = vec![p];
            for q in [0.35, 0.7, 1.0] {
                // each strap follows whatever lies under it
                let e = o - v(0.0, 0.0, ln * 1.5 * q) * (if d[1] < -0.3 && d[0] > -0.35 { 0.75 } else { 1.0 });
                let g = f.surface_point(e, (d + v(0.0, 0.0, 0.12)).unit(), 9.0).unwrap_or(e);
                let r = 2.6 + 1.9 * q;
                let far = if (g - e).dot(d) < r { e + d * r * 1.5 } else { g };
                pp.push(far + d * (0.15 + 0.12 * tier as f64));
            }
            for (a, b) in pp.windows(2).map(|w| (w[0], w[1])) {
                f.add(
                    FlatCone::new(
                        a,
                        b,
                        w * cfg.pick(0.78, 0.86),
                        w * cfg.pick(0.78, 0.86),
                        cfg.pick(0.85, 1.15),
                        (b - a).cross(d),
                    )
                    .rounded(0.2),
                    0.05,
                );
            }
            f.add(
                Sphere(pp[pp.len() - 1] - (pp[pp.len() - 1] - pp[pp.len() - 2]).unit() * 0.1 + d * cfg.pick(0.35, 0.5), 0.45),
                0.05,
            );
        }
    }
}

/// A fist round a bar of radius r at c. palm: from the palm toward the bar.
fn fist(cfg: &Cfg, f: &mut Field, c: V3, axis: V3, palm: V3, r: f64, wr: V3, s: f64) {
    let axis = axis.unit();
    let palm = (palm - axis * palm.dot(axis)).unit();
    let side = axis.cross(palm);
    let q = |vv: f64| (vv * s).max(cfg.pick(0.31, 0.52));
    let o = c - palm * (r + 0.4 * s);
    f.add(limb(&[wr, o], &[0.72 * s, 0.75 * s], 2), 0.25);
    f.add(Ellipsoid(o, v(0.58, 1.12, 0.98) * s, M3([palm, axis, palm.cross(axis)])), 0.25);
    let at = |a: f64, h: f64, e: f64| c + (-palm * a.cos() + side * a.sin()) * (r + e * s) + axis * h * s;
    for i in 0..4 {
        let h = (i as f64 - 1.5) * 0.56;
        f.add(
            limb(
                &[[15.0_f64, 0.2_f64], [55.0, 0.34], [95.0, 0.22], [130.0, 0.3], [175.0, 0.14]]
                    .into_iter()
                    .map(|[a, e]| at(a.to_radians(), h, e))
                    .collect::<Vec<_>>(),
                &[q(0.34), q(0.35), q(0.31), q(0.32), q(0.27)],
                4,
            ),
            0.05,
        );
    }
    f.add(
        limb(
            &[v(5.0, 0.75, 0.1), v(50.0, 1.0, 0.25), v(105.0, 0.8, 0.2)]
                .into_iter()
                .map(|V3([a, h, e])| at((-a).to_radians(), h, e))
                .collect::<Vec<_>>(),
            &[q(0.42), q(0.37), q(0.3)],
            4,
        ),
        0.08,
    );
}

fn arms(cfg: &Cfg, f: &mut Field) {
    for sx in [-1.0, 1.0] {
        let (sh, el, wr) = (SH[sx], ELB[sx], WR[sx]);
        let (u, vv) = ((el - sh).unit(), (wr - el).unit());
        let out = u.cross(vv).unit();
        let fr = out.cross(u).unit();
        let s = 1.42;
        f.apply_ops(&vec![
            add(Ellipsoid(sh + u * 0.6, v(1.35, 1.4, 1.85) * s, basis(u, fr)), 0.5),
            add(limb(&[sh, el], &[1.05 * s, 0.76 * s], 6), 0.5),
            add(Ellipsoid(sh + (el - sh) * 0.62 + fr * 0.6, v(0.84, 0.84, 1.5) * s, basis(u, fr)), 0.22),
            add(Ellipsoid(sh + (el - sh) * 0.56 - fr * 0.6, v(0.8, 0.72, 1.7) * s, basis(u, fr)), 0.25),
            add(Sphere(el - fr * 0.15, 0.76 * s), 0.25),
            add(limb(&[el, el * 0.65 + wr * 0.35, wr], &[0.82 * s, 0.98 * s, 0.6 * s], 6), 0.4),
        ]);
        // vambrace with rims and a ridge
        let (a, b) = (el * 0.72 + wr * 0.28, el * 0.08 + wr * 0.92);
        f.add(limb(&[a, (a + b) / 2.0, b], &[1.55, 1.42, 1.1], 4), 0.05);
        f.add(limb(&[a - out * 1.42 * sx, b - out * 1.0 * sx], &[0.4, 0.35], 2), 0.18);
        for (p, r) in [(a, 1.5), (b, 1.08)] {
            f.add(Ring(p, vv.unit(), r, cfg.pick(0.34, 0.5)), 0.06);
        }
        // arm ring
        f.add(Ring(sh + (el - sh) * 0.66, u.unit(), cfg.pick(1.5, 1.45), cfg.pick(0.34, 0.5)), 0.06);
        // pauldron: three lames over a cap, each with a rim
        let ax = (u * 0.75 + (sh - CH.p(v(0.0, 0.0, 1.6))).unit() * 0.5).unit();
        let up = (v(0.0, 0.0, 1.0) - ax * ax[2] + v(0.0, 0.0, 0.001)).unit();
        let mm = basis(ax, up);
        for (_, [q, r]) in [[2.55, 1.95], [1.45, 2.25], [0.3, 2.45]].into_iter().enumerate() {
            let c = sh + ax * q * 0.85 + up * 0.35;
            f.add(Ellipsoid(c, v(r, r, 1.25), mm), 0.04);
            f.add(Ring(c + ax * 0.25, ax.unit(), r - 0.12, cfg.pick(0.3, 0.42)), 0.06);
        }
        let b = on(f, sh + up * 0.3, (up + ax * 0.2).unit(), 0.0, 5.0);
        f.add(Sphere(b, 0.7), 0.1);
    }
    fist(cfg, f, GRIP, *SWORD, (GRIP - WR[-1.0]).unit() + v(0.25, -0.4, 0.2), 0.62, WR[-1.0], 1.3);
    fist(cfg, f, FIST, v(-0.1, 0.05, 1.0), (FIST - WR[1.0]).unit(), 0.6, WR[1.0], 1.3);
}

fn sword(cfg: &Cfg, f: &mut Field) {
    let d = *SWORD;
    let flat = d.cross(v(0.25, 1.0, 0.0)).unit(); // edge direction: the flat of the blade faces the front
    let n = d.cross(flat);
    f.add(Cone(GRIP - d * 3.6, GRIP + d * 2.0, 0.62, 0.62), 0.0);
    for i in 0..8 {
        f.add(Ring(GRIP + d * (-3.0 + 0.62 * i as f64), d.unit(), 0.6, 0.2), 0.06);
    }
    f.add(Sphere(GRIP - d * 4.2, 1.05), 0.1);
    f.add(Ring(GRIP - d * 4.2, n.unit(), 1.0, 0.26), 0.06);
    let g = GRIP + d * 2.3;
    for sg in [-1.0, 1.0] {
        // guard: two small wings
        f.add(
            limb(&[g, g + flat * sg * 2.0 + d * 0.1, g + flat * sg * 3.7 + d * 1.1], &[0.72, 0.62, cfg.pick(0.42, 0.55)], 6),
            0.1,
        );
        f.add(limb(&[g + flat * sg * 0.8 + d * 0.3, g + flat * sg * 2.4 + d * 1.3], &[0.45, cfg.pick(0.34, 0.52)], 3), 0.1);
    }
    f.add(Ellipsoid(g, v(1.2, 1.2, 0.85), basis(n, d)), 0.08);
    let (ll, w0, w1, th) = (22.5, 1.55, 1.15, cfg.pick(0.55, 0.7));
    let b = g + d * 0.4;
    let blade = move |p: V3| {
        let q = v(p[0] - b[0], p[1] - b[1], p[2] - b[2]);
        let [a, s, t] = [d, flat, n].map(|e| e[0] * q[0] + e[1] * q[1] + e[2] * q[2]);
        let u = (a / ll).clamp(0.0, 1.0);
        let ww = w0 + (w1 - w0) * u;
        let ww = ww.min(((ll - a) * 0.3).clamp(0.0, 9.0) + 0.12);
        let ww = ww + 0.28 * (-((a - 1.2) / 0.8).powi(2)).exp();
        let s = s.abs();
        let half = th * (1.0 - 0.42 * (s / ww.max(0.3)).clamp(0.0, 1.0))
            - (if a > 0.8 {
                if a < ll * 0.62 {
                    0.24 * (-(s / 0.36).powi(4)).exp()
                } else {
                    0.0
                }
            } else {
                0.0
            });
        smax((s - ww) * 0.85, smax(t.abs() - half, (-a).max(a - ll), 0.05), 0.12) * 0.85
    };
    let e = b + d * ll;
    f.add(Func(blade, b.min(e) - V3::splat(2.2), b.max(e) + V3::splat(2.2)), 0.05);
}

fn head(cfg: &Cfg, f: &mut Field) {
    let ll = *HD;
    let ee = |c: V3, r: V3| ll.ell(c, r, M3::ID);
    let lim = |pp: &[V3], r: &[f64], n: f64| {
        limb(
            &pp.iter().copied().map(|p| ll.p(p)).collect::<Vec<_>>(),
            &r.iter().copied().map(|q| q * ll.s).collect::<Vec<_>>(),
            n as usize,
        )
    };
    let mut ops = vec![
        add(ee(v(0.0, 0.3, 0.35), v(1.55, 1.75, 1.75)), 0.3),
        add(ee(v(0.0, -0.62, -0.75), v(1.16, 1.1, 1.4)), 0.35),
        add(ee(v(0.0, -1.42, -1.72), v(0.5, 0.4, 0.38)), 0.25),
    ];
    for sx in [-1.0, 1.0] {
        ops.push(add(ee(v(sx * 0.78, -1.28, -0.5), v(0.46, 0.42, 0.42)), 0.25));
        ops.push(add(
            lim(&[v(sx * 1.2, -0.2, -0.9), v(sx * 0.9, -0.85, -1.55), v(sx * 0.35, -1.35, -1.85)], &[0.35, 0.34, 0.3], 6.0),
            0.25,
        ));
        ops.push(sub(ee(v(sx * 0.6, -1.8, 0.1), v(0.46, 0.32, 0.27)), 0.12));
    }
    ops.push(add(lim(&[v(0.0, -1.62, 0.5), v(0.0, -1.93, -0.1), v(0.0, -2.12, -0.48)], &[0.22, 0.22, 0.27], 6.0), 0.1));
    for sx in [-1.0, 1.0] {
        ops.push(add(ee(v(sx * 0.24, -1.88, -0.55), v(0.19, 0.22, 0.17)), 0.06));
        ops.push(add(ee(v(sx * 0.6, -1.48, 0.08), v(0.4, 0.33, 0.26)), 0.02));
        ops.push(add(
            lim(&[v(sx * 0.22, -1.7, 0.04), v(sx * 0.6, -1.84, 0.26), v(sx * 1.04, -1.48, 0.1)], &[0.14, 0.15, 0.12], 6.0),
            0.04,
        ));
        ops.push(add(
            lim(&[v(sx * 0.12, -1.8, 0.42), v(sx * 0.58, -1.82, 0.62), v(sx * 1.2, -1.36, 0.42)], &[0.2, 0.21, 0.15], 6.0),
            0.1,
        ));
    }
    ops.push(add(lim(&[v(-0.45, -1.68, -1.06), v(0.0, -1.86, -0.98), v(0.45, -1.68, -1.06)], &[0.13, 0.18, 0.13], 6.0), 0.05));
    ops.push(add(lim(&[v(-0.38, -1.66, -1.3), v(0.0, -1.82, -1.34), v(0.38, -1.66, -1.3)], &[0.14, 0.2, 0.14], 6.0), 0.05));
    f.apply_ops(&ops);
    // halo: ring and a crown of straight and waved rays, square to the head, bedded in the hair
    let n = ll.r * v(0.0, 1.0, -0.12).unit();
    let c = ll.p(v(0.0, 1.75, 0.55));
    let mm = basis(n, ll.r * v(0.0, 0.0, 1.0));
    f.add(Ring(c, n.unit(), 3.55, cfg.pick(0.55, 0.65)), 0.1);
    f.add(Ring(c, n.unit(), 2.7, cfg.pick(0.4, 0.55)), 0.1);
    let m = 16;
    for i in 0..m {
        let t = 2.0 * PI * (i as f64 + 0.5) / m as f64;
        let (d, s) = (mm * v(t.cos(), t.sin(), 0.0), mm * v(-t.sin(), t.cos(), 0.0));
        if d[2] < -0.62 {
            // the neck and the wings are there
            continue;
        }
        f.add(Cone(c + d * 2.6, c + d * 3.6, cfg.pick(0.42, 0.55), cfg.pick(0.42, 0.55)), 0.08);
        if i % 2 == 1 {
            f.add(
                FlatCone::new(c + d * 3.6, c + d * 6.1, 0.72, cfg.pick(0.3, 0.52), cfg.pick(0.85, 1.15), s).rounded(0.25),
                0.08,
            );
        } else {
            f.add(
                limb(
                    &[c + d * 3.6, c + d * 4.3 + s * 0.28, c + d * 5.0 - s * 0.25, c + d * 5.5],
                    &[0.52, 0.45, 0.42, cfg.pick(0.32, 0.53)],
                    5,
                ),
                0.08,
            );
        }
    }
    f.add(ll.cone(v(0.0, 1.0, 0.5), v(0.0, 1.65, 0.55), 1.2, 1.2), 0.2);
    f.add(Ellipsoid(c, v(1.75, 1.75, 0.95), mm), 0.08); // boss at the back, tied to the ring by spokes
    f.add(Ring(c + n * 0.55, n.unit(), 1.25, cfg.pick(0.28, 0.4)), 0.06);
    for i in 0..8 {
        let d = mm * v((i as f64 * PI / 4.0).cos(), (i as f64 * PI / 4.0).sin(), 0.0);
        f.add(Cone(c + d * 1.5, c + d * 2.8, cfg.pick(0.4, 0.55), cfg.pick(0.4, 0.55)), 0.08);
    }
    // hair: parted, swept back from the brow and streaming to its left
    f.add(ee(v(0.0, 0.5, 0.6), v(1.7, 1.75, 1.68)), 0.1);
    for sx in [-1.0, 1.0] {
        f.add(lim(&[v(sx * 0.9, 0.7, 0.4), v(sx * 1.05, 1.1, -1.2), v(sx * 0.9 + 0.4, 1.7, -2.6)], &[0.9, 0.75, 0.5], 6.0), 0.3);
        for i in 0..7 {
            let q = i as f64 / 6.0;
            let z = 1.95 - 2.1 * q;
            let y0 = -1.25 + 1.0 * q;
            let pp = vec![
                v(sx * (0.12 + 1.15 * q), y0, z + 0.28),
                v(sx * (0.95 + 0.85 * q), y0 + 0.65, z + 0.38 - 0.3 * q),
                v(sx * (1.75 + 0.25 * q), 0.6, z - 0.75),
                v(sx * 2.0 + 0.2, 1.2, z - 1.9 - 0.25 * q),
                v(sx * 2.1 + 0.6 + 0.25 * (i % 3) as f64, 1.9 + 0.3 * (i % 2) as f64, z - 2.7 - 0.3 * (i % 2) as f64),
            ];
            f.add(lim(&pp, &[0.26, 0.33, 0.36, 0.36, cfg.pick(0.25, 0.42)], 6.0), 0.03);
        }
    }
    for i in -4..5 {
        // over the crown and down the back, in front of and below the halo
        let x = 0.36 * i as f64;
        let pp = vec![
            v(x * 1.2, 1.5, -0.9),
            v(x * 1.5 + 0.1, 2.5, -2.1),
            v(x * 1.7 + 0.3, 3.0 - 0.1 * (i as f64).abs(), -3.6),
            v(x * 1.6 + 0.9 + 0.2 * (i % 2) as f64, 3.7 - 0.12 * (i as f64).abs(), -5.2),
            v(x * 1.9 + 2.0, 4.0 + 0.4 * (i % 2) as f64, -6.6 - 0.8 * (i % 2) as f64),
        ];
        f.add(lim(&pp, &[0.42, 0.5, 0.5, 0.42, cfg.pick(0.25, 0.42)], 6.0), 0.06);
    }
    // circlet with a sun
    let pp = linspace(-PI, 0.0, 19)
        .map(|t| on(f, ll.p(v(0.0, 0.35, 1.2)), ll.r * v(t.cos(), t.sin(), 0.02), 0.0, 4.0))
        .collect::<Vec<_>>();
    f.add(limb(&pp, &vec![cfg.pick(0.34, 0.5); 2], 2), 0.05);
    f.add(Sphere(pp[9], 0.6), 0.05);
}

/// Feathered wing on a bent arm. Local frame: x out from the body, y back, z up; three layers in front, two behind.
fn wing(cfg: &Cfg, f: &mut Field, sx: f64, root: V3, rr: M3, s: f64) {
    let pp = |a: f64, z: f64, y: f64| root + rr * (v(sx * a, y + 0.012 * a * a, z) * s);
    let diam = |ang: f64, y: f64| rr * v(sx * ang.to_radians().cos(), y, ang.to_radians().sin());
    let nn = rr * v(0.0, -1.0, 0.0);
    let (sh, el, wr, tip) = ([0.0, 0.0], [5.6, 5.0], [9.4, 14.6], [12.2, 19.4]);
    let lerp = |p: [f64; 2], q: [f64; 2], t: f64| [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t];
    let fit = |p: V3, d: V3, ln: f64| {
        // keep the tips inside the base
        let mut ln = ln;
        while ln > 3.0 && (p + d * ln)[0].hypot((p + d * ln)[1]) > 24.0 {
            ln -= 0.25;
        }
        ln
    };
    // stations along the trailing side: (point on the arm, angle, primary length)
    let mut st = Vec::new();
    for i in 0..cfg.choose(10, 9) {
        // primaries, from the leading one inward
        let t = i as f64 / cfg.pick(9.0, 8.0);
        st.push((lerp(tip, wr, t), 74.0 - 88.0 * t, 13.5 - 1.2 * t, 1.42));
    }
    for i in 0..cfg.choose(10, 8) {
        // secondaries
        let t = (i as f64 + 0.6) / cfg.pick(10.0, 8.0);
        st.push((lerp(wr, el, t), -18.0 - 36.0 * t, 12.6 - 3.0 * t, 1.55));
    }
    for i in 0..cfg.choose(5, 4) {
        // tertials
        let t = (i as f64 + 0.6) / cfg.pick(5.0, 4.0);
        st.push((lerp(el, sh, t), -56.0 - 24.0 * t, 9.4 - 2.4 * t, 1.5));
    }
    let m = st.len();
    let th = cfg.pick(0.42, 0.58);
    for (j, (p, a, ln, w)) in st.iter().copied().enumerate() {
        let d = diam(a, 0.05);
        let q = pp(p[0], p[1], 0.45 + 0.35 * (j % 2) as f64);
        f.add(yokai::Feather::new(cfg, q, d, nn, fit(q, d, ln * s), w * s, th, -1.1, cfg.pick(0.16, 0.08), 0.05), 0.05);
    }
    for (row, [frac, w, y, off, _]) in
        [[0.56, 1.3, 1.0, 0.0, 1.0], [0.36, 1.15, 1.5, 0.5, 1.0], [0.2, 1.05, 1.9, 0.0, 1.0]].into_iter().enumerate()
    {
        // coverts, front and back
        for j in 0..m - usize::from(off > 0.0) {
            let ((mut p, mut a, mut ln, _), nx) = (st[j], st[(j + 1).min(m - 1)]);
            if off != 0.0 {
                (p, a, ln) = (lerp(p, nx.0, 0.5), (a + nx.1) / 2.0, (ln + nx.2) / 2.0);
            }
            for face in [-1.0, 1.0] {
                if face > 0.0 && row == 1 && cfg.fdm {
                    continue;
                }
                let q = pp(p[0], p[1], 0.6 + face * y * 0.62);
                let d = diam(a, -0.02 * face);
                let l2 = fit(q, d, (ln * frac).max(2.4) * s);
                f.add(yokai::Feather::new(cfg, q, d, nn * -face, l2, w * s, th + 0.04, -0.35, cfg.pick(0.14, 0.07), 0.0), 0.05);
            }
        }
    }
    // the arm itself, and a scale of small feathers along its leading edge
    let arm = [sh, lerp(sh, el, 0.6), el, lerp(el, wr, 0.5), wr, lerp(wr, tip, 0.6), tip].map(|p| pp(p[0], p[1], 0.6));
    f.add(limb(&arm, &[2.0 * s, 1.75 * s, 1.6 * s, 1.5 * s, 1.4 * s, 1.1 * s, 0.7 * s], 6), 0.25);
    let qq = spline(&arm, 6);
    for i in (1..qq.len() - 3).step_by(1) {
        let tg = (qq[i + 1] - qq[i - 1]).unit();
        let o = tg.cross(nn).unit() * -sx; // to the trailing side
        let r = interp(
            i as f64 / (qq.len() as f64 - 1.0),
            &linspace(0.0, 1.0, 7).collect::<Vec<_>>(),
            &[2.0, 1.75, 1.6, 1.5, 1.4, 1.1, 0.7],
        ) * s;
        for face in [-1.0, 1.0] {
            for vv in if i % 2 == 1 { [-0.1_f64, 0.75] } else { [-0.55, 0.35] } {
                let e = (nn * -face * vv.cos() + o * vv.sin()).unit();
                let c = qq[i] + e * (r - 0.05);
                f.add(Ellipsoid(c, v(0.75 * s, 1.15 * s, 0.38), basis(e, o - tg * 0.35)), 0.05);
            }
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1611;
    let diam = 50.0;
    let mut rng = Rng::new(seed);
    let mut f = yokai::new_field(cfg, diam, 66.0, cfg.pick(0.125, 0.135));
    floor(cfg, &mut f, &mut rng);
    flames(cfg, &mut f);
    fiend(cfg, &mut f);
    f.apply_ops(&trunk());
    cuirass(cfg, &mut f);
    legs(cfg, &mut f);
    skirt(cfg, &mut f);
    wing(cfg, &mut f, 1.0, CH.p(v(1.2, 1.7, 1.7)), rot(0.0, 0.0, -20.0) * rot(-8.0, 0.0, 0.0) * rot(0.0, 6.0, 0.0), 1.0);
    wing(cfg, &mut f, -1.0, CH.p(v(-1.2, 1.7, 1.7)), rot(0.0, 0.0, 4.0) * rot(-14.0, 0.0, 0.0) * rot(0.0, -14.0, 0.0), 1.0);
    arms(cfg, &mut f);
    sword(cfg, &mut f);
    head(cfg, &mut f);
    chain(cfg, &mut f);
    f.map(|_, d| d - cfg.pick(0.02, 0.075));
    let head_top = HD.p(v(0.0, 0.4, 2.3))[2];
    figure(yokai::finish(cfg, &mut f, diam, cfg.vox(0.0155))?, &[("head_top", head_top)])
}

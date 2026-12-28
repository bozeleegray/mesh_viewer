//! Skeleton Mage, Medium, 25 mm base: a long-dead sorcerer still working its last ritual, raising the dead under its feet.
use crate::bases::{Style, base_dims};
use crate::geom::{M3, UP, V3, interp, linspace, rot, v};
use crate::kits::boned;
use crate::kits::common::arange;
use crate::kits::limbs::limb;
use crate::kits::monster::num::arclen;
use crate::kits::monster::yokai;
use crate::kits::monster::yokai::{Drape, axes, lay};
use crate::kits::robed::Folds;
use crate::kits::{props, robed};
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Local, Op, Ring, Sphere, add, smax, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::LazyLock;

static CHEST: LazyLock<Local> = LazyLock::new(|| Local { c: v(0.1, -0.5, 16.3), r: rot(14.0, 3.0, 6.0), s: 1.0 });
static HEAD: LazyLock<Local> = LazyLock::new(|| Local { c: v(-0.1, -2.6, 21.7), r: rot(6.0, 4.0, 8.0), s: 1.0 });
static SH_R: LazyLock<V3> = LazyLock::new(|| CHEST.p(v(-2.7, 0.1, 2.0)));
const EL_R: V3 = v(-5.9, 0.4, 16.4);
const WR_R: V3 = v(-6.5, -3.1, 18.6);
static SH_L: LazyLock<V3> = LazyLock::new(|| CHEST.p(v(2.7, 0.1, 2.0)));
const EL_L: V3 = v(5.9, -0.9, 16.3);
const WR_L: V3 = v(6.6, -4.4, 17.9);
const STAFF0: V3 = v(-7.9, -5.6, 0.2);
const STAFF1: V3 = v(-6.5, -4.0, 25.2);
static RISER: LazyLock<Local> = LazyLock::new(|| Local { c: v(5.2, -7.0, 4.9), r: rot(-22.0, 6.0, 24.0), s: 0.72 });
static PALM: LazyLock<V3> = LazyLock::new(|| WR_L + v(0.35, -1.5, 1.0));
const SLIT: f64 = -0.42;
fn staff_at(z: f64) -> V3 {
    STAFF0 + (STAFF1 - STAFF0) * (z - STAFF0[2]) / (STAFF1[2] - STAFF0[2])
}

fn skirt_c(z: f64) -> [f64; 2] {
    let t = (z / 11.5).clamp(0.0, 1.0);
    [0.35 * (1.0 - t), 0.7 + 1.5 * (1.0 - t).powf(1.4)]
}

fn skirt_r(a: f64, z: f64) -> f64 {
    let zs = [0.0, 1.5, 4.0, 7.0, 10.0, 11.6, 13.0];
    let rx = interp(z, &zs, &[5.7, 5.1, 4.2, 3.3, 2.55, 2.2, 2.2]);
    let ry = interp(z, &zs, &[5.6, 5.0, 4.1, 3.1, 2.2, 1.8, 1.8]);
    1.0 / ((a.sin() / rx).powi(2) + (a.cos() / ry).powi(2)).sqrt()
}

/// Folds that fall from the belt and swing back with the stride.
fn skirt_folds(cfg: &Cfg, a: f64, z: f64) -> f64 {
    let g = ((11.8 - z) / 8.5).clamp(0.0, 1.0);
    let aw = a
        + 0.15 * (2.0 * a + 0.8).sin()
        + 0.1 * (5.0 * a + 1.0).sin()
        + 0.1 * (0.5 * z + 2.0 * a).sin()
        + 0.035 * (z - 6.0) * a.sin();
    let main = ((6.0 * aw + 0.4).sin().powi(2) + 0.03).sqrt() - 0.6;
    let fine = (21.0 * aw + 1.4 * (0.7 * z).sin()).sin();
    cfg.pick(1.0, 0.75) * g.powf(0.7) * 1.35 * main + cfg.pick(0.09, 0.0) * fine * g.powf(0.5)
}

fn hem(cfg: &Cfg, a: f64) -> f64 {
    if cfg.fdm {
        // down to the floor
        return -0.5 + 0.0 * a;
    }
    1.55 + 0.75 * (0.9 * (5.0 * a + 0.6).sin() * (3.0 * a + 1.9).sin() + 0.45 * (17.0 * a).sin() * (4.0 * a).sin())
}

fn slit(z: f64) -> f64 {
    0.12 + 0.62 * ((11.0 - z) / 8.0).clamp(0.0, 1.0).powf(0.9) + 0.05 * (2.3 * z).sin()
}

fn skirt(cfg: &Cfg, f: &mut Vec<Op>) {
    let cfg = *cfg;
    let polar = move |p: V3| {
        let [cx, cy] = skirt_c(p[2]);
        let (x, y) = (p[0] - cx, p[1] - cy);
        [(x * x + y * y).sqrt(), x.atan2(-y)]
    };
    let fn_ = move |p: V3| {
        let [r, a] = polar(p);
        let d = (r - skirt_r(a, p[2]) - skirt_folds(&cfg, a, p[2]) * (r / 1.6).clamp(0.0, 1.0)) * 0.65;
        smax(smax(d, p[2] - 12.0, 0.3), (hem(&cfg, a) - p[2]) * 0.6, 0.2)
    };
    let gap = move |p: V3| {
        // the robe is open over the leading leg
        let [r, a] = polar(p);
        smax(smax(((a - SLIT - 0.02 * p[2]).abs() - slit(p[2])) * r.max(0.6) * 0.8, 0.8 - r, 0.4), p[2] - 10.6, 0.3)
    };
    let core = move |p: V3| {
        // carries the skirt; the ragged hem hangs clear of the floor around it
        let [r, a] = polar(p);
        smax((r - skirt_r(a, p[2]) - skirt_folds(&cfg, a, p[2]) + 1.0) * 0.65, p[2] - 3.5, 0.3)
    };
    f.push(add(Func(fn_, v(-7.4, -6.0, 0.0), v(7.4, 9.4, 12.2)), 0.0));
    f.push(add(Func(core, v(-7.4, -6.0, -0.6), v(7.4, 9.4, 3.6)), 0.1));
    f.push(sub(Func(gap, v(-7.4, -6.0, -0.6), v(4.0, 2.4, 10.8)), 0.3));
    for s in [-1.0, 1.0] {
        // its turned edges
        let mut pp = Vec::new();
        for z in linspace(10.0, 0.2, 8) {
            let a = SLIT + 0.02 * z + s * (slit(z) + 0.1);
            let [cx, cy] = skirt_c(z);
            let q = skirt_r(a, z) + 0.6 * skirt_folds(&cfg, a, z) - 0.3;
            pp.push(v(cx + q * a.sin(), cy - q * a.cos(), z));
        }
        f.push(add(yokai::rod(&cfg, &pp, &vec![0.46; 8], 5), 0.35));
    }
    // trailing leg: hidden support
    f.push(add(yokai::rod(&cfg, &[v(1.2, 1.6, 7.0), v(1.7, 2.6, 3.0), v(1.8, 3.2, -0.3)], &[1.5, 1.3, 1.2], 5), 0.4));
    // tatters streaming behind
    let half = cfg.pick(0.38, 0.64);
    for ([x0, x1], [bx0, bx1], [y, z], sd) in [
        ([-2.0, 0.0], [-6.0, -3.0], [8.3, 3.4], 0.4),
        ([-0.7, 1.4], [-1.5, 1.9], [9.6, 4.6], 2.0),
        ([0.8, 2.2], [3.3, 6.5], [7.9, 3.0], 3.6),
    ] {
        f.push(add(
            yokai::cloth(
                &cfg,
                &[v(x0, 2.1, 11.2), v((x0 + x1) / 2.0, 2.6, 11.2), v(x1, 2.1, 11.2)],
                &[v(bx0, y - 0.9, z), v((bx0 + bx1) / 2.0, y, z + 0.5), v(bx1, y - 0.7, z - 0.4)],
                &Drape {
                    wave: 0.5,
                    n: 1.7,
                    rag: 1.7,
                    seed: sd,
                    belly: 0.6,
                    out: v(0.0, 0.5, 1.0),
                    half: Some(half),
                    ..Drape::default()
                },
            ),
            0.2,
        ));
    }
}

/// Upper robe: a hide round back and flanks, open in front from the collar to the belt.
fn coat(cfg: &Cfg, f: &mut Vec<Op>) {
    let cc = *CHEST;
    f.push(add(
        limb(
            &[v(0.0, 0.7, 11.2), cc.p(v(0.0, 0.5, -2.2)), cc.p(v(0.0, 0.4, 0.4)), cc.p(v(0.0, 0.35, 1.9))],
            &[1.95, 2.0, 2.3, 1.7],
            7,
        ),
        0.4,
    ));
    f.push(add(cc.ell(v(0.0, 0.35, 0.5), v(2.7, 1.95, 2.4), M3::ID), 0.5));
    f.push(add(limb(&[*SH_R, cc.p(v(0.0, 0.6, 2.35)), *SH_L], &[1.15, 1.35, 1.15], 6), 0.45));
    for i in 0..cfg.choose(7, 4) {
        // folds dragged down from the shoulders to the belt, behind
        let b = -1.0 + 2.0 * i as f64 / (cfg.pick(7.0, 4.0) - 1.0);
        let pp = vec![
            cc.p(v(2.6 * b, 1.35 - 0.6 * b * b, 2.4)),
            cc.p(v(2.35 * b, 2.35 - 1.2 * b * b, 0.3)),
            cc.p(v(1.5 * b, 2.15 - 0.6 * b * b, -3.2)),
        ];
        f.push(add(limb(&pp, &[0.3, 0.42, 0.3], 6), 0.3));
    }
    // front opening
    f.push(sub(cc.ell(v(0.0, -2.1, 0.0), v(1.95, 1.95, 3.5), M3::ID), 0.15));
    f.push(sub(cc.ell(v(0.0, -1.3, -2.6), v(1.35, 1.35, 1.8), M3::ID), 0.2));
    for s in [-1.0, 1.0] {
        // turned-back edges
        let pp = vec![
            cc.p(v(s * 1.0, 0.5, 3.25)),
            cc.p(v(s * 1.95, -0.75, 2.55)),
            cc.p(v(s * 2.3, -1.35, 0.8)),
            cc.p(v(s * 1.95, -1.5, -1.2)),
            cc.p(v(s * 0.95, -1.5, -3.3)),
            cc.p(v(s * 0.35, -1.45, -4.3)),
        ];
        f.push(add(yokai::rod(cfg, &pp, &[0.42, 0.58, 0.55, 0.5, 0.45, 0.42], 8), 0.15));
    }
}

fn belt(cfg: &Cfg, f: &mut Vec<Op>) {
    for [dz, r] in [[0.0, 0.42], [0.7, 0.42]] {
        // two turns of rope
        f.push(add(
            yokai::rod(
                cfg,
                &linspace(0.0, 2.0 * PI, 13)
                    .map(|t| v(2.35 * t.cos(), 0.7 - 0.15 * dz + 2.1 * t.sin(), 11.3 + dz + 0.25 * (t + 0.5).sin()))
                    .collect::<Vec<_>>(),
                &[r, r],
                4,
            ),
            0.05,
        ));
    }
    if !cfg.fdm {
        // lay of the rope
        for i in 0..34 {
            let t = 2.0 * PI * i as f64 / 34.0;
            let c = v(2.72 * t.cos(), 0.65 + 2.48 * t.sin(), 11.65 + 0.25 * (t + 0.5).sin());
            f.push(sub(
                Cone(
                    c - v(0.0, 0.0, 0.75) - v(-t.sin(), t.cos(), 0.0) * 0.12,
                    c + v(0.0, 0.0, 0.75) + v(-t.sin(), t.cos(), 0.0) * 0.12,
                    0.07,
                    0.07,
                ),
                0.05,
            ));
        }
    }
    let kn = v(0.7, -1.6, 11.5);
    f.push(add(Sphere(kn, 0.72), 0.1));
    f.push(add(yokai::rod(cfg, &[kn, kn + v(0.3, -0.75, -1.5), kn + v(0.2, -1.3, -3.4)], &[0.42, 0.4, 0.42], 6), 0.06));
    f.push(add(yokai::rod(cfg, &[kn, kn + v(0.8, -0.55, -1.2), kn + v(1.2, -0.9, -2.5)], &[0.42, 0.4, 0.42], 6), 0.06));
    for e in [kn + v(0.2, -1.3, -3.5), kn + v(1.2, -0.9, -2.6)] {
        f.push(add(Ellipsoid(e, v(cfg.pick(0.5, 0.64), cfg.pick(0.5, 0.64), 0.66), M3::ID), 0.08));
    }
    // scroll and flask at the left hip
    f.extend(props::scroll(cfg, v(2.5, -0.9, 9.9), v(3.8, 1.9, 9.0), 0.72));
    let c = v(3.1, -1.7, 8.4);
    f.push(add(Sphere(c, 0.95), 0.05));
    f.push(add(Cone(c, c + v(-0.35, 0.25, 1.6), 0.45, 0.42), 0.12));
    f.push(add(Sphere(c + v(-0.35, 0.25, 1.6), cfg.pick(0.55, 0.62)), 0.03));
    f.push(add(yokai::rod(cfg, &[c + v(-0.35, 0.25, 1.6), v(2.3, -0.7, 11.3)], &[0.36, 0.36], 3), 0.08));
}

/// Wide sleeve fallen back to the elbow, its torn mouth trailing to tip.
fn sleeve(cfg: &Cfg, f: &mut Vec<Op>, sh: V3, el: V3, wr: V3, tip: V3, seed: f64) {
    let d = (wr - el).unit();
    let m = el + d * 1.0;
    f.push(add(
        robed::folded(
            &[sh * 0.85 + el * 0.15, (sh + el) / 2.0 + v(0.0, 0.0, -0.15), el, m],
            &[1.25, 1.35, 1.6, 1.9],
            &[0.05, 0.14, 0.22, 0.22],
            8,
            Folds { n: 6.0, twist: 0.5, seed: seed, soft: 0.25 },
        ),
        0.3,
    ));
    f.extend(robed::open_end_ops(cfg, el + d * 0.85, d, 1.8, 0.8, 0.35, seed, cfg.pick(1.15, 1.25)));
    f.push(add(
        yokai::cloth(
            cfg,
            &[(sh + el) / 2.0 + v(0.0, 0.2, -0.8), el + v(0.0, 0.2, -1.0), m + v(0.0, 0.1, -0.8)],
            &[tip + (sh - el) * 0.4, tip, tip + d * 1.7],
            &Drape {
                wave: 0.4,
                n: 1.6,
                rag: 1.6,
                seed: seed,
                belly: 0.5,
                out: v(0.4, 1.0, 0.0),
                half: Some(cfg.pick(0.38, 0.58)),
                ..Drape::default()
            },
        ),
        0.3,
    ));
}

/// Vertebrae along the polyline P (straight pieces).
fn spine(cfg: &Cfg, f: &mut Field, pp: &[V3], step: f64, r: f64) {
    f.add(limb(pp, &vec![cfg.pick(0.5, 0.62) * r; pp.len()], 5), 0.05);
    let ll = arclen(&pp);
    for q in arange(0.3, ll[ll.len() - 1], step).collect::<Vec<_>>() {
        let i = (ll.partition_point(|&x| x <= q) - 1).min(pp.len() - 2);
        let t = (pp[i + 1] - pp[i]).unit();
        let c = pp[i] + t * (q - ll[i]);
        f.add(Ellipsoid(c, v(0.85 * r, 0.8 * r, 0.36 * r), axes(t, v(0.0, 1.0, 0.01))), 0.06);
    }
}

fn skeleton(cfg: &Cfg, f: &mut Field) {
    let cc = *CHEST;
    spine(cfg, f, &[v(0.0, 0.2, 10.8), cc.p(v(0.0, 0.45, -2.6)), cc.p(v(0.0, 0.6, -1.0))], 0.82, 1.0);
    f.add(cc.ell(v(0.0, 0.2, 0.0), v(2.0, 1.3, 2.3), M3::ID), 0.1);
    boned::ribs(
        cfg,
        f,
        &Local { c: cc.p(v(0.0, -0.1, 0.0)), r: cc.r, s: 1.0 },
        v(1.95, 1.65, 2.6),
        cfg.choose(6, 4),
        -0.75,
        0.8,
        0.72,
    );
    spine(cfg, f, &[cc.p(v(0.0, 0.3, 2.0)), HEAD.p(v(0.0, 0.7, -0.8))], 0.75, 0.95);
    for s in [-1.0, 1.0] {
        // collarbones
        f.add(
            yokai::rod(
                cfg,
                &[cc.p(v(s * 0.3, -1.3, 1.95)), cc.p(v(s * 1.2, -1.2, 2.45)), cc.p(v(s * 2.2, -0.4, 2.55))],
                &[0.38, 0.33, 0.4],
                5,
            ),
            0.05,
        );
    }
    // pelvis and the leading (right) leg
    let (hip, kn, an) = (v(-1.2, -0.3, 10.3), v(-2.1, -3.9, 6.9), v(-1.7, -3.7, 1.7));
    f.add(Ellipsoid(v(-0.4, -0.3, 10.4), v(1.5, 1.0, 1.0), M3::ID), 0.2);
    f.add(Sphere(hip, 0.8), 0.1);
    f.add(
        limb(&[hip, hip * 0.75 + kn * 0.25, hip * 0.2 + kn * 0.8, kn], &[0.62, cfg.pick(0.5, 0.6), cfg.pick(0.5, 0.6), 0.75], 6),
        0.06,
    );
    for s in [-1.0, 1.0] {
        f.add(Sphere(kn + v(s * 0.42, 0.15, -0.15), 0.6), 0.08);
    }
    f.add(Ellipsoid(kn + v(0.0, -0.65, 0.15), v(0.46, 0.34, 0.55), M3::ID), 0.05); // kneecap
    f.add(
        limb(
            &[kn + v(0.15, 0.0, -0.5), kn * 0.75 + an * 0.25 + v(0.15, -0.1, 0.0), an + v(0.2, 0.0, 0.6), an + v(0.2, 0.0, 0.0)],
            &[0.66, cfg.pick(0.44, 0.56), cfg.pick(0.42, 0.55), 0.58],
            6,
        ),
        0.05,
    );
    if !cfg.fdm {
        f.add(limb(&[kn + v(-0.75, 0.3, -0.8), an + v(-0.5, 0.25, 0.1)], &[0.32, 0.34], 4), 0.04); // fibula
    }
    bone_foot(cfg, f, an, v(-0.1, -1.0, 0.0).unit());
    // arms
    for [_, el, wr] in [[*SH_R, EL_R, WR_R], [*SH_L, EL_L, WR_L]] {
        let d = (wr - el).unit();
        let o = d.cross(v(0.0, 0.0, 1.0)).unit() * cfg.pick(0.4, 0.3);
        f.add(Sphere(el, 0.72), 0.08);
        f.add(limb(&[el, el + d * 0.8], &[0.7, 0.62], 3), 0.1);
        boned::bone(cfg, f, el + o + d * 0.2, wr + o * 0.7, cfg.pick(0.35, 0.52), 0.04, 1.35);
        boned::bone(cfg, f, el - o + d * 0.2, wr - o * 0.7, cfg.pick(0.35, 0.52), 0.04, 1.35);
    }
}

fn bone_foot(cfg: &Cfg, f: &mut Field, an: V3, fwd: V3) {
    let s = fwd.cross(v(0.0, 0.0, 1.0));
    f.add(limb(&[an, an + v(0.0, 0.0, -0.6) + fwd * 0.4], &[0.62, 0.62], 3), 0.1);
    f.add(Ellipsoid(v(an[0], an[1], 0.6) - fwd * 0.55, v(0.55, 0.8, 0.55), M3::ID), 0.15); // heel
    for x in cfg.choose(&[-0.75, -0.38, 0.0, 0.38, 0.78][..], &[-0.6, 0.05, 0.7]).iter().copied() {
        let p = v(an[0], an[1], 0.95) + fwd * 0.4 + s * x * 0.6;
        let q = v(an[0], an[1], 0.6) + fwd * (1.9 - 0.25 * x.abs()) + s * x;
        let e = v(an[0], an[1], 0.45) + fwd * (2.9 - 0.4 * x.abs()) + s * x * 1.15;
        f.add(yokai::rod(cfg, &[p, q, e], &[0.33, 0.33, 0.33], 4), 0.05);
        f.add(Sphere(q, cfg.pick(0.4, 0.58)), 0.04);
    }
    f.add(limb(&[v(an[0], an[1], 0.2) - fwd * 0.6, v(an[0], an[1], 0.2) + fwd * 1.9], &[0.5, 0.6], 3), 0.1);
}

/// Finger bones closed round a shaft through c along ax.
fn grip(cfg: &Cfg, f: &mut Field, wr: V3, c: V3, ax: V3, _s: f64) {
    let ax = ax.unit();
    let u = wr - c;
    let u = (u - ax * u.dot(ax)).unit();
    let vv = ax.cross(u);
    let rr = cfg.pick(1.05, 1.2);
    f.add(limb(&[wr, wr * 0.5 + (c + u * rr) * 0.5, c + u * rr], &[0.62, 0.72, 0.7], 4), 0.1);
    let n = cfg.choose(4, 3);
    let r = cfg.pick(0.34, 0.57);
    for i in 0..n {
        let o = c + ax * (0.95 - 1.9 * i as f64 / (n as f64 - 1.0));
        let pp = [
            vec![wr + ax * (0.35 - 0.7 * i as f64 / (n as f64 - 1.0))],
            [0.35_f64, 1.25, 2.2, 3.2, 4.1].into_iter().map(|t| o + (u * t.cos() + vv * t.sin()) * rr).collect::<Vec<_>>(),
        ]
        .concat();
        f.add(yokai::rod(cfg, &pp, &vec![r; 6], 5), 0.03);
        if !cfg.fdm {
            for q in pp[1..5].iter().copied() {
                f.add(Sphere(q, 0.4), 0.04);
            }
        }
    }
    f.add(
        yokai::rod(
            cfg,
            &[
                wr + ax * 0.4,
                c + ax * 1.2 + (u * 0.6 - vv * 0.8) * rr,
                c + ax * 1.35 + (-u * 0.3 - vv * 0.95) * rr,
                c + ax * 1.0 + (-u * 0.95 - vv * 0.3) * rr,
            ],
            &vec![r * 1.05; 4],
            5,
        ),
        0.04,
    );
}

fn cowl(cfg: &Cfg, f: &mut Vec<Op>) {
    let ll = *HEAD;
    let cc = *CHEST;
    // hood: a peaked shell, its tip falling behind
    f.push(add(ll.ell(v(0.0, 0.6, 0.6), v(2.65, 2.75, 2.75), M3::ID), 0.0));
    f.push(add(
        limb(
            &[ll.p(v(0.0, 0.3, 2.3)), ll.p(v(0.0, 1.9, 2.7)), ll.p(v(0.2, 3.5, 1.7)), ll.p(v(0.5, 4.3, 0.1))],
            &[1.3, 1.25, 0.8, cfg.pick(0.45, 0.6)],
            7,
        ),
        0.6,
    ));
    f.push(add(limb(&[ll.p(v(0.0, 1.6, -0.8)), cc.p(v(0.0, 0.9, 2.6))], &[2.2, 2.3], 4), 0.6));
    // cape round the shoulders
    for s in [-1.0, 1.0] {
        f.push(add(
            limb(&[ll.p(v(s * 1.7, 0.6, -1.5)), cc.p(v(s * 1.8, 0.2, 2.9)), cc.p(v(s * 2.9, 0.3, 2.3))], &[0.95, 1.05, 0.95], 5),
            0.4,
        ));
    }
    for i in 0..cfg.choose(9, 6) {
        // torn points of the cape
        let a = (-118.0 + 236.0 * i as f64 / (cfg.pick(9.0, 6.0) - 1.0)).to_radians();
        let o = v(a.sin(), a.cos(), 0.0);
        let p = cc.p(v(3.0 * o[0], 0.5 + 1.75 * o[1], 2.2));
        let q = cc.p(v(3.55 * o[0], 0.6 + 2.35 * o[1], 0.6 - 0.8 * (i % 2) as f64));
        f.push(add(limb(&[cc.p(v(2.0 * o[0], 0.6 + 1.1 * o[1], 3.0)), p, q], &[0.7, 0.72, cfg.pick(0.36, 0.58)], 6), 0.35));
    }
    for [y, w] in [[0.7_f64, 0.34], [1.75, 0.38], [2.55, 0.34]] {
        // folds of the hood, concentric with its rim
        let q = (1.0 - ((y - 0.6) / 2.75).powi(2)).sqrt();
        f.push(add(
            limb(
                &linspace(-125.0, 125.0, 9)
                    .map(f64::to_radians)
                    .collect::<Vec<_>>()
                    .into_iter()
                    .map(|t| ll.p(v(2.55 * q * t.sin(), y + 0.25 * (2.0 * t).cos(), 0.6 + 2.65 * q * t.cos())))
                    .collect::<Vec<_>>(),
                &[[vec![0.2], vec![w; 7]].concat(), vec![0.2]].concat(),
                4,
            ),
            0.3,
        ));
    }
    f.push(sub(ll.ell(v(0.0, -1.6, -0.1), v(2.05, cfg.pick(2.7, 1.7), 2.5), M3::ID), 0.25)); // opening
    f.push(sub(ll.ell(v(0.0, -1.6, -2.4), v(1.35, 1.7, 1.6), M3::ID), 0.2));
    let pp = linspace(-142.0, 142.0, 13)
        .map(f64::to_radians)
        .collect::<Vec<_>>()
        .into_iter()
        .map(|a| {
            ll.p(v(
                2.28 * a.sin() * (if a.cos() > 0.0 { 1.0 } else { 0.92 }),
                -0.85 + 0.75 * (1.0 - a.cos()) * 0.6,
                0.2 + 2.72 * a.cos(),
            ))
        })
        .collect::<Vec<_>>();
    // rolled edge
    f.push(add(yokai::rod(cfg, &pp, &[0.4, 0.46, 0.48, 0.48, 0.5, 0.52, 0.54, 0.52, 0.5, 0.48, 0.48, 0.46, 0.4], 4), 0.2));
}

fn staff(cfg: &Cfg, f: &mut Field) {
    let d = (STAFF1 - STAFF0).unit();
    f.add(Cone(STAFF0, STAFF1, cfg.r_haft(0.45), cfg.r_haft(0.45)), 0.05);
    let grip = staff_at(18.7);
    let mut z = 1.6;
    while z < 23.6 {
        if (z - grip[2]).abs() > 1.75 {
            let q = 1.0 - 0.012 * z;
            let mm = axes(d, v(0.3, 1.0, 0.0));
            let c = staff_at(z);
            f.add(Ellipsoid(c, v(0.84 * q, 0.84 * q, 0.46), mm), 0.08);
            if !cfg.fdm {
                for s in [-1.0, 1.0] {
                    // transverse processes
                    f.add(Cone(c, c + mm.0[0] * s * 1.05 * q - d * 0.2, 0.38, 0.36), 0.08);
                }
                f.add(Cone(c, c + mm.0[0].cross(d).unit() * 1.1 * q - d * 0.35, 0.38, 0.36), 0.08);
            }
        }
        z += cfg.pick(1.05, 1.5);
    }
    f.add(Cone(STAFF0, STAFF0 + d * 1.0, 0.8, 0.62), 0.08);
    for q in [-1.75, 1.75] {
        f.add(Ring(grip + d * q, d.unit(), 0.62, cfg.pick(0.3, 0.4)), 0.05);
    }
    // ram-horned skull
    let ss = Local { c: STAFF1 + d * 0.7, r: rot(4.0, 0.0, 6.0), s: 0.66 };
    for s in [-1.0, 1.0] {
        let mut pp = Vec::new();
        for t in linspace(0.0, 1.0, 13) {
            // a ram's curl: back over the crown, down, and forward beside the cheek
            let (a, q) = (-0.5 + 5.6 * t, 2.1 - 1.15 * t);
            pp.push(ss.p(v(s * (1.15 + 1.9 * t), 0.95 + q * a.sin(), 0.1 + q * a.cos())));
        }
        f.add(
            limb(
                &pp,
                &if !cfg.fdm {
                    linspace(0.0, 1.0, 13).map(|t| 0.72 - 0.36 * t).collect::<Vec<_>>()
                } else {
                    linspace(0.0, 1.0, 13).map(|t| 0.76 - 0.06 * t).collect::<Vec<_>>()
                },
                4,
            ),
            0.08,
        );
        if !cfg.fdm {
            for ((a, b), t) in
                pp[1..pp.len() - 2].iter().copied().zip(pp[2..pp.len() - 1].iter().copied()).zip(linspace(0.08, 0.85, 10))
            {
                f.sub(Ring((a + b) / 2.0, (b - a).unit(), 0.8 - 0.36 * t, 0.15), 0.06);
            }
        }
    }
    boned::skull(cfg, f, &ss);
    // charms: finger bones on cords
    for (o, ln, n) in [(v(-0.8, 0.5, 0.0), 3.2, 3), (v(0.75, 0.55, 0.0), 2.3, 2)] {
        let a = staff_at(23.4);
        let p = a + o;
        f.add(yokai::rod(cfg, &[a, p, p - v(0.0, 0.0, ln)], &[0.31, 0.31, 0.31], 5), 0.06);
        for i in 0..n {
            f.add(
                Ellipsoid(p - v(0.0, 0.0, ln - 0.95 * i as f64), v(cfg.pick(0.42, 0.6), cfg.pick(0.42, 0.6), 0.42), M3::ID),
                0.05,
            );
        }
    }
}

/// Grave-fire on the palm, and the stream that pours from it into the rising skull.
fn fire(cfg: &Cfg, f: &mut Field) {
    let c = *PALM + v(0.0, -0.1, 0.55);
    f.add(Ellipsoid(c + v(0.0, 0.05, 0.55), v(1.15, 1.1, 1.05), M3::ID), 0.15);
    for [a0, h, w, r] in cfg
        .choose(
            &[
                [0.6, 5.6, 0.25, 1.0],
                [2.4, 3.9, 0.75, 0.72],
                [4.4, 3.4, 0.85, 0.68],
                [5.8, 4.3, 0.8, 0.66],
                [3.4, 2.4, 1.15, 0.5],
                [1.3, 2.7, 1.1, 0.52],
            ][..],
            &[[0.6, 5.2, 0.25, 1.05], [2.6, 3.4, 0.8, 0.85], [5.2, 3.8, 0.8, 0.85]],
        )
        .iter()
        .copied()
    {
        let mut pp = Vec::new();
        for t in linspace(0.0, 1.0, 6) {
            // tongues leaning together, their tips licking back
            let a = a0 + 1.0 * t;
            let q = w * (0.7 + 0.75 * (PI * t).sin() - 0.1 * t);
            pp.push(c + v(q * a.cos() + 0.25 * (5.0 * t + a0).sin(), q * a.sin() + 0.9 * t * t, h * t + 0.1));
        }
        f.add(limb(&pp, &[r, r * 1.05, r * 0.92, r * 0.72, (r * 0.48).max(cfg.pick(0.31, 0.57)), cfg.pick(0.26, 0.55)], 5), 0.3);
    }
    // stream: two strands winding round each other, then parting to wrap the skull and sink between the ribs
    let s = *PALM + v(0.1, -0.9, -0.1);
    let e = RISER.p(v(0.0, 0.1, 2.6));
    for (i, sd) in cfg.choose(&[-1.0, 1.0][..], &[1.0]).iter().copied().enumerate() {
        let mut pp = Vec::new();
        for t in linspace(0.0, 0.92, 10) {
            let q = s * (1.0 - t) + e * t + v(1.1, -0.9, 0.0) * (PI * t).sin() * 0.9;
            let w = if t != 0.0 { 0.62 * (PI * t).sin().powf(0.6) } else { 0.0 };
            let a = PI * i as f64 + 7.0 * t;
            pp.push(q + v(a.cos(), a.sin(), 0.0) * w * cfg.pick(1.0, 0.7));
        }
        pp.push(RISER.p(v(sd * 1.2, 1.0, 2.2)));
        pp.push(RISER.p(v(sd * 1.95, 1.2, 0.6)));
        pp.push(RISER.p(v(sd * 1.75, 1.2, -1.2)));
        pp.push(RISER.p(v(sd * 1.0, 0.9, -2.6)));
        f.add(
            yokai::rod(cfg, &pp, &[0.55, 0.52, 0.48, 0.45, 0.43, 0.42, 0.42, 0.42, 0.42, 0.44, 0.46, 0.46, 0.44, 0.42], 4),
            0.12,
        );
    }
}

/// The skeleton coming up through the floor.
fn riser(cfg: &Cfg, f: &mut Field, _g: &mut Field) {
    let ll = *RISER;
    let tt = Local { c: v(5.7, -5.9, 1.3), r: rot(-8.0, 4.0, 24.0), s: 0.8 };
    spine(cfg, f, &[tt.p(v(0.0, 0.4, 1.4)), ll.p(v(0.0, 0.7, -0.6))], 0.7, 0.85);
    boned::ribs(cfg, f, &tt, v(2.15, 1.5, 2.6), cfg.choose(5, 3), -0.75, 0.8, 0.74);
    for s in [-1.0, 1.0] {
        f.add(
            yokai::rod(
                cfg,
                &[tt.p(v(0.0, -0.9, 2.1)), tt.p(v(s * 1.5, -0.7, 2.5)), tt.p(v(s * 2.7, 0.1, 2.0))],
                &[0.38, 0.36, 0.5],
                5,
            ),
            0.08,
        );
        f.add(tt.sphere(v(s * 2.7, 0.1, 1.9), 0.7), 0.08);
    }
    boned::skull(cfg, f, &ll);
    // one arm heaves on the floor, the other gropes for the hem
    let r = cfg.pick(0.35, 0.58);
    let (a, b, c) = (tt.p(v(2.7, 0.1, 1.9)), v(9.6, -4.0, 3.1), v(9.4, -6.4, 1.3));
    boned::bone(cfg, f, a, b, cfg.pick(0.42, 0.56), 0.04, 1.35);
    boned::bone(cfg, f, b, c, cfg.pick(0.42, 0.56), 0.04, 1.35);
    boned::hand(cfg, f, c, v(-0.35, -1.0, -0.2), v(0.0, 0.0, -1.0), r, 1.2, 0.3, 0.72, -1.0);
    let (a, b, c) = (tt.p(v(-2.7, 0.1, 1.9)), v(1.9, -7.6, 3.4), v(1.0, -5.9, 5.3));
    boned::bone(cfg, f, a, b, cfg.pick(0.42, 0.56), 0.04, 1.35);
    boned::bone(cfg, f, b, c, cfg.pick(0.42, 0.56), 0.04, 1.35);
    boned::hand(cfg, f, c, v(-0.1, 0.45, 1.0), v(0.0, 1.0, -0.2), r, 1.1, 0.35, 0.72, 1.0);
}

/// Flagstones heaved up round the hole.
fn slabs(cfg: &Cfg, g: &mut Field) {
    let c = v(5.6, -6.2, 0.0);
    for [a, d, w, t, tilt] in [
        [20.0_f64, 3.3_f64, 1.5_f64, 1.0_f64, 34.0_f64],
        [75.0, 3.2, 1.6, 1.1, 40.0],
        [135.0, 3.3, 1.5, 1.0, 30.0],
        [245.0, 3.4, 1.35, 0.95, 26.0],
        [300.0, 3.3, 1.5, 0.9, 30.0],
    ] {
        let q = a.to_radians();
        let o = v(q.cos(), q.sin(), 0.0);
        let mm = M3([v(-o[1], o[0], 0.0), o, v(0.0, 0.0, 1.0)]) * rot(-tilt, 5.0, 7.0);
        g.add(Cuboid(c + o * d + v(0.0, 0.0, 0.35), v(w, t, cfg.pick(0.4, 0.55)), 0.12, mm), 0.08);
    }
    for (i, [x, y]) in [[2.2, -9.6], [3.4, -10.4], [9.9, -1.9], [1.7, -4.2], [7.6, -9.0]].into_iter().enumerate() {
        g.add(Cuboid(v(x, y, 0.35), v(0.55, 0.42, 0.4), 0.1, rot(20.0 * i as f64, 13.0, 47.0 * i as f64)), 0.05);
    }
}

/// The ritual circle: two rings and a band of runes.
fn circle(cfg: &Cfg, g: &mut Field) {
    if cfg.fdm {
        g.sub(Ring(v(0.0, 0.0, 0.5), UP, 9.6, 0.42), 0.05);
        return;
    }
    for r in [7.9, 10.5] {
        g.sub(Ring(v(0.0, 0.0, 0.42), UP, r, 0.24), 0.05);
    }
    let glyph: [&[[f64; 4]]; 5] = [
        &[[-0.4, -0.7, -0.4, 0.7], [-0.4, 0.7, 0.4, 0.1], [0.4, 0.1, -0.4, -0.1]],
        &[[0.0, -0.7, 0.0, 0.7], [0.0, 0.6, 0.45, 0.1], [0.0, 0.6, -0.45, 0.1]],
        &[[-0.4, -0.7, 0.4, 0.7], [-0.4, 0.7, 0.4, -0.7]],
        &[[-0.4, -0.7, -0.4, 0.7], [0.4, -0.7, 0.4, 0.7], [-0.4, 0.4, 0.4, -0.2]],
        &[[0.35, 0.7, -0.35, 0.1], [-0.35, 0.1, 0.35, -0.1], [0.35, -0.1, -0.35, -0.7]],
    ];
    for i in 0..24 {
        let a = 2.0 * PI * i as f64 / 24.0 + 0.1;
        let (o, s) = (v(a.cos(), a.sin(), 0.0), v(-a.sin(), a.cos(), 0.0));
        for [x0, y0, x1, y1] in glyph[i % 5].iter().copied() {
            let [p, q] = [[x0, y0], [x1, y1]].map(|[x, y]| o * (9.2 + y) + s * x + v(0.0, 0.0, 0.42));
            g.sub(Cone(p, q, 0.21, 0.21), 0.04);
        }
    }
}

fn candles(cfg: &Cfg, g: &mut Field) {
    for [x, y, h, r] in [
        [-9.0, 2.9, 3.4, 0.85],
        [-7.3, 3.7, 2.1, 0.9],
        [-8.9, 4.7, 1.3, 0.8],
        [8.6, 3.3, 2.9, 0.85],
        [7.7, 5.0, 1.6, 0.9],
        [-10.4, -2.4, 1.7, 0.8],
    ] {
        let p = lay(g, x, y, 0.0, 9.0);
        g.add(Ellipsoid(p, v(r * 1.75, r * 1.6, 0.42), M3::ID), 0.25);
        let t = p + v(0.0, 0.0, h);
        g.add(Cone(p, t, r, r * 0.86), 0.15);
        for i in 0..cfg.choose(5, 3) {
            // runs of wax
            let a = 1.3 * i as f64 + x;
            let o = v(a.cos(), a.sin(), 0.0) * r * 0.86;
            let ln = h * (0.45 + 0.45 * (2.7 * i as f64 + y).sin().powi(2));
            g.add(
                limb(
                    &[t + o * 0.8 + v(0.0, 0.0, 0.35), t + o * 1.06 - v(0.0, 0.0, ln * 0.5), t + o * 1.12 - v(0.0, 0.0, ln)],
                    &[cfg.pick(0.28, 0.42), cfg.pick(0.27, 0.42), cfg.pick(0.36, 0.5)],
                    4,
                ),
                cfg.pick(0.08, 0.25),
            );
        }
        g.sub(Ellipsoid(t + v(0.0, 0.0, r * 0.95), v(r * 0.62, r * 0.62, r * 0.5), M3::ID), 0.1);
        let f0 = t + v(0.0, 0.0, r * 0.3);
        // flame
        g.add(
            limb(
                &[f0, f0 + v(0.0, 0.05, 0.75), f0 + v(0.12, 0.3, 1.75)],
                &[cfg.pick(0.32, 0.6), cfg.pick(0.47, 0.66), cfg.pick(0.3, 0.57)],
                5,
            ),
            0.05,
        );
    }
}

fn grimoire(cfg: &Cfg, g: &mut Field) {
    let bb = Local { c: v(-3.6, -9.0, 0.85), r: rot(6.0, 0.0, 16.0), s: 0.86 };
    g.apply_ops(&props::open_book(cfg, &bb, 1.9, 1.65, 0.4));
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 3033;
    let r_top = base_dims(25.0).2;
    let mut f = yokai::new_field(cfg, 25.0, 29.5, 0.088);
    let mut g = yokai::new_field(cfg, 25.0, 8.0, 0.088);
    g.add(yokai::ground(r_top, Style::Flagstone, seed, 0.0, 1.0), 0.0);
    circle(cfg, &mut g);
    g.sub(Ellipsoid(v(5.6, -6.2, 0.4), v(2.9, 2.6, 0.9), M3::ID), 0.2);
    slabs(cfg, &mut g);
    candles(cfg, &mut g);
    grimoire(cfg, &mut g);
    let mut o = Vec::new(); // the cloth in one go, so that no blend is cut off at the window of an earlier part
    skirt(cfg, &mut o);
    // sleeves first: the cut of their mouths must not reach the cape
    sleeve(cfg, &mut o, *SH_R, EL_R, WR_R, v(-6.6, 2.6, 9.6), 1.0);
    sleeve(cfg, &mut o, *SH_L, EL_L, WR_L, v(7.0, 2.2, 9.4), 4.0);
    coat(cfg, &mut o);
    cowl(cfg, &mut o);
    belt(cfg, &mut o);
    f.apply_ops(&o);
    skeleton(cfg, &mut f);
    boned::skull(cfg, &mut f, &*HEAD);
    staff(cfg, &mut f);
    grip(cfg, &mut f, WR_R, staff_at(18.7), STAFF1 - STAFF0, 1.0);
    boned::hand(cfg, &mut f, WR_L, v(0.12, -1.0, 0.35), v(0.0, 0.3, 1.0), cfg.pick(0.34, 0.54), 1.35, 0.5, 1.0, -1.0);
    fire(cfg, &mut f);
    riser(cfg, &mut f, &mut g);
    yokai::merge(&mut f, &g, 0.08);
    let m = yokai::finish(cfg, &mut f, 25.0, 0.0)?;
    let head_top = HEAD.p(v(0.0, 0.6, 3.35))[2];
    figure(m, &[("head_top", head_top)])
}

//! Vine Blight, Medium, 25 mm base: a strangling vine that has grown itself a body in the ruins and armed it with the sword of
//! the last explorer who came through.
use crate::bases::{base_dims, Style};
use crate::geom::{interp, linspace, modulo, rot, v, M3, V3};
use crate::kits::limbs::{limb, FlatCone};
use crate::kits::monster::num::Cubic;
use crate::kits::monster::yokai;
use crate::kits::monster::yokai::{axes, lay, SKEW};
use crate::kits::skeleton::speaking_skull;
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Ellipsoid, Field, Func, Local, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::LazyLock;

static CH: LazyLock<Local> = LazyLock::new(|| Local { c: v(-0.1, 0.0, 16.4), r: rot(20.0, 0.0, -6.0), s: 1.0 });
static HD: LazyLock<Local> = LazyLock::new(|| Local { c: v(-0.7, -4.2, 23.6), r: rot(2.0, 6.0, -12.0), s: 1.12 });
const PEL: V3 = v(0.0, 2.0, 10.4);
static DRUM: LazyLock<Local> = LazyLock::new(|| Local { c: v(4.7, -5.4, 2.3), r: rot(0.0, 4.0, 24.0), s: 1.0 });
const SH_R: V3 = v(-4.6, 0.6, 20.0);
const EL_R: V3 = v(-8.6, 3.2, 22.6);
const WR_R: V3 = v(-8.3, 0.4, 27.4);
const SH_L: V3 = v(4.4, -0.6, 19.4);
const EL_L: V3 = v(8.4, -1.4, 16.8);
const WR_L: V3 = v(5.9, -5.4, 18.0);
/// Ivy leaf from root along d, upper face toward n: heart-shaped base, two side points, drawn-out tip; it folds up along
/// the midrib and droops (bend > 0) at the tip.
fn ivy(cfg: &Cfg, f: &mut Field, root: V3, d: V3, n: V3, ll: f64, bend: f64, k: f64) {
    let d = d.unit();
    let n = (n - d * n.dot(d)).unit();
    let s = n.cross(d);
    let w = 0.46 * ll;
    let t = cfg.pick(0.32, 0.56);
    let vein = cfg.pick(0.09, 0.0);
    let fn_ = move |p: V3| {
        let q = v(p[0] - root[0], p[1] - root[1], p[2] - root[2]);
        let [a, b, c] = [d, s, n].map(|e| e[0] * q[0] + e[1] * q[1] + e[2] * q[2]);
        let u = (a / ll).clamp(0.0, 1.0);
        let ab = b.abs();
        let c = c + bend * ll * u * u - 0.22 * ab;
        let ww = w * interp(u, &[0.0, 0.06, 0.2, 0.34, 0.5, 0.62, 0.85, 1.0], &[0.42, 0.72, 0.98, 1.0, 0.62, 0.52, 0.27, 0.1]);
        let rib = 0.12 * (-(b / 0.2).powi(2)).exp()
            - vein
                * (-(modulo((a - 0.8 * ab) / 0.62 + 0.3, 1.0) - 0.5).powi(2) / 0.022).exp()
                * (ab / 0.25 - 0.6).clamp(0.0, 1.0);
        let g = smax(ab - ww, (a - ll).max(-a - 0.15), 0.12);
        smax(g * 0.75, (c.abs() - t - rib) * 0.85, cfg.pick(0.12, 0.4))
    };
    let e = root + d * ll;
    let m = w + t + 0.3;
    let (lo, hi) = (root.min(e), root.max(e));
    f.add(Func(fn_, lo.min(lo - n * bend * ll) - V3::splat(m), hi.max(hi - n * bend * ll) + V3::splat(m)), k);
}

/// Points and rotation-minimizing frames along the curve.
fn frames(s: &Cubic, n: usize) -> (Vec<V3>, Vec<V3>, Vec<V3>) {
    let (pp, dd): (Vec<V3>, Vec<V3>) = linspace(0.0, 1.0, n).map(|t| (s.at(t), s.slope(t).unit())).unzip();
    let mut uu = vec![axes(dd[0], SKEW).0[0]];
    for &d in &dd[1..] {
        let u = uu[uu.len() - 1];
        uu.push((u - d * u.dot(d)).unit());
    }
    (pp, dd, uu)
}

/// Creepers twisted into a rope along pts. R: radius of the lay from end to end, r: radii of the strands. Returns the strands.
fn rope(
    cfg: &Cfg,
    f: &mut Field,
    pts: &[V3],
    rrr: &[f64],
    r: &[f64],
    n: usize,
    turns: f64,
    rng: &mut Rng,
    k: f64,
) -> Vec<Vec<V3>> {
    let n = cfg.choose(n, (n - 1).max(3));
    let m = 7 + (turns.abs() * 9.0) as usize;
    let (pp, diam, uu) = frames(&Cubic::along(pts), m);
    let t = linspace(0.0, 1.0, m).collect::<Vec<_>>();
    let along = |x: &[f64]| -> Vec<f64> {
        let at = linspace(0.0, 1.0, x.len()).collect::<Vec<_>>();
        t.iter().map(|&t| interp(t, &at, x)).collect()
    };
    let rrrr = along(rrr);
    let rr = along(r).into_iter().map(|r| r.max(cfg.pick(0.33, 0.56))).collect::<Vec<_>>();
    f.add(limb(&pp, &rrrr.iter().map(|r| (r * 0.92).max(0.4)).collect::<Vec<_>>(), 2), 0.1);
    let mut out = Vec::new();
    for i in 0..n {
        let ph = 2.0 * PI * i as f64 / n as f64 + rng.uniform(-0.15, 0.15);
        let a = t.iter().copied().map(|tt| ph + 2.0 * PI * turns * tt).collect::<Vec<_>>();
        let bump = t.iter().copied().map(|tt| 1.0 + 0.14 * (2.3 * tt * PI * 2.0 + 5.0 * ph).sin()).collect::<Vec<_>>();
        let qq = (0..m)
            .map(|j| pp[j] + (uu[j] * a[j].cos() + diam[j].cross(uu[j]) * a[j].sin()) * rrrr[j] * bump[j])
            .collect::<Vec<_>>();
        let thick = rng.uniform(0.88, 1.12);
        f.add(limb(&qq, &rr.iter().map(|r| r * thick).collect::<Vec<_>>(), 3), k);
        out.push(qq);
    }
    out
}

fn thorn(cfg: &Cfg, f: &mut Field, p: V3, d: V3, ll: f64, r: f64) {
    let d = d.unit();
    f.add(Cone(p - d * 0.3, p + d * ll * cfg.pick(1.0, 0.8), cfg.pick(r, 0.6), cfg.pick(0.2, 0.45)), 0.12);
}

/// Points of a tendril that leaves p along d and rolls up toward `up`.
fn curl(p: V3, d: V3, up: V3, ll: f64, turn: f64, n: usize) -> Vec<V3> {
    let d = d.unit();
    let up = (up - d * up.dot(d)).unit();
    let (mut out, mut a, mut q) = (vec![p], 0.0_f64, p);
    for i in 0..n {
        let s = (i as f64 + 1.0) / n as f64;
        q = q + (d * a.cos() + up * a.sin()) * ll / n as f64 * (1.35 - 0.7 * s);
        a += turn * 2.0 * PI / n as f64 * 1.6 * s.powf(1.4);
        out.push(q);
    }
    out
}

fn trunk(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    f.add(CH.ell(v(0.0, 0.9, 0.4), v(4.0, 3.5, 4.6), M3::ID), 0.3);
    f.add(CH.ell(v(0.0, 1.0, 3.4), v(4.5, 2.9, 2.2), M3::ID), 0.8);
    f.add(Ellipsoid(PEL + v(0.0, -0.1, 0.2), v(2.9, 2.4, 2.0), M3::ID), 1.0);
    f.add(limb(&[CH.p(v(0.0, 1.2, 2.5)), CH.p(v(0.0, 0.2, 5.6)), HD.p(v(0.0, 1.0, -0.4))], &[2.5, 2.0, 1.7], 4), 0.8);
    // creepers wound round it, both ways, over and under one another; all are laid on the plain trunk
    let ss = Cubic::along(&[
        PEL + v(0.0, 0.0, -1.2),
        PEL + v(0.0, -0.4, 2.0),
        CH.p(v(0.0, 0.9, -1.0)),
        CH.p(v(0.0, 0.9, 2.0)),
        CH.p(v(0.0, 0.8, 4.6)),
    ]);
    let mut vines = Vec::new();
    let n = cfg.choose(17, 11);
    for j in 0..n {
        let s = if j % 2 == 1 { 1.0 } else { -1.0 };
        let ph = 2.0 * PI * j as f64 / n as f64 + rng.uniform(-0.2, 0.2);
        let (t0, t1) = (rng.uniform(0.0, 0.22), rng.uniform(0.86, 1.0));
        let turns = rng.uniform(0.55, 0.95) * s;
        let mut qq = Vec::new();
        for t in linspace(t0, t1, 20) {
            let a = ph + 2.0 * PI * turns * t;
            let c = ss.at(t);
            if let Some(p) = f.surface_point(c, v(a.cos(), a.sin(), 0.12), 8.0) {
                let u = (p - c).unit();
                qq.push(p + u * (0.12 + 0.28 * (9.4 * t + 2.1 * j as f64).sin()));
            }
        }
        vines.push((qq, rng.uniform(0.5, 0.78)));
    }
    // across the shoulders and round the nape
    for i in 0..cfg.choose(9, 6) {
        let u = i as f64 / (cfg.pick(9.0, 6.0) - 1.0);
        let mut qq = Vec::new();
        for vv in linspace(-1.0, 1.0, 15) {
            let c = CH.p(v(3.6 * vv, 0.4, 3.6));
            let w = (28.0 + 118.0 * u + 16.0 * vv * (if i % 2 == 1 { 1.0 } else { -1.0 })).to_radians();
            if let Some(p) = f.surface_point(c, CH.r * v(0.25 * vv, w.cos(), w.sin()), 6.5) {
                qq.push(p + (p - c).unit() * (0.1 + 0.25 * (5.0 * vv + 2.4 * i as f64).sin()));
            }
        }
        if qq.len() > 3 {
            vines.push((qq, rng.uniform(0.5, 0.7)));
        }
    }
    for i in 0..cfg.choose(8, 5) {
        let w = (-20.0 + 220.0 * i as f64 / (cfg.pick(8.0, 5.0) - 1.0)).to_radians();
        let mut qq = Vec::new();
        for t in linspace(0.0, 1.0, 9) {
            let c = CH.p(v(0.0, 0.9, 2.6)) * (1.0 - t) + HD.p(v(0.0, 0.9, -0.4)) * t;
            let a = w + 0.9 * t * (if i % 2 == 1 { 1.0 } else { -1.0 });
            if let Some(p) = f.surface_point(c, v(a.cos(), a.sin(), 0.15), 6.0) {
                qq.push(p + (p - c).unit() * 0.18);
            }
        }
        if qq.len() > 3 {
            vines.push((qq, rng.uniform(0.5, 0.65)));
        }
    }
    // the hollow, and what is in it
    f.sub(CH.ell(v(0.1, -2.6, -0.3), cfg.choose(v(2.7, 3.2, 3.3), v(2.5, 2.7, 3.1)), M3::ID), 0.35);
    // they part in front of the skull
    let hole = |q: V3| {
        let q = CH.r.inv(q - CH.c);
        q[1] < -0.6 && (q[0] / 2.5).powi(2) + ((q[2] + 0.4) / 2.8).powi(2) < 1.0
    };
    for (qq, r) in vines {
        let r = f64::max(r, cfg.pick(0.4, 0.62));
        for seg in qq.split(|&q| hole(q)).filter(|seg| seg.len() > 3) {
            f.add(limb(seg, &[r * 0.8, r, r, r * 0.8], 3), 0.07);
        }
    }
    let ll = Local { c: CH.p(v(0.25, -1.75, -0.35)), r: CH.r * rot(-14.0, 14.0, 12.0), s: 1.0 };
    f.add(CH.ell(v(0.1, 0.4, 0.2), v(2.0, 1.2, 2.4), M3::ID), 0.2);
    f.apply_ops(&speaking_skull(cfg, &ll));
    // lips of the hollow: thick vines round its edge
    for s in [-1.0, 1.0] {
        let pp = [
            v(s * 0.2, -2.9, 3.9),
            v(s * 1.9, -2.9, 2.9),
            v(s * 2.95, -2.35, 0.6),
            v(s * 2.7, -2.0, -1.9),
            v(s * 0.9, -2.2, -3.6),
            v(-s * 0.6, -1.9, -4.4),
        ]
        .into_iter()
        .map(|q| CH.p(q))
        .collect::<Vec<_>>();
        f.add(limb(&pp, &[0.62, 0.7, 0.72, 0.66, 0.6, 0.5], 6), 0.08);
        for [q, d] in [[pp[1], v(s * 0.5, -1.0, 0.4)], [pp[2], v(s * 0.6, -1.0, -0.1)], [pp[3], v(s * 0.5, -1.0, -0.5)]] {
            thorn(cfg, f, q, CH.r * d, 0.9, 0.34);
        }
    }
    // bars across it
    for pp in [
        [v(-2.9, -2.4, 1.9), v(-1.2, -3.6, 2.75), v(0.9, -3.7, 2.9), v(2.9, -2.5, 2.9)],
        [v(-2.7, -2.2, -3.2), v(-1.0, -3.7, -3.1), v(1.2, -3.7, -2.9), v(2.9, -2.3, -1.9)],
    ] {
        f.add(limb(&pp.iter().copied().map(|q| CH.p(q)).collect::<Vec<_>>(), &vec![cfg.pick(0.46, 0.58); 4], 6), 0.08);
    }
}

/// The explorer's arm, through the bars and hanging, the hand half closed.
fn bone_arm(cfg: &Cfg, f: &mut Field) {
    let r = cfg.pick(0.36, 0.55);
    let (a, b) = (CH.p(v(-2.1, -3.1, -2.5)), CH.p(v(-2.6, -4.4, -6.2)));
    f.add(limb(&[CH.p(v(-2.0, -0.9, -0.2)), a], &[cfg.pick(0.5, 0.62), cfg.pick(0.42, 0.58)], 2), 0.06);
    f.add(Sphere(a, cfg.pick(0.66, 0.78)), 0.1);
    for s in (if !cfg.fdm { &[-1.0, 1.0][..] } else { &[0.0][..] }).iter().copied() {
        f.add(
            limb(
                &[a + v(s * 0.36, 0.0, 0.0), (a + b) / 2.0 + v(s * 0.5, 0.0, 0.0), b + v(s * 0.3, 0.0, 0.0)],
                &[r * 1.1, r * 0.95, r],
                3,
            ),
            0.05,
        );
    }
    f.add(Sphere(b, cfg.pick(0.62, 0.75)), 0.12);
    for i in 0..4 {
        let x = i as f64 - 1.5;
        let p = b + v(x * cfg.pick(0.38, 0.45), -0.15, -0.6);
        let q = p + v(x * 0.28, -0.75, -1.0);
        let e = q + v(x * 0.1, 0.35, -1.05);
        f.add(limb(&[p, q, e], &[cfg.pick(0.31, 0.5), cfg.pick(0.31, 0.5), cfg.pick(0.3, 0.48)], 2), 0.05);
    }
    let p = b + v(0.6, -0.2, -0.3);
    f.add(limb(&[p, p + v(0.7, -0.5, -0.5), p + v(0.8, -0.7, -1.3)], &vec![cfg.pick(0.33, 0.5); 3], 2), 0.05);
}

fn head(cfg: &Cfg, f: &mut Field) {
    let ll = *HD;
    let lb = |pp: &[V3], q: &[f64], n: f64| {
        limb(
            &pp.iter().copied().map(|vv| ll.p(vv)).collect::<Vec<_>>(),
            &q.iter().copied().map(|vv| vv * ll.s).collect::<Vec<_>>(),
            n as usize,
        )
    };
    let r = |vv: f64| vv.max(cfg.pick(0.3, 0.5));
    let mut ops = vec![
        add(ll.ell(v(0.0, 0.5, 0.5), v(1.95, 2.2, 1.9), M3::ID), 0.5),
        add(ll.ell(v(0.0, -0.9, -0.3), v(1.5, 1.2, 1.3), M3::ID), 0.5),
        add(ll.ell(v(0.0, -0.2, -1.9), v(1.5, 1.5, 1.0), M3::ID), 0.5),
    ];
    for s in [-1.0, 1.0] {
        ops.push(sub(ll.ell(v(s * 0.82, -1.75, 0.3), v(0.62, 0.95, 0.55), rot(0.0, s * 24.0, 0.0)), 0.15));
    }
    ops.push(sub(ll.ell(v(0.0, -1.75, -1.75), v(1.12, 1.35, cfg.pick(0.95, 0.9)), M3::ID), 0.2));
    f.apply_ops(&ops);
    // vines running from the brow over the crown to the nape
    for x in cfg.choose(&[-1.5, -0.95, -0.35, 0.3, 0.9, 1.5][..], &[-1.3, -0.45, 0.45, 1.3][..]).iter().copied() {
        let pp = vec![
            v(x * 0.55, -1.85, 0.95),
            v(x * 0.95, -1.2, 1.75),
            v(x * 1.25, 0.4, 2.15 - 0.3 * x * x),
            v(x * 1.2, 1.9, 1.3 - 0.2 * x * x),
            v(x * 0.9, 2.5, -0.4),
        ];
        f.add(lb(&pp, &[r(0.34), r(0.42), r(0.46), r(0.42), r(0.36)], 6.0), 0.08);
    }
    for s in [-1.0, 1.0] {
        // scowl
        f.add(
            lb(
                &[v(s * 0.05, -2.15, 0.35), v(s * 0.75, -2.15, 0.85), v(s * 1.5, -1.45, 1.25), v(s * 2.0, -0.2, 1.3)],
                &[r(0.42), r(0.5), r(0.46), r(0.36)],
                6.0,
            ),
            0.12,
        );
        // cheek
        f.add(
            lb(
                &[v(s * 0.3, -2.2, -0.35), v(s * 1.0, -1.95, -0.35), v(s * 1.65, -1.1, -0.1), v(s * 2.0, 0.2, 0.2)],
                &[r(0.33), r(0.4), r(0.4), r(0.34)],
                6.0,
            ),
            0.12,
        );
        // jaw
        f.add(
            lb(
                &[v(s * 1.85, 0.2, -0.3), v(s * 1.62, -0.6, -1.7), v(s * 1.15, -1.7, -2.65), v(0.0, -2.2, -2.95)],
                &[r(0.42), r(0.45), r(0.45), r(0.48)],
                6.0,
            ),
            0.15,
        );
        f.add(
            lb(&[v(s * 1.95, 0.6, -0.8), v(s * 1.6, 0.2, -2.0), v(s * 1.0, -0.8, -3.0)], &[r(0.5), r(0.5), r(0.42)], 6.0),
            0.12,
        );
        f.add(ll.sphere(v(s * 0.82, -1.18, 0.27), cfg.pick(0.36, 0.46)), 0.04); // seed eyes
        if !cfg.fdm {
            f.sub(ll.cone(v(s * 0.8, -1.75, 0.27), v(s * 0.8, -1.45, 0.27), 0.1, 0.1), 0.03);
        }
    }
    // nose knot
    f.add(lb(&[v(0.0, -2.05, 0.7), v(0.0, -2.45, 0.0), v(0.0, -2.45, -0.5)], &[r(0.34), r(0.42), r(0.42)], 6.0), 0.12);
    // upper lip
    f.add(
        lb(
            &[v(-1.4, -1.5, -0.75), v(-0.7, -2.15, -0.72), v(0.0, -2.35, -0.75), v(0.7, -2.15, -0.72), v(1.4, -1.5, -0.75)],
            &[r(0.32); 5],
            6.0,
        ),
        0.1,
    );
    // thorn teeth
    let [r0, r1] = cfg.choose([0.31, 0.23], [0.44, 0.38]);
    for x in cfg.choose(&[-1.1, -0.62, -0.18, 0.3, 0.72, 1.12][..], &[-0.85, 0.05, 0.9][..]).iter().copied() {
        let y = -2.2 + 0.5 * x * x;
        let big = if (f64::abs(x) - 0.65).abs() < 0.12 { 1.35 } else { 1.0 };
        f.add(ll.cone(v(x, y, -0.8), v(x * 0.95, y + 0.02, -1.15 - 0.42 * big), r0, r1), 0.05);
    }
    for x in cfg.choose(&[-0.9, -0.42, 0.06, 0.5, 0.95][..], &[-0.45, 0.5][..]).iter().copied() {
        let y = -2.1 + 0.55 * x * x;
        f.add(ll.cone(v(x, y, -2.75), v(x, y - 0.02, -2.15), r0, r1), 0.05);
    }
    // beard of tendrils
    for [x, y, h, c] in [[-1.15, -1.6, 1.8, -0.9], [-0.45, -2.1, 1.0, -0.5], [0.35, -2.1, 1.15, 0.6], [1.15, -1.55, 1.9, 0.9]] {
        let pp = vec![
            v(x, y, -2.8),
            v(x * 1.05, y - 0.15, -2.8 - h * 0.45),
            v(x * 1.0 + 0.25 * c, y + 0.15, -2.8 - h * 0.85),
            v(x + 0.75 * c, y + 0.1, -2.8 - h),
        ];
        f.add(lb(&pp, &[r(0.4), r(0.36), r(0.32), r(0.31)], 6.0), 0.12);
    }
    // horns of new growth, rolled at the tip like fern fronds
    for [s, h] in [[-1.0, 1.0], [1.0, 0.82]] {
        let pp =
            curl(ll.p(v(s * 1.45, 0.2, 1.7)), ll.r * v(s * 0.55, 0.55, 1.0), ll.r * v(s * 0.9, -0.5, -0.4), 6.6 * h, 1.05, 12);
        f.add(limb(&pp, &[0.72, 0.62, 0.52, cfg.pick(0.42, 0.56), cfg.pick(0.42, 0.58)], 3), 0.2);
    }
}

/// Root toes from the ankle c, down onto whatever lies there and creeping on over it.
fn roots(cfg: &Cfg, f: &mut Field, c: V3, dirs: &[f64], rng: &mut Rng, ll: f64, r: f64, up: f64) {
    for a in dirs.iter().copied() {
        let a = a.to_radians();
        let l = ll * rng.uniform(0.8, 1.2);
        let mut pp = vec![c];
        for t in linspace(0.28, 1.0, 11) {
            let w = a + 0.5 * (3.1 * t + 7.0 * a).sin();
            let (mut x, mut y) = (c[0] + w.cos() * l * t, c[1] + w.sin() * l * t);
            let q = x.hypot(y);
            if q > 11.2 {
                (x, y) = (x * 11.2 / q, y * 11.2 / q);
            }
            let mut p = lay(f, x, y, 0.08, c[2] + 0.7);
            p[2] = if t < 0.35 { p[2].max(c[2] - up * 3.0 * t) } else { p[2] };
            pp.push(p);
        }
        f.add(limb(&pp, &[r * 1.25, r * 1.1, r, r * 0.85, r * 0.7, (r * 0.55).max(cfg.pick(0.31, 0.5))], 4), 0.2);
    }
}

fn legs(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let (hl, kl, al) = (PEL + v(1.9, -0.6, 0.2), v(5.2, -3.4, 10.3), v(4.3, -4.6, 5.3));
    let (hr, kr, ar) = (PEL + v(-1.9, 0.2, 0.0), v(-4.3, 1.4, 6.2), v(-4.0, 4.8, 1.5));
    rope(
        cfg,
        f,
        &[hl, (hl + kl) / 2.0 + v(0.3, 0.0, 0.5), kl, (kl + al) / 2.0 + v(0.3, 0.2, 0.0), al],
        &[1.45, 1.35, 1.2, 1.05, 0.95],
        &[0.82, 0.75, 0.7, 0.62, 0.6],
        5,
        1.7,
        rng,
        0.07,
    );
    rope(
        cfg,
        f,
        &[hr, (hr + kr) / 2.0 + v(-0.5, 0.0, 0.2), kr, (kr + ar) / 2.0 + v(-0.1, -0.1, 0.0), ar],
        &[1.5, 1.45, 1.25, 1.1, 1.05],
        &[0.85, 0.8, 0.7, 0.65, 0.62],
        5,
        -1.6,
        rng,
        0.07,
    );
    for [k, o] in [[kl, v(0.2, -0.9, 0.5)], [kr, v(-0.4, -0.9, 0.2)]] {
        // knots for knees
        for i in 0..2 {
            f.add(
                Ring(
                    k + o * 0.35 + v(0.0, 0.0, 0.45 - 0.9 * i as f64),
                    (o + v(0.4 - 0.8 * i as f64, 0.2, 1.4)).unit(),
                    1.35,
                    cfg.pick(0.5, 0.6),
                ),
                0.12,
            );
        }
        thorn(cfg, f, k + o * 1.6, o, 1.2, 0.42);
    }
    roots(cfg, f, al, &[-114.0, -90.0, -66.0, -42.0], rng, 3.9, 0.62, 1.6);
    roots(cfg, f, ar, &[-170.0, -125.0, -75.0, -20.0, 40.0, 85.0, 140.0], rng, 5.2, 0.7, 1.6);
}

fn arms(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    for (_, sh) in [(-1.0, SH_R), (1.0, SH_L)] {
        f.add(Sphere(sh, 1.9), 0.8);
    }
    // right arm, back and up; its strands run on into the coil round the hilt
    rope(
        cfg,
        f,
        &[
            CH.p(v(-2.6, 1.2, 3.6)),
            SH_R,
            (SH_R + EL_R) / 2.0 + v(0.0, 0.3, -0.3),
            EL_R,
            (EL_R + WR_R) / 2.0 + v(-0.5, 0.4, 0.0),
            WR_R,
        ],
        &[1.3, 1.4, 1.2, 1.05, 0.9, 0.75],
        &[0.8, 0.8, 0.7, 0.62, 0.55, 0.5],
        4,
        2.1,
        rng,
        0.07,
    );
    let (g, d) = (v(-7.3, -2.0, 29.0), v(0.62, 0.36, 0.72).unit());
    let mm = axes(d, SKEW);
    let t = linspace(0.0, 1.0, 34).collect::<Vec<_>>();
    let w0 = (WR_R - g).dot(mm.0[1]).atan2((WR_R - g).dot(mm.0[0]));
    let qq = t
        .iter()
        .copied()
        .map(|u| {
            g + d * (-1.5 + 2.7 * u) + (mm.0[0] * (w0 + 15.5 * u).cos() + mm.0[1] * (w0 + 15.5 * u).sin()) * cfg.pick(0.98, 1.05)
        })
        .collect::<Vec<_>>();
    f.add(
        limb(
            &[vec![WR_R - (WR_R - EL_R).unit() * 0.6, WR_R], qq.clone()].concat(),
            &[[vec![0.85, 0.72], vec![cfg.pick(0.5, 0.6); 30]].concat(), vec![cfg.pick(0.36, 0.55); 2]].concat(),
            2,
        ),
        0.08,
    );
    let e = qq[qq.len() - 1];
    f.add(
        limb(
            &curl(e, d * 0.3 + (qq[qq.len() - 1] - qq[qq.len() - 3]), v(-0.6, -1.0, 0.3), 3.4, 0.95, 12),
            &[cfg.pick(0.42, 0.56), cfg.pick(0.32, 0.52)],
            3,
        ),
        0.08,
    );
    sword(cfg, f, g, d);
    // left arm, thrown forward
    rope(
        cfg,
        f,
        &[
            CH.p(v(2.4, 1.0, 3.4)),
            SH_L,
            (SH_L + EL_L) / 2.0 + v(0.4, 0.0, 0.5),
            EL_L,
            (EL_L + WR_L) / 2.0 + v(0.5, 0.0, -0.4),
            WR_L,
        ],
        &[1.3, 1.4, 1.2, 1.1, 1.05, 0.95],
        &[0.8, 0.8, 0.7, 0.65, 0.62, 0.55],
        4,
        -2.0,
        rng,
        0.07,
    );
    f.add(Ellipsoid(WR_L + v(0.0, -0.4, 0.1), v(1.35, 1.2, 1.15), M3::ID), 0.3);
    for (_, V3([a, b, ll])) in
        [v(-1.0, 0.65, 5.2), v(-0.35, 1.1, 5.4), v(0.42, 1.05, 4.9), v(0.95, 0.35, 4.0), v(-0.75, -0.8, 4.2)]
            .into_iter()
            .enumerate()
    {
        let o = v(a, -0.55, b).unit();
        let pp = curl(WR_L + v(a * 0.6, -0.5, b * 0.5), o, v(-0.1 * a, -1.0, -0.65 * b), ll, 0.62, 12);
        f.add(limb(&pp, &[0.68, 0.58, cfg.pick(0.48, 0.55), cfg.pick(0.33, 0.53)], 3), 0.12);
        if !cfg.fdm {
            for j in [3, 6] {
                thorn(cfg, f, pp[j], v(a, 0.5, b), 0.62, 0.28);
            }
        }
    }
}

/// Broad, notched explorer's sword, point up.
fn sword(cfg: &Cfg, f: &mut Field, g: V3, d: V3) {
    let s = d.cross(v(0.35, -1.0, 0.1)).unit();
    let n = d.cross(s);
    let (b, e) = (g + d * 1.9, g + d * 11.4);
    f.add(limb(&[g - d * 2.2, b], &vec![cfg.pick(0.5, 0.6); 2], 2), 0.0);
    f.add(Sphere(g - d * 2.6, 0.85), 0.1);
    f.add(FlatCone::new(b, e - d * 1.7, 0.92, 0.82, cfg.pick(0.72, 1.15), s).rounded(0.18), 0.04);
    f.add(FlatCone::new(e - d * 1.9, e, 0.8, 0.22, cfg.pick(0.7, 1.1), s).rounded(0.18), 0.04);
    f.add(limb(&[b, e - d * 1.6], &[cfg.pick(0.44, 0.64), cfg.pick(0.42, 0.6)], 2), 0.08); // ridge of the blade
    f.add(
        limb(
            &[b - s * 2.0 + d * 0.5, b - s * 0.9, b + s * 0.9, b + s * 2.0 + d * 0.5],
            &[cfg.pick(0.5, 0.62), cfg.pick(0.42, 0.6), cfg.pick(0.42, 0.6), cfg.pick(0.5, 0.62)],
            4,
        ),
        0.08,
    );
    for [t, q] in [[4.6, 1.0], [6.9, -1.0], [8.1, 1.0]] {
        let c = b + d * t + s * q * 1.02;
        f.sub(Cone(c - n * 1.0, c + n * 1.0, 0.24, 0.24), 0.05);
    }
}

fn foliage(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let big = cfg.pick(1.0, 1.15);
    let ss = Cubic::along(&[CH.p(v(0.0, 1.0, -4.2)), CH.p(v(0.0, 0.9, 0.0)), CH.p(v(0.0, 0.6, 3.2)), CH.p(v(0.0, -0.2, 5.0))]);
    let mut jobs = Vec::new();
    // mantle down the back, laid like tiles from the bottom row up
    for (i, V3([t, n, half])) in
        [v(0.1, 5.0, 62.0), v(0.32, 6.0, 80.0), v(0.54, 7.0, 95.0), v(0.74, 7.0, 100.0), v(0.95, 6.0, 85.0)]
            .into_iter()
            .enumerate()
    {
        for j in 0..n as usize {
            let a = 90.0 + half * (2.0 * (j as f64 + 0.5 * (i % 2) as f64 * 0.5) / (n - 1.0) - 1.0) + rng.uniform(-5.0, 5.0);
            let w = a.to_radians();
            let u = CH.r * v(w.cos(), w.sin(), 0.22);
            jobs.push((ss.at(t), u, v(0.0, 0.0, -1.0) + u * 0.32 + v(w.cos() * 0.35, 0.0, 0.0), rng.uniform(2.9, 3.5) * big));
        }
    }
    // shoulder tufts
    for (s, sh) in [(-1.0, SH_R), (1.0, SH_L)] {
        for vv in [v(0.9, 0.2, 0.3), v(0.75, -0.8, 0.15), v(0.5, 0.9, 0.5), v(0.7, -0.2, 0.9), v(0.15, -0.7, 0.9)] {
            let u = v(s * vv[0], vv[1], vv[2]).unit();
            jobs.push((sh, u, v(s * 0.75, vv[1] * 0.5, -0.75) + u * 0.2, rng.uniform(2.6, 3.1) * big));
        }
    }
    for (c, u, d, ll) in jobs.iter().copied() {
        let Some(p) = f.surface_point(c, u, 6.0) else { continue };
        if ll > 0.0 && (p - c).len() > 5.4 {
            continue;
        }
        ivy(cfg, f, p - u * 0.12, d, u + v(0.0, 0.0, 0.5), ll, 0.25, 0.05);
    }
    // skirt
    for [a, ll] in
        [[-150.0_f64, 3.2_f64], [-105.0, 3.0], [-62.0, 2.7], [-15.0, 3.1], [35.0, 3.4], [78.0, 3.6], [118.0, 3.4], [165.0, 3.2]]
    {
        let w = a.to_radians();
        let u = v(w.cos(), w.sin(), 0.0);
        if let Some(p) = f.surface_point(PEL + v(0.0, 0.0, 0.9), u, 5.0) {
            ivy(cfg, f, p - u * 0.1, v(0.0, 0.0, -1.0) + u * 0.4, u + v(0.0, 0.0, 0.3), ll * big, 0.12, 0.05);
        }
    }
    // mane
    for [x, y, z, ll] in [
        [0.0, 0.2, 1.0, 3.0],
        [-0.7, 0.3, 0.8, 2.8],
        [0.7, 0.35, 0.8, 2.8],
        [0.0, 1.0, 0.45, 3.2],
        [-0.9, 0.9, 0.2, 2.9],
        [0.9, 0.9, 0.2, 2.9],
        [0.0, 1.0, -0.25, 3.0],
    ] {
        let u = HD.r * v(x, y, z).unit();
        let c = HD.p(v(0.0, 0.5, 0.3));
        if let Some(p) = f.surface_point(c, u, 5.0) {
            if (p - c).len() < 3.7 {
                // not on a horn
                ivy(
                    cfg,
                    f,
                    p - u * 0.15,
                    HD.r * v(x * 0.5, 1.0, 0.1 - 0.75 * y) + u * 0.12,
                    u + v(0.0, 0.0, 0.35),
                    ll * big,
                    0.22,
                    0.05,
                );
            }
        }
    }
    // single leaves along the arms and legs
    for (a, b, t, u, d) in [
        (SH_R, EL_R, 0.75, v(-0.7, 0.2, -0.7), v(-0.6, 0.6, -0.8)),
        (EL_R, WR_R, 0.35, v(-1.0, 0.4, 0.0), v(-0.8, 0.5, -0.5)),
        (EL_R, WR_R, 0.7, v(0.6, 0.8, 0.0), v(0.5, 0.9, -0.2)),
        (SH_L, EL_L, 0.7, v(0.8, 0.4, 0.5), v(0.8, 0.5, -0.3)),
        (EL_L, WR_L, 0.4, v(0.9, 0.0, 0.3), v(0.7, 0.2, -0.7)),
        (EL_L, WR_L, 0.75, v(0.0, 0.1, 1.0), v(-0.5, 0.7, 0.4)),
        (PEL + v(1.9, -0.6, 0.2), v(5.2, -3.4, 10.3), 0.6, v(-0.2, -0.6, 0.8), v(-0.3, -0.8, -0.7)),
        (v(5.2, -3.4, 10.3), v(4.3, -4.6, 5.3), 0.45, v(1.0, 0.2, 0.0), v(0.8, 0.3, -0.7)),
        (v(-4.3, 1.4, 6.2), v(-4.0, 4.8, 1.5), 0.4, v(-1.0, 0.0, 0.2), v(-0.7, -0.4, -0.7)),
    ] {
        let u = u.unit();
        if let Some(p) = f.surface_point(a + (b - a) * t, u, 3.0) {
            ivy(cfg, f, p - u * 0.15, d, u + v(0.0, 0.0, 0.4), 2.6 * big, 0.25, 0.05);
        }
    }
}

/// Fluted column drum, carved block, helmet.
fn ruin(cfg: &Cfg, f: &mut Field) {
    let (rr, h) = (2.55, 3.0);
    let nf = cfg.pick(14.0, 10.0);
    let drum = move |p: V3| {
        let q = DRUM.r.inv(p - DRUM.c);
        let (a, r) = (q[2].atan2(q[1]), (q[1].powi(2) + q[2].powi(2)).sqrt());
        let fl = 0.26 * ((0.5 * nf * a).sin().abs() + 0.02).sqrt();
        let edge = h + 0.28 * (3.0 * a + 1.0).sin() * (5.0 * a).sin();
        let g = smax(r - rr + 0.14 - fl, q[0].abs() - edge, 0.15);
        g.max(-(q[1].abs().max(q[2].abs()) - 0.6).max((h - 0.55) - q[0].abs())) * 0.8
        // dowel sockets
    };
    f.add(Func(drum, DRUM.c - V3::splat(4.4), DRUM.c + V3::splat(4.4)), 0.08);
    // carved block with a stepped fret, sunk at one corner
    let bb = Local { c: v(5.2, 7.2, 1.35), r: rot(7.0, -8.0, -32.0), s: 1.0 };
    f.add(bb.cuboid(v(0.0, 0.0, 0.0), v(2.9, 1.7, 1.9), 0.18, M3::ID), 0.08);
    let w = cfg.pick(0.2, 0.3);
    for sy in [1.0] {
        let y = 1.72 * sy;
        for x0 in [-1.35, 1.35] {
            let pp = vec![[-1.0, -0.9], [-1.0, 0.9], [0.85, 0.9], [0.85, -0.45], [-0.2, -0.45], [-0.2, 0.25]];
            for ([a, b], [c, d]) in pp.windows(2).map(|w| (w[0], w[1])) {
                f.sub(bb.cone(v(x0 + a, y, b), v(x0 + c, y, d), w, w), 0.04);
            }
        }
    }
    for x in [-1.4, 0.0, 1.4] {
        f.sub(bb.sphere(v(x, 0.0, 2.05), 0.45), 0.06);
    }
    f.sub(
        limb(
            &[v(-0.6, 2.0, 1.9), v(-0.2, 1.0, 2.0), v(0.5, 0.4, 1.95), v(0.7, -0.8, 1.95), v(1.4, -1.9, 1.9)]
                .into_iter()
                .map(|q| bb.p(q))
                .collect::<Vec<_>>(),
            &[0.22, 0.3, 0.2, 0.26, 0.2],
            3,
        ),
        0.04,
    );
    // helmet, on its side
    let hh = Local { c: v(-6.0, -6.6, 1.5), r: rot(-24.0, 26.0, -38.0), s: 1.0 };
    f.add(hh.ell(v(0.0, 0.0, 0.1), v(2.15, 2.4, 2.2), M3::ID), 0.1);
    f.add(Ring(hh.p(v(0.0, 0.0, -0.35)), (hh.r * v(0.0, 0.12, 1.0)).unit(), 2.3, cfg.pick(0.42, 0.56)), 0.08);
    f.sub(hh.ell(v(0.0, -2.1, -1.0), v(1.35, 1.5, 1.1), M3::ID), 0.12);
    f.add(
        limb(
            &[v(0.0, -2.3, 0.0), v(0.0, 0.0, 2.35), v(0.0, 2.35, 0.0)].into_iter().map(|q| hh.p(q)).collect::<Vec<_>>(),
            &vec![cfg.pick(0.42, 0.55); 3],
            8,
        ),
        0.1,
    );
    // nasal
    f.add(
        limb(
            &[v(0.0, -2.35, -0.2), v(0.0, -2.55, -1.5)].into_iter().map(|q| hh.p(q)).collect::<Vec<_>>(),
            &vec![cfg.pick(0.42, 0.55); 2],
            3,
        ),
        0.1,
    );
    for i in 0..8 {
        let w = 2.0 * PI * (i as f64 + 0.5) / 8.0;
        f.add(hh.sphere(v(2.68 * w.cos(), 2.68 * w.sin(), -0.35), 0.28), 0.04);
    }
}

/// Creepers over the ground, the stones and the helmet, with leaves of their own.
fn undergrowth(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let big = cfg.pick(1.0, 1.15);
    let runs: [&[[f64; 2]]; 5] = [
        &[[-3.4, -2.8], [-4.6, -4.6], [-6.0, -6.4], [-7.6, -7.6], [-9.6, -5.0], [-10.6, -1.8]],
        &[[-2.0, 6.0], [0.6, 7.4], [3.6, 7.0], [6.0, 6.4], [8.4, 5.0], [10.6, 2.4]],
        &[[-6.0, 6.6], [-8.4, 4.4], [-10.4, 2.6], [-10.9, 0.0]],
        &[[0.0, -2.0], [-0.8, -5.0], [0.2, -8.0], [-1.6, -10.8]],
        &[[-1.0, 8.4], [1.0, 10.6], [-3.2, 10.9], [-6.6, 9.0]],
    ];
    for pp in runs.iter().copied() {
        let ss = Cubic::along(&pp.iter().map(|&[x, y]| v(x, y, 0.0)).collect::<Vec<_>>());
        let qq = linspace(0.0, 1.0, 16).map(|t| lay(f, ss.at(t)[0], ss.at(t)[1], 0.1, 9.0)).collect::<Vec<_>>();
        f.add(limb(&qq, &[cfg.pick(0.52, 0.62), cfg.pick(0.5, 0.6), cfg.pick(0.36, 0.55)], 2), 0.12);
        for (i, t) in linspace(0.18, 0.95, 5).enumerate() {
            let (p, d) = (ss.at(t), ss.slope(t));
            let d = d.unit();
            let s = if i % 2 == 1 { 1.0 } else { -1.0 };
            let vv = v(-d[1] * s, d[0] * s, 0.0) + d * 0.4;
            let q = lay(f, p[0], p[1], 0.0, 9.0);
            let e = p + vv.unit() * 2.0;
            if e[0].hypot(e[1]) > 11.3 || q[2] > 7.0 {
                continue;
            }
            let z = lay(f, e[0], e[1], 0.0, 9.0);
            if (z[2] - q[2]).abs() > 1.6 {
                continue;
            }
            ivy(
                cfg,
                f,
                q + v(0.0, 0.0, 0.15),
                z + v(0.0, 0.0, 0.3) - q,
                v(0.0, 0.0, 1.0),
                rng.uniform(2.0, 2.5) * big,
                0.06,
                0.05,
            );
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1597;
    let diam = 25.0;
    let rr = base_dims(diam).0;
    let mut rng = Rng::new(seed);
    let mut f = yokai::new_field(cfg, diam, 40.0, cfg.pick(0.088, 0.095));
    f.add(yokai::ground(rr, Style::Flagstone, seed, 0.0, 1.0), 0.0);
    ruin(cfg, &mut f);
    undergrowth(cfg, &mut f, &mut rng);
    legs(cfg, &mut f, &mut rng);
    trunk(cfg, &mut f, &mut rng);
    arms(cfg, &mut f, &mut rng);
    head(cfg, &mut f);
    foliage(cfg, &mut f, &mut rng);
    bone_arm(cfg, &mut f);
    f.map(|_, d| d - cfg.pick(0.025, 0.05)); // a little thicker all over: leaf edges, thorns and the teeth of the skull
    if cfg.fdm {
        // soften ridges and rims that a 0.4 mm nozzle cannot follow
        f.map(|_, d| d.clamp(-2.0, 2.0));
        f.blur(0.9);
    }
    let head_top = HD.p(v(0.0, 0.4, 2.55))[2];
    figure(yokai::finish(cfg, &mut f, diam, cfg.vox(0.011))?, &[("head_top", head_top)])
}

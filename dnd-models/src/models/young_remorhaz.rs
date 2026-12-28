//! Young Remorhaz, Large, 50 mm base: it has come up through the ice of a frozen lake under a loaded sled.
use crate::bases::base_dims;
use crate::geom::{M3, V3, interp, linspace, rot, v};
use crate::kits::arthro::Station;
use crate::kits::arthro::Sweep;
use crate::kits::common::Sites;
use crate::kits::limbs::limb;
use crate::kits::monster::yokai;
use crate::kits::monster::yokai::{SKEW, axes, lay};
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::bounds;
use crate::sdf::{Cone, Ellipsoid, Field, Func, Local, Prim, Sphere, add, smax, smin, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::LazyLock;

const ICE: f64 = 1.7;
const WATER: f64 = 0.35;
static HD: LazyLock<Local> = LazyLock::new(|| Local { c: v(-1.6, -10.6, 28.6), r: rot(24.0, 5.0, -12.0), s: 1.0 });
const SPINE: [(V3, f64, V3); 17] = [
    (v(14.6, -13.4, 12.4), 0.8, v(0.6, -0.5, 0.6)),
    (v(17.4, -10.8, 9.2), 1.35, v(0.8, -0.5, 0.4)),
    (v(17.6, -6.4, 4.6), 1.9, v(0.8, -0.6, 0.2)),
    (v(16.8, -0.4, -2.0), 2.4, v(0.8, -0.4, 0.2)),
    (v(14.6, 8.0, -5.6), 2.9, v(0.6, 0.2, 1.0)),
    (v(10.4, 13.6, -1.0), 3.3, v(0.4, 0.5, 1.0)),
    (v(4.0, 16.4, 6.6), 3.6, v(0.0, 0.5, 1.0)),
    (v(-5.0, 16.0, 8.2), 3.8, v(-0.2, 0.5, 1.0)),
    (v(-12.0, 11.4, 1.6), 4.0, v(-0.6, 0.4, 0.8)),
    (v(-11.0, 4.0, -7.0), 4.2, v(-0.8, 0.4, 0.2)),
    (v(-3.0, 0.4, -9.0), 4.4, v(-0.3, 1.0, -0.3)),
    (v(2.6, 1.2, -2.0), 4.6, v(0.0, 1.0, 0.0)),
    (v(4.0, 3.6, 7.0), 4.7, v(0.05, 1.0, 0.1)),
    (v(3.4, 5.0, 15.6), 4.7, v(0.0, 1.0, 0.2)),
    (v(1.6, 3.2, 23.4), 4.4, v(0.0, 0.9, 0.6)),
    (v(0.0, -2.0, 28.6), 4.0, v(0.0, 0.4, 1.0)),
    (v(-1.0, -7.4, 29.4), 3.6, v(0.0, 0.0, 1.0)),
];

fn spine() -> Sweep {
    Sweep::with_steps(&SPINE.map(|q| q.0), &SPINE.map(|q| q.1), &SPINE.map(|q| q.2), 14)
}

/// Lengths along the spine at which the plates meet.
fn joints(sw: &Sweep) -> Vec<f64> {
    let (mut out, mut s) = (vec![0.0], 0.0);
    while s < sw.length() {
        s += (0.86 * interp(s, &sw.len, &sw.r)).max(2.15);
        out.push(s);
    }
    out
}

/// The armored skin, evaluated in body coordinates: s along the spine, a round it (0 = back, pi = belly).
fn body(cfg: &Cfg, f: &mut Field, sw: &Sweep, jt: &[f64], seed: u64) {
    let fdm = cfg.fdm;
    let long = sw.length();
    let fine = linspace(0.0, long, (long / 0.08) as usize).collect::<Vec<_>>();
    let at = |mm: &[V3]| {
        let col = [0, 1, 2].map(|k| mm.iter().map(|q| q[k]).collect::<Vec<_>>());
        fine.iter().map(|&s| V3([0, 1, 2].map(|k| interp(s, &sw.len, &col[k])))).collect::<Vec<_>>()
    };
    let (cc, tt, dd, ss) = (at(&sw.p), at(&sw.t), at(&sw.d), at(&sw.s));
    let rad = fine.iter().map(|&s| interp(s, &sw.len, &sw.r)).collect::<Vec<_>>();
    let tree = Sites::new(cc.clone(), 1.0);
    let (n1, n2) = (Noise3::new(2.2, seed), Noise3::new(0.6, seed + 1));
    let bump = |x: f64, w: f64| (-(x / w).powi(2)).exp();
    let step = |x: f64| 1.0 / (1.0 + (-x.clamp(-40.0, 40.0)).exp());
    let part = |s: f64| (jt.partition_point(|&q| q <= s).max(1) - 1).min(jt.len() - 2);
    let skin = |p: V3| {
        let [(i, dist)] = tree.nearest::<1>(p, 8.0);
        if dist >= 8.0 {
            return 9.0;
        }
        let vv = p - cc[i];
        let r = rad[i];
        let along = vv.dot(tt[i]);
        let s = (fine[i] + along).clamp(0.0, long - 0.001);
        let a = vv.dot(ss[i]).atan2(vv.dot(dd[i]));
        let b = a.abs();
        let amp = (r / 4.2).clamp(0.42, 1.0);
        let base = r / ((a.cos() / 0.86).powi(2) + (a.sin() / 1.06).powi(2)).sqrt();
        // back plates: the rear edge (u = 0) is the high one and bows toward the tail over the spine
        let sb = (s + 0.5 * amp * b.min(1.6).cos() - 0.2).clamp(0.0, long - 0.001);
        let j = part(sb);
        let ln = jt[j + 1] - jt[j];
        let u = (sb - jt[j]) / ln;
        let lat = b * r;
        let mut plate = 0.95 * (1.0 - u).powf(0.8) * (u * ln / 0.22).clamp(0.0, 1.0).sqrt() + 0.1;
        plate += 0.2 * bump(u * ln - 0.42, 0.24); // rolled rim
        plate += 0.26 * bump(lat, 0.45) * ((1.0 - u) * 3.0).clamp(0.0, 1.0); // keel
        plate += 0.32 * bump(b - 1.42, 0.12); // side margin
        plate -= (if fdm { 0.0 } else { 0.2 }) * bump((lat - 0.62 * r).abs(), 0.17) * (u * ln / 0.7 - 0.6).clamp(0.0, 1.0); // sutures
        // belly plates and flanks
        let jb = part(s);
        let lb = jt[jb + 1] - jt[jb];
        let ub = (s - jt[jb]) / lb;
        let mut belly = 0.42 * (ub.min(1.0 - ub) * lb / 0.45).clamp(0.0, 1.0).sqrt() - 0.35 * bump(b - 2.45, 0.09) - 0.12;
        belly -= 0.18 * bump((PI - b) * r, 0.2);
        let n = n1.at(p);
        let mut flank = -0.34 + (if fdm { 0.08 } else { 0.15 }) * (s * 2.0 * PI / 0.85 + 1.6 * n).sin();
        let pr = (r * (b - 1.68)).hypot((ub - 0.5) * lb);
        flank += if r > 2.6 { 0.35 * bump(pr - 0.62, 0.2) - 0.3 * bump(pr, 0.36) } else { 0.0 };
        let (w1, w2) = (step((1.55 - b) / 0.022), step((b - 2.35) / 0.06));
        let mut disp = w1 * plate + (1.0 - w1) * (w2 * belly + (1.0 - w2) * flank);
        disp += 0.07 * n + (if fdm { 0.02 } else { 0.05 }) * n2.at(p);
        if !fdm {
            // heat cracks at the front of the plates
            disp -= 0.13 * w1 * bump((4.2 * a + 2.4 * n + 1.7 * j as f64).sin(), 0.13) * ((u - 0.3) * 4.0).clamp(0.0, 1.0);
        }
        let end = if i == 0 { (-along - 0.3 * r).max(0.0) } else { 0.0 };
        (dist + end - base - amp * disp) * 0.72
    };
    let n = (long / 5.0) as usize + 1;
    for k in 0..n {
        // in windows along the spine
        let span = (long * k as f64 / n as f64 - 0.5)..=(long * (k as f64 + 1.0) / n as f64 + 0.5);
        let (lo, hi) = bounds(sw.p.iter().zip(&sw.len).filter(|(_, s)| span.contains(s)).map(|(p, _)| (*p, *p)));
        let (lo, hi) = (lo - V3::splat(6.4), hi + V3::splat(6.4));
        if hi[2] > -0.6 {
            f.map_box(lo, hi, |p, d| d.min(skin(p)));
        }
    }
}

/// Heat plate: a leaf-shaped blade from p along e, leaning toward `back`, `ll` long and w wide, with a midrib and veins.
fn leaf(cfg: &Cfg, p: V3, e: V3, back: V3, ll: f64, w: f64) -> impl Prim + 'static {
    let e = e.unit();
    let back = (back - e * back.dot(e)).unit();
    let axes = M3([e.cross(back), back, e]);
    let (th, least, veins) = (cfg.pick(0.34, 0.56), cfg.pick(0.3, 0.5), cfg.pick(0.1, 0.0));
    let blade = move |q: V3| {
        let V3([x, y, z]) = axes.inv(q - p);
        let t = (z / ll).clamp(0.0, 1.0);
        let y = y - 0.55 * ll * t.powf(1.6);
        let half = (0.5 * w * (0.72 + 1.1 * t - 1.75 * t.powf(2.4)) + 0.05).max(least);
        let k = y.abs() / half;
        let rib =
            0.2 * (-(y / 0.26).powi(2)).exp() + veins * (2.0 * PI * (z - 0.8 * y.abs()) / 0.85).cos() * (k * 3.0).clamp(0.0, 1.0);
        let thick = th * (1.25 - 0.4 * t) + rib * (1.3 - k).clamp(0.0, 1.0);
        smax(smax(x.abs() - thick, (y.abs() - half) * 0.7, 0.22), (z - ll).max(-1.2 - z), 0.25) * 0.85
    };
    Func(blade, p - V3::splat(ll + w), p + V3::splat(ll + w))
}

fn plates(cfg: &Cfg, f: &mut Field, sw: &Sweep, jt: &[f64]) {
    for j in 2..jt.len() - 2 {
        let s = jt[j] + 0.32 * (jt[j + 1] - jt[j]);
        let Station { p, t, d, s: sd, r } = sw.at(s);
        if p[2] < 0.5 || s > sw.length() - 5.5 || (cfg.fdm && r < 1.7) {
            continue;
        }
        let k = (r / 4.6).powf(0.8);
        let up = (-((p[2] - 17.0) / 13.0).powi(2)).exp();
        for sg in [-1.0, 1.0] {
            let e = (d * 0.5_f64.cos() + sd * (sg * 0.5_f64).sin()).unit();
            let q = f.surface_point(p, e, r + 1.8).unwrap_or(p + e * r);
            f.add(leaf(cfg, q - e * 0.35, e + sd * sg * 0.15, -t, (2.7 + 2.0 * up) * k + 0.4, (2.5 + 0.7 * up) * k + 0.3), 0.22);
        }
    }
}

/// Jointed leg through P: each piece widens to a collared joint with a spur; the last is a curved dagger.
fn leg(cfg: &Cfg, f: &mut Field, pp: &[V3], r0: f64, k: f64) {
    let lo = cfg.pick(0.36, 0.58);
    let rr = vec![r0, r0 * 0.78, r0 * 0.6];
    for i in 0..3 {
        let (a, b) = (pp[i], pp[i + 1]);
        let d = (b - a).unit();
        let ra = (rr[i] * 0.78).max(lo);
        if i < 2 {
            let spur = k > 0.75;
            f.add(
                limb(&[a, a * 0.55 + b * 0.45, b - d * 0.2], &[ra, ra * 1.06, (rr[i] * 1.05).max(lo)], 4),
                if i == 0 { 0.25 } else { 0.07 },
            );
            f.add(Sphere(b, (rr[i] * 0.88).max(lo)), 0.05);
            let o = ((b - a).unit() - (pp[i + 2] - b).unit()).unit(); // spur on the outside of the bend
            if spur {
                f.add(
                    Cone(
                        b - d * 0.35 + o * rr[i] * 0.5,
                        b + d * 0.35 * k + o * (rr[i] + 0.55 * k),
                        cfg.pick(0.44, 0.58),
                        cfg.pick(0.24, 0.52),
                    ),
                    0.12,
                );
            }
        } else {
            f.add(
                limb(
                    &[a, a * 0.5 + b * 0.5 + (a - pp[1]).unit() * 0.35 * k, b],
                    &[rr[i].max(lo), (rr[i] * 0.8).max(lo), cfg.pick(0.25, 0.53)],
                    6,
                ),
                0.06,
            );
        }
    }
}

fn legs(cfg: &Cfg, f: &mut Field, sw: &Sweep, jt: &[f64]) {
    for j in 1..jt.len() - 1 {
        let s = 0.5 * (jt[j] + jt[j + 1]);
        let Station { p, t, d, s: sd, r } = sw.at(s);
        if s > sw.length() - 7.0 || s < 2.5 || p[2] < ICE + 0.6 {
            continue;
        }
        let mut k = (r / 4.3).min(1.0).powf(0.8);
        if r < 2.6 {
            // short legs on every other segment of the tail
            k *= 0.9;
            if j % 2 == 1 {
                continue;
            }
        }
        for sg in [-1.0, 1.0] {
            let e = sd * sg;
            let root = p + (e - d * 0.32).unit() * r * 0.86;
            let w = (j as f64 * 1.15 + 0.7 * sg).sin();
            // hump: planted on the ice, or groping for it
            let mut pp;
            if r > 3.0 && p[1] > 8.0 {
                let out = v(e[0], e[1], 0.0).unit();
                let fw = v(t[0], t[1], 0.0);
                let mut foot = root.zip(v(1.0, 1.0, 0.0), |a, b| a * b) + out * 3.4 + fw * 1.5 * w;
                let q = foot[0].hypot(foot[1]);
                foot = foot * (21.4_f64 / q).min(1.0);
                let hang = root[2] - ICE > 7.0;
                foot[2] = if hang { root[2] - 7.2 } else { (ICE - 0.2).max(root[2] - 7.4) };
                let knee = root + out * 2.6 + v(0.0, 0.0, 1.0) + fw * 0.5 * w;
                let q = knee[0].hypot(knee[1]);
                let knee = knee.zip(v(1.0, 1.0, 0.0) * (22.2_f64 / q).min(1.0) + v(0.0, 0.0, 1.0), |a, b| a * b);
                let mid = knee * 0.45 + foot * 0.55 + out * 0.9;
                let q = mid[0].hypot(mid[1]);
                let mid = mid.zip(v(1.0, 1.0, 0.0) * (22.4_f64 / q).min(1.0) + v(0.0, 0.0, 1.0), |a, b| a * b);
                pp = vec![root, knee, mid, foot];
            } else {
                pp = vec![root];
                for (vv, ll) in [
                    (e * 1.0 + d * 0.25 + t * 0.45 * w, 4.5),
                    (e * 0.55 - d * 0.75 + t * (0.25 + 0.5 * w), 4.2),
                    (-d * 0.95 - e * 0.32 + t * (0.35 + 0.4 * w), 5.0),
                ] {
                    pp.push(pp[pp.len() - 1] + vv.unit() * ll * k);
                }
            }
            leg(cfg, f, &pp, 1.12 * k, k);
        }
    }
}

/// Last pair of legs, long and trailing, as on a centipede.
fn tail(cfg: &Cfg, f: &mut Field, sw: &Sweep) {
    let Station { p, t, d, s: sd, .. } = sw.at(0.3);
    for sg in [-1.0, 1.0] {
        let q = vec![
            p + sd * sg * 0.4,
            p - t * 2.4 + sd * sg * 1.7 + d * 0.3,
            p - t * 4.4 + sd * sg * 2.6 + d * 1.2,
            p - t * 6.0 + sd * sg * 2.3 + d * 2.6,
        ];
        f.add(limb(&q, &[0.75, 0.62, 0.5, cfg.pick(0.24, 0.5)], 7), 0.15);
        for i in [1, 2] {
            f.add(Sphere(q[i], cfg.pick(0.68, 0.75)), 0.12);
        }
    }
}

fn head(cfg: &Cfg, f: &mut Field) {
    let ll = &HD;
    let lb = |pp: &[V3], q: &[f64], n: usize| limb(&pp.iter().copied().map(|vv| ll.p(vv)).collect::<Vec<_>>(), &q, n);
    let jaw = rot(30.0, 0.0, 0.0);
    let kk = |x: f64, y: f64, z: f64| v(0.0, -0.4, -2.2) + jaw * v(x, y, z);
    // upper jaw dropped lower jaw head shield
    let mut ops = vec![
        add(ll.ell(v(0.0, 1.6, -0.4), v(4.3, 4.8, 3.5), M3::ID), 0.5),
        add(ll.ell(v(0.0, -3.4, 0.7), v(3.7, 4.2, 1.9), rot(6.0, 0.0, 0.0)), 0.6),
        add(ll.ell(kk(0.0, -3.2, -0.7), v(3.1, 4.6, 1.35), jaw), 0.6),
        sub(ll.ell(v(0.0, -5.0, -2.5), v(2.75, 5.2, 2.2), rot(16.0, 0.0, 0.0)), 0.35),
        sub(ll.ell(v(0.0, -0.9, -1.7), v(1.8, 2.8, 1.5), M3::ID), 0.4),
        add(ll.ell(v(0.0, 0.9, 1.5), v(5.7, 5.0, 2.0), rot(4.0, 0.0, 0.0)), 0.15),
    ];
    for s in [-1.0, 1.0] {
        // cheek, root of the mandible grooves of the shield hooded brow
        ops.push(add(ll.ell(v(s * 3.9, -0.2, -1.9), v(1.8, 2.7, 1.9), M3::ID), 0.5));
        ops.push(sub(ll.ell(v(s * 1.7, -0.9, 3.75), v(0.42, 3.8, 0.5), rot(9.0, 0.0, s * 14.0)), 0.3));
        ops.push(add(
            lb(
                &[v(s * 0.9, -6.3, 2.0), v(s * 2.6, -4.3, 2.9), v(s * 4.7, -1.6, 2.9), v(s * 5.6, 1.6, 2.2)],
                &[0.5, 0.8, 0.95, 0.6],
                6,
            ),
            0.25,
        ));
    }
    ops.push(add(
        lb(&[v(0.0, -6.6, 2.0), v(0.0, -3.0, 3.1), v(0.0, 1.0, 3.9), v(0.0, 5.2, 3.0)], &[0.4, 0.55, 0.75, 0.5], 6),
        0.35,
    ));
    f.apply_ops(&ops);
    for s in [-1.0, 1.0] {
        for i in 0..8 {
            // knobs along the back rim of the shield, and a scatter over its lobes
            let w = (12.0 + 13.0 * i as f64).to_radians();
            if let Some(c) = f.surface_point(ll.p(v(s * 5.1 * w.sin(), 0.9 + 4.4 * w.cos(), 1.5)), ll.r.0[2], 4.0) {
                f.add(Sphere(c - ll.r.0[2] * 0.12, 0.5 + 0.08 * (i % 2) as f64), 0.12);
            }
        }
        for (x, y, q) in [
            (1.0, 2.6, 0.42),
            (2.9, 1.9, 0.5),
            (3.5, 0.2, 0.42),
            (2.7, -0.6, 0.36),
            (1.0, 0.4, 0.36),
            (3.0, 3.4, 0.4),
            (4.4, 1.3, 0.38),
        ] {
            if let Some(c) = f.surface_point(ll.p(v(s * x, y, 1.5)), ll.r.0[2], 4.0) {
                f.add(Sphere(c - ll.r.0[2] * 0.1, q), 0.12);
            }
        }
        for (V3([x, y, z]), r) in [(v(4.35, -2.6, 1.55), 1.5), (v(2.75, -5.3, 1.75), 0.95)] {
            // faceted eyes
            let (c, w) = (ll.p(v(s * x, y, z)), 0.5);
            f.sub(Sphere(c + ll.r * v(s * 0.25, -0.2, -0.05), r * 1.1), 0.15);
            let eye = move |p: V3| {
                let q = (0..3)
                    .map(|i| ll.r.0[i][0] * (p[0] - c[0]) + ll.r.0[i][1] * (p[1] - c[1]) + ll.r.0[i][2] * (p[2] - c[2]))
                    .collect::<Vec<_>>();
                let g =
                    (2.0 * PI * q[1] / w).cos() + (PI * (q[1] + 1.732 * q[2]) / w).cos() + (PI * (q[1] - 1.732 * q[2]) / w).cos();
                (q[0].powi(2) + q[1].powi(2) + q[2].powi(2)).sqrt() - r - cfg.choose(0.035, 0.0) * g
            };
            f.add(Func(eye, c - V3::splat(r) - V3::splat(0.2), c + V3::splat(r) + V3::splat(0.2)), 0.03);
        }
        // budding frill: a fan of short spines behind the shield
        for (V3([x, y, z]), V3([dx, dy, dz]), n, r) in [
            (v(4.9, 1.8, 0.4), v(1.0, 0.45, -0.25), 3.6, 0.8),
            (v(5.0, 3.0, 1.4), v(0.9, 0.75, 0.15), 4.8, 0.95),
            (v(4.0, 4.4, 2.3), v(0.7, 0.95, 0.5), 5.4, 1.0),
            (v(2.2, 5.1, 3.0), v(0.32, 1.0, 0.75), 4.8, 0.9),
        ] {
            let (a, d) = (v(s * x, y, z), v(s * dx, dy, dz).unit());
            f.add(lb(&[a - d * 0.8, a + d * n * 0.5, a + d * n + v(0.0, 0.0, 0.5)], &[r, r * 0.68, cfg.pick(0.2, 0.5)], 6), 0.35);
        }
        // mandible: ringed root, sickle blade, saw teeth inside
        let mm = vec![
            v(s * 4.4, -1.6, -2.1),
            v(s * 7.5, -4.4, -2.5),
            v(s * 8.3, -8.6, -3.0),
            v(s * 6.2, -12.2, -3.4),
            v(s * 2.7, -14.0, -3.5),
        ];
        f.add(lb(&mm, &[1.75, 1.6, 1.3, 0.95, cfg.pick(0.28, 0.5)], 9), 0.3);
        // upper ridge
        f.add(lb(&mm[1..4].iter().copied().map(|q| q + v(s * 0.35, 0.0, 0.55)).collect::<Vec<_>>(), &[0.75, 0.8, 0.45], 8), 0.3);
        for t in [0.35, 0.62, 0.89] {
            let c = mm[0] * (1.0 - t) + mm[1] * t;
            let n = (mm[1] - mm[0]).unit();
            f.sub(
                limb(
                    &linspace(0.0, 2.0 * PI, 13)
                        .map(|w| ll.p(c + axes(n, SKEW) * v(1.95 * w.cos(), 1.95 * w.sin(), 0.0)))
                        .collect::<Vec<_>>(),
                    &vec![0.3; 2],
                    2,
                ),
                0.12,
            );
        }
        let qq = mm.iter().copied().map(|q| q).collect::<Vec<_>>();
        for (i, t) in linspace(1.45, 3.45, cfg.choose(7, 5)).enumerate() {
            let j = t as usize;
            let c = qq[j] * (1.0 - t + j as f64) + qq[j + 1] * (t - j as f64);
            let d = (qq[j + 1] - qq[j]).unit();
            let inn = v(0.0, -7.5, -3.0) - c;
            let inn = (inn - d * inn.dot(d)).unit();
            let w = interp(t, &[0.0, 1.0, 2.0, 3.0, 4.0], &[1.75, 1.6, 1.3, 0.95, 0.4]);
            f.add(
                ll.cone(
                    c + inn * w * 0.6,
                    c + inn * (w + 1.15 - 0.07 * i as f64) + d * 0.4,
                    cfg.pick(0.62, 0.7),
                    cfg.pick(0.22, 0.5),
                ),
                0.12,
            );
        }
        // feelers under the jaw
        f.add(
            lb(
                &[kk(s * 2.4, -1.6, -1.2), kk(s * 3.6, -3.6, -2.6), kk(s * 3.0, -6.6, -2.4), kk(s * 1.7, -8.0, -0.8)],
                &[0.75, 0.6, 0.5, cfg.pick(0.32, 0.5)],
                7,
            ),
            0.2,
        );
        for q in [v(3.6, -3.6, -2.6), v(3.0, -6.6, -2.4)] {
            f.add(ll.sphere(kk(s * q[0], q[1], q[2]), 0.72), 0.12);
        }
        // antennae, beaded
        let ww = vec![
            v(s * 1.7, -5.2, 2.6),
            v(s * 3.2, -7.2, 6.2),
            v(s * 6.6, -4.6, 10.4),
            v(s * 10.2, 1.8, 11.4),
            v(s * 11.8, 8.2, 8.6),
            v(s * 11.0, 11.6, 5.6),
        ];
        f.add(ll.sphere(ww[0], 1.0), 0.25);
        let ant = limb(
            &ww.iter().copied().map(|q| ll.p(q)).collect::<Vec<_>>(),
            &if !cfg.fdm { vec![0.62, 0.56, 0.5, 0.44, 0.38, 0.32] } else { vec![0.68, 0.62, 0.6, 0.58, 0.55, 0.52] },
            12,
        );
        let beads = ant.segs[3..].iter().step_by(2).map(|c| c.bbox()).map(|(lo, hi)| (lo + hi) * 0.5).collect::<Vec<_>>();
        f.add(ant, 0.12);
        for (i, c) in beads.into_iter().enumerate() {
            f.add(Sphere(c, cfg.choose(0.7 - 0.009 * i as f64, 0.72)), 0.08);
        }
    }
    // teeth: outer rows of both jaws, a shorter row inside
    let r = cfg.pick(0.36, 0.52);
    for t in cfg
        .choose(&[-84.0, -63.0, -44.0, -26.0, -9.0, 9.0, 26.0, 44.0, 63.0, 84.0][..], &[-80.0, -48.0, -17.0, 17.0, 48.0, 80.0])
        .iter()
        .copied()
        .map(f64::to_radians)
        .collect::<Vec<_>>()
    {
        let n = 2.3 * (0.6 + 0.4 * t.cos()) * (if 0.2 < t.abs() && t.abs() < 0.6 { 1.25 } else { 1.0 });
        let b = v(2.85 * t.sin(), -3.7 - 3.5 * t.cos(), -0.35);
        f.add(lb(&[b, b + v(0.0, 0.1, -0.6 * n), b + v(-0.1 * t.sin(), 0.6, -n)], &[r * 1.25, r, cfg.pick(0.15, 0.45)], 4), 0.1);
        let b = kk(2.55 * (t * 0.95).sin(), -3.3 - 4.1 * (t * 0.95).cos(), 0.0);
        let u = jaw * v(0.0, 0.12, 1.0);
        f.add(lb(&[b, b + u * 0.6 * n, b + u * n + v(0.0, 0.4, 0.0)], &[r * 1.25, r, cfg.pick(0.15, 0.45)], 4), 0.1);
    }
    if !cfg.fdm {
        for t in [-60.0_f64, -30.0, 0.0, 30.0, 60.0].into_iter().map(f64::to_radians).collect::<Vec<_>>() {
            let b = v(1.9 * t.sin(), -2.4 - 2.3 * t.cos(), -0.35);
            f.add(ll.cone(b, b + v(0.0, 0.4, -1.3), 0.36, 0.16), 0.08);
        }
    }
    // tongue
    f.add(
        lb(
            &[kk(0.0, -0.4, 0.2), kk(0.0, -3.0, 0.75), kk(0.2, -5.6, 0.9), kk(0.6, -7.4, 2.2)],
            &[1.1, 1.0, 0.75, cfg.pick(0.34, 0.52)],
            6,
        ),
        0.25,
    );
}

/// Broken plate of ice: an irregular polygon with layered edges.
fn slab(cfg: &Cfg, c: V3, rr: M3, rx: f64, ry: f64, t: f64, seed: u64) -> impl Prim + 'static {
    let cfg = *cfg;
    let mut rng = Rng::new(seed);
    let n = 6;
    let turn = rng.uniforms(-0.3, 0.3, n);
    let sides = turn.iter().enumerate().map(|(i, u)| (2.0 * PI * i as f64 / n as f64 + u).sin_cos()).collect::<Vec<_>>();
    let share = rng.uniforms(0.78, 1.0, n);
    let tilt = rng.uniforms(-0.25, 0.25, n);
    let sides = (0..n)
        .map(|i| (v(sides[i].1, sides[i].0, tilt[i]), (rx * sides[i].1).hypot(ry * sides[i].0) * share[i]))
        .collect::<Vec<_>>();
    let nz = Noise2::new(1.5, seed);
    let fn_ = move |p: V3| {
        let q = rr.inv(p - c);
        let V3([x, y, z]) = q;
        let e = sides.iter().map(|(n, h)| q.dot(*n) - h).fold(f64::MIN, f64::max);
        let layer = cfg.pick(0.06, 0.03) * (2.0 * PI * z / 0.62).cos();
        smax(z.abs() - t + 0.08 * nz.at(x, y), e + layer, 0.1) * 0.85
    };
    let b = rx.max(ry) + t;
    Func(fn_, c - V3::splat(b), c + V3::splat(b))
}

/// Ice sheet with holes where the body passes through, water, cracks, snow. Returns the holes [(x, y, r)].
fn ice(cfg: &Cfg, f: &mut Field, sw: &Sweep, rr: f64, seed: u64) -> Vec<V3> {
    let mut rng = Rng::new(seed);
    let mut holes = Vec::new();
    for i in 0..sw.p.len() - 1 {
        if (sw.p[i][2] - 1.0) * (sw.p[i + 1][2] - 1.0) < 0.0 {
            let slope = sw.t[i][2].abs();
            holes.push(v(sw.p[i][0], sw.p[i][1], sw.r[i] * (1.0 + 0.35 * (1.0 - slope)) + 1.5));
        }
    }
    let last = holes.len() - 1;
    holes[last] = v(holes[last][0], holes[last][1] - 0.6, 7.7);
    let (n1, n2, n3) = (Noise2::new(2.6, seed), Noise2::new(0.8, seed + 1), Noise2::new(6.0, seed + 2));
    let sides = holes
        .iter()
        .copied()
        .map(|_| {
            let mut u = rng.uniforms(0.0, 2.0 * PI, 9);
            u.sort_by(f64::total_cmp);
            u
        })
        .collect::<Vec<_>>();
    let (layer, around) = (cfg.pick(0.06, 0.03), holes.clone());
    let sheet = move |p: V3| {
        let (x, y) = (p[0], p[1]);
        let (mut hole, mut rip) = (99.0_f64, 0.0);
        for (&V3([hx, hy, r]), w) in around.iter().zip(&sides) {
            let q = (x - hx).hypot(y - hy);
            let side = |a: &f64| (x - hx) * a.cos() + (y - hy) * a.sin() - r * (0.9 + 0.1 * (5.0 * a).sin());
            hole = hole.min(w.iter().map(side).fold(q - r * 1.25, f64::max));
            rip += 0.14 * (2.0 * PI * q / 1.35).cos() * (-((q - r * 0.8) / 2.6).powi(2)).exp();
        }
        let hole = hole + 0.45 * n1.at(x, y) + 0.1 * n2.at(x, y);
        let snow = ((n3.at(x, y) - 0.1) * 2.2).clamp(0.0, 1.0) * ((hole - 1.2) / 2.0).clamp(0.0, 1.0);
        let top = ICE + 0.05 * n1.at(x, y) + snow * (0.42 + 0.1 * n1.at(1.4 * x, 1.4 * y));
        let edge = x.hypot(y) - (rr - 1.5) + 0.35 * n1.at(x + 9.0, y) + 0.1 * n2.at(x, y);
        let lay = layer * (2.0 * PI * p[2] / 0.6).cos();
        let ice = smax(smax((p[2] - top) * 0.9, (-hole + lay) * 0.8, 0.12), (edge + lay) * 0.8, 0.12);
        smin(ice, p[2] - WATER - rip, 0.1)
    };
    f.add(Func(sheet, v(-rr, -rr, -0.7), v(rr, rr, ICE + 1.4)), 0.0);
    // cracks running out from the holes
    for (&V3([hx, hy, r]), n) in holes.iter().zip([4, 4, 5, 9]) {
        for i in 0..n {
            let mut a = 2.0 * PI * (f64::from(i) + rng.uniform(-0.25, 0.25)) / f64::from(n);
            let (mut p, mut pp, wd) = (v(hx + r * 0.8 * a.cos(), hy + r * 0.8 * a.sin(), ICE + 0.12), Vec::new(), 0.42);
            for _ in 0..rng.integers(5, 9) as usize {
                pp.push(p);
                a += rng.uniform(-0.55, 0.55);
                p = p + v(a.cos(), a.sin(), 0.0) * rng.uniform(1.4, 2.4);
            }
            f.sub(limb(&pp, &linspace(wd, 0.16, pp.len()).collect::<Vec<_>>(), 1), 0.05);
            let q = pp[pp.len() / 2];
            f.sub(limb(&[q, q + v((a + 0.9).cos(), (a + 0.9).sin(), 0.0) * 2.4], &[0.28, 0.12], 1), 0.05);
        }
    }
    holes
}

/// Plates heaved up round the holes, leaning outward, and lumps thrown clear.
fn slabs(cfg: &Cfg, f: &mut Field, holes: &[V3], sw: &Sweep, seed: u64) {
    let mut rng = Rng::new(seed + 5);
    let low = sw.p.iter().filter(|p| p[2] > -3.0 && p[2] < 9.0).copied().collect::<Vec<_>>();
    let mut done: Vec<V3> = Vec::new();
    for (&V3([hx, hy, r]), n) in holes.iter().zip([4, 5, 6, 9]) {
        let big = r > 7.0;
        for i in 0..n {
            let a = 2.0 * PI * (f64::from(i) + rng.uniform(-0.2, 0.2)) / f64::from(n) + (if big { 0.2 } else { 0.9 });
            let o = v(a.cos(), a.sin(), 0.0);
            let [rx, ry] =
                if big { [rng.uniform(2.6, 3.9), rng.uniform(2.3, 3.4)] } else { [rng.uniform(1.6, 2.3), rng.uniform(1.4, 2.2)] };
            let tilt = rng.uniform(28.0, 62.0);
            let c = v(hx, hy, 0.0) + o * (r + rx * 0.45) + v(0.0, 0.0, ICE + 0.62 * rx * tilt.to_radians().sin());
            if c[0].hypot(c[1]) + rx * 0.5 > 22.6 || (c[0] + 13.0).hypot(c[1] + 11.4) < 5.2 {
                continue;
            }
            if low.iter().any(|p| (*p - c).len() < if big { 5.0 } else { 3.4 })
                || done.iter().copied().any(|q| (c - q).len() < 2.9)
            {
                continue;
            }
            done.push(c);
            let rm = rot(0.0, 0.0, a.to_degrees()) * rot(rng.uniform(-14.0, 14.0), tilt, 0.0);
            let t = cfg.pick(0.72, 0.85);
            f.add(slab(cfg, c, rm, rx, ry, t, seed + 31 * done.len() as u64), 0.06);
            let foot = c - rm.0[2] * 0.9 + o * 0.8; // packed snow and brash under it
            f.add(
                Ellipsoid(
                    foot.zip(v(1.0, 1.0, 0.0), |a, b| a * b) + v(0.0, 0.0, ICE),
                    v(rx * 0.75, rx * 0.75, (c[2] - ICE).max(0.7) * 0.85),
                    M3::ID,
                ),
                0.3,
            );
        }
    }
    for i in 0..34 {
        let (a, q) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(7.0, 21.5));
        let (x, y) = (q * a.cos(), q * a.sin());
        if holes.iter().copied().map(|h| (x - h[0]).hypot(y - h[1]) - h[2]).fold(f64::MAX, f64::min) < 0.5 {
            continue;
        }
        let p = lay(f, x, y, 0.15, 3.2);
        let e = rng.uniform(0.45, 1.05);
        if p[2] < 2.6 {
            f.add(
                slab(
                    cfg,
                    p,
                    {
                        let r = rng.uniforms(-28.0, 28.0, 2);
                        rot(r[0], r[1], rng.uniform(0.0, 180.0))
                    },
                    e,
                    e * 0.8,
                    (e * 0.6).max(cfg.pick(0.45, 0.6)),
                    seed + 700 + i,
                ),
                0.05,
            );
        }
    }
}

/// Sled standing on end in a crack: two runners curled at the front, cross slats, a chest and a bedroll lashed on.
fn sled(cfg: &Cfg, f: &mut Field) {
    // local frame: +y toward the front of the sled, +z out of its deck
    let y = v(-0.3, -0.34, 1.0).unit();
    let z = (v(0.66, -0.62, 0.0) - y * v(0.66, -0.62, 0.0).dot(y)).unit();
    let ll = Local { c: v(-14.6, -10.4, ICE), r: M3([y.cross(z), y, z]), s: 1.0 };
    let r = cfg.pick(0.42, 0.58);
    f.sub(Ellipsoid(v(-14.4, -10.6, ICE), v(3.8, 2.6, 1.0), rot(0.0, 0.0, 45.0)), 0.15);
    for s in [-1.0, 1.0] {
        f.add(
            limb(
                &[
                    v(s * 2.5, -2.4, -1.2),
                    v(s * 2.5, 4.0, -1.2),
                    v(s * 2.5, 9.6, -1.2),
                    v(s * 2.5, 12.2, -0.3),
                    v(s * 2.4, 12.6, 1.4),
                    v(s * 2.3, 11.2, 1.9),
                ]
                .into_iter()
                .map(|q| ll.p(q))
                .collect::<Vec<_>>(),
                &vec![r * cfg.pick(1.15, 1.25); 6],
                8,
            ),
            0.05,
        );
        f.add(limb(&[ll.p(v(s * 2.3, -2.4, 0.2)), ll.p(v(s * 2.3, 10.8, 0.2))], &[r, r], 2), 0.05);
        for q in [0.8, 4.4, 8.0] {
            f.add(ll.cone(v(s * 2.5, q, -1.2), v(s * 2.3, q, 0.2), r, r), 0.08);
        }
    }
    f.add(ll.cuboid(v(0.0, 4.4, 0.05), v(2.35, 5.9, cfg.pick(0.3, 0.45)), 0.1, M3::ID), 0.05);
    for i in 0..8 {
        // slats
        f.add(
            ll.cuboid(
                v(0.12 * (if i % 2 == 0 { 1.0 } else { -1.0 }), -1.0 + 1.55 * i as f64, 0.4),
                v(2.95 + 0.15 * (3.0 * i as f64).sin(), 0.62, cfg.pick(0.34, 0.5)),
                0.12,
                rot(0.0, 0.0, 3.0 * (5.0 * i as f64).sin()),
            ),
            0.03,
        );
    }
    f.add(limb(&[ll.p(v(-2.3, 11.9, 0.9)), ll.p(v(2.3, 11.9, 0.9))], &vec![r * cfg.pick(1.05, 1.2); 2], 2), 0.05);
    // chest
    f.add(ll.cuboid(v(0.1, 2.6, 2.1), v(1.95, 2.1, 1.5), 0.15, M3::ID), 0.04);
    f.add(ll.ell(v(0.1, 2.6, 3.5), v(2.05, 2.2, 0.75), M3::ID), 0.1);
    for q in [1.2, 4.0] {
        f.add(ll.cuboid(v(0.1, q, 2.35), v(2.12, 0.3, 1.75), 0.12, M3::ID), 0.05);
    }
    f.add(ll.cuboid(v(0.1, 0.45, 3.0), v(0.42, 0.22, 0.5), 0.1, M3::ID), 0.05);
    // bedroll across, its end a spiral
    let (a, b) = (v(-2.7, 6.9, 2.1), v(2.8, 6.9, 2.1));
    f.add(ll.cone(a, b, 1.5, 1.5), 0.05);
    f.sub(ll.cuboid(v(-4.55, 6.9, 2.1), v(1.3, 2.0, 2.0), 0.0, M3::ID), 0.1);
    f.sub(ll.cuboid(v(4.65, 6.9, 2.1), v(1.3, 2.0, 2.0), 0.0, M3::ID), 0.1);
    if !cfg.fdm {
        for x in [-3.25, 3.35] {
            f.sub(
                limb(
                    &linspace(0.0, 13.0, 40)
                        .map(|w| ll.p(v(x, 6.9 + (0.2 + 0.085 * w) * w.cos(), 2.1 + (0.2 + 0.085 * w) * w.sin())))
                        .collect::<Vec<_>>(),
                    &vec![0.13; 2],
                    1,
                ),
                0.03,
            );
        }
    }
    for x in [-1.6, 1.7] {
        // straps
        let pp = linspace(-0.9, PI + 0.9, 14).map(|w| ll.p(v(x, 6.9 + 1.55 * w.cos(), 2.1 + 1.55 * w.sin()))).collect::<Vec<_>>();
        f.add(limb(&pp, &vec![cfg.pick(0.3, 0.42); 2], 2), 0.05);
    }
    for s in [-1.0, 1.0] {
        // lashing crossed over the chest
        f.add(
            limb(
                &[v(-s * 2.7, 0.2, 0.6), v(-s * 2.05, 0.7, 3.2), v(0.1, 2.6, 4.3), v(s * 2.2, 4.6, 3.2), v(s * 2.7, 5.0, 0.6)]
                    .into_iter()
                    .map(|q| ll.p(q))
                    .collect::<Vec<_>>(),
                &vec![cfg.pick(0.28, 0.42); 2],
                6,
            ),
            0.06,
        );
    }
    // snapped trace, trailing over the ice
    let pp = vec![ll.p(v(0.0, 12.0, 0.9)), ll.p(v(0.2, 11.0, 3.2)), ll.p(v(0.5, 7.0, 5.2))];
    f.add(limb(&pp, &vec![cfg.pick(0.34, 0.5); 3], 7), 0.08);
    f.add(limb(&[pp[pp.len() - 1], ll.p(v(0.4, 5.6, 4.6)), ll.p(v(0.1, 4.6, 4.0))], &vec![cfg.pick(0.34, 0.5); 3], 5), 0.08);
    f.add(Ellipsoid(v(-14.8, -10.6, 0.6), v(4.2, 3.4, 1.6), rot(0.0, 0.0, 45.0)), 0.5); // slush it stands in
}

/// Boot prints from the sled over the edge.
fn tracks(f: &mut Field) {
    let (mut p, mut a) = (v(-9.6, -13.4, 0.0), (-52.0_f64).to_radians());
    for i in 0..5 {
        let d = v(a.cos(), a.sin(), 0.0);
        let n = v(-d[1], d[0], 0.0);
        let q = p + n * (if i % 2 == 1 { 0.85 } else { -0.85 });
        if q[0].hypot(q[1]) < 21.6 {
            let z = lay(f, q[0], q[1], 0.0, 3.0)[2];
            let rr = M3([d, n, v(0.0, 0.0, 1.0)]);
            for (o, s) in [(0.62, v(1.0, 0.66, 0.62)), (-0.85, v(0.58, 0.55, 0.62))] {
                f.add(
                    Ellipsoid(
                        q.zip(v(1.0, 1.0, 0.0), |a, b| a * b) + d * o + v(0.0, 0.0, z - 0.1),
                        v(s[0] + 0.5, s[1] + 0.5, 0.42),
                        rr,
                    ),
                    0.15,
                );
            }
            for (o, s) in [(0.62, v(1.0, 0.66, 0.62)), (-0.85, v(0.58, 0.55, 0.62))] {
                f.sub(Ellipsoid(q.zip(v(1.0, 1.0, 0.0), |a, b| a * b) + d * o + v(0.0, 0.0, z + 0.12), s, rr), 0.05);
            }
        }
        p = p + d * 3.0;
        a += 0.13;
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1093;
    let diam = 50.0;
    let (rr, _, _) = base_dims(50.0);
    let mut f = yokai::new_field(cfg, diam, 46.0, cfg.pick(0.115, 0.13));
    let sw = spine();
    let jt = joints(&sw);
    let holes = ice(cfg, &mut f, &sw, rr, seed);
    tracks(&mut f);
    slabs(cfg, &mut f, &holes, &sw, seed);
    sled(cfg, &mut f);
    body(cfg, &mut f, &sw, &jt, seed);
    plates(cfg, &mut f, &sw, &jt);
    legs(cfg, &mut f, &sw, &jt);
    tail(cfg, &mut f, &sw);
    head(cfg, &mut f);
    f.map(|_, d| d - cfg.pick(0.035, 0.065)); // a little thicker all over: claws, spurs, rims and lashings
    let head_top = HD.p(v(0.0, 1.0, 4.6))[2];
    figure(yokai::finish(cfg, &mut f, diam, cfg.vox(0.0155))?, &[("head_top", head_top)])
}

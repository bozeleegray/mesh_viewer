//! Needle Blight, Medium, 25 mm base: a dead fir that hunts, caught in the middle of a volley.
use crate::bases::{Style, base_dims};
use crate::geom::{M3, UP, V3, frame, linspace, modulo, rot, v};
use crate::kits::common::arclen;
use crate::kits::foliage::Bark;
use crate::kits::limbs::limb;
use crate::kits::monster::num::interp3;
use crate::kits::monster::yokai::{self, lay};
use crate::kits::undead::spline;
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Func, Local, Ring, Sphere, smax};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const PEL: V3 = V3([0.7, 1.7, 10.4]);
const WAIST: V3 = V3([0.9, 1.3, 12.8]);
const CHEST: V3 = V3([0.3, -0.1, 15.6]);
const HUMP: V3 = V3([0.0, -0.6, 17.8]);
const LOG: (V3, V3, f64) = (V3([-9.3, -2.2, 1.6]), V3([0.6, -6.6, 1.4]), 2.15); // fallen trunk: ends, radius

/// Frame of the head.
fn face() -> Local {
    Local { c: v(-0.9, -4.3, 18.7), r: rot(-9.0, -7.0, -13.0), s: 1.2 }
}

/// Shoulder, elbow and wrist on side sx.
fn arm(sx: f64) -> [V3; 3] {
    if sx < 0.0 {
        [v(-2.9, -1.5, 16.9), v(-6.2, -1.9, 14.2), v(-5.7, -5.2, 15.5)]
    } else {
        [v(3.2, -0.1, 17.3), v(7.1, 1.9, 18.0), v(7.3, 0.4, 22.9)]
    }
}

/// Hip, knee and ankle on side sx.
fn leg(sx: f64) -> [V3; 3] {
    if sx < 0.0 {
        [v(-0.6, 1.1, 10.2), v(-3.9, -2.9, 9.6), v(-4.0, -3.7, 5.0)]
    } else {
        [v(1.8, 2.0, 10.0), v(4.3, 1.9, 6.2), v(4.5, 5.9, 1.5)]
    }
}
/// Radius at the point of a needle or claw.
fn pt(cfg: &Cfg) -> f64 {
    cfg.pick(0.32, 0.55)
}

fn needle(cfg: &Cfg, f: &mut Field, p: V3, d: V3, ll: f64, r: f64) {
    f.add(Cone(p, p + d.unit() * ll, cfg.pick(r, 0.64), cfg.pick(0.32, 0.5)), 0.12);
}

/// Fir bough through pts: a stem and rows of needles raked toward its tip, two at the sides and one along the top
/// (`up`), the longest a third of the way along. droop: how far the side needles hang.
fn bough(cfg: &Cfg, f: &mut Field, pts: &[V3], up: V3, ll: f64, r: f64, droop: f64) {
    let rake = 0.62;
    let qq = spline(pts, 14);
    let s = arclen(&qq);
    f.add(limb(pts, &[cfg.pick(r, 0.62), cfg.pick(r * 0.85, 0.6), cfg.pick(0.31, 0.58)], 5), 0.12);
    let step = 0.86 * cfg.pick(1.0, 1.9);
    let n = ((s[s.len() - 1] / step) as usize).max(2);
    let at = |t: f64| interp3(t, &s, &qq);
    let mut tip = up;
    for i in 1..n + 1 {
        let t = s[s.len() - 1] * i as f64 / n as f64;
        let (p, tt) = (at(t), (at((t + 0.05).min(s[s.len() - 1])) - at((t - 0.15).max(0.0))).unit());
        tip = tt;
        let uu = (up - tt * up.dot(tt)).unit();
        let ss = tt.cross(uu);
        let u = t / s[s.len() - 1];
        let l = ll * (0.62 + 0.38 * (PI * (0.25 + 0.85 * u).min(1.0)).sin()) * (1.0 - 0.3 * u);
        for sg in [-1.0, 1.0] {
            needle(cfg, f, p + tt * 0.2 * sg, tt * rake + ss * sg * 0.85 + uu * (0.12 - droop), l, 0.36);
        }
        if i % 2 == 0 {
            needle(cfg, f, p, tt * rake + uu * 0.6, l * 0.8, 0.36);
        }
    }
    needle(cfg, f, at(s[s.len() - 1]), tip, ll * 0.6, 0.36);
}

/// Fir cone hanging from c along d: a spindle of scales in a spiral.
fn fir_cone(cfg: &Cfg, f: &mut Field, c: V3, d: V3, ll: f64, w: f64) {
    let (u, vv, d) = frame(d, UP);
    f.add(Ellipsoid(c + d * ll * 0.5, v(w * 0.82, w * 0.82, ll * 0.52), M3([u, vv, d])), 0.1);
    let n = cfg.choose(26, 12);
    for i in 0..n {
        let t = (i as f64 + 0.5) / n as f64;
        let a = 2.39996 * i as f64;
        let o = u * a.cos() + vv * a.sin();
        let q = w * 0.92 * (1.0 - (2.0 * t - 0.92).powi(2) * 0.85).max(0.0).sqrt();
        let mm = M3([d.cross(o), d, o]);
        f.add(Ellipsoid(c + d * ll * t + o * (q - 0.16), v(0.42, 0.42, 0.26), mm * rot(28.0, 0.0, 0.0)), 0.04);
    }
}

/// Snapped branch stub with a hollow break.
fn stub(cfg: &Cfg, f: &mut Field, p: V3, d: V3, ll: f64, r: f64) {
    let d = d.unit();
    f.add(limb(&[p - d * 0.4, p + d * ll], &[r * 1.35, r], 3), 0.25);
    if !cfg.fdm {
        f.sub(Sphere(p + d * (ll + r * 0.95), r * 0.62), 0.08);
    }
}

fn wood(cfg: &Cfg, f: &mut Field, seed: u64) {
    let bark = |pts: &[V3], rs: &[f64], i: f64, n: usize, amp: f64| Bark::new(cfg, pts, rs, seed + (7.0 * i) as u64, n, amp);
    f.add(
        bark(&[PEL - UP * 0.9, PEL, WAIST, CHEST, HUMP], &[1.5, 1.95, 1.5, 2.35, 2.0], 0.0, 11, 0.24)
            .twisted(0.2)
            .knots(&[(0.62, 1.2, 0.8)]),
        0.3,
    );
    f.add(
        bark(&[HUMP - v(0.1, -0.5, 1.2), HUMP + v(-0.3, -1.3, 0.6), face().p(v(0.0, 0.9, -0.6))], &[1.9, 1.6, 1.25], 1.0, 9, 0.2),
        0.6,
    );
    // sinews: roots that wind up the trunk from the hips to the shoulders
    for V3([a0, a1, r]) in
        [v(-150.0, -20.0, 0.52), v(-95.0, 60.0, 0.45), v(-30.0, 120.0, 0.5), v(60.0, 200.0, 0.5), v(150.0, 280.0, 0.46)]
    {
        let mut pts = Vec::new();
        for t in linspace(0.0, 1.0, 6) {
            let o = if [0.0, 1.0].contains(&t) {
                PEL * (1.0 - t) + HUMP * t
            } else {
                interp3(t, &[0.0, 0.33, 0.7, 1.0], &[PEL, WAIST, CHEST, HUMP])
            };
            let a = (a0 + (a1 - a0) * t).to_radians();
            let p = f.surface_point(o, v(a.cos(), a.sin(), 0.0), 5.0);
            pts.push(p.map_or(o, |p| p - v(a.cos(), a.sin(), 0.0) * 0.12));
        }
        f.add(limb(&pts, &[r * 1.2, r, r * 0.9, r * 1.1], 5), 0.1);
    }
    for sx in [-1.0, 1.0] {
        let [sh, el, wr] = arm(sx);
        f.add(
            bark(
                &[CHEST * 0.4 + HUMP * 0.6, sh, sh * 0.5 + el * 0.5 + v(0.0, 0.0, 0.35), el],
                &[1.5, 1.35, 0.95, 0.9],
                3.0 + sx,
                7,
                0.2,
            ),
            0.6,
        );
        f.add(
            bark(
                &[el - (wr - el).unit() * 0.4, el * 0.55 + wr * 0.45 + v(0.25 * sx, 0.3, 0.0), wr],
                &[0.98, 0.9, 0.68],
                7.0 + sx,
                6,
                0.18,
            ),
            0.25,
        );
        let [hp, kn, an] = leg(sx);
        f.add(
            bark(&[hp, hp * 0.5 + kn * 0.5 + v(0.2 * sx, 0.0, 0.4), kn], &[1.6, 1.3, 1.05], 11.0 + sx, 8, 0.22)
                .knots(&[(0.62, 0.4, 0.6)]),
            0.6,
        );
        f.add(
            bark(
                &[kn + (kn - an).unit() * 0.3, kn * 0.5 + an * 0.5 + v(0.1 * sx, 0.45, 0.0), an],
                &[1.12, 0.95, 0.8],
                15.0 + sx,
                7,
                0.2,
            ),
            0.25,
        );
    }
    stub(cfg, f, arm(1.0)[1] + v(0.4, 0.4, -0.3), v(0.7, 0.5, -0.6), 1.0, 0.45);
    stub(cfg, f, arm(-1.0)[1] + v(-0.5, 0.2, 0.0), v(-0.8, 0.6, -0.1), 1.0, 0.45);
    stub(cfg, f, leg(-1.0)[1] + v(-0.2, -0.6, 0.3), v(-0.4, -0.8, 0.5), 0.9, 0.5);
    stub(cfg, f, leg(1.0)[1] + v(0.6, -0.4, 0.2), v(0.8, -0.6, 0.35), 0.9, 0.48);
}

/// Root toes: gripping over the fallen trunk in front, splayed and dug in behind.
fn feet(cfg: &Cfg, f: &mut Field) {
    let an = leg(-1.0)[2];
    let (a, b, r) = LOG;
    let ax = (b - a).unit();
    let out = ax.cross(UP).unit();
    let out = if out[1] < 0.0 { out } else { -out };
    let o = a + ax * (an - a).dot(ax);
    let ring = |t: f64, s: f64, e: f64| o + ax * s + (out * t.to_radians().sin() + UP * t.to_radians().cos()) * (r + e);
    let tip = cfg.pick(0.33, 0.58);
    for (s0, s1, t1) in [(-0.55, -2.1, 78.0), (-0.15, -0.6, 100.0), (0.2, 0.9, 98.0), (0.6, 2.4, 74.0)] {
        f.add(
            limb(
                &[an + v(0.0, 0.0, 0.2), ring(16.0, s0, 0.45), ring(t1 * 0.55, (s0 + s1) / 2.0, 0.42), ring(t1, s1, 0.05)],
                &[0.72, 0.62, 0.5, tip],
                5,
            ),
            0.15,
        );
    }
    for s1 in [-0.9, 1.1] {
        f.add(limb(&[an, ring(-25.0, s1 * 0.5, 0.35), ring(-68.0, s1, 0.05)], &[0.7, 0.55, tip], 5), 0.15);
    }
    let an = leg(1.0)[2];
    for (i, [t, ll]) in
        [[-150.0_f64, 3.0_f64], [-108.0, 3.6], [-62.0, 3.4], [-15.0, 3.0], [60.0, 2.6], [128.0, 2.7]].into_iter().enumerate()
    {
        let d = v(t.to_radians().cos(), t.to_radians().sin(), 0.0);
        let s = UP.cross(d) * (if i % 2 == 1 { 0.4 } else { -0.4 });
        let q = v(an[0], an[1], 0.0);
        f.add(
            limb(
                &[an + UP * 0.5, q + d * 1.0 + UP * 0.95, q + d * ll * 0.65 + s + UP * 0.5, q + d * ll + UP * 0.05],
                &[0.8, 0.68, 0.52, tip],
                5,
            ),
            0.18,
        );
    }
}

/// Four long jointed twigs and a thumb; palm: the way the hand closes.
fn claw(cfg: &Cfg, f: &mut Field, wr: V3, fw: V3, palm: V3, spread: f64, curl: f64, ll: f64) -> [V3; 3] {
    let fw = fw.unit();
    let palm = (palm - fw * palm.dot(fw)).unit();
    let s = fw.cross(palm);
    let o = wr + fw * 0.7;
    f.add(Ellipsoid(o, v(1.0, 0.62, 1.05), M3([s, palm, fw])), 0.3);
    let q = cfg.pick(0.4, 0.6);

    for i in 0..cfg.choose(4, 3) {
        let t = (i as f64 - cfg.pick(1.5, 1.0)) * cfg.pick(1.0, 1.4);
        let d = (fw + s * t * spread).unit();
        let a = o + s * t * 0.5 + fw * 0.3;
        let b = a + d * ll * 0.42 - palm * 0.12;
        let c = b + (d + palm * curl * 0.7).unit() * ll * 0.36;
        let e = c + (d * 0.6 + palm * curl * 1.5).unit() * ll * 0.36;
        f.add(limb(&[a, b], &[q * 1.1, q], 2), 0.1);
        f.add(Sphere(b, q * 1.2), 0.06);
        f.add(limb(&[b, c], &[q, q * 0.9], 2), 0.05);
        f.add(Sphere(c, q * 1.08), 0.05);
        f.add(Cone(c, e, q * 0.9, pt(cfg)), 0.05);
    }
    let d = (fw * 0.5 - s * 0.9 + palm * 0.5).unit();
    let a = o - s * 0.6;
    let b = a + d * ll * 0.4;
    f.add(limb(&[a, b], &[q * 1.15, q], 2), 0.12);
    f.add(Sphere(b, q * 1.15), 0.05);
    f.add(Cone(b, b + (d + fw * 0.9 + palm * 0.7).unit() * ll * 0.42, q, pt(cfg)), 0.05);
    [o, s, palm]
}

/// Tiers of boughs down the hunched back, the lowest first so that each tier lies over the next.
fn mantle(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let axis = [HUMP + v(-0.2, -0.3, 0.2), CHEST + v(0.0, 0.3, 0.8), CHEST * 0.5 + WAIST * 0.5, WAIST - UP * 0.6];
    let at = |t: f64| interp3(t, &[0.0, 0.33, 0.66, 1.0], &axis);
    let tiers = cfg.choose(
        vec![[1.0, 5.0, 62.0, 4.6], [0.7, 6.0, 82.0, 5.0], [0.38, 6.0, 98.0, 5.2], [0.08, 6.0, 104.0, 4.8]],
        vec![[1.0, 3.0, 50.0, 4.6], [0.6, 4.0, 80.0, 5.0], [0.1, 4.0, 95.0, 4.8]],
    );
    for [t, n, wide, ll] in tiers {
        let o = at(t);
        for i in 0..n as usize {
            let a = (90.0 + (i as f64 - (n - 1.0) / 2.0) * 2.0 * wide / (n - 1.0) * 0.92 + rng.uniform(-5.0, 5.0)).to_radians();
            let d = v(a.cos(), a.sin(), 0.0);
            let p = f.surface_point(o, (d + UP * 0.15).unit(), 3.6).unwrap_or(o + d * 1.8);
            let p = if (p - o).len() < 3.0 { p } else { o + d * 2.2 };
            let l = ll * rng.uniform(0.88, 1.1);
            let lift = 0.75 + rng.uniform(-0.1, 0.15);
            let pts = vec![
                p - d * 0.7 + UP * 0.2,
                p + d * l * 0.3 + UP * l * 0.1 * lift,
                p + d * l * 0.62 - UP * l * 0.16,
                p + d * l * 0.85 - UP * l * 0.42,
            ];
            bough(cfg, f, &pts, (UP * 0.8 + d * 0.5).unit(), 2.35, 0.42, 0.05);
        }
    }
}

/// Boughs hanging from the limb a-b.
fn sleeve(cfg: &Cfg, f: &mut Field, a: V3, b: V3, n: usize, ll: f64, rng: &mut Rng, lean: V3) {
    for i in 0..n {
        let t = (i as f64 + 0.5) / n as f64;
        let p = a * (1.0 - t) + b * t;
        let d = (-UP + lean * (0.6 + 0.3 * (i % 2) as f64) + rng.normal3(0.0, 0.12)).unit();
        let l = ll * rng.uniform(0.85, 1.1);
        let o = (lean - UP * lean.dot(UP)).unit();
        bough(cfg, f, &[p, p + d * l * 0.5 + o * 0.5, p + d * l], o, 1.9, 0.4, 0.0);
    }
}

fn head(cfg: &Cfg, f: &mut Field, seed: u64) {
    let ll = face();
    let lim = |pts: &[V3], rs: &[f64]| {
        limb(
            &pts.iter().copied().map(|p| ll.p(p)).collect::<Vec<_>>(),
            &rs.iter().copied().map(|r| r * ll.s).collect::<Vec<_>>(),
            5,
        )
    };
    f.add(
        Bark::new(
            cfg,
            &[v(0.0, 1.0, -0.9), v(0.0, 0.1, 0.0), v(0.0, 0.2, 1.3), v(0.15, 0.6, 2.4)]
                .into_iter()
                .map(|p| ll.p(p))
                .collect::<Vec<_>>(),
            &[1.45, 1.7, 1.55, 0.9],
            seed + 40,
            10,
            0.17,
        )
        .twisted(0.05),
        0.35,
    );
    f.add(ll.ell(v(0.0, -0.75, -1.0), v(1.2, 1.15, 1.35), M3::ID), 0.4);
    f.add(ll.ell(v(0.0, -0.75, -2.05), v(0.95, 0.95, 0.6), M3::ID), 0.3); // jaw
    for sx in [-1.0, 1.0] {
        // cheek and jaw strands
        f.add(
            lim(
                &[v(sx * 1.45, -0.6, 0.0), v(sx * 1.3, -1.15, -0.75), v(sx * 1.02, -1.3, -1.75), v(sx * 0.4, -1.5, -2.45)],
                &[0.42, 0.42, 0.42, 0.44],
            ),
            0.12,
        );
        // brow, growing out into a twig
        f.add(
            lim(
                &[
                    v(sx * 0.1, -1.75, 0.34),
                    v(sx * 0.72, -1.78, 0.8),
                    v(sx * 1.45, -1.05, 1.15),
                    v(sx * 2.15, -0.5, 1.6),
                    v(sx * 2.5, -0.2, 2.6),
                ],
                &[0.38, 0.46, 0.42, 0.36, cfg.pick(0.3, 0.52)],
            ),
            0.08,
        );
        f.add(lim(&[v(sx * 0.3, -1.55, -0.56), v(sx * 0.85, -1.45, -0.62), v(sx * 1.4, -0.9, -0.1)], &[0.25, 0.28, 0.25]), 0.06);
        // slanted hollows with a bead of resin glinting in each
        f.sub(ll.ell(v(sx * 0.7, -1.95, 0.06), v(0.58, 1.05, 0.4), rot(0.0, -sx * 28.0, 0.0)), 0.05);
        f.add(ll.sphere(v(sx * 0.68, -1.26, 0.02), cfg.pick(0.3, 0.36)), 0.02);
        f.add(
            lim(&[v(sx * 2.0, -0.6, 1.45), v(sx * 2.7, -0.5, 1.6), v(sx * 3.3, -0.3, 1.4)], &[0.36, 0.34, cfg.pick(0.29, 0.52)]),
            0.06,
        );
    }
    // maw
    f.sub(ll.ell(v(0.0, -2.0, -1.58), v(0.92, 1.25, 0.74), M3::ID), 0.08);
    // twig nose
    f.add(lim(&[v(0.0, -1.5, 0.25), v(0.0, -1.95, -0.25), v(0.1, -2.75, -0.35)], &[0.34, 0.34, 0.3]), 0.08);
    let m = cfg.choose(5, 3);
    for i in 0..m {
        let x = (i as f64 - (m as f64 - 1.0) / 2.0) * 1.2 / (m as f64 - 1.0);
        let y = -1.72 + 0.55 * x * x;
        for (z0, z1, on) in [(-0.68, -1.3, i % 2 == 0), (-2.35, -1.75, i % 2 == 1)] {
            if on {
                f.add(ll.cone(v(x, y, z0), v(x * 0.95, y - 0.05, z1), 0.3, cfg.pick(0.25, 0.3)), 0.04);
            }
        }
    }
    // beard
    for i in 0..cfg.choose(9, 5) {
        let x = (i as f64 - (cfg.pick(9.0, 5.0) - 1.0) / 2.0) * cfg.pick(0.27, 0.5);
        let p = ll.p(v(x, -1.25 + 0.25 * x * x, -2.4));
        needle(
            cfg,
            f,
            p,
            ll.r * v(0.35 * x, -0.25 + 0.15 * (i % 2) as f64, -1.0),
            1.9 - 0.4 * x.abs() + 0.35 * (i % 2) as f64,
            0.36,
        );
    }
    // crest
    for [x, y, z, dx, dy, dz, l] in cfg.choose(
        vec![
            [0.0, -0.2, 1.5, 0.0, 0.25, 1.0, 3.4],
            [-0.7, 0.2, 1.3, -0.45, 0.4, 1.0, 3.0],
            [0.7, 0.2, 1.3, 0.45, 0.4, 1.0, 3.1],
            [0.1, 0.9, 1.3, 0.1, 0.9, 0.8, 3.4],
            [-0.9, 0.8, 0.6, -0.8, 0.9, 0.4, 2.8],
            [0.9, 0.8, 0.6, 0.8, 0.9, 0.4, 2.8],
        ],
        vec![[0.0, 0.0, 1.5, 0.0, 0.3, 1.0, 3.2], [-0.8, 0.5, 1.1, -0.7, 0.7, 0.7, 2.8], [0.8, 0.5, 1.1, 0.7, 0.7, 0.7, 2.8]],
    ) {
        let d = ll.r * v(dx, dy, dz).unit();
        let p = ll.p(v(x, y, z));
        bough(
            cfg,
            f,
            &[p, p + d * l * 0.55 + ll.r * v(0.0, 0.2, 0.0), p + d * l + ll.r * v(0.0, 0.55, 0.0)],
            (ll.r * v(0.0, -1.0, 0.3)).unit(),
            1.8,
            0.4,
            0.0,
        );
    }
}

fn log(cfg: &Cfg, f: &mut Field, seed: u64) {
    let (a, b, r) = LOG;
    f.add(
        Bark::new(cfg, &[a, a * 0.5 + b * 0.5 + v(0.1, -0.15, 0.1), b], &[r * 0.95, r, r * 0.92], seed, 17, 0.26)
            .twisted(0.02)
            .knots(&[(0.62, 2.4, 0.95)]),
        0.15,
    );
    let d = (b - a).unit();
    let (u, vv, _) = frame(d, UP);
    // splintered end at b
    f.sub(
        Func(
            |p: V3| -((p[0] - b[0]) * d[0] + (p[1] - b[1]) * d[1] + (p[2] - b[2]) * d[2]) + 0.25,
            b - V3::splat(2.9),
            b + V3::splat(2.9),
        ),
        0.05,
    );
    f.sub(Ellipsoid(b, v(1.35, 1.35, 1.1), M3([u, vv, d])), 0.1);
    let n = cfg.choose(13, 8);
    for i in 0..n {
        let t = 2.0 * PI * i as f64 / n as f64;
        let o = u * t.cos() + vv * t.sin();
        let p = b + o * (r * 0.74) - d * 0.5;
        if p[2] > 0.1 {
            f.add(Cone(p, p + d * (1.3 + 0.8 * (3.1 * i as f64 + 1.0).sin()) + o * 0.1, 0.5, pt(cfg)), 0.08);
        }
    }
    f.sub(
        Func(
            |p: V3| (p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1] + (p[2] - a[2]) * d[2] + 0.3,
            a - V3::splat(3.2),
            a + V3::splat(3.2),
        ),
        0.06,
    );
    for q in cfg.choose(vec![0.5, 0.95, 1.4], vec![0.75, 1.45]) {
        // year rings
        f.sub(Ring(a - d * 0.3, d.unit(), q, cfg.pick(0.11, 0.17)), 0.05);
    }
    // bracket fungus on the front face
    for (s, z, w) in [(3.0, 1.7, 1.15), (4.7, 2.3, 0.9), (8.6, 1.5, 1.1)] {
        let c = a + d * s;
        let o = v(d[1], -d[0], 0.0).unit();
        let o = if o[1] < 0.0 { o } else { -o };
        let q = v(c[0], c[1], 0.0) + o * (r * r - (z - c[2]).powi(2)).max(0.1).sqrt() + UP * z;
        let mm = M3([d, o, UP]);
        f.add(Ellipsoid(q, v(w, w * 0.85, cfg.pick(0.36, 0.55)), mm * rot(8.0, 0.0, 0.0)), 0.08);
        f.add(Ellipsoid(q + UP * 0.25, v(w * 0.62, w * 0.5, 0.36), mm), 0.05);
    }
}

/// Round shield dug into the ground, planks, iron rim and boss, bristling with needles.
fn shield(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let n = v(0.22, -0.84, 0.5).unit();
    let c = v(6.1, -4.7, 2.2);
    let u = UP.cross(n).unit();
    let vv = n.cross(u);
    let mm = M3([u, vv, n]);
    let ll = Local { c: c, r: mm, s: 1.0 };
    let (rrr, th) = (3.2, cfg.pick(0.42, 0.62));
    let disc = move |p: V3| {
        let q = v(p[0] - c[0], p[1] - c[1], p[2] - c[2]);
        let V3([x, y, z]) = mm.inv(q);
        let rr = (x * x + y * y).sqrt();
        let z = z + 0.045 * rr * rr; // domed
        let g = (modulo(x / 1.12 + 0.5, 1.0) - 0.5).abs() * 1.12; // plank seams
        let d = z.abs() - th + (if rr < rrr - 0.4 { cfg.pick(0.2, 0.18) * (1.0 - g / 0.16).clamp(0.0, 1.0) } else { 0.0 });
        let notch = 0.75 - ((x + 2.3).powi(2) + (y - 2.6).powi(2)).sqrt(); // a bite out of the rim
        smax(smax(d, rr - rrr, 0.12), notch, 0.1) * 0.85
    };
    f.add(Func(disc, c - V3::splat(rrr) - V3::splat(0.4), c + V3::splat(rrr) + V3::splat(0.4)), 0.06);
    let z = |r: f64| -0.045 * r * r;
    let pts = linspace(152.0_f64.to_radians(), 477.0_f64.to_radians(), 40)
        .map(|t| ll.p(v(rrr * t.cos(), rrr * t.sin(), z(rrr))))
        .collect::<Vec<_>>();
    f.add(limb(&pts, &vec![cfg.pick(0.42, 0.62); 2], 2), 0.05);
    f.add(ll.ell(v(0.0, 0.0, 0.2), v(1.0, 1.0, 0.75), M3::ID), 0.05);
    f.add(Ring(ll.p(v(0.0, 0.0, th - 0.02)), n.unit(), 1.12, cfg.pick(0.24, 0.32)), 0.05);
    for i in 0..6 {
        let t = i as f64 * PI / 3.0 + 0.3;
        f.add(ll.sphere(v(1.72 * t.cos(), 1.72 * t.sin(), th - 0.16), 0.27), 0.03);
    }
    for (i, [x, y]) in
        [[-1.6, 1.6], [-0.6, 2.3], [0.7, 1.7], [1.9, 1.3], [-2.3, 0.2], [2.4, -0.3], [1.3, 2.6], [-1.7, -1.1], [1.2, -1.7]]
            .into_iter()
            .enumerate()
    {
        if cfg.fdm && i % 2 == 1 {
            continue;
        }
        let p = ll.p(v(x, y, 0.1));
        let d = (n + (u * x + vv * y) * 0.1 + UP * 0.35 + rng.normal3(0.0, 0.2)).unit();
        f.add(Cone(p, p + d * rng.uniform(1.9, 2.8), cfg.pick(0.38, 0.62), pt(cfg)), 0.05);
    }
}

fn floor(cfg: &Cfg, f: &mut Field, rng: &mut Rng, rr: f64) {
    let c = v(6.1, -4.0, 0.0);
    f.add(Ellipsoid(c, v(3.3, 1.6, 0.75), rot(0.0, 0.0, 20.0)), 0.4); // earth thrown up by the shield
    for (x, y, r) in [(9.6, 2.6, 0.75), (8.9, 4.0, 0.5), (-6.5, 7.6, 0.85), (-7.7, 6.6, 0.55), (0.6, 9.8, 0.6), (9.6, -1.0, 0.5)]
    {
        f.add(Ellipsoid(lay(f, x, y, 0.0, 9.0), v(r, r * 0.8, r * 0.7), rot(10.0, 5.0, 40.0 * x)), 0.08);
    }
    if !cfg.fdm {
        for _ in 0..110 {
            // needle litter
            let (t, q) = (rng.uniform(0.0, 2.0 * PI), (rr - 1.9) * rng.uniform(0.02, 1.0).sqrt());
            let p = lay(f, q * t.cos(), q * t.sin(), 0.02, 9.0);
            if p[2] < 0.9 {
                let b = rng.uniform(0.0, 2.0 * PI);
                let e = lay(f, p[0] + 1.2 * b.cos(), p[1] + 1.2 * b.sin(), 0.02, 9.0);
                if e[2] < 0.9 {
                    f.add(Cone(p, e, 0.26, 0.22), 0.08);
                }
            }
        }
    }
    // toadstools
    for [x, y, h, w] in [[-3.2, 8.2, 2.3, 1.15], [-1.7, 9.0, 1.6, 0.9], [-4.4, 9.0, 1.4, 0.8]] {
        let p = lay(f, x, y, 0.0, 9.0);
        f.add(Ellipsoid(p + UP * h, v(w, w, w * 0.62), rot(8.0, -6.0, 0.0)), 0.0);
        f.sub(Ellipsoid(p + UP * (h - 0.62 * w), v(w * 0.8, w * 0.8, w * 0.42), M3::ID), 0.05);
        f.add(
            limb(&[p - UP * 0.2, p + UP * h * 0.6 + v(0.1, 0.0, 0.0), p + UP * h], &[0.5, cfg.pick(0.38, 0.55), 0.42], 3),
            0.15,
        );
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1679;
    let diam = 25.0;
    let (rr, ..) = base_dims(diam);
    let mut rng = Rng::new(seed);
    let mut f = yokai::new_field(cfg, diam, 31.0, cfg.pick(0.096, 0.092));
    wood(cfg, &mut f, seed);
    mantle(cfg, &mut f, &mut rng);
    for (sx, lean, n) in [(-1.0, v(-0.3, 0.55, 0.0), [2, 3]), (1.0, v(0.5, 0.75, 0.0), [3, 3])] {
        let [sh, el, wr] = arm(sx);
        sleeve(cfg, &mut f, sh * 0.6 + el * 0.4, el, cfg.choose(n[0], 1), 3.6, &mut rng, lean);
        sleeve(cfg, &mut f, el, wr * 0.85 + el * 0.15, cfg.choose(n[1], 2), 3.3, &mut rng, lean);
    }
    claw(cfg, &mut f, arm(-1.0)[2], v(-0.1, -1.0, 0.2), v(0.3, 0.0, -1.0), 0.5, 0.6, 3.3);
    let (fw, palm) = (v(0.05, -0.35, 1.0).unit(), v(-0.3, -1.0, -0.2));
    let [o, s, pl] = claw(cfg, &mut f, arm(1.0)[2], fw, palm, 0.38, 0.9, 3.2);
    for i in 0..cfg.choose(5, 3) {
        // the needles about to fly
        let t = (i as f64 - cfg.pick(2.0, 1.0)) * cfg.pick(0.36, 0.7);
        let p = o + pl * 0.75 + s * t * 0.5;
        let d = (v(-0.25, -1.0, 0.1) + s * t * 0.75 + UP * 0.22 * (i % 2) as f64).unit();
        f.add(Cone(p - d * 1.4, p + d * 3.6, cfg.pick(0.38, 0.6), pt(cfg)), 0.05);
    }
    for [p, d] in [
        [arm(1.0)[1] + v(-0.9, -0.2, -0.7), v(-0.1, 0.0, -1.0)],
        [arm(-1.0)[1] + v(0.6, -0.4, -0.5), v(0.05, -0.1, -1.0)],
        [WAIST + v(-1.7, 0.7, 0.4), v(-0.3, 0.1, -1.0)],
    ] {
        f.add(limb(&[p + UP * 0.6, p, p + d.unit() * 0.5], &[0.4, cfg.pick(0.34, 0.56), 0.45], 3), 0.15);
        fir_cone(cfg, &mut f, p + d.unit() * 0.3, d, 2.6, 0.85);
    }
    head(cfg, &mut f, seed);
    let head_top = face().p(v(0.0, 0.3, 2.2))[2];
    f.map(|_, d| d - cfg.pick(0.03, 0.05));
    // floor
    log(cfg, &mut f, seed + 90); // before the ground, which closes round its sawn end
    f.add(yokai::ground(rr, Style::Earth, seed, 0.1, 1.0), 0.12);
    feet(cfg, &mut f);
    shield(cfg, &mut f, &mut rng);
    let p = lay(&f, 0.6, -9.6, 0.4, 9.0);
    fir_cone(cfg, &mut f, p, v(1.0, 0.25, 0.02), 2.7, 0.9);
    floor(cfg, &mut f, &mut rng, rr);
    figure(yokai::finish(cfg, &mut f, diam, 0.008)?, &[("head_top", head_top)])
}

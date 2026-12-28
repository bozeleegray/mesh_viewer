//! Krampus, Medium, 25 mm base: the horned winter demon of Alpine folklore, who walks beside Saint Nicholas on the eve of
//! 6 December and carries the naughty children off.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{M3, Pair, V3, interp, linspace, modulo, rot, v};
use crate::kits::common::arange;
use crate::kits::limbs::limb;
use crate::kits::monster::num::{cumsum, interp3, thinned};
use crate::kits::undead::spline;
use crate::mesh::{corners, largest};
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Local, Prim, Ring, Sphere, smax};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::LazyLock;

static HEAD: LazyLock<Local> = LazyLock::new(|| Local { c: v(0.25, -3.7, 20.2), r: rot(-9.0, 8.0, 14.0), s: 1.0 });
static BASKET: LazyLock<Local> = LazyLock::new(|| Local { c: v(0.0, 4.7, 12.3), r: rot(11.0, 0.0, 0.0), s: 1.0 });
const BH: f64 = 6.6;
const HIP: Pair<V3> = Pair([v(-1.5, 1.3, 11.6), v(1.5, 0.7, 11.6)]);
const KNEE: Pair<V3> = Pair([v(-3.3, -1.0, 8.0), v(3.0, -3.3, 8.9)]);
const HOCK: Pair<V3> = Pair([v(-3.4, 3.7, 4.7), v(3.2, 0.2, 4.7)]);
const FETL: Pair<V3> = Pair([v(-3.3, 2.7, 1.6), v(3.3, -1.5, 1.6)]);
const SHO: Pair<V3> = Pair([v(-3.1, -0.9, 18.3), v(3.1, -1.1, 18.1)]);
const ELB: Pair<V3> = Pair([v(-7.0, 0.0, 19.3), v(6.1, 0.5, 15.2)]);
const WRI: Pair<V3> = Pair([v(-7.6, -2.0, 23.2), v(6.5, -3.4, 13.4)]);
const CHAIN_HAND: V3 = v(6.5, -4.9, 12.9);
const SWITCH_HAND: V3 = v(-7.7, -2.9, 24.6);
static SWITCH_AX: LazyLock<V3> = LazyLock::new(|| v(-0.12, 0.5, 0.86).unit());
const BONES: [(Pair<V3>, Pair<V3>, f64); 5] =
    [(HIP, KNEE, 0.9), (KNEE, HOCK, 1.0), (HOCK, FETL, 1.0), (SHO, ELB, 0.45), (ELB, WRI, 0.35)];
const PRINTS: [[f64; 2]; 3] = [[3.4, 6.6], [-3.6, 8.7], [6.6, 2.0]];
fn seg(a: V3, b: V3, r: f64) -> impl Prim {
    Ellipsoid((a + b) / 2.0, v(r, r, (b - a).len() * 0.5), along(b - a))
}

fn along(d: V3) -> M3 {
    let d = d.unit();
    let u = d.cross(if d[2].abs() > 0.5 { v(0.3, 1.0, 0.2) } else { v(0.0, 0.0, 1.0) }).unit();
    M3([u, d.cross(u), d])
}

fn body(f: &mut Field) {
    f.add(Ellipsoid(v(0.0, 1.1, 11.9), v(2.35, 1.75, 1.6), M3::ID), 0.3);
    f.add(Ellipsoid(v(0.0, 0.4, 13.9), v(2.0, 1.5, 2.0), rot(14.0, 0.0, 0.0)), 0.6);
    f.add(Ellipsoid(v(0.0, -0.4, 16.6), v(2.75, 1.85, 2.5), rot(28.0, 0.0, 0.0)), 0.7);
    f.add(Cone(v(-2.7, -0.6, 18.2), v(2.7, -0.7, 18.1), 1.15, 1.15), 0.7);
    f.add(limb(&[v(0.0, -0.5, 18.2), v(0.05, -1.9, 19.3), HEAD.p(v(0.0, 0.8, 0.2))], &[1.7, 1.45, 1.35], 5), 0.6);
    for s in [-1.0, 1.0] {
        // pectorals and abdominals, separated by grooves
        f.add(Ellipsoid(v(s * 1.2, -2.0, 16.9), v(1.35, 0.75, 1.0), rot(20.0, s * 14.0, s * 12.0)), 0.18);
        for (z, y, w) in [(15.2, -1.2, 0.74), (14.2, -0.95, 0.74), (13.2, -0.7, 0.7)] {
            f.add(Ellipsoid(v(s * 0.62, y, z), v(w, 0.5, 0.56), M3::ID), 0.22);
        }
        // legs
        let (hp, kn, hk, ft) = (HIP[s], KNEE[s], HOCK[s], FETL[s]);
        f.add(Cone(hp, kn, 1.75, 1.05), 0.6);
        f.add(seg(hp + v(s * 0.45, 0.4, 0.0), kn + v(0.0, 0.5, 0.4), 1.45), 0.5);
        f.add(Sphere(kn, 1.1), 0.3);
        f.add(Cone(kn, hk, 0.95, 0.62), 0.35);
        f.add(seg(kn + (hk - kn) * 0.02 + v(0.0, 0.25, -0.35), kn + (hk - kn) * 0.75, 0.95), 0.4);
        f.add(Sphere(hk + v(0.0, 0.15, 0.05), 0.72), 0.25);
        f.add(Cone(hk, ft, 0.62, 0.55), 0.25);
        f.add(Sphere(ft, 0.68), 0.2);
        // arms
        let (sh, el, wr) = (SHO[s], ELB[s], WRI[s]);
        f.add(Ellipsoid(sh + (el - sh).unit() * 0.35 + v(0.0, 0.0, 0.15), v(1.4, 1.35, 1.3), M3::ID), 0.5);
        f.add(Cone(sh, el, 0.95, 0.75), 0.4);
        f.add(seg(sh + (el - sh).unit() * 0.9, el - (el - sh).unit() * 0.3, 1.05), 0.3);
        f.add(Sphere(el, 0.8), 0.25);
        f.add(Cone(el, wr, 0.78, 0.56), 0.25);
        f.add(seg(el, el + (wr - el) * 0.75, 0.95), 0.3);
    }
}

fn hooves(cfg: &Cfg, f: &mut Field) {
    for s in [-1.0, 1.0] {
        let ft = FETL[s];
        let fw = v(s * 0.12, -1.0, 0.0).unit();
        let sd = v(-fw[1], fw[0], 0.0);
        for q in [-1.0, 1.0] {
            let a = ft + sd * q * 0.3 + fw * 0.15 - v(0.0, 0.0, 0.35);
            let b = v(ft[0], ft[1], 0.62) + sd * q * 0.48 + fw * 1.2;
            f.add(Cone(a, b, 0.5, 0.6), 0.03);
            f.add(Cone(v(ft[0], ft[1], 0.6) + sd * q * 0.42, b, 0.58, 0.58), 0.05);
        }
        if !cfg.fdm {
            for q in [-1.0, 1.0] {
                // dew claw
                f.add(Cone(ft - fw * 0.55 + sd * q * 0.35, ft - fw * 0.85 + sd * q * 0.4 - v(0.0, 0.0, 0.4), 0.32, 0.3), 0.05);
            }
        }
    }
}

/// Stranded locks on the body surface as it stands, combed along the nearest limb and hanging a little.
fn fur(cfg: &Cfg, f: &mut Field, rng: &mut Rng) -> Result<()> {
    let segs = [
        vec![(v(0.0, -1.2, 18.8), v(0.0, 1.2, 12.2), 0.0)],
        BONES.iter().copied().flat_map(|(a, b, w)| [-1.0, 1.0].into_iter().map(move |s| (a[s], b[s], w))).collect::<Vec<_>>(),
    ]
    .concat();
    const WIDTH: [f64; 11] = [2.0, 1.4, 1.4, 0.8, 0.8, 0.6, 0.6, 1.0, 1.0, 0.8, 0.8];
    let mut out = Vec::new();
    let gap = cfg.pick(0.72, 1.15);
    // the bone nearest to a point and the place along it; None where no hair grows
    let bone = |p: V3, n: V3| {
        let far = |i: usize| seg_dist(p, segs[i].0, segs[i].1) - WIDTH[i];
        let i = (0..segs.len()).min_by(|&i, &j| far(i).total_cmp(&far(j)))?;
        let (a, b, _) = segs[i];
        let t = ((p - a).dot(b - a) / (b - a).dot(b - a)).clamp(0.0, 1.0);
        if i == 0 {
            // bare chest and belly; nothing under the basket or the head
            if (n[1] < 0.15 && p[0].abs() < 2.55 && p[2] < 18.1) || (p - HEAD.c).len() < 2.3 {
                return None;
            }
        }
        if p[0].abs() < 2.45 && p[1] < 0.6 && (12.0 < p[2] && p[2] < 18.1) {
            return None;
        }
        if p[1] > 1.6 && p[0].abs() < 1.9 && p[2] > 12.6 {
            return None;
        }
        if (i >= 9 && t > 0.86)
            || (([5, 6].contains(&i) && t > 0.55) || (p - FETL[-1.0]).len() < 1.1 || (p - FETL[1.0]).len() < 1.1)
        {
            return None;
        }
        if (p[2] - 12.4).abs() < 0.75 && p[0].abs() < 2.7 && i < 3 {
            // belt line
            return None;
        }
        Some(i)
    };
    let skin = corners(&f.to_solid()?);
    let order = rng.permutation(skin.len());
    let mut kept = order.iter().map(|&i| skin[i]).collect::<Vec<_>>();
    kept.retain(|&p| bone(p, f.normal(p)).is_some());
    for p in thinned(&kept, gap) {
        let n = f.normal(p);
        let Some(i) = bone(p, n) else { continue };
        let (a, b, w) = segs[i];
        let down = v(0.0, 0.0, -1.0);
        let d = (b - a).unit() * w + down * (if i == 0 { 1.0 } else { 0.55 }) + rng.normal3(0.0, 1.0) * 0.13;
        let d = (d - n * d.dot(n)).unit();
        let mut ll = [1.9, 2.2, 2.2, 1.6, 1.6, 1.0, 1.0, 1.6, 1.6, 1.6, 1.6][i] * rng.uniform(0.8, 1.25);
        if [3, 4, 5, 6].contains(&i) && n[1] > 0.3 {
            ll *= 1.25; // feathering behind the shanks
        }
        out.push((p, n, d, ll));
    }
    let r = cfg.pick(0.31, 0.55);
    for (p, n, d, ll) in out.iter().copied() {
        let sd = n.cross(d);
        let c = sd * rng.uniform(-0.25, 0.25);
        let pp = vec![
            p - n * 0.3,
            p + d * ll * 0.35 + n * 0.16,
            p + d * ll * 0.7 + n * 0.2 + c * 0.5,
            p + d * ll + n * rng.uniform(0.05, 0.4) + c,
        ];
        for &q in cfg.choose(&[-1.0, 0.0, 1.0][..], &[0.0][..]) {
            let qq =
                pp.iter().copied().zip([0.22, 0.34, 0.24, 0.04].into_iter()).map(|(vvv, o)| vvv + sd * q * o).collect::<Vec<_>>();
            f.add(limb(&qq, &[r, r * 1.08, r, r * 0.95], 4), 0.04);
        }
    }
    Ok(())
}

fn seg_dist(p: V3, a: V3, b: V3) -> f64 {
    let t = ((p - a).dot(b - a) / (b - a).dot(b - a)).clamp(0.0, 1.0);
    (p - a - (b - a) * t).len()
}

fn head(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let hh = *HEAD;
    f.add(hh.ell(v(0.0, 0.2, 0.4), v(1.75, 1.95, 1.65), M3::ID), 0.4);
    f.add(hh.cone(v(0.0, -0.8, 0.15), v(0.0, -3.5, -0.75), 1.3, 0.82), 0.4); // muzzle
    f.add(hh.ell(v(0.0, -2.3, 0.35), v(0.6, 1.5, 0.45), rot(18.0, 0.0, 0.0)), 0.3); // bridge of the nose
    f.add(hh.cone(v(0.0, -0.4, -1.5), v(0.0, -2.65, -3.0), 0.95, 0.6), 0.3); // dropped jaw
    f.add(hh.ell(v(0.0, -3.85, -0.45), v(0.85, 0.5, 0.55), M3::ID), 0.12); // nose pad
    for s in [-1.0, 1.0] {
        f.add(hh.ell(v(s * 0.55, -3.7, -0.35), v(0.4, 0.45, 0.38), M3::ID), 0.1);
        if !cfg.fdm {
            f.sub(hh.ell(v(s * 0.5, -4.2, -0.38), v(0.2, 0.3, 0.13), rot(0.0, s * 30.0, 0.0)), 0.04);
        }
        f.add(hh.ell(v(s * 1.2, -0.95, -0.35), v(0.6, 0.95, 0.55), rot(20.0, 0.0, 0.0)), 0.25); // cheekbone
    }
    f.sub(hh.ell(v(0.0, -2.75, -1.72), v(1.6, 2.0, 0.66), rot(19.0, 0.0, 0.0)), 0.1); // gape
    for s in [-1.0, 1.0] {
        // curled lip, fangs, tusks
        f.add(
            limb(
                &[v(0.0, -3.95, -0.95), v(s * 0.7, -3.6, -1.0), v(s * 0.98, -2.5, -0.72), v(s * 1.18, -1.2, -0.95)]
                    .into_iter()
                    .map(|p| hh.p(p))
                    .collect::<Vec<_>>(),
                &[0.27, 0.3, 0.3, 0.27].into_iter().map(|q| cfg.pick(q, 0.5)).collect::<Vec<_>>(),
                6,
            ),
            0.1,
        );
        for &V3([y, x, ll]) in
            cfg.choose(&[v(-3.3, 0.72, 1.15), v(-2.6, 0.92, 0.65), v(-1.95, 1.0, 0.5)][..], &[v(-3.3, 0.66, 0.9)][..])
        {
            let z = -1.0 + 0.2 * (y + 3.4);
            f.add(hh.cone(v(s * x, y, z), v(s * x * 0.97, y - 0.08, z - ll), cfg.r_feature(0.3), cfg.pick(0.3, 0.52)), 0.03);
        }
        f.add(hh.cone(v(s * 0.5, -2.65, -2.75), v(s * 0.82, -3.05, -1.75), cfg.r_feature(0.31), cfg.pick(0.3, 0.52)), 0.04);
        // wrinkles across the muzzle
        if !cfg.fdm {
            for j in 0..3 {
                let y = -1.9 - 0.45 * j as f64;
                f.add(
                    limb(
                        &[
                            v(s * 0.15, y - 0.1, 0.62 - 0.16 * j as f64),
                            v(s * 0.6, y + 0.1, 0.42 - 0.17 * j as f64),
                            v(s * 0.95, y + 0.35, -0.1 - 0.14 * j as f64),
                        ]
                        .into_iter()
                        .map(|p| hh.p(p))
                        .collect::<Vec<_>>(),
                        &[0.17, 0.2, 0.15],
                        5,
                    ),
                    0.1,
                );
            }
        }
        // slanted eye under the brow
        let e = v(s * 0.92, -1.38, 0.72);
        f.sub(hh.sphere(e, 0.66), 0.1);
        f.add(hh.sphere(e + v(-s * 0.02, 0.06, 0.0), 0.52), 0.02);
        if !cfg.fdm {
            f.sub(hh.ell(e + v(s * 0.16, -0.44, -0.02), v(0.24, 0.2, 0.11), M3::ID), 0.02); // goat's slit pupil
        }
        f.add(
            limb(
                &[v(s * 0.12, -2.0, 0.82), v(s * 0.75, -1.85, 1.4), v(s * 1.45, -1.15, 1.8), v(s * 1.75, -0.4, 1.7)]
                    .into_iter()
                    .map(|p| hh.p(p))
                    .collect::<Vec<_>>(),
                &[0.32, 0.4, 0.38, 0.28].into_iter().map(|q| cfg.pick(q, 0.52)).collect::<Vec<_>>(),
                6,
            ),
            0.12,
        );
        f.add(
            limb(
                &[v(s * 0.5, -1.95, 0.35), v(s * 1.0, -1.72, 0.2), v(s * 1.5, -1.05, 0.5)]
                    .into_iter()
                    .map(|p| hh.p(p))
                    .collect::<Vec<_>>(),
                &vec![cfg.pick(0.17, 0.28); 3],
                5,
            ),
            0.08,
        );
        // drooping ear, cupped
        let r = rot(12.0, s * 118.0, s * 12.0);
        let c = v(s * 1.6, 0.1, 0.4);
        f.add(hh.ell(c + r * v(0.0, 0.0, 1.45), v(0.8, cfg.pick(0.42, 0.62), 1.65), r), 0.15);
        f.sub(hh.ell(c + r * v(0.0, -0.62, 1.5), v(0.42, cfg.pick(0.38, 0.2), 1.15), r), 0.08);
    }
    // tongue over the lower jaw, hanging clear of the chest and curling at the tip
    let tt = spline(
        &[
            v(0.0, -1.2, -1.9),
            v(0.0, -2.5, -2.3),
            v(0.1, -3.35, -2.8),
            v(0.25, -3.4, -3.9),
            v(0.5, -3.0, -4.9),
            v(0.8, -3.2, -5.7),
            v(1.05, -3.75, -6.0),
        ]
        .into_iter()
        .map(|p| hh.p(p))
        .collect::<Vec<_>>(),
        7,
    );
    let n = tt.len();
    let ww = linspace(0.0, 1.0, n).map(|t| interp(t, &[0.0, 0.4, 0.8, 1.0], &[0.6, 0.72, 0.62, 0.36])).collect::<Vec<_>>();
    for i in 0..n - 1 {
        let t = (tt[i + 1] - tt[i]).unit();
        let x = (hh.r.0[0] - t * t.dot(hh.r.0[0])).unit();
        f.add(
            Ellipsoid(
                (tt[i] + tt[i + 1]) / 2.0,
                v(ww[i].max(cfg.pick(0.0, 0.56)), cfg.pick(0.36, 0.55), 0.5),
                M3([x, t.cross(x), t]),
            ),
            0.08,
        );
    }
    // split beard and a mane between and behind the horns
    let r = cfg.pick(0.31, 0.55);
    for s in [-1.0, 1.0] {
        for (x, y, ll) in [(0.3, -2.3, 2.6), (0.6, -1.7, 2.3), (0.95, -1.0, 1.9), (1.2, -0.3, 1.8)] {
            let q = v(s * x, y, -2.75 + 0.6 * (y + 2.3).abs());
            for _ in 0..cfg.choose(3, 1) {
                let o = rng.normal3(0.0, 1.0) * 0.22;
                f.add(
                    limb(
                        &[
                            hh.p(q + v(0.0, 0.0, 0.4)),
                            hh.p(q + o + v(s * 0.15, 0.05, -ll * 0.4)),
                            hh.p(q + o * 0.6 + v(s * 0.35, 0.3, -ll * 0.75)),
                            hh.p(q + o * 0.2 + v(s * 0.3, 0.1, -ll)),
                        ],
                        &[r * 1.1, r * 1.1, r, r * 0.95],
                        5,
                    ),
                    0.05,
                );
            }
        }
    }
    for x in linspace(-1.5, 1.5, cfg.choose(8, 4)) {
        for (y0, z0, ll) in [(-0.9_f64, 1.75_f64, 2.4_f64), (0.6, 1.75, 2.6), (1.5, 0.9, 2.6), (1.8, 0.0, 2.6)] {
            let z = z0 - 0.28 * x * x;
            let q = v(x, y0, z);
            let d = v(x * 0.25, 1.0, 0.15 - 0.3 * y0.max(0.0)) + rng.normal3(0.0, 1.0) * 0.12;
            f.add(
                limb(
                    &[
                        hh.p(q - v(0.0, 0.3, 0.3)),
                        hh.p(q + d * ll * 0.35 + v(0.0, 0.0, 0.15)),
                        hh.p(q + d * ll * 0.7 - v(0.0, 0.0, 0.2)),
                        hh.p(q + d * ll - v(0.0, 0.0, 0.8)),
                    ],
                    &[r, r * 1.15, r * 1.05, r * 0.95],
                    5,
                ),
                0.05,
            );
        }
    }
    // ibex horns: knotted ridges on the front, smooth tip
    for s in [-1.0, 1.0] {
        let cc = spline(
            &[
                v(s * 0.8, -0.6, 1.2),
                v(s * 1.35, -0.6, 3.0),
                v(s * 2.3, 0.2, 5.0),
                v(s * 3.0, 2.0, 6.3),
                v(s * 3.6, 4.2, 6.1),
                v(s * 4.1, 5.6, 4.7),
                v(s * 4.6, 5.9, 3.3),
            ]
            .into_iter()
            .map(|p| hh.p(p))
            .collect::<Vec<_>>(),
            16,
        );
        let ll = [vec![0.0], cumsum(&cc.windows(2).map(|w| (w[1] - w[0]).len()).collect::<Vec<_>>())].concat();
        let rr = ll
            .iter()
            .map(|&l| {
                let u = l / ll[ll.len() - 1];
                let saw = modulo(l / cfg.pick(0.78, 1.1), 1.0);
                (1.05 * (1.0 - u).powf(0.62)).max(cfg.pick(0.31, 0.55))
                    * (1.0 + cfg.pick(0.17, 0.12) * (saw - 0.4) * ((0.86 - u) / 0.15).clamp(0.0, 1.0))
            })
            .collect::<Vec<_>>();
        for i in 0..cc.len() - 1 {
            f.add(Cone(cc[i], cc[i + 1], rr[i], rr[i + 1]), 0.0);
        }
        f.add(hh.ell(v(s * 0.85, -0.5, 1.45), v(1.15, 1.1, 0.5), rot(0.0, s * 15.0, 0.0)), 0.12); // burr
    }
}

/// Clawed fist closed round a shaft of radius rh through c; `palm` points from the shaft to the palm.
fn grip(cfg: &Cfg, f: &mut Field, c: V3, ax: V3, palm: V3, wr: V3, rh: f64, turn: f64) {
    let r = cfg.pick(0.33, 0.52);
    let palm = (palm - ax * palm.dot(ax)).unit();
    let b = ax.cross(palm) * turn;
    let pm = c + palm * (rh + 0.45);
    f.add(Ellipsoid(pm, v(0.55, 0.75, 1.15), M3([palm, ax.cross(palm), ax])), 0.15);
    f.add(Cone(wr, pm, 0.58, 0.6), 0.25);
    let pt = |o: f64, a: f64, x: f64| {
        let a = a.to_radians();
        c + ax * o + (palm * a.cos() + b * a.sin()) * (rh + r * 0.85 + x)
    };
    for &[o, k] in
        cfg.choose(&[[-0.95, -22.0], [-0.33, -4.0], [0.31, 8.0], [0.93, 0.0]][..], &[[-0.95, -15.0], [0.0, 0.0], [0.95, 0.0]][..])
    {
        let pp = vec![pt(o * 0.85, 15.0, 0.3), pt(o, 72.0 + k, 0.42), pt(o * 0.97, 150.0 + k, 0.3), pt(o * 0.9, 215.0 + k, 0.05)];
        for i in 0..3 {
            // straight phalanges between swollen joints
            f.add(Cone(pp[i], pp[i + 1], r * (1.08 - 0.06 * i as f64), r * (1.0 - 0.05 * i as f64)), 0.04);
            f.add(Sphere(pp[i + 1], r * (1.25 - 0.09 * i as f64)), 0.08);
        }
        f.add(
            limb(
                &[pp[3], pt(o * 0.9 - 0.1, 240.0 + k, 0.4), pt(o * 0.9 - 0.3, 256.0 + k, 0.95)],
                &[r * 0.95, cfg.pick(0.31, 0.52), cfg.pick(0.3, 0.52)],
                4,
            ),
            0.03,
        );
    }
    f.add(limb(&[pt(0.6, -20.0, 0.1), pt(1.25, -70.0, 0.1), pt(1.35, -130.0, 0.05)], &[r * 1.15, r * 1.1, r], 6), 0.06);
    f.add(limb(&[pt(1.35, -130.0, 0.05), pt(1.45, -165.0, 0.3)], &[r * 0.9, cfg.pick(0.3, 0.52)], 4), 0.03);
}

/// Bundle of birch twigs, bound above and below the fist, fanning and forking to the top.
fn switch(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let (c, ax) = (SWITCH_HAND, *SWITCH_AX);
    let rr = along(ax);
    let r = cfg.pick(0.31, 0.53);
    let n = cfg.choose(9, 5);
    f.add(Cone(c - ax * 1.9, c + ax * 2.4, 0.4, 0.45), 0.05);
    for i in 0..n {
        let a = 2.0 * PI * i as f64 / n as f64;
        let o = rr.0[0] * a.cos() + rr.0[1] * a.sin();
        let ll = rng.uniform(6.6, 8.6);
        let g = cfg.pick(0.34, 0.34);
        let sp = if i % 3 > 0 { rng.uniform(0.17, 0.27) } else { 0.06 };
        let pp = vec![
            c - ax * rng.uniform(2.0, 2.5) + o * g * 1.3,
            c + o * g,
            c + ax * 2.0 + o * g,
            c + ax * (2.0 + (ll - 2.0) * 0.5) + o * (g + ll * sp * 0.45),
            c + ax * ll + o * (g + ll * sp) + rng.normal3(0.0, 1.0) * 0.25,
        ];
        f.add(limb(&pp, &[r, r, r, r, r * 0.97], 6), 0.04);
        for &t in cfg.choose(&[0.45, 0.72][..], &[][..]) {
            // side twigs
            let q = pp[2] + (pp[4] - pp[2]) * t + (pp[3] - (pp[2] + pp[4]) / 2.0) * 4.0 * t * (1.0 - t);
            let d = (ax + o * 0.35 + rng.normal3(0.0, 1.0) * 0.5).unit();
            f.add(Cone(q, q + d * rng.uniform(1.1, 1.8), 0.3, 0.3), 0.05);
        }
    }
    for z in [1.75, 2.15, -1.55] {
        f.add(Ring(c + ax * z, ax.unit(), cfg.pick(0.72, 0.75), cfg.pick(0.25, 0.4)), 0.05);
    }
}

/// Oval chain link: axis d, straight part 2 * half long, `side` is across the opening, wire radius r.
fn link(f: &mut Field, c: V3, d: V3, side: V3, half: f64, w: f64, r: f64) {
    let (d, side) = (d.unit(), (side - d.unit() * side.dot(d.unit())).unit());
    let nn = d.cross(side);
    let fn_ = move |at: V3| {
        let p = vec![at[0] - c[0], at[1] - c[1], at[2] - c[2]];
        let [x, y, z] = [d, side, nn].map(|vv| p[0] * vv[0] + p[1] * vv[1] + p[2] * vv[2]);
        let q = ((x.abs() - half).max(0.0).powi(2) + y * y).sqrt() - w;
        (q * q + z * z).sqrt() - r
    };
    let e = half + w + r;
    f.add(Func(fn_, c - V3::splat(e), c + V3::splat(e)), 0.03);
}

fn chain(cfg: &Cfg, f: &mut Field, pp: &[V3], rng: &mut Rng) {
    let r = cfg.pick(0.31, 0.5);
    let (half, w) = (cfg.pick(0.42, 0.55), cfg.pick(0.52, 0.72));
    let pitch = 2.0 * half + 2.0 * w - r * 0.75;
    let cc = spline(pp, 14);
    let ll = [vec![0.0], cumsum(&cc.windows(2).map(|w| (w[1] - w[0]).len()).collect::<Vec<_>>())].concat();
    let at = |vv: f64| interp3(vv, &ll, &cc);
    for (i, vv) in arange(pitch / 2.0, ll[ll.len() - 1], pitch).collect::<Vec<_>>().into_iter().enumerate() {
        let (c, d) = (at(vv), at(vv + 0.2) - at(vv - 0.2));
        let u = along(d);
        let a = (90.0 * (i % 2) as f64 + 40.0 + rng.uniform(-10.0, 10.0)).to_radians();
        link(f, c, d, u.0[0] * a.cos() + u.0[1] * a.sin(), half, w, r);
    }
}

fn belt(cfg: &Cfg, f: &mut Field) {
    let c = v(0.0, 0.75, 12.45);
    let rr = vec![2.62, 2.05];
    let ring = |a: f64, x: f64, z: f64| c + v((rr[0] + x) * a.sin(), -(rr[1] + x) * a.cos(), z - 0.15 * a.cos());
    for a in linspace(0.0, 2.0 * PI, 40 + 1).take(40) {
        let b = Cuboid(
            ring(a, 0.0, 0.0),
            v(0.36, cfg.pick(0.3, 0.45), 0.62),
            0.1,
            rot(0.0, 0.0, (rr[1] * a.sin()).atan2(rr[0] * a.cos()).to_degrees()),
        );
        f.add(b, 0.05);
    }
    f.add(Cuboid(ring(0.0, 0.25, 0.0), v(0.8, 0.3, 0.8), 0.15, M3::ID), 0.03); // buckle
    f.sub(Cuboid(ring(0.0, 0.62, 0.0), v(0.45, 0.22, 0.45), 0.08, M3::ID), 0.03);
    for (a, s, _) in [(0.0_f64, 1.15_f64, 0.0_f64), (0.8, 1.0, 0.05), (-0.8, 1.0, 0.0), (1.55, 0.9, 0.1), (-1.55, 0.9, 0.1)] {
        // cowbells
        let q = ring(a, if a == 0.0 { 0.55 } else { 1.15 }, -0.55);
        f.add(Cone(ring(a, 0.0, 0.0), q, cfg.pick(0.32, 0.5), cfg.pick(0.32, 0.5)), 0.05); // its strap
        let lean = rot(-6.0, 0.0, a.to_degrees());
        let bb = Local { c: q, r: lean, s: s };
        f.add(Ring(bb.p(v(0.0, 0.0, 0.05)), (bb.r * v(1.0, 0.0, 0.0)).unit(), 0.36, cfg.pick(0.25, 0.4)), 0.04);
        let bell = move |at: V3| {
            let p = bb.r.inv(at - bb.c) / s;
            let g = ((-0.3 - p[2]) / 1.7).clamp(0.0, 1.0);
            let (w, d) = (0.55 + g * 0.42, 0.42 + g * 0.33);
            let e = (((p[0].abs() / w).powi(3) + (p[1].abs() / d).powi(3)).powf(1.0 / 3.0) - 1.0) * d;
            let rim = (-((p[2] + 1.85) / 0.16).powi(2)).exp() * 0.1;
            smax(e - rim, (p[2] + 1.15).abs() - 0.88, 0.12) * s * 0.85
        };
        f.add(Func(bell, bb.c - V3::splat(2.4 * s), bb.c + V3::splat(2.4 * s)), 0.03);
        if !cfg.fdm {
            f.add(bb.sphere(v(0.0, 0.0, -2.1), 0.34), 0.04); // clapper
        }
    }
}

fn basket(cfg: &Cfg, f: &mut Field) {
    let bb = *BASKET;
    let n = 8.0; // waves of the weave round the basket
    let row = cfg.pick(0.62, 1.05);
    let rad = |z: f64| 2.05 + 0.75 * (z / BH).clamp(0.0, 1.0).powf(0.8);
    let fn_ = move |at: V3| {
        let p = bb.r.inv(at - bb.c);
        let (x1, y1, z1) = (p[0], p[1], p[2]);
        let (r, a) = ((x1.powi(2) + y1.powi(2)).sqrt(), x1.atan2(y1));
        let j = (z1 / row).floor();
        let vv = (z1 / row - j - 0.5) * 2.0;
        let sg = if j % 2.0 == 0.0 { 1.0 } else { -1.0 };
        let weave = cfg.pick(0.17, 0.3) * (1.0 - vv * vv).max(0.0).sqrt() * (0.75 + 0.75 * sg * (a * n).cos());
        let out = r - (rad(z1) + weave - 0.12);
        let cup = (r - (rad(z1) - cfg.pick(0.75, 1.15))).max(BH - 1.3 - z1);
        smax(out, (z1 - BH / 2.0).abs() - BH / 2.0, 0.1).max(-cup) * 0.75
    };
    let e = 4.6;
    let ctr = bb.p(v(0.0, 0.0, BH / 2.0));
    f.add(Func(fn_, ctr - V3::splat(e), ctr + V3::splat(e)), 0.05);
    // plaited rim
    let th = linspace(0.0, 2.0 * PI, 90).collect::<Vec<_>>();
    for ph in [0.0, PI] {
        let pp = th
            .iter()
            .copied()
            .map(|t| {
                bb.p(v(
                    (rad(BH) - 0.12 + 0.2 * (11.0 * t + ph).cos()) * t.sin(),
                    (rad(BH) - 0.12 + 0.2 * (11.0 * t + ph).cos()) * t.cos(),
                    BH + 0.2 * (11.0 * t + ph).sin(),
                ))
            })
            .collect::<Vec<_>>();
        for (a, b) in pp.windows(2).map(|w| (w[0], w[1])) {
            f.add(Cone(a, b, cfg.pick(0.33, 0.46), cfg.pick(0.33, 0.46)), 0.03);
        }
    }
    // shoulder straps
    for s in [-1.0, 1.0] {
        let pp = vec![
            bb.p(v(s * 1.5, -1.6, 5.6)),
            v(s * 1.9, 0.4, 19.75),
            v(s * 1.95, -1.6, 19.35),
            v(s * 2.15, -2.65, 17.7),
            v(s * 2.45, -1.95, 15.6),
            v(s * 2.35, 0.2, 14.0),
            bb.p(v(s * 1.7, -0.9, 1.4)),
        ];
        let cc = spline(&pp, 24);
        for (a, b) in cc.windows(2).map(|w| (w[0], w[1])) {
            let q = (a + b) / 2.0;
            let o = q - v(0.0, 0.0, 16.2);
            let t = (b - a).unit();
            let o = (o - t * o.dot(t)).unit();
            f.add(Cuboid(q, v(0.52, cfg.pick(0.3, 0.5), (b - a).len() * 0.5 + 0.16), 0.12, M3([o.cross(t), o, t])), 0.05);
        }
    }
}

/// Caught child: head in a bobble hat over the rim, howling, both mittens on it, a scarf below.
fn child(cfg: &Cfg, f: &mut Field) {
    let top = BASKET.p(v(0.35, 0.55, BH));
    let hh = Local { c: top + v(0.0, 0.0, 1.55), r: rot(0.0, 0.0, 138.0) * rot(-6.0, 9.0, 0.0), s: 1.0 };
    f.add(Cone(top - v(0.0, 0.0, 1.8), top + v(0.0, 0.0, 0.4), 1.35, 0.95), 0.2);
    f.add(Ring(hh.p(v(0.0, 0.05, -1.25)), (hh.r * v(0.0, 0.1, 1.0)).unit(), 0.85, cfg.pick(0.38, 0.5)), 0.05); // scarf
    f.add(hh.ell(v(0.0, 0.0, 0.0), v(1.42, 1.38, 1.4), M3::ID), 0.1);
    f.add(hh.ell(v(0.0, -0.75, -0.45), v(1.05, 0.75, 0.8), M3::ID), 0.2); // cheeks and chin
    f.sub(hh.ell(v(0.0, -1.5, -0.6), v(0.46, 0.5, 0.4), M3::ID), 0.06); // open mouth
    f.add(hh.sphere(v(0.0, -1.5, 0.02), 0.27), 0.06); // nose
    for s in [-1.0, 1.0] {
        f.sub(hh.ell(v(s * 0.52, -1.3, 0.28), v(0.34, 0.3, 0.27), M3::ID), 0.06);
        if !cfg.fdm {
            f.add(hh.sphere(v(s * 0.52, -1.16, 0.26), 0.24), 0.02);
            // brow, raised in the middle
            f.add(
                limb(
                    &[hh.p(v(s * 0.2, -1.42, 0.68)), hh.p(v(s * 0.55, -1.36, 0.58)), hh.p(v(s * 0.9, -1.1, 0.4))],
                    &vec![0.15; 3],
                    4,
                ),
                0.05,
            );
        }
    }
    // knitted hat: ribbed cuff, slouching crown, bobble
    f.add(hh.ell(v(0.0, 0.2, 1.2), v(1.45, 1.42, 1.1), rot(-10.0, 0.0, 0.0)), 0.03);
    for i in 0..cfg.choose(15, 11) {
        let a = 2.0 * PI * i as f64 / cfg.pick(15.0, 11.0);
        let q = v(1.42 * a.sin(), 0.12 - 1.4 * a.cos(), 1.12 + 0.16 * a.cos());
        f.add(hh.cone(q - v(0.0, 0.0, 0.27), q + v(0.0, 0.0, 0.27), cfg.pick(0.31, 0.44), cfg.pick(0.31, 0.44)), 0.05);
    }
    f.add(hh.cone(v(0.0, 0.5, 1.9), v(0.3, 1.0, 2.7), 0.85, 0.5), 0.3);
    f.add(hh.sphere(v(0.4, 1.2, 3.05), 0.68), 0.05);
    // mittens on the rim
    for a in [8.0_f64, 92.0] {
        let t = a.to_radians();
        let o = v(t.sin(), t.cos(), 0.0);
        let pp = |r: f64, z: f64| BASKET.p(o * r + v(0.0, 0.0, BH + z));
        f.add(Cone(pp(1.5, -0.8), pp(2.35, 0.5), 0.55, 0.5), 0.1);
        f.add(Ring(pp(2.2, 0.45), (BASKET.r * (o + v(0.0, 0.0, 0.6))).unit(), 0.45, cfg.pick(0.2, 0.3)), 0.05);
        f.add(limb(&[pp(2.4, 0.5), pp(2.95, 0.4), pp(3.2, -0.35)], &[0.55, 0.58, 0.52], 5), 0.06);
        let sd = BASKET.r * v(o[1], -o[0], 0.0) * (if a < 50.0 { 1.0 } else { -1.0 });
        f.add(Cone(pp(2.6, 0.4), pp(2.9, 0.25) + sd * 0.7, 0.35, cfg.pick(0.33, 0.5)), 0.06); // thumb
    }
}

fn snow(seed: u64, rt: f64) -> impl Prim {
    let (n1, n2, n3) = (Noise2::new(5.2, seed), Noise2::new(1.9, seed + 1), Noise2::new(0.45, seed + 2));
    let drifts = [[-7.2, 5.2, 3.2, 2.4, 1.0], [7.6, 5.0, 2.4, 2.8, 0.8], [-0.5, -5.4, 3.5, 1.6, 0.35], [0.6, 7.8, 2.6, 1.6, 0.5]];
    let mut holes = Vec::new();
    for s in [-1.0, 1.0] {
        holes.push((FETL[s][0] + s * 0.05, FETL[s][1] - 0.6, 1.45));
    }
    let pp = PRINTS.iter().flat_map(|&[x, y]| [-1.0, 1.0].map(|q| [x + q * 0.42, y])).collect::<Vec<_>>();
    let fn_ = move |p: V3| {
        let (x, y) = (p[0], p[1]);
        let r = (x * x + y * y).sqrt();
        let mut t = 0.42 + 0.24 * n1.at(x, y) + 0.13 * n2.at(x, y) + 0.035 * n3.at(x, y);
        for [cx, cy, a, b, z] in drifts.iter() {
            t = t + z * (-((x - cx) / a).powi(2) - ((y - cy) / b).powi(2)).exp();
        }
        for (cx, cy, w) in holes.iter().copied() {
            // snow pushed up round the planted hooves
            let q = ((x - cx).powi(2) + ((y - cy) * 0.8).powi(2)).sqrt();
            t = t - 0.45 * (-(q / w).powi(4)).exp() + 0.3 * (-((q - w - 0.45) / 0.35).powi(2)).exp();
        }
        for [cx, cy] in pp.iter() {
            let q = (((x - cx) / 0.36).powi(2) + ((y - cy) / 0.85).powi(2)).sqrt();
            t = t - 0.5 / (1.0 + ((q - 1.0) * 7.0).exp()) + 0.12 * (-((q - 1.6) / 0.35).powi(2)).exp();
        }
        let t = t * ((rt - r) / 1.3).clamp(0.0, 1.0).powf(0.5);
        (p[2] - t).max(-0.6 - p[2]).max((p[0] * p[0] + p[1] * p[1]).sqrt() - rt) * 0.8
    };
    Func(fn_, v(-rt, -rt, -0.7), v(rt, rt, 2.6))
}

fn sledge(cfg: &Cfg, f: &mut Field) {
    let ss = Local { c: v(-5.9, -5.7, 0.45), r: rot(0.0, -4.0, -38.0) * rot(-5.0, 0.0, 0.0), s: 1.0 };
    let rr = cfg.pick(0.34, 0.52);
    for s in [-1.0, 1.0] {
        let x = s * 1.15;
        f.add(
            limb(
                &[v(x, 2.9, 0.1), v(x, 0.0, 0.05), v(x, -2.0, 0.15), v(x, -2.95, 0.8), v(x, -2.85, 1.7), v(x, -2.2, 1.85)]
                    .into_iter()
                    .map(|p| ss.p(p))
                    .collect::<Vec<_>>(),
                &vec![rr; 6],
                7,
            ),
            0.04,
        );
        for y in [-1.3, 1.7] {
            f.add(ss.cone(v(x, y, 0.1), v(x * 0.9, y, 1.3), cfg.pick(0.33, 0.52), cfg.pick(0.33, 0.52)), 0.06);
        }
    }
    for y in [-1.3, 1.7] {
        f.add(ss.cuboid(v(0.0, y, 1.15), v(1.35, 0.33, cfg.pick(0.32, 0.5)), 0.08, M3::ID), 0.04);
    }
    for (x, a, b) in [(-0.95, -1.95, 2.5), (0.0, -2.1, 2.7), (0.95, -1.9, 2.3)] {
        // slats
        f.add(ss.cuboid(v(x, (a + b) / 2.0, 1.6), v(0.38, (b - a) / 2.0, cfg.pick(0.31, 0.5)), 0.08, M3::ID), 0.02);
        if !cfg.fdm {
            for y in [-1.3, 1.7] {
                f.add(ss.sphere(v(x, y, 1.9), 0.17), 0.02);
            }
        }
    }
    f.add(ss.cone(v(-1.15, -2.25, 1.85), v(1.15, -2.25, 1.85), rr, rr), 0.05);
    f.add(ss.ell(v(0.1, 0.9, 1.85), v(1.25, 1.35, 0.5), M3::ID), 0.25); // snow settled on the seat
}

fn boot(cfg: &Cfg, f: &mut Field) {
    let bb = Local { c: v(1.3, -8.3, 0.4), r: rot(0.0, 5.0, 52.0), s: 1.15 };
    f.add(bb.cone(v(0.0, 0.6, 0.7), v(0.0, 0.75, 1.9), 0.8, 0.92), 0.1);
    f.add(bb.ell(v(0.0, -0.75, 0.42), v(0.8, 1.15, 0.72), M3::ID), 0.3);
    f.add(bb.cuboid(v(0.0, -0.25, 0.0), v(0.8, 1.6, 0.24), 0.18, M3::ID), 0.03); // sole
    f.add(bb.cuboid(v(0.0, 0.95, -0.15), v(0.72, 0.5, 0.3), 0.12, M3::ID), 0.03); // heel
    // turned-down cuff
    f.add(Ring(bb.p(v(0.0, 0.75, 2.05)), (bb.r * v(0.0, 0.08, 1.0)).unit(), 0.82, cfg.pick(0.36, 0.44)), 0.05);
    f.sub(bb.sphere(v(0.0, 0.75, 2.6), 0.62), 0.05);
    for &V3([x, y, ll]) in cfg.choose(&[v(-0.3, 0.5, 2.1), v(0.35, 0.7, 2.6), v(0.0, 1.15, 1.8)][..], &[v(0.0, 0.75, 2.0)][..]) {
        // birch twigs in place of a present
        f.add(
            bb.cone(
                v(x * 0.5, 0.75, 1.4),
                v(x * 2.2, 0.75 + (y - 0.75) * 2.4, 1.6 + ll),
                cfg.pick(0.31, 0.5),
                cfg.pick(0.31, 0.5),
            ),
            0.04,
        );
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1206;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.085, 0.09));
    let hb = cfg.vox(0.1);
    let mut rng = Rng::new(seed);
    let rt = r_top - 0.2;
    let mut f = Field::new(v(-11.6, -11.6, -0.7), v(11.6, 11.6, 35.5), h);
    body(&mut f);
    if !cfg.fdm {
        // veins and coarse skin on the bare parts
        let coarse = Noise3::new(0.45, seed + 7);
        f.ripple(0.3, |p| 0.04 * coarse.at(p));
    }
    hooves(cfg, &mut f);
    fur(cfg, &mut f, &mut rng)?;
    basket(cfg, &mut f);
    belt(cfg, &mut f);
    child(cfg, &mut f);
    head(cfg, &mut f, &mut rng);
    grip(cfg, &mut f, SWITCH_HAND, *SWITCH_AX, WRI[-1.0] - SWITCH_HAND + v(-0.4, 0.8, 0.0), WRI[-1.0], 0.6, -1.0);
    switch(cfg, &mut f, &mut rng);
    let ax = v(0.05, 0.12, 1.0).unit();
    grip(cfg, &mut f, CHAIN_HAND, ax, WRI[1.0] - CHAIN_HAND, WRI[1.0], 0.5, 1.0);
    let c = CHAIN_HAND;
    f.add(Cone(c - ax * 0.9, c + ax * 0.9, 0.55, 0.55), 0.05); // the chain, bunched in the fist
    chain(
        cfg,
        &mut f,
        &[c - ax * 0.9, v(6.7, -5.2, 7.5), v(6.75, -5.3, 2.6), v(6.3, -5.9, 0.9), v(5.2, -7.6, 0.75), v(3.9, -8.2, 0.75)],
        &mut rng,
    );
    chain(
        cfg,
        &mut f,
        &[
            c + ax * 0.9,
            c + v(0.45, -0.3, 1.55),
            c + v(1.15, -0.55, 1.6),
            c + v(1.6, -0.7, 0.4),
            c + v(1.6, -0.7, -1.2),
            c + v(1.6, -0.7, -2.6),
        ],
        &mut rng,
    );
    let mut g = Field::new(v(-r_top, -r_top, -0.7), v(r_top, r_top, 7.0), hb);
    g.add(snow(seed, rt), 0.0);
    sledge(cfg, &mut g);
    boot(cfg, &mut g);
    let head_top = HEAD.p(v(0.0, 0.2, 2.05))[2];
    f.fill_voids();
    let slim = |m: manifold_csg::Manifold| if cfg.draft { m } else { m.simplify(0.01) };
    let m = [&mut f, &mut g].map(|f| {
        f.within(rt);
        f.floor(-0.6);
        f.to_solid().map(slim)
    });
    let [m, ground] = m;
    let m = bevel_base(diam, cfg).union(&m?.union(&ground?).translate(0.0, 0.0, hh));
    let m = largest(m);
    figure(m, &[("head_top", head_top)])
}

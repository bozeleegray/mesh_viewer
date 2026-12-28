//! Cat-sìth, Medium, 25 mm base: the fairy cat of Scottish folklore (and of the Irish, as the cat sídhe), a
//! black cat as large as a dog with one white spot on its breast. It was said to steal the soul of a corpse before the
//! gods could claim it, so the dead were watched night and day (the Feill Fadalach) until burial, with music and games
//! to keep the cat's mind off its errand; on Samhain a saucer of milk left by the door earned its blessing. Here the
//! watchers have fled: it stands on the breast of the dead, back arched and every hair on end, drawing the soul out of
//! the open mouth.
use crate::bases::base_dims;
use crate::bases::{Style, textured_base};
use crate::figure;
use crate::geom::{M3, V3, linspace, rot, v};
use crate::kits::common::arange;
use crate::kits::loft;
use crate::kits::loft::Loft;
use crate::kits::loft::Row;
use crate::kits::loft::Station;
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Local, Prim, Sphere};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;

const TURN: f64 = -35.0;
const KIST: V3 = v(3.2, 9.7, 2.5);
const BODY: f64 = KIST.0[2] + 1.75;
/// Cat's head in the frame L (x its left, -y the muzzle), hissing.
fn head(cfg: &Cfg, f: &mut Field, ll: &Local) {
    let up = ll.r.0[2];
    let row = |y: f64, z: f64, w: f64, a: f64, b: f64| (ll.p(v(0.0, y, z)), w * ll.s, a * ll.s, b * ll.s);
    f.add(
        Loft::new(
            &[
                row(1.4, -0.1, 1.15, 1.0, 1.1),
                row(0.2, 0.05, 1.65, 1.3, 1.3),
                row(-0.8, 0.0, 1.5, 1.12, 0.9),
                row(-1.45, -0.12, 1.1, 0.82, 0.5),
                row(-2.05, -0.22, 0.88, 0.58, 0.42),
            ],
            up,
            20,
        ),
        0.5,
    );
    // jaw
    f.add(
        Loft::new(&[row(0.0, -1.0, 1.2, 0.5, 0.6), row(-0.8, -1.75, 0.92, 0.3, 0.5), row(-1.6, -2.4, 0.66, 0.27, 0.42)], up, 12),
        0.25,
    );
    // gape
    f.sub(
        Loft::new(
            &[
                row(-0.7, -0.95, 0.65, 0.28, 0.35),
                row(-1.5, -1.3, 0.7, 0.5, 0.55),
                row(-2.4, -1.65, 0.72, 0.72, 0.75),
                row(-3.4, -1.9, 0.75, 0.85, 0.9),
            ],
            up,
            14,
        ),
        0.1,
    );
    let [t0, t1] = cfg.choose([0.24, 0.34], [0.42, 0.5]);
    // tongue
    f.add(
        Loft::new(
            &[row(-0.7, -1.5, 0.42, 0.24, 0.35), row(-1.4, -1.9, 0.46, 0.26, 0.4), row(-2.05, -2.0, 0.36, 0.26, 0.28)],
            up,
            9,
        ),
        0.08,
    );
    for sx in [-1.0, 1.0] {
        f.add(ll.ell(v(sx * 1.15, -0.35, -0.55), v(0.65, 0.85, 0.85), M3::ID), 0.35); // cheek
        f.add(ll.ell(v(sx * 0.46, -1.98, -0.35), v(0.6, 0.5, 0.48), M3::ID), 0.15); // whisker pad
        f.add(ll.cone(v(sx * 0.52, -2.1, -0.6), v(sx * 0.56, -2.15, -1.25), t1 - 0.02, t0), 0.05); // fangs
        f.add(ll.cone(v(sx * 0.42, -1.7, -2.2), v(sx * 0.48, -1.9, -1.45), t1, t0), 0.05);
        for j in 0..2 {
            // snarl creases beside the nose
            f.sub(
                loft::cord(
                    &[
                        ll.p(v(sx * 0.25, -1.75 + 0.42 * j as f64, 0.52 + 0.17 * j as f64)),
                        ll.p(v(sx * 0.6, -1.85 + 0.42 * j as f64, 0.3 + 0.17 * j as f64)),
                        ll.p(v(sx * 0.9, -1.75 + 0.4 * j as f64, -0.05)),
                    ],
                    &[0.08, 0.12, 0.07],
                ),
                0.1,
            );
        }
        // large slanted eye under an angry brow
        let e = v(sx * 0.78, -1.12, 0.45);
        f.sub(ll.ell(e + v(sx * 0.08, -0.12, 0.0), v(0.68, 0.55, 0.5), rot(0.0, -sx * 22.0, 0.0)), 0.15);
        f.add(ll.ell(e + v(sx * 0.06, -0.12, -0.04), v(0.45, 0.42, 0.34), rot(0.0, -sx * 22.0, 0.0)), 0.02);
        let a = v(sx * 0.45, -0.9, 0.12).unit();
        f.sub(ll.cone(e + a * 0.62 + v(0.0, 0.0, 0.2), e + a * 0.62 - v(0.0, 0.0, 0.2), 0.13, 0.13), 0.04); // slit pupil
        f.add(
            loft::cord(
                &[v(-sx * 0.52, -0.36, 0.12), v(-sx * 0.05, -0.26, 0.5), v(sx * 0.48, 0.08, 0.68), v(sx * 0.66, 0.5, 0.6)]
                    .into_iter()
                    .map(|q| ll.p(e + q))
                    .collect::<Vec<_>>(),
                &[0.2, 0.28, 0.29, 0.26],
            ),
            0.14,
        );
        // ears flattened sideways and back
        let (b, tip) = (v(sx * 1.0, 0.25, 0.85), v(sx * 2.75, 1.0, 1.35));
        let (ax, op) = ((tip - b).unit(), v(sx * 0.35, -1.0, 0.45).unit());
        let op = (op - ax * op.dot(ax)).unit();
        let (wd, ln) = (ax.cross(op), (tip - b).len());
        let th = cfg.pick(0.34, 0.54);
        f.add(
            Loft::new(
                &[[-0.1, 0.85], [0.25, 0.92], [0.6, 0.66], [1.0, th.max(0.3)]]
                    .into_iter()
                    .map(|[t, w]| (ll.p(b + ax * ln * t), th * ll.s, w * ll.s, w * ll.s))
                    .collect::<Vec<_>>(),
                ll.r * wd,
                12,
            )
            .blade(0.0),
            0.15,
        );
        f.sub(
            Loft::new(
                &[[0.15, 0.5], [0.4, 0.52], [0.8, 0.28]]
                    .into_iter()
                    .map(|[t, w]| (ll.p(b + ax * ln * t + op * (th + 0.24)), 0.27, w, w))
                    .collect::<Vec<_>>(),
                ll.r * wd,
                8,
            )
            .blade(0.0),
            0.08,
        );
        // cheek ruff and crown
        for (q, d, l, w) in [
            (v(1.5, -0.35, 0.0), v(0.7, 1.0, 0.0), 1.5, 0.42),
            (v(1.55, -0.45, -0.6), v(0.75, 1.0, -0.35), 1.7, 0.45),
            (v(1.35, -0.5, -1.15), v(0.6, 1.0, -0.8), 1.6, 0.42),
            (v(0.95, -0.7, -1.65), v(0.35, 1.0, -1.0), 1.4, 0.38),
            (v(0.35, -0.3, 1.2), v(0.1, 1.0, 0.45), 1.4, 0.4),
            (v(0.6, 0.6, 1.15), v(0.2, 1.0, 0.6), 1.5, 0.42),
        ] {
            let (q, d) = (ll.p(v(sx * q[0], q[1], q[2])), ll.r * v(sx * d[0], d[1], d[2]).unit());
            let o = (q - ll.p(v(0.0, -0.1, -0.2))).unit();
            f.add(loft::thin_lock(cfg, q - o * 0.12, d, l, w, d.cross(o), d - o * 0.1, 0.27, 7, 0.05 * sx), 0.1);
        }
    }
    f.add(ll.ell(v(0.0, -2.4, 0.05), v(0.42, 0.3, 0.27), M3::ID), 0.06); // nose
    f.sub(ll.cone(v(0.0, -2.68, -0.18), v(0.0, -2.45, -0.6), 0.09, 0.09), 0.04);
}

/// Paw flat on the shroud, claws hooked into it.
fn paw(cfg: &Cfg, f: &mut Field, c: V3, s: f64) {
    f.add(Ellipsoid(c + v(0.0, -0.1, 0.0), v(0.78 * s, 0.95 * s, 0.55 * s), M3::ID), 0.25);
    for (i, x) in [-0.58, -0.2, 0.2, 0.58].into_iter().enumerate() {
        let t = c + v(x, if [1, 2].contains(&i) { -0.8 } else { -0.6 }, -0.08) * s;
        f.add(Ellipsoid(t, v(0.25 * s, 0.42 * s, 0.36 * s), M3::ID), 0.06);
        f.add(
            Cone(t + v(0.0, -0.25, 0.05) * s, t + v(x * 0.2, -0.68, -0.28) * s, cfg.pick(0.31, 0.4), cfg.pick(0.28, 0.36)),
            0.04,
        );
    }
}

fn cat(cfg: &Cfg, f: &mut Field, g: f64, rng: &mut Rng) -> Local {
    let down = v(0.0, 0.0, -1.0);
    let trunk = Loft::new(
        &[
            (v(0.0, 4.9, g + 5.6), 1.2, 1.1, 1.3),
            (v(0.0, 4.0, g + 7.0), 1.75, 1.35, 1.8),
            (v(0.0, 2.5, g + 9.1), 1.7, 1.3, 1.75),
            (v(0.0, 0.6, g + 10.5), 1.55, 1.3, 1.6),
            (v(0.0, -1.3, g + 9.6), 1.65, 1.35, 1.8),
            (v(0.0, -2.9, g + 7.7), 1.75, 1.4, 1.9),
            (v(0.1, -4.0, g + 7.3), 1.35, 1.25, 1.55),
            (v(0.3, -4.9, g + 7.6), 1.2, 1.1, 1.2),
        ],
        v(0.0, 0.15, 1.0),
        34,
    );
    f.add(&trunk, 0.0);
    f.add(Ellipsoid(v(0.0, -3.3, g + 6.0), v(1.35, 1.25, 1.6), M3::ID), 0.6); // breast
    let mut limbs = Vec::new();
    for sx in [-1.0, 1.0] {
        let lead = if sx > 0.0 { -0.45 } else { 0.25 };
        let (sh, el, wr) = (v(sx * 1.3, -2.5, g + 6.8), v(sx * 1.5, -1.7, g + 4.4), v(sx * 1.3, -2.5 + lead, g + 1.6));
        let ft = v(sx * 1.3, -2.85 + lead, g + 0.35);
        f.add(loft::muscle(v(sx * 0.9, -1.6, g + 9.1), sh + v(0.0, 0.0, -0.3), 0.75, 1.3, 0.6), 0.4);
        f.add(loft::muscle(sh, el, 1.05, 1.35, 0.75), 0.45);
        f.add(Cone(el, wr, 0.86, 0.6), 0.3);
        f.add(Cone(wr, ft, 0.6, 0.62), 0.2);
        paw(cfg, f, ft, 1.0);
        let (hip, kn) = (v(sx * 1.25, 3.7, g + 6.5), v(sx * 1.65, 2.1 + 0.4 * lead, g + 4.4));
        let (hk, an) = (v(sx * 1.45, 4.5 + 0.5 * lead, g + 2.3), v(sx * 1.4, 3.8 + 0.5 * lead, g + 0.4));
        f.add(loft::muscle(hip, kn, 1.2, 1.75, 0.72), 0.5);
        f.add(Cone(kn, hk, 0.95, 0.58), 0.35);
        f.add(loft::muscle(kn, hk, 0.75, 1.0, 0.5), 0.3);
        f.add(Cone(hk, an, 0.56, 0.6), 0.2);
        paw(cfg, f, an + v(0.0, -0.2, 0.0), 0.98);
        limbs.push((
            sx,
            [
                (hip, kn, 1.2, 0.95, 5.0, 1.6),
                (kn, hk, 0.85, 0.6, 4.0, 1.15),
                (sh, el, 1.1, 0.8, 4.0, 1.4),
                (el, wr, 0.75, 0.6, 4.0, 1.05),
            ],
        ));
    }
    let tl = Loft::new(
        &[
            (v(0.0, 4.6, g + 6.6), 0.85, 0.85, 0.85),
            (v(0.3, 5.7, g + 7.9), 0.95, 0.95, 0.95),
            (v(1.2, 6.5, g + 10.4), 1.15, 1.15, 1.15),
            (v(1.4, 6.3, g + 13.2), 1.1, 1.1, 1.1),
            (v(0.4, 5.4, g + 15.4), 0.9, 0.9, 0.9),
            (v(-0.9, 4.5, g + 16.3), 0.62, 0.62, 0.62),
            (v(-1.8, 4.0, g + 16.0), 0.4, 0.4, 0.4),
        ],
        v(1.0, 0.3, 0.0),
        36,
    );
    f.add(&tl, 0.5);
    let sleek = f.clone(); // the body before the coat
    // flanks: locks hanging down and back, lifting toward the spine
    for (i, t) in linspace(0.9, 0.08, 15).enumerate() {
        for a in arange(34.0, 165.0, 22.0).collect::<Vec<_>>() {
            for sx in [-1.0, 1.0] {
                let a1 = a + (if i % 2 == 1 { 11.0 } else { 0.0 }) + rng.uniform(-4.0, 4.0);
                let Station { c, t: tt, .. } = trunk.station(t);
                let p = trunk.surf(t, a1.min(172.0), sx, 0.0);
                let o = (p - c).unit();
                let q = sleek.surface_point(c, o, 3.6);
                let q = q.map_or(p, |q| q);
                let rise = a1.to_radians().cos().max(0.0);
                let d = (-tt * 0.7 + o * (0.18 + 0.75 * rise) + down * 0.9 * (1.0 - rise)).unit();
                f.add(
                    loft::thin_lock(
                        cfg,
                        q - o * 0.18,
                        d,
                        1.75 * rng.uniform(0.8, 1.2),
                        0.48 * rng.uniform(0.85, 1.15),
                        d.cross(o),
                        (-tt * 0.8 + down * (1.0 - rise) - o * 0.12 * (1.0 - rise)).unit(),
                        0.28,
                        7,
                        0.06 * (if i % 2 == 1 { 1.0 } else { -1.0 }),
                    ),
                    0.1,
                );
            }
        }
    }
    // legs
    for (sx, segs) in limbs.iter().copied() {
        for (a, b, r0, r1, n, ln) in segs.iter().copied() {
            let w = (b - a).unit();
            let u = w.cross(v(1.0, 0.0, 0.0)).unit();
            let vv = u.cross(w);
            for i in 0..n as usize {
                let t = (i as f64 + 0.4) / n;
                for j in 0..8 {
                    let q = 2.0 * PI * (j as f64 + 0.5 * (i % 2) as f64) / 8.0;
                    let o = u * q.cos() + vv * q.sin();
                    if (o[0] * sx) < -0.4 {
                        continue;
                    }
                    let c = a + (b - a) * t;
                    let p = sleek.surface_point(c, o, 2.4);
                    let p = p.map_or(c + o * (r0 + (r1 - r0) * t), |p| p);
                    let d = (w + o * 0.2 + v(0.0, 0.25, 0.0)).unit();
                    f.add(
                        loft::thin_lock(
                            cfg,
                            p - o * 0.15,
                            d,
                            ln * rng.uniform(0.8, 1.2),
                            0.4,
                            d.cross(o),
                            (w + down * 0.4).unit(),
                            0.26,
                            6,
                            0.05,
                        ),
                        0.1,
                    );
                }
            }
        }
    }
    // bottle-brush tail
    for (i, t) in linspace(0.08, 0.95, 21).enumerate() {
        let Station { c, t: tt, u: uu, s: ss, r } = tl.station(t);
        for j in 0..7 {
            let q = 2.0 * PI * (j as f64 + 0.5 * (i % 2) as f64) / 7.0;
            let o = uu * q.cos() + ss * q.sin();
            let d = (tt * 0.8 + o * 0.75).unit();
            f.add(
                loft::thin_lock(
                    cfg,
                    c + o * (r[0] - 0.2),
                    d,
                    (1.0 + 0.75 * r[0]) * rng.uniform(0.85, 1.15),
                    0.42,
                    d.cross(o),
                    (tt + o * 0.35).unit(),
                    0.29,
                    6,
                    0.04,
                ),
                0.12,
            );
        }
    }
    let Station { c, t: tt, .. } = tl.station(1.0);
    f.add(loft::thin_lock(cfg, c - tt * 0.3, tt, 1.3, 0.42, v(0.0, 0.0, 1.0), tt, 0.36, 6, 0.1), 0.1);
    // crest standing along the spine
    for (i, t) in linspace(0.93, 0.06, 27).enumerate() {
        let Station { c, t: tt, u: uu, s: ss, r } = trunk.station(t);
        for off in (if i % 2 == 1 { [-0.28, 0.75] } else { [-0.75, 0.28] }).iter().copied() {
            let o = (uu + ss * off).unit();
            let ln = (1.5 + 0.75 * (PI * t).sin()) * (1.0 - 0.25 * off.abs());
            f.add(
                loft::thin_lock(
                    cfg,
                    c + o * (r[1] - 0.3),
                    (o - tt * 0.45).unit(),
                    ln * rng.uniform(0.88, 1.12),
                    0.55,
                    tt,
                    (-tt * 0.7 + o * 0.7).unit(),
                    0.36,
                    8,
                    0.0,
                ),
                0.16,
            );
        }
    }
    // the white spot: a bib of broad smooth locks
    f.add(Ellipsoid(v(0.05, -4.35, g + 6.1), v(1.1, 0.55, 1.45), rot(-12.0, 0.0, 0.0)), 0.2);
    for (z, xs) in [(6.9, vec![-0.6, 0.0, 0.6]), (6.1, vec![-0.75, -0.25, 0.3, 0.8]), (5.3, vec![-0.45, 0.05, 0.5])] {
        for x in xs {
            if let Some(p) = f.surface_point(v(x, -3.0, g + z), v(0.0, -1.0, 0.0), 4.0) {
                f.add(
                    loft::thin_lock(
                        cfg,
                        p + v(0.0, 0.12, 0.2),
                        v(x * 0.25, -0.35, -1.0),
                        1.35,
                        0.48,
                        v(1.0, 0.0, 0.0),
                        v(0.0, 0.15, -1.0),
                        0.3,
                        7,
                        0.0,
                    ),
                    0.06,
                );
            }
        }
    }
    let hl = Local { c: v(0.65, -5.55, g + 8.0), r: rot(0.0, 0.0, 40.0) * rot(12.0, 0.0, 0.0) * rot(0.0, -6.0, 0.0), s: 1.08 };
    head(cfg, f, &hl);
    hl
}

/// Round plate, half thickness t, with softened edges.
fn disc(c: V3, ax: V3, r: f64, t: f64, rr: f64) -> impl Prim {
    let (c, ax) = (c, ax.unit());
    let fn_ = move |p: V3| {
        let d = vec![p[0] - c[0], p[1] - c[1], p[2] - c[2]];
        let u = (0..3).map(|k| d[k] * ax[k]).sum::<f64>();
        let q = (d.iter().copied().map(|vv| vv * vv).sum::<f64>() - u * u).max(0.0).sqrt();
        let (a, b) = (q - r + rr, u.abs() - t + rr);
        a.max(0.0).hypot(b.max(0.0)) + a.max(b).min(0.0) - rr
    };
    Func(fn_, c - V3::splat(r) - V3::splat(t), c + V3::splat(r) + V3::splat(t))
}

/// Panelled chest with iron straps, and the winding sheet hanging over its sides.
fn kist(cfg: &Cfg, f: &mut Field, hh: f64, seed: u64) {
    let V3([w, l, h]) = KIST;
    let (n1, n2) = (Noise3::new(0.5, seed), Noise3::new(1.7, seed + 1));
    let grain = move |p: V3| {
        let d = (p[0].abs() - w + 0.3).max(p[1].abs() - l + 0.3).max((p[2] - hh - h / 2.0 + 0.2).abs() - h / 2.0 - 0.2);
        d + 0.07 * n1.at(v(p[0] * 1.3, p[1] * 0.12, p[2] * 1.3)) + 0.04 * n2.at(v(p[0], p[1] * 0.3, p[2]))
    };
    f.add(Func(grain, v(-w, -l, hh - 0.6), v(w, l, hh + h)), 0.0);
    f.add(Cuboid(v(0.0, 0.0, hh + h - 0.35), v(w, l, 0.35), 0.12, M3::ID), 0.08); // lid
    f.add(Cuboid(v(0.0, 0.0, hh + 0.2), v(w, l, 0.35), 0.12, M3::ID), 0.08); // plinth
    for sx in [-1.0, 1.0] {
        for y in [-8.6, 8.6] {
            // iron straps
            f.add(Cuboid(v(sx * (w - 0.1), y, hh + h / 2.0), v(0.3, 0.5, h / 2.0 + 0.12), 0.1, M3::ID), 0.04);
            if !cfg.fdm {
                for z in [0.75, 1.55] {
                    f.add(Sphere(v(sx * (w + 0.2), y, hh + z), 0.22), 0.05);
                }
            }
        }
    }
    for sy in [-1.0, 1.0] {
        // rope handles on the ends
        f.add(
            loft::cord(
                &[
                    v(-1.2, sy * (l - 0.35), hh + 1.55),
                    v(-0.8, sy * (l + 0.05), hh + 0.95),
                    v(0.0, sy * (l + 0.1), hh + 0.75),
                    v(0.8, sy * (l + 0.05), hh + 0.95),
                    v(1.2, sy * (l - 0.35), hh + 1.55),
                ],
                &vec![cfg.pick(0.32, 0.5); 5],
            ),
            0.08,
        );
    }
    let sheet = move |p: V3| {
        let sg = if p[0] > 0.0 { 1.0 } else { -1.0 };
        let low = ((hh + h - p[2]) / h).clamp(0.0, 1.0);
        let fold = (p[1] * 2.7 + 0.8 * (p[1] * 0.9 + sg).sin()).sin() * 0.6 + 0.4 * (p[1] * 4.4 + 2.0 * sg).sin();
        let th = 0.36 + low * (0.3 + 0.42 * fold);
        let hem = hh + 0.75 + 0.35 * (p[1] * 0.75 + 1.5 * sg).sin() - 0.12 * fold;
        let side = (p[0].abs() - w - th).max(w - 0.6 - p[0].abs());
        let d = side.max((hem - p[2]).max(p[2] - (hh + h + 0.32 + 0.06 * fold)));
        let top = (p[0].abs() - w - 0.36).max((p[2] - hh - h).abs() - 0.3 - 0.07 * fold);
        d.min(top).max((p[1] + 0.1).abs() - 7.55 - 0.15 * (3.0 * p[2]).sin()) * 0.8
    };
    f.add(Func(sheet, v(-w - 1.0, -8.0, hh), v(w + 1.0, 8.0, hh + h + 0.6)), 0.12);
}

/// The dead under the cat: wrapped to the neck, face bare, mouth fallen open. Returns the mouth.
fn corpse(cfg: &Cfg, f: &mut Field, hh: f64) -> V3 {
    let z = hh + KIST[2] + 0.3;
    let b = Loft::new(
        &[
            (v(0.0, 8.9, z + 0.75), 0.75, 0.95, 0.9),
            (v(0.0, 8.2, z + 0.55), 0.95, 1.0, 0.8),
            (v(0.0, 7.2, z + 0.45), 0.95, 0.6, 0.7),
            (v(0.0, 4.6, z + 0.5), 1.35, 0.85, 0.8),
            (v(0.0, 2.6, z + 0.55), 1.75, 1.0, 0.8),
            (v(0.0, 0.4, z + 0.55), 1.75, 0.9, 0.8),
            (v(0.0, -2.4, z + 0.65), 2.15, 1.15, 0.9),
            (v(0.0, -4.0, z + 0.6), 2.2, 0.9, 0.9),
            (v(0.0, -5.0, z + 0.6), 1.1, 0.75, 0.8),
        ],
        v(0.0, 0.0, 1.0),
        40,
    );
    f.add(&b, 0.25);
    // station of the row nearest to y
    let far = |i: usize, y: f64| (b.station(i as f64 / 39.0).c[1] - y).abs();
    let at = |y: f64| (0..40).min_by(|&i, &j| far(i, y).total_cmp(&far(j, y))).unwrap() as f64 / 39.0;
    let side = |q: f64| if q >= 0.0 { 1.0 } else { -1.0 };
    for (i, y) in linspace(-4.2, 7.0, 13).enumerate() {
        // creases of the winding sheet, slanting across
        let t0 = at(y);
        let s = if i % 2 == 1 { 1.0 } else { -1.0 };
        let pts = [-80.0, -45.0, -10.0, 25.0, 60.0, 82.0_f64]
            .map(|q| b.surf((t0 + s * 0.0007 * q).clamp(0.0, 1.0), q.abs(), side(q), 0.03));
        f.sub(loft::cord(&pts, &[0.08, 0.17, 0.15, 0.17, 0.15, 0.08]), 0.18);
    }
    let r = cfg.pick(0.28, 0.42);
    for y in [5.7, 7.6] {
        // ties at knees and ankles
        let t0 = at(y);
        f.add(
            loft::cord(&[-95.0, -60.0, -20.0, 20.0, 60.0, 95.0_f64].map(|q| b.surf(t0, q.abs(), side(q), 0.02)), &[r; 6]),
            0.06,
        );
        let k = b.surf(t0, 0.0, 1.0, 0.15);
        f.add(Sphere(k, r * 1.35), 0.08);
        for sx in [-1.0, 1.0] {
            f.add(Cone(k, k + v(sx * 0.7, 0.5, -0.12), r * 0.95, r * 0.95), 0.06);
        }
    }
    // head, chin up on a small pillow
    f.add(Cuboid(v(0.0, -7.7, z + 0.2), v(2.1, 1.35, 0.45), 0.4, M3::ID), 0.2);
    // local -y is the face, turned up; z the crown
    let ll = Local { c: v(0.0, -7.0, z + 1.35), r: rot(0.0, 24.0, 0.0) * rot(0.0, 0.0, 180.0) * rot(-74.0, 0.0, 0.0), s: 1.2 };
    f.add(ll.ell(v(0.0, 0.45, 0.2), v(1.2, 1.1, 1.4), M3::ID), 0.3); // hooded skull, sunk in the pillow
    f.add(loft::muscle(ll.p(v(0.0, 0.3, -0.6)), v(0.0, -4.6, z + 0.6), 0.85, 0.8, 0.6), 0.3); // neck
    f.add(ll.ell(v(0.0, -0.35, -0.55), v(0.72, 0.75, 0.95), M3::ID), 0.15);
    f.add(ll.ell(v(0.0, -0.15, 0.4), v(0.92, 0.95, 0.95), M3::ID), 0.15);
    f.add(ll.cone(v(0.0, -1.0, 0.62), v(0.0, -1.36, 0.08), 0.15, 0.26), 0.12); // nose
    for sx in [-1.0, 1.0] {
        f.sub(ll.ell(v(sx * 0.45, -1.1, 0.5), v(0.38, 0.34, 0.3), M3::ID), 0.1); // sunken eye
        f.add(ll.ell(v(sx * 0.44, -0.84, 0.48), v(0.34, 0.26, 0.2), M3::ID), 0.06); // closed lid
        f.sub(ll.ell(v(sx * 0.72, -0.85, -0.3), v(0.22, 0.35, 0.42), M3::ID), 0.2); // hollow cheek
    }
    f.add(ll.ell(v(0.0, -0.95, -0.55), v(0.52, 0.32, 0.55), M3::ID), 0.12); // lips and chin
    f.sub(ll.ell(v(0.0, -1.25, -0.5), v(0.3, 0.6, 0.36), M3::ID), 0.06);
    // edge of the hood of the sheet
    f.add(
        loft::cord(
            &linspace(-2.3, 2.3, 9)
                .map(|q| ll.p(v(1.02 * q.sin(), -0.15 + 0.1 * q.cos(), 0.2 + 1.25 * q.cos())))
                .collect::<Vec<_>>(),
            &vec![cfg.pick(0.27, 0.42); 9],
        ),
        0.2,
    );
    ll.p(v(0.0, -0.9, -0.55))
}

/// The soul: a twisting wisp out of the dead mouth, with a small wailing face, thinning into the cat's jaws.
fn soul(cfg: &Cfg, f: &mut Field, m: V3, jaws: V3) {
    let up = jaws - m;
    let a = cfg.pick(1.0, 1.2);
    let pts = vec![
        m,
        m + up * 0.16 + v(-0.1, 0.15, 0.0),
        m + up * 0.36 + v(-0.3, -0.35, 0.0),
        m + up * 0.58 + v(0.15, -0.6, 0.0),
        m + up * 0.8 + v(0.3, -0.2, 0.0),
        jaws,
    ];
    let rows: Vec<Row> = pts.iter().zip([0.3, 0.36, 0.6, 0.85, 0.5, 0.34]).map(|(p, r)| loft::round(*p, r * a)).collect();
    let body = Loft::free(&rows, 22).cap(1.0);
    f.add(&body, 0.12);
    for s0 in 0..3 {
        // streamers winding up it
        let (mut line, mut rs) = (Vec::new(), Vec::new());
        for (_, t) in linspace(0.08, 0.92, 12).enumerate() {
            let Station { c, u: uu, s: ss, r, .. } = body.station(t);
            let q = 2.0 * PI * s0 as f64 / 3.0 + 4.0 * t;
            line.push(c + (uu * q.cos() + ss * q.sin()) * r[0] * 0.95);
            rs.push(cfg.pick(0.2, 0.3) * (0.6 + 0.5 * (PI * t).sin()));
        }
        f.add(loft::cord(&line, &rs), 0.1);
    }
    let c = body.station(0.56).c;
    let ll = Local { c: c + v(0.25, -0.4, 0.0), r: rot(0.0, 0.0, 32.0) * rot(-8.0, 0.0, 0.0), s: 1.0 };
    f.add(ll.ell(v(0.0, 0.0, 0.1), v(0.85, 0.8, 1.05), M3::ID), 0.2);
    for sx in [-1.0, 1.0] {
        f.sub(ll.ell(v(sx * 0.35, -0.78, 0.3), v(0.21, 0.3, 0.25), M3::ID), 0.05);
    }
    f.sub(ll.ell(v(0.0, -0.76, -0.4), v(0.22, 0.32, 0.36), M3::ID), 0.05);
}

fn props(cfg: &Cfg, f: &mut Field, hh: f64) {
    // saucer of milk
    let c = v(7.3, -3.2, hh);
    let r = cfg.pick(0.34, 0.45);
    let bowl = move |p: V3| {
        let (q, z) = ((p[0] - c[0]).hypot(p[1] - c[1]), p[2] - c[2]);
        let wall = 1.55 + 0.68 * (z / 1.3).clamp(0.0, 1.0).sqrt();
        let d = (q - wall).max(z - 1.25).max(-0.5 - z) * 0.8;
        let rim = (q - 2.05).hypot(z - 1.2) - r;
        let milk = (q - 1.72).max(0.85 + 0.05 * (q * 5.0).cos() - z);
        d.max(-milk + 0.0).min(rim)
    };
    f.add(Func(bowl, c - v(2.6, 2.6, 0.5), c + v(2.6, 2.6, 1.7)), 0.05);
    // candlestick knocked over, the candle broken from it
    let (a, d) = (v(6.0, 3.3, hh + 0.95), v(0.55, 0.8, -0.12).unit());
    f.add(disc(a, d, 1.35, cfg.pick(0.36, 0.55), 0.12), 0.05);
    f.add(Cone(a, a + d * 3.0, 0.5, 0.45), 0.25);
    for (t, r1) in [(1.2, 0.72), (2.2, 0.62), (3.1, 0.8)] {
        f.add(Ellipsoid(a + d * t, v(r1, r1, r1 * 0.7), M3::ID), 0.1);
    }
    f.add(Cone(v(8.7, 1.6, hh + 0.6), v(8.2, 4.0, hh + 0.6), 0.52, 0.52), 0.05); // candle
    f.add(Cone(v(8.2, 4.0, hh + 0.6), v(8.0, 4.6, hh + 0.65), cfg.pick(0.3, 0.45), cfg.pick(0.3, 0.45)), 0.05);
    f.add(Ellipsoid(v(8.8, 1.2, hh + 0.2), v(0.9, 0.7, 0.35), M3::ID), 0.2); // spilt wax
    // creepie stool with the fiddle against it
    let s = v(-7.5, 1.1, hh);
    f.add(disc(s + v(0.0, 0.0, 3.0), v(0.0, 0.0, 1.0), 1.9, 0.5, 0.12), 0.0);
    for q in [0.5_f64, 2.6, 4.7] {
        let o = v(q.cos(), q.sin(), 0.0);
        f.add(Cone(s + o * 1.65 + v(0.0, 0.0, -0.2), s + o * 0.95 + v(0.0, 0.0, 2.6), 0.5, 0.55), 0.12);
    }
    let (b, ax) = (v(-7.0, -2.9, hh + 0.9), v(-0.05, 0.62, 0.8).unit());
    let mut nrm = v(1.0, 0.0, 0.0).cross(ax).unit();
    if nrm[2] < 0.0 {
        nrm = -nrm;
    }
    let mm = M3([ax.cross(nrm), ax, nrm]);
    let ll = Local { c: b, r: mm, s: 1.0 };
    let t = cfg.pick(0.5, 0.62);
    f.add(ll.ell(v(0.0, 0.3, 0.0), v(1.5, 1.35, t), M3::ID), 0.0);
    f.add(ll.ell(v(0.0, 2.2, 0.0), v(1.15, 1.1, t), M3::ID), 0.35);
    for sx in [-1.0, 1.0] {
        f.sub(ll.sphere(v(sx * 1.6, 1.35, 0.0), 0.62), 0.08);
        f.sub(ll.cone(v(sx * 0.62, 0.8, t), v(sx * 0.5, 1.6, t), 0.12, 0.12), 0.03);
    }
    f.add(ll.cone(v(0.0, 2.6, t * 0.8), v(0.0, 5.6, t * 0.8), 0.42, cfg.pick(0.36, 0.5)), 0.08);
    f.add(ll.cone(v(0.0, -0.8, t * 0.9), v(0.0, 2.6, t * 1.1), 0.26, 0.3), 0.06);
    f.add(ll.cuboid(v(0.0, 0.75, t * 1.05), v(0.6, 0.16, 0.25), 0.05, M3::ID), 0.05);
    f.add(ll.sphere(v(0.0, 5.75, t * 0.65), 0.58), 0.08);
    for y in [4.9, 5.4] {
        f.add(ll.cone(v(-0.85, y, t * 0.8), v(0.85, y, t * 0.8), cfg.pick(0.32, 0.45), cfg.pick(0.32, 0.45)), 0.05);
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1847;
    let diam = 25.0;
    let (rr, hh, r_top) = base_dims(diam);
    let mut rng = Rng::new(seed);
    let mut f = Field::new(v(-rr, -rr, hh - 1.0), v(rr, rr, hh + 24.5), cfg.vox(0.095));
    props(cfg, &mut f, hh);
    kist(cfg, &mut f, hh, seed);
    let mouth = corpse(cfg, &mut f, hh);
    // the cat gets its own field, so its coat does not blend into the scene
    let mut c = f.like();
    let hl = cat(cfg, &mut c, hh + BODY, &mut rng);
    c.map(|_, d| d - cfg.pick(0.035, 0.0)); // lock tips just over 0.6 mm
    f.merge(&c);
    soul(cfg, &mut f, mouth, hl.p(v(0.0, -1.6, -1.55)));
    f.map(|_, d| d - cfg.pick(0.0, 0.085));
    f.map(|p, d| d.max((hh - 0.55 - p[2]).max(p[0].hypot(p[1]) - (if p[2] < hh + 0.5 { r_top - 0.1 } else { rr - 0.25 }))));
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    f.fill_voids();
    let head_top = BODY + 11.8;
    let m = textured_base(diam, Style::Flagstone, seed, cfg)?.union(&f.to_solid()?.rotate(0.0, 0.0, TURN));
    figure(largest(m).simplify(0.005), &[("head_top", head_top)])
}

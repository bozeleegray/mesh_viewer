//! Warhorse Skeleton, Large, 50 mm base: the bones of a knight's charger, still making the charge that killed it.
use crate::bases::{Style, base_dims};
use crate::geom::{M3, V3, interp, linspace, rot, v};
use crate::kits::boned;
use crate::kits::limbs::{FlatCone, limb};
use crate::kits::monster::num::Cubic;
use crate::kits::monster::num::arclen;
use crate::kits::monster::yokai;
use crate::kits::monster::yokai::{Cloth, Drape, SKEW, axes, lay};
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Func, Local, Ring, Sphere, add, smax, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::LazyLock;

static T: LazyLock<Local> = LazyLock::new(|| Local { c: v(0.0, 0.0, 23.2), r: rot(-22.0, 0.0, 0.0), s: 1.0 });
static HD: LazyLock<Local> =
    LazyLock::new(|| Local { c: v(1.0, -14.9, 35.2), r: rot(0.0, 0.0, 15.0) * rot(44.0, 0.0, 0.0), s: 1.06 });
const JAW: f64 = 25.0;
static SADDLE: LazyLock<Local> = LazyLock::new(|| Local { c: T.p(v(0.0, 1.0, 2.5)), r: T.r, s: 1.0 });
const STAKE: [V3; 2] = [v(0.9, -16.6, -0.5), v(3.3, -2.6, 31.4)];
const STIRRUP: V3 = v(7.6, 0.2, 12.6);
static COL: LazyLock<Vec<V3>> = LazyLock::new(|| {
    [
        [v(0.0, 12.6, -1.4), v(0.0, 10.0, -0.3), v(0.0, 5.0, 0.1), v(0.0, 0.0, 0.0), v(0.0, -4.6, 0.0), v(0.0, -8.2, -1.6)]
            .into_iter()
            .map(|q| T.p(q))
            .collect::<Vec<_>>(),
        vec![v(0.1, -11.6, 25.6), v(0.5, -13.0, 29.6), HD.p(v(0.0, 0.5, -0.1))],
    ]
    .concat()
});
/// Long bone: waisted, slightly bowed shaft with a pair of condyles at each end, set apart along `side`.
fn bone(f: &mut Field, a: V3, b: V3, r: f64, ra: f64, rb: f64, side: V3, bow: V3, k: f64) -> M3 {
    let (a, b, d) = (a, b, (b - a).unit());
    let s = (side - d * d.dot(side)).unit();
    let mm = M3([s, d.cross(s), d]);
    let w = bow;
    f.add(
        limb(
            &[a, a * 0.8 + b * 0.2 + w * 0.6, (a + b) / 2.0 + w, a * 0.2 + b * 0.8 + w * 0.6, b],
            &[r * 1.25, r * 1.0, r * 0.92, r * 1.0, r * 1.25],
            7,
        ),
        k,
    );
    for (e, q, sg) in [(a, ra, 1.0), (b, rb, -1.0)] {
        for x in [-1.0, 1.0] {
            f.add(Ellipsoid(e + s * x * r * 0.6 * q + d * sg * 0.15 * r, v(r * 0.62 * q, r * 0.95 * q, r * 0.82 * q), mm), 0.2);
        }
        // flare of the joint
        f.add(limb(&[e + d * sg * 0.9 * r * q, e + d * sg * 2.4 * r], &[r * 1.08 * q, r * 0.95], 3), 0.25);
    }
    mm
}

/// Shod hoof: truncated cone from the coronet to a flat sole, longer at the toe, with a shoe, coronet band and frog.
fn hoof(cfg: &Cfg, f: &mut Field, top: V3, sole: V3, toe: V3, r: f64) {
    let a = (sole - top).unit();
    let ll = (sole - top).len();
    let t = (toe - a * a.dot(toe)).unit();
    let s = a.cross(t);
    let loc = move |p: V3| {
        let q = p - top;
        [s.dot(q), t.dot(q), a.dot(q)]
    };
    let wall = move |p: V3| {
        let [x, y, z] = loc(p);
        let u = (z / ll).clamp(0.0, 1.0);
        let rr = 0.78 * r + 0.34 * r * u;
        let q = (x * x + ((y - 0.42 * r * u) / 1.1).powi(2)).sqrt() - rr;
        let ridge = 0.09 * (-((z - 0.72 * ll) / 0.12).powi(2)).exp(); // joint between horn and shoe
        smax(q + ridge, (z - ll).max(-z - 0.1), 0.12) * 0.88
    };
    let m = r * 1.8;
    f.add(Func(wall, top.min(sole) - V3::splat(m), top.max(sole) + V3::splat(m)), 0.08);
    f.add(Ring(top + a * 0.1, a.unit(), r * 0.74, 0.3), 0.12);
    if !cfg.fdm {
        let c = sole + t * 0.42 * r;
        f.sub(limb(&[c - t * 1.5 * r, c + t * 0.1 * r], &[0.42, 0.1], 3), 0.06);
    }
}

fn column(cfg: &Cfg, f: &mut Field) -> (Cubic, Vec<f64>) {
    let u = arclen(&COL);
    let sp = Cubic::new(&u, &COL);
    let ts = linspace(0.0, u[u.len() - 1], 40).collect::<Vec<_>>();
    f.add(
        limb(
            &ts.iter().copied().step_by(3).map(|t| sp.at(t)).collect::<Vec<_>>(),
            &ts.iter()
                .copied()
                .step_by(3)
                .map(|t| interp(t, &[0.0, 8.0, u[5], u[5] + 4.0, u[u.len() - 1]], &[0.75, 0.95, 1.05, 1.15, 0.95]))
                .collect::<Vec<_>>(),
            4,
        ),
        0.2,
    );
    // neck vertebrae: long, waisted, winged; trunk vertebrae: short, with a blade above
    let n = cfg.choose(17, 12);
    for i in 0..n {
        let q = u[5] * (0.03 + 0.95 * i as f64 / (n as f64 - 1.0));
        let (c, t) = (sp.at(q), sp.slope(q).unit());
        let side = v(1.0, 0.0, 0.0);
        let up = side.cross(t).unit();
        let up = if up[2] > 0.0 { up } else { -up };
        let mm = M3([side, up, t]);
        f.add(Ellipsoid(c, v(1.3, 1.2, 0.62), mm), 0.1);
        let w = (-((q - 0.8 * u[5]) / 3.6).powi(2)).exp(); // withers
        let h = 2.0 + 3.0 * w;
        let lean = t * (-1.0 - 0.9 * w);
        f.add(FlatCone::new(c + up * 0.7, c + up * h + lean, 0.55, 0.5, cfg.pick(0.8, 1.15), t).rounded(0.25), 0.15);
        if q < 0.42 * u[5] {
            // transverse processes of the loin
            for s in [-1.0, 1.0] {
                f.add(limb(&[c, c + v(s * 2.7, 0.0, 0.0) - up * 0.1], &[0.65, cfg.pick(0.42, 0.56)], 3), 0.12);
            }
        }
    }
    let ll = u[u.len() - 1] - u[5];
    for i in 0..6 {
        let q = u[5] + ll * (0.08 + 0.155 * i as f64);
        let (c, t) = (sp.at(q), sp.slope(q).unit());
        let side = (v(1.0, 0.0, 0.0) - t * t[0]).unit();
        let back = side.cross(t);
        let back = if back[1] > 0.0 { back } else { -back };
        let mm = M3([side, back, t]);
        f.add(Ellipsoid(c + t * 0.8, v(1.35, 1.35, 0.7), mm), 0.12);
        f.add(Ellipsoid(c - t * 0.7, v(1.2, 1.2, 0.65), mm), 0.12);
        f.add(
            FlatCone::new(
                c + back * 0.6 - t * 0.2,
                c + back * (2.2 - 0.08 * i as f64) - t * 0.3,
                0.95,
                0.55,
                cfg.pick(0.9, 1.2),
                t,
            )
            .rounded(0.3),
            0.2,
        );
        for s in [-1.0, 1.0] {
            f.add(
                limb(&[c + side * s * 0.8 + t * 0.6, c + side * s * 2.1 - t * 0.7 - back * 0.3], &[0.7, cfg.pick(0.45, 0.58)], 3),
                0.18,
            );
        }
    }
    (sp, u)
}

fn ribs(cfg: &Cfg, f: &mut Field) {
    let n = cfg.choose(9, 7);
    let ster =
        |y: f64| -8.3 - 0.13 * (y + 8.0) + 0.02 * (y + 8.0).powi(2) - 0.9 * (PI * ((y + 9.5) / 11.0).clamp(0.0, 1.0)).sin();
    let mut arch = Vec::new();
    for i in 0..n {
        let vv = i as f64 / (n as f64 - 1.0);
        let y = -7.2 + 12.0 * vv;
        let w = 2.9 + 1.9 * (PI * (0.18 + 0.62 * vv)).sin().powf(0.8);
        let top = -0.1 - 1.0 * ((-y - 5.5) / 2.0).max(0.0);
        let bot = if vv < 0.62 { ster(y) } else { ster(y) + 7.0 * (vv - 0.62).powf(1.15) };
        let r = cfg.pick(0.52, 0.62);
        for s in [-1.0, 1.0] {
            let mut pp = vec![
                v(s * 0.6, y, top),
                v(s * w * 0.62, y + 0.2, top + 0.25),
                v(s * w, y + 0.7, top * 0.7 + bot * 0.3),
                v(s * w * 0.95, y + 1.4, top * 0.35 + bot * 0.65),
            ];
            pp.extend(if vv < 0.62 {
                vec![v(s * w * 0.52, y + 1.5, bot + 0.55), v(s * 0.4, y + 0.6, bot)]
            } else {
                vec![v(s * w * 0.78, y + 1.6, bot + 0.6)]
            });
            if vv >= 0.62 {
                arch.push((s, i as f64, T.p(pp[pp.len() - 1])));
            }
            f.add(
                limb(
                    &pp.iter().copied().map(|q| T.p(q)).collect::<Vec<_>>(),
                    &vec![r * 1.25, r * 1.2, r * 1.1, r * 1.08, r * 1.0, r][..pp.len()],
                    8,
                ),
                0.12,
            );
        }
    }
    for s in [-1.0, 1.0] {
        // gristle joining the false ribs to the breastbone
        let pp = arch.iter().copied().filter(|&(q, _, _p)| q == s).map(|(_, _, p)| p).collect::<Vec<_>>();
        f.add(limb(&[vec![T.p(v(s * 0.4, 0.6, ster(0.0)))], pp.clone()].concat(), &vec![0.62; pp.len() + 1], 6), 0.18);
    }
    let ys = linspace(-9.4, 1.2, 7).collect::<Vec<_>>();
    f.add(
        limb(
            &ys.iter()
                .copied()
                .enumerate()
                .map(|(j, y)| T.p(v(0.0, y, ster(y) + (if j == 0 { 0.9 } else { 0.0 }))))
                .collect::<Vec<_>>(),
            &[0.8, 0.95, 0.95, 0.9, 0.85, 0.75, 0.55],
            5,
        ),
        0.2,
    );
    for y in ys[1..ys.len() - 1].iter().copied() {
        // segments and keel of the breastbone
        f.add(T.ell(v(0.0, y, ster(y) - 0.35), v(0.6, 0.62, 0.95), M3::ID), 0.15);
    }
}

fn girdles(cfg: &Cfg, f: &mut Field) {
    for s in [-1.0, 1.0] {
        // shoulder blade: a long triangle with a raised spine, lying on the ribs
        let (a, b) = (T.p(v(s * 3.3, -4.0, 0.9)), T.p(v(s * 4.9, -9.0, -5.0)));
        let d = (b - a).unit();
        let nr = (d.cross(T.r * v(0.0, 1.0, 0.75)) * s).unit();
        let nr = if nr[0] * s > 0.0 { nr } else { -nr };
        let wd = nr.cross(d); // across the blade
        let wd = if wd[1] > 0.0 { wd } else { -wd };
        f.add(FlatCone::new(a, b, 2.5, 0.9, cfg.pick(1.05, 1.3), wd).rounded(0.35), 0.2);
        f.add(limb(&[a - d * 1.2 + wd * 1.7, a - d * 1.9, a - d * 1.0 - wd * 1.8], &[0.5, 0.6, 0.5], 5), 0.2);
        f.add(
            limb(&[a + nr * 0.4 - d * 1.2, a * 0.5 + b * 0.5 + nr * 0.95, b * 0.85 + a * 0.15 + nr * 0.5], &[0.35, 0.5, 0.4], 6),
            0.15,
        );
        f.sub(limb(&[a + nr * 0.95 + wd * 1.1, a * 0.45 + b * 0.55 + nr * 0.95 + wd * 0.7], &[0.55, 0.3], 4), 0.25);
        f.sub(limb(&[a + nr * 0.95 - wd * 1.1, a * 0.45 + b * 0.55 + nr * 0.95 - wd * 0.75], &[0.5, 0.25], 4), 0.25);
        f.add(Sphere(b, 1.05), 0.3);
        f.add(limb(&[a - d * 0.4, T.p(v(0.0, -3.6, 1.0))], &[0.7, 0.8], 3), 0.2); // holds the blade to the withers
        f.add(limb(&[b - d * 1.8, T.p(v(s * 1.8, -7.0, -4.6))], &[0.6, 0.6], 3), 0.2);
        // pelvis: flared wing, crest, seat bone, floor
        let hip = T.p(v(s * 2.9, 10.0, -2.9));
        f.add(
            limb(&[T.p(v(s * 0.9, 7.8, 0.9)), T.p(v(s * 2.7, 6.6, 0.75)), T.p(v(s * 4.3, 6.4, -1.2))], &[0.72, 0.85, 0.95], 6),
            0.2,
        );
        f.add(
            FlatCone::new(T.p(v(s * 2.5, 7.1, -0.1)), hip, 1.7, 0.85, cfg.pick(1.1, 1.3), T.r * v(s * 0.8, 0.0, -0.75))
                .rounded(0.35),
            0.35,
        );
        f.add(limb(&[hip, T.p(v(s * 2.5, 12.2, -3.0)), T.p(v(s * 2.3, 14.2, -2.3))], &[1.05, 0.72, 1.0], 6), 0.25);
        f.add(limb(&[hip, T.p(v(s * 1.4, 10.6, -4.4)), T.p(v(0.0, 10.8, -4.7))], &[0.95, 0.7, 0.75], 5), 0.25);
        f.add(
            limb(&[T.p(v(s * 2.3, 14.0, -2.7)), T.p(v(s * 0.9, 12.6, -4.3)), T.p(v(0.0, 11.2, -4.7))], &[0.75, 0.65, 0.7], 5),
            0.25,
        );
        f.add(Sphere(hip, 1.35), 0.25);
    }
}

fn foreleg(cfg: &Cfg, f: &mut Field, s: f64, kn: V3, fl: V3, sole: V3, toe: V3) {
    let (sh, el) = (T.p(v(s * 4.8, -9.3, -5.7)), T.p(v(s * 4.5, -5.4, -8.2)));
    bone(f, sh, el, 0.95, 1.25, 1.25, v(1.0, 0.0, 0.0), v(0.0, 0.0, 0.0), 0.1);
    let d = (kn - el).unit();
    let back = (el - sh).unit();
    // point of the elbow
    f.add(limb(&[el + d * 0.7, el - d * 0.8 + back * 0.4, el - d * 1.8 + v(0.0, 0.6, 0.5)], &[0.85, 0.7, 0.62], 5), 0.2);
    f.add(limb(&[el, T.p(v(s * 2.6, -4.8, -7.4))], &[0.8, 0.6], 3), 0.2); // tie to the ribs
    bone(f, el, kn, 0.82, 1.35, 1.35, v(1.0, 0.0, 0.0), d.cross(v(1.0, 0.0, 0.0)).unit() * 0.15, 0.1);
    let e = (fl - kn).unit();
    f.add(Ellipsoid(kn + e * 0.4, v(1.25, 1.15, 0.75), axes(e, SKEW)), 0.12); // carpal bones, two rows
    f.add(Sphere(kn + e * 0.2 + e.cross(v(1.0, 0.0, 0.0)).unit() * -1.0, 0.62), 0.2);
    cannon(cfg, f, kn + e * 0.7, fl, sole, toe);
}

fn cannon(cfg: &Cfg, f: &mut Field, a: V3, fl: V3, sole: V3, toe: V3) {
    let d = (fl - a).unit();
    let t = (toe - d * d.dot(toe)).unit();
    bone(f, a, fl, 0.72, 1.3, 1.45, v(1.0, 0.0, 0.0), v(0.0, 0.0, 0.0), 0.1);
    for x in [-1.0, 1.0] {
        // splint bones
        f.add(
            limb(
                &[a + v(x * 0.6, 0.0, 0.0) - t * 0.55 + d * 0.3, a * 0.35 + fl * 0.65 + v(x * 0.5, 0.0, 0.0) - t * 0.5],
                &[0.45, 0.32],
                4,
            ),
            0.1,
        );
        f.add(Sphere(fl + v(x * 0.55, 0.0, 0.0) - t * 0.95, 0.5), 0.15); // sesamoids
    }
    let q = fl * 0.42 + sole * 0.58;
    f.add(limb(&[fl, fl * 0.6 + q * 0.4, q], &[0.95, 0.75, 1.0], 6), 0.12);
    hoof(cfg, f, q, sole, toe, 1.55);
}

fn hindleg(cfg: &Cfg, f: &mut Field, s: f64, st: V3, ho: V3, fl: V3, sole: V3, toe: V3) {
    let hip = T.p(v(s * 3.3, 10.0, -3.1));
    bone(f, hip, st, 1.05, 1.25, 1.2, v(1.0, 0.0, 0.0), v(0.0, -0.25, 0.1), 0.1);
    f.add(Ellipsoid(hip + (st - hip).unit() * 1.6 + v(s * 0.9, 0.7, 0.0), v(0.7, 0.8, 1.0), M3::ID), 0.25); // trochanter
    f.add(Ellipsoid(st + v(0.0, -1.35, 0.35), v(0.85, 0.62, 1.0), M3::ID), 0.18); // kneecap
    let d = (ho - st).unit();
    f.add(limb(&[st + d * 0.6 + v(0.0, -0.9, -0.5), st + d * 2.6 + v(0.0, -0.35, -0.3)], &[0.7, 0.45], 4), 0.2); // shin crest
    bone(f, st, ho, 0.88, 1.35, 1.2, v(1.0, 0.0, 0.0), v(0.0, 0.0, 0.0), 0.1);
    let e = (fl - ho).unit();
    // point of the hock
    f.add(
        limb(&[ho + e * 1.1 + v(0.0, 0.4, 0.0), ho + v(0.0, 1.0, 0.3), ho - e * 1.7 + v(0.0, 1.5, 0.2)], &[0.85, 0.75, 0.85], 5),
        0.15,
    );
    f.add(Ellipsoid(ho + e * 0.8, v(1.2, 1.2, 0.8), axes(e, SKEW)), 0.12);
    cannon(cfg, f, ho + e * 1.2, fl, sole, toe);
}

fn head(cfg: &Cfg, f: &mut Field) {
    let ll = *HD;
    let jt = Local { c: ll.p(v(0.0, -1.5, -0.8)), r: ll.r * rot(JAW, 0.0, 0.0), s: ll.s };
    let lb = |ff: &Local, pp: &[V3], q: &[f64], n: usize| {
        limb(
            &pp.iter().copied().map(|vv| ff.p(vv)).collect::<Vec<_>>(),
            &q.iter().copied().map(|vv| vv * ff.s).collect::<Vec<_>>(),
            n,
        )
    };
    let mut ops = vec![
        add(ll.ell(v(0.0, -1.3, 0.35), v(1.45, 1.9, 1.35), M3::ID), 0.3),
        add(
            lb(
                &ll,
                &[v(0.0, -2.4, 0.25), v(0.0, -5.0, 0.0), v(0.0, -7.4, -0.35), v(0.0, -9.0, -0.8)],
                &[1.45, 1.2, 0.85, 0.72],
                6,
            ),
            0.4,
        ),
        add(ll.ell(v(0.0, -4.9, -0.85), v(1.2, 2.2, 0.95), M3::ID), 0.35),
        add(ll.ell(v(0.0, 0.2, 0.1), v(1.0, 0.7, 0.9), M3::ID), 0.3),
    ];
    for s in [-1.0, 1.0] {
        // temple hollow above the cheek teeth cheekbone rim nostril opening
        ops.push(sub(ll.ell(v(s * 1.55, -1.2, 0.5), v(0.5, 0.95, 0.7), M3::ID), 0.25));
        ops.push(sub(ll.ell(v(s * 1.5, -5.7, 0.05), v(0.42, 1.7, 0.42), M3::ID), 0.35));
        ops.push(add(
            lb(
                &ll,
                &[
                    v(s * 1.05, -6.0, -0.5),
                    v(s * 1.45, -4.4, -0.45),
                    v(s * 1.9, -3.0, -0.45),
                    v(s * 1.95, -1.9, -0.3),
                    v(s * 1.45, -0.8, -0.3),
                ],
                &[0.3, 0.4, 0.42, 0.4, 0.4],
                6,
            ),
            0.18,
        ));
        ops.push(add(
            lb(
                &ll,
                &[v(s * 1.15, -3.95, 0.7), v(s * 1.35, -3.1, 1.25), v(s * 1.6, -2.3, 1.05), v(s * 1.95, -1.95, 0.2)],
                &[0.35, 0.42, 0.4, 0.36],
                6,
            ),
            0.15,
        ));
        ops.push(sub(ll.ell(v(s * 1.75, -2.95, 0.42), v(0.95, 0.72, 0.68), M3::ID), 0.1));
        ops.push(sub(ll.ell(v(s * 0.62, -8.2, -0.3), v(0.42, 1.1, 0.42), rot(12.0, 0.0, 0.0)), 0.12));
    }
    // nasal beak
    ops.push(add(
        lb(&ll, &[v(0.0, -5.4, 0.75), v(0.0, -7.2, 0.42), v(0.0, -8.6, 0.05)], &[0.62, 0.5, cfg.pick(0.32, 0.45)], 6),
        0.15,
    ));
    ops.push(add(ll.ell(v(0.0, -9.3, -1.0), v(0.95, 0.75, 0.6), M3::ID), 0.25));
    // lower jaw: deep cheek plates, bars meeting at the chin
    for s in [-1.0, 1.0] {
        ops.push(add(
            lb(&jt, &[v(s * 1.35, 0.1, 0.1), v(s * 1.35, 0.35, -1.2), v(s * 1.25, -0.3, -2.4)], &[0.5, 0.6, 0.7], 6),
            0.2,
        ));
        ops.push(add(jt.ell(v(s * 1.25, -1.2, -1.75), v(0.48, 1.7, 1.25), M3::ID), 0.3));
        ops.push(add(
            lb(
                &jt,
                &[v(s * 1.2, -1.6, -1.9), v(s * 0.95, -4.4, -1.75), v(s * 0.6, -6.4, -1.35), v(s * 0.3, -7.6, -1.05)],
                &[0.8, 0.68, 0.6, 0.62],
                6,
            ),
            0.2,
        ));
    }
    ops.push(add(jt.ell(v(0.0, -7.7, -0.95), v(0.9, 0.85, 0.5), M3::ID), 0.25));
    f.apply_ops(&ops);
    let r = cfg.pick(0.2, 0.3);
    for s in [-1.0, 1.0] {
        for i in 0..cfg.choose(6, 4) {
            // cheek teeth
            let y = -3.6 - cfg.pick(0.56, 0.85) * i as f64;
            f.add(ll.cuboid(v(s * (1.0 - 0.03 * i as f64), y, -1.75), v(0.34, cfg.pick(0.25, 0.36), 0.5), 0.08, M3::ID), 0.05);
            f.add(
                jt.cuboid(v(s * (1.0 - 0.03 * i as f64), y + 1.6, -1.05), v(0.34, cfg.pick(0.25, 0.36), 0.5), 0.08, M3::ID),
                0.05,
            );
        }
        f.add(ll.cone(v(s * 0.72, -8.4, -1.2), v(s * 0.72, -8.45, -1.75), r, r * 0.7), 0.05); // tushes
    }
    for x in cfg.choose(&[-0.7, -0.42, -0.14, 0.14, 0.42, 0.7][..], &[-0.6, 0.0, 0.6]).iter().copied() {
        let y = 0.55 * x * x;
        f.add(ll.cone(v(x, -9.75 + y, -1.2), v(x, -10.0 + y, -2.0), r * 1.1, r * 1.1), 0.04);
        f.add(jt.cone(v(x, -8.2 + y, -0.8), v(x, -8.55 + y, -0.05), r * 1.1, r * 1.1), 0.04);
    }
    if !cfg.fdm {
        // crack across the cheek and sutures of the brow
        f.sub(
            lb(
                &ll,
                &[v(0.95, -4.4, 0.95), v(1.15, -5.0, 0.55), v(1.0, -5.5, 0.6), v(1.1, -6.2, 0.2)],
                &[0.12, 0.16, 0.13, 0.05],
                3,
            ),
            0.04,
        );
    }
    // chanfron: plate down the face with a flared brow, central ridge, rivets and a spike
    let t = cfg.pick(0.7, 1.0);
    f.add(
        FlatCone::new(ll.p(v(0.0, -1.7, 1.75)), ll.p(v(0.0, -6.6, 0.98)), 1.4 * ll.s, 0.78 * ll.s, t, ll.r * v(1.0, 0.0, 0.0))
            .rounded(0.2),
        0.06,
    );
    f.add(lb(&ll, &[v(0.0, -0.7, 2.0), v(0.0, -3.0, 2.0), v(0.0, -7.0, 1.2)], &[0.35, 0.36, 0.3], 4), 0.12);
    f.add(
        lb(
            &ll,
            &[v(-1.25, -1.2, 1.55), v(-0.7, -0.5, 1.95), v(0.0, -0.3, 2.1), v(0.7, -0.5, 1.95), v(1.25, -1.2, 1.55)],
            &[0.36; 5],
            5,
        ),
        0.08,
    );
    f.add(ll.cone(v(0.0, -2.5, 1.9), v(0.0, -3.9, 4.6), 0.62, cfg.pick(0.3, 0.46)), 0.12);
    f.add(Ring(ll.p(v(0.0, -2.65, 2.2)), (ll.r * v(0.0, -0.45, 0.88)).unit(), 0.62, 0.24), 0.06);
    for [y, w] in [[-1.9, 1.12], [-4.2, 0.85], [-6.3, 0.6]] {
        for s in [-1.0, 1.0] {
            f.add(ll.sphere(v(s * w, y, 1.75 - 0.155 * (-1.7 - y) + 0.36), cfg.pick(0.27, 0.34)), 0.04);
        }
    }
    // bit ring and reins, the loose one blown back over the neck
    let rr = cfg.pick(0.36, 0.56);
    for s in [-1.0, 1.0] {
        let c = ll.p(v(s * 1.25, -6.9, -1.35));
        f.add(Ring(c, (ll.r * v(1.0, 0.0, 0.0)).unit(), 0.72, cfg.pick(0.32, 0.46)), 0.06);
        f.add(ll.cone(v(s * 1.25, -6.6, -0.9), v(s * 0.7, -6.8, -0.7), 0.35, 0.35), 0.1);
        // cheek strap
        f.add(
            lb(
                &ll,
                &[
                    v(s * 1.25, -6.7, -0.75),
                    v(s * 1.75, -4.4, -0.6),
                    v(s * 1.9, -1.6, -0.9),
                    v(s * 1.3, -0.1, 0.5),
                    v(0.0, 0.15, 1.35),
                ],
                &[cfg.pick(0.34, 0.5); 5],
                6,
            ),
            0.06,
        );
    }
    let c = ll.p(v(1.3, -6.6, -1.9));
    f.add(
        yokai::rod(
            cfg,
            &[c, v(5.0, -16.6, 25.4), v(5.0, -12.2, 25.0), v(3.7, -8.2, 27.0), SADDLE.p(v(1.4, -3.5, 1.8))],
            &vec![rr; 5],
            8,
        ),
        0.06,
    );
}

/// Lames of plate over the crest of the neck; the lower ones have fallen away.
fn crinet(cfg: &Cfg, f: &mut Field, sp: &Cubic, u: &[f64]) {
    let n = 5;
    for i in 0..n {
        let q = u[u.len() - 1] - 1.9 - 1.75 * i as f64;
        let (c, t) = (sp.at(q), sp.slope(q).unit());
        let side = (v(1.0, 0.0, 0.0) - t * t[0]).unit();
        let back = side.cross(t);
        let back = if back[1] > 0.0 { back } else { -back };
        let r = 2.15 + 0.14 * i as f64;
        let w = (78.0 - 6.0 * (i % 2) as f64).to_radians();
        let fn_ = |uu: f64, vv: f64| {
            let a = (2.0 * uu - 1.0) * w;
            let z = (vv - 0.5) * 1.9;
            let rr = r + 0.42 * (0.5 - vv) + 0.35 * (-(a / 0.16).powi(2)).exp();
            c + side * a.sin() * rr + back * a.cos() * rr + t * z
        };
        f.add(Cloth::new(fn_, cfg.pick(0.36, 0.56), 9.0), 0.05);
        for s in [-1.0, 1.0] {
            let a = s * w * 0.82;
            f.add(Sphere(c + side * a.sin() * (r + 0.4) + back * a.cos() * (r + 0.4), cfg.pick(0.34, 0.42)), 0.04);
        }
    }
}

fn saddle(cfg: &Cfg, f: &mut Field) {
    let ll = *SADDLE;
    f.add(ll.ell(v(0.0, 0.2, -0.5), v(1.5, 3.4, 1.4), M3::ID), 0.3); // tree, down on the backbone
    let seat = |uu: f64, vv: f64| {
        let (x, y) = (2.0 * uu - 1.0, 2.0 * vv - 1.0);
        let a = x * 1.25;
        let (xx, yy, zz) = (4.1 * a.sin(), 3.3 * y + 0.0 * x, 1.0 * y * y + 0.4 - 4.0 * (1.0 - a.cos()) * 1.05);
        ll.p(v(xx, yy, zz))
    };
    f.add(Cloth::new(seat, cfg.pick(0.5, 0.65), 12.0), 0.2);
    for [y, h, w, lean] in [[-3.2, 3.1, 2.2, -0.5], [3.2, 3.5, 2.9, 0.9]] {
        // pommel and cantle, with rolled edges
        f.add(
            FlatCone::new(
                ll.p(v(0.0, y, 0.0)),
                ll.p(v(0.0, y + lean * 0.7, h - w * 0.75)),
                w,
                w * 0.85,
                cfg.pick(1.0, 1.2),
                ll.r * v(1.0, 0.0, 0.0),
            )
            .rounded(0.3),
            0.25,
        );
        let pp = linspace(-0.35, PI + 0.35, 9)
            .map(|a| ll.p(v(w * a.cos() * 0.98, y + lean * (0.4 + 0.5 * a.sin()), h - w * 0.75 + w * 0.85 * a.sin())))
            .collect::<Vec<_>>();
        f.add(limb(&pp, &vec![0.5; 9], 4), 0.1);
        for a in [0.5_f64, 1.2, 1.94, 2.64] {
            f.add(
                Sphere(
                    ll.p(v(
                        w * 0.62 * a.cos(),
                        y + lean * 0.6 + (if y > 0.0 { 0.62 } else { -0.62 }),
                        h - w * 0.75 + w * 0.55 * a.sin(),
                    )),
                    cfg.pick(0.3, 0.38),
                ),
                0.05,
            );
        }
    }
    f.add(ll.ell(v(0.0, -3.9, 2.9), v(0.75, 0.75, 0.75), M3::ID), 0.15);
    // sword cut in the cantle
    f.sub(
        limb(
            &[v(-1.8, 4.6, 3.8), v(-1.1, 4.0, 2.4), v(-1.5, 3.8, 1.4)].into_iter().map(|q| ll.p(q)).collect::<Vec<_>>(),
            &[0.5, 0.3, 0.12],
            3,
        ),
        0.05,
    );
    // girth under the breastbone
    let r = cfg.pick(0.42, 0.58);
    for s in [-1.0, 1.0] {
        f.add(
            limb(
                &[
                    ll.p(v(s * 3.6, -0.6, -2.4)),
                    T.p(v(s * 5.0, 0.0, -3.6)),
                    T.p(v(s * 4.8, 0.2, -6.6)),
                    T.p(v(s * 2.6, 0.2, -8.7)),
                    T.p(v(0.0, 0.0, -9.3)),
                ],
                &vec![r * 1.25; 5],
                7,
            ),
            0.1,
        );
    }
    // stirrup leather, pulled back by the rider's foot
    f.add(
        limb(&[ll.p(v(3.6, 0.2, -2.2)), ll.p(v(5.4, 0.8, -4.6)), STIRRUP + v(0.0, 0.0, 1.9)], &[r * 1.3, r * 1.2, r * 1.2], 5),
        0.1,
    );
    // empty stirrup on the other side, swung forward
    let c = v(-6.3, -2.4, 14.0);
    f.add(limb(&[ll.p(v(-3.6, 0.0, -2.2)), ll.p(v(-5.3, -0.8, -4.6)), c + v(0.0, 0.0, 1.5)], &vec![r * 1.2; 3], 5), 0.1);
    stirrup(cfg, f, c, v(1.0, 0.3, 0.0), 1.0);
}

fn stirrup(cfg: &Cfg, f: &mut Field, c: V3, n: V3, s: f64) {
    let n = n.unit();
    let e = v(0.0, 0.0, 1.0).cross(n);
    let r = cfg.pick(0.4, 0.56);
    let pp = [[0.0, 1.6], [-0.95, 0.9], [-1.3, -0.4], [-1.15, -1.3], [1.15, -1.3], [1.3, -0.4], [0.95, 0.9], [0.0, 1.6]]
        .into_iter()
        .map(|[x, z]| c + e * x * s + v(0.0, 0.0, z * s))
        .collect::<Vec<_>>();
    for (a, b) in pp.windows(2).map(|w| (w[0], w[1])) {
        f.add(Cone(a, b, r, r), 0.05);
    }
    f.add(Cone(pp[3], pp[4], r * 1.25, r * 1.25), 0.05);
}

/// What is left of the caparison, streaming from the croup, and the tail.
fn rags(cfg: &Cfg, f: &mut Field, _sp: &Cubic) {
    let top = vec![T.p(v(0.9, 4.2, 2.2)), T.p(v(0.6, 6.4, 2.5)), T.p(v(0.2, 8.8, 2.2)), T.p(v(0.0, 11.0, 1.4))];
    let mid = vec![T.p(v(-4.9, 4.0, -0.6)), T.p(v(-5.2, 6.4, -0.6)), T.p(v(-5.2, 9.2, -0.8)), T.p(v(-4.4, 12.2, -1.2))];
    let bot = vec![v(-7.4, 4.6, 11.4), v(-8.0, 8.4, 9.8), v(-8.6, 12.4, 10.2), v(-8.4, 16.4, 12.0)];
    f.add(
        yokai::cloth(
            cfg,
            &top,
            &mid,
            &Drape {
                wave: 0.4,
                n: 3.0,
                rag: 0.0,
                belly: 1.2,
                out: T.r * v(-0.5, 0.0, 1.0),
                size: 11.0,
                half: Some(cfg.pick(0.42, 0.6)),
                ..Drape::default()
            },
        ),
        0.12,
    );
    f.add(
        yokai::cloth(
            cfg,
            &mid,
            &bot,
            &Drape {
                wave: 0.95,
                n: 3.0,
                rag: 2.6,
                seed: 1.3,
                belly: 0.8,
                out: v(-1.0, 0.1, 0.25),
                size: 13.0,
                half: Some(cfg.pick(0.42, 0.6)),
            },
        ),
        0.12,
    );
    f.add(
        limb(&top.iter().copied().map(|p| p + T.r * v(0.0, 0.0, 0.35)).collect::<Vec<_>>(), &vec![cfg.pick(0.4, 0.55); 4], 5),
        0.1,
    );
    // tail: small vertebrae in a plume of dead hair
    let pp = vec![COL[0], v(0.2, 14.6, 18.7), v(0.6, 17.6, 18.0), v(1.2, 20.0, 15.4), v(1.5, 21.6, 11.8)];
    f.add(limb(&pp, &[0.9, 0.8, 0.72, 0.62, 0.5], 7), 0.2);
    let cc = Cubic::new(&(0..5).map(f64::from).collect::<Vec<_>>(), &pp);
    for vv in linspace(0.2, 2.9, 11) {
        f.add(Ellipsoid(cc.at(vv), v(1.05 - 0.12 * vv, 1.05 - 0.12 * vv, 0.42), axes(cc.slope(vv), SKEW)), 0.1);
    }
    for (i, V3([dx, dz, e])) in
        [v(-1.3, 0.2, 9.4), v(1.2, 0.5, 8.2), v(-0.5, 1.1, 10.8), v(0.7, -1.0, 7.2), v(0.0, 0.1, 6.0)].into_iter().enumerate()
    {
        let a = cc.at(1.9 + 0.12 * i as f64);
        let b = v(1.0 + dx * 1.2, 20.6 + 0.5 * (2.1 * i as f64).sin(), 14.4 + dz);
        f.add(
            yokai::rod(cfg, &[a, b, v(1.4 + dx * 1.7, 21.9, e + 2.0), v(1.2 + dx * 1.5, 20.9, e)], &[0.62, 0.7, 0.52, 0.3], 8),
            0.2,
        );
    }
}

/// The knight: on his back behind his horse, one foot in the stirrup, his arms trailing, the sword under one hand.
fn rider(cfg: &Cfg, f: &mut Field) {
    stirrup(cfg, f, STIRRUP, v(1.0, 0.25, 0.0), 1.05);
    let (an, kn, hp) = (STIRRUP + v(0.3, 0.6, -0.3), v(9.9, 4.2, 8.2), v(11.0, 9.0, 4.2));
    let r = cfg.pick(0.6, 0.72);
    // sabaton
    f.add(
        limb(
            &[an + v(0.0, 0.5, -0.5), an + v(-0.1, -0.7, 0.1), an + v(-0.2, -2.3, 0.6), an + v(-0.2, -3.4, 0.6)],
            &[0.85, 0.75, 0.68, cfg.pick(0.35, 0.52)],
            6,
        ),
        0.1,
    );
    bone(f, an, kn, r, 1.25, 1.35, v(1.0, 0.0, 0.0), v(0.0, 0.0, 0.0), 0.1);
    // greave
    f.add(limb(&[an * 0.75 + kn * 0.25 + v(-0.2, -0.3, 0.2), kn * 0.8 + an * 0.2 + v(-0.2, -0.3, 0.2)], &[0.75, 0.9], 4), 0.2);
    bone(f, kn, hp, r * 1.1, 1.3, 1.2, v(1.0, 0.0, 0.0), v(0.0, 0.0, 0.0), 0.1);
    f.add(Ellipsoid(kn + v(0.2, -0.6, 0.5), v(1.15, 0.8, 1.15), M3::ID), 0.12); // poleyn
    // torso in a dented breastplate over a torn mail skirt
    // local z to the head, -y up
    let pp = Local { c: v(11.0, 13.6, 2.9), r: rot(0.0, 0.0, 16.0) * rot(-82.0, 0.0, 0.0), s: 1.0 };
    f.add(pp.ell(v(0.0, 0.0, 0.4), v(2.6, 1.9, 3.0), M3::ID), 0.2);
    f.add(pp.ell(v(0.0, -0.5, 1.1), v(2.3, 1.9, 2.0), M3::ID), 0.2);
    f.add(limb(&[pp.p(v(0.0, -2.3, 2.8)), pp.p(v(0.0, -2.55, 0.8)), pp.p(v(0.0, -1.9, -1.8))], &[0.3, 0.42, 0.3], 5), 0.25);
    for [z, q] in [[-2.2, 2.4], [-3.2, 2.7]] {
        // fauld
        f.add(pp.ell(v(0.0, 0.0, z), v(q, 1.75, 0.75), M3::ID), 0.05);
    }
    f.add(pp.ell(v(0.0, 0.2, -4.2), v(2.8, 1.7, 1.0), M3::ID), 0.15);
    f.add(limb(&[pp.p(v(-1.3, -1.6, 3.1)), pp.p(v(0.0, -1.9, 2.9)), pp.p(v(1.3, -1.6, 3.1))], &vec![0.38; 3], 5), 0.08);
    f.sub(limb(&[pp.p(v(0.7, -2.9, 1.7)), pp.p(v(1.5, -2.6, 0.6))], &[0.45, 0.25], 3), 0.05); // lance hole
    // free leg, thrown out
    let (h2, k2, a2) = (pp.p(v(1.6, 0.2, -4.4)) + v(0.6, 0.0, 0.0), v(17.6, 5.6, 3.6), v(19.6, 0.4, 1.2));
    bone(f, h2, k2, r * 1.1, 1.2, 1.3, v(1.0, 0.0, 0.0), v(0.0, 0.0, 0.0), 0.1);
    bone(f, k2, a2, r, 1.3, 1.2, v(1.0, 0.0, 0.0), v(0.0, 0.0, 0.0), 0.1);
    f.add(Ellipsoid(k2 + v(0.2, 0.0, 0.6), v(1.1, 1.1, 0.8), M3::ID), 0.12);
    f.add(limb(&[a2, a2 + v(0.4, -1.0, 0.7), a2 + v(0.9, -1.6, 1.9)], &[0.8, 0.72, 0.5], 5), 0.12);
    // arms
    for (s, el, wr) in [(1.0, v(16.4, 15.4, 1.2), v(19.0, 11.0, 1.1)), (-1.0, v(5.2, 13.8, 1.2), v(1.0, 16.0, 1.0))] {
        let sh = pp.p(v(s * 2.5, 0.2, 2.2));
        f.add(Ellipsoid(sh + v(s * 0.2, 0.0, 0.3), v(1.35, 1.35, 1.15), M3::ID), 0.1);
        f.add(Ring(sh + v(s * 0.2, 0.0, 0.3), (el - sh).unit(), 1.2, 0.34), 0.08);
        bone(f, sh, el, r * 0.95, 1.2, 1.25, v(1.0, 0.0, 0.0), v(0.0, 0.0, 0.0), 0.1);
        bone(f, el, wr, r * 0.9, 1.25, 1.1, v(1.0, 0.0, 0.0), v(0.0, 0.0, 0.0), 0.1);
        let d = (wr - el).unit();
        let w = d.cross(v(0.0, 0.0, 1.0));
        f.add(Ellipsoid(wr + d * 0.7, v(0.95, 0.85, 0.6), M3([d, w, v(0.0, 0.0, 1.0)])), 0.15);
        for i in 0..cfg.choose(4, 3) {
            let x = (i as f64 - 1.35) * cfg.pick(0.52, 0.75);
            let b = wr + d * 1.2 + w * x;
            f.add(
                limb(
                    &[b, b + d * 1.0 + v(0.0, 0.0, 0.25), b + d * 1.8 + w * x * 0.3 - v(0.0, 0.0, 0.35)],
                    &vec![cfg.pick(0.34, 0.5); 3],
                    4,
                ),
                0.05,
            );
        }
    }
    // sword under the outflung hand, its blade lying along the edge of the base
    let (g, d) = (v(20.1, 8.0, 0.8), v(0.1, -1.0, 0.0).unit());
    let w = d.cross(v(0.0, 0.0, 1.0));
    f.add(FlatCone::new(g, g + d * 10.0, 0.95, cfg.pick(0.5, 0.6), cfg.pick(0.75, 1.1), w).rounded(0.2), 0.05);
    f.add(Cone(g - d * 3.0, g, cfg.pick(0.45, 0.58), cfg.pick(0.45, 0.58)), 0.06);
    f.add(limb(&[g + w * 1.9 + d * 0.3, g, g - w * 1.9 + d * 0.3], &vec![cfg.pick(0.45, 0.58); 3], 4), 0.08);
    f.add(Sphere(g - d * 3.5, 0.75), 0.08);
    // skull, thrown back
    let n = pp.p(v(0.0, 0.2, 3.6));
    let c = n + pp.r * v(0.0, 0.0, 1.0) * 2.6 + v(0.0, 0.0, -0.3);
    f.add(limb(&[n - pp.r * v(0.0, 0.0, 0.6), c], &[0.95, 0.9], 3), 0.2);
    let ff = v(-0.45, 0.25, 0.75).unit();
    let z = (v(-0.2, 1.0, 0.0) - ff * ff.dot(v(-0.2, 1.0, 0.0))).unit();
    boned::skull(cfg, f, &Local { c: c + v(0.0, 0.0, 0.5), r: M3([(-ff).cross(z), -ff, z]), s: 0.92 });
}

/// Rough pole from a to b with bark furrows; `point`: sharpened length at b; `broken`: torn end at b.
fn timber(cfg: &Cfg, f: &mut Field, a: V3, b: V3, ra: f64, rb: f64, seed: f64, point: f64, broken: f64, k: f64) {
    let d = (b - a).unit();
    let ll = (b - a).len();
    let mm = axes(d, SKEW);
    let tip = cfg.pick(0.28, 0.42);
    let amp = cfg.pick(0.1, 0.06);
    let fn_ = move |p: V3| {
        let V3([x, y, z]) = mm.inv(p - a);
        let w = y.atan2(x);
        let r = if point == 0.0 { interp(z, &[0.0, ll], &[ra, rb]) } else { interp(z, &[0.0, ll - point, ll], &[ra, rb, tip]) };
        let mut r = r + amp
            * (7.0 * w + 0.5 * (0.9 * z + seed).sin()).sin()
            * (if point == 0.0 { 1.0 } else { ((ll - point - z) / 0.4).clamp(0.0, 1.0) });
        if point != 0.0 {
            // hewn facets
            r = r - 0.1 * ((z - ll + point) / 0.5).clamp(0.0, 1.0) * (2.5 * w).sin().abs();
        }
        let mut end = z - ll;
        if broken != 0.0 {
            end = z
                - ll
                - broken
                    * (0.6 * (3.0 * w + seed).sin() * (5.0 * w + 2.0 * seed).sin() + 0.25 * (9.0 * w).sin())
                    * ((x * x + y * y).sqrt() / 0.9).clamp(0.0, 1.0);
        }
        smax((x * x + y * y).sqrt() - r, (end * 0.45).max(-z), 0.1) * 0.85
    };
    let m = ra.max(rb) + broken + 0.4;
    f.add(Func(fn_, a.min(b) - V3::splat(m), a.max(b) + V3::splat(m)), k);
}

fn lash(cfg: &Cfg, f: &mut Field, c: V3, d: V3, r: f64, turns: usize) {
    let q = cfg.pick(0.34, 0.5);
    for j in 0..turns {
        f.add(Ring(c + d.unit() * (j as f64 - (turns as f64 - 1.0) / 2.0) * q * 1.7, d.unit(), r + 0.05, q), 0.05);
    }
}

fn barricade(cfg: &Cfg, f: &mut Field) {
    timber(cfg, f, STAKE[0], STAKE[1], 1.15, 0.95, 0.4, 5.0, 0.0, 0.08);
    // beam, snapped under the striking hoof
    timber(cfg, f, v(15.6, -13.6, 4.8), v(-4.9, -19.0, 4.0), 1.3, 1.2, 1.7, 0.0, 1.3, 0.08);
    timber(cfg, f, v(-16.6, -14.0, 2.9), v(-5.6, -19.0, 1.5), 1.25, 1.2, 2.9, 0.0, 1.4, 0.08);
    for (a, b, q) in [
        (v(13.6, -18.2, -0.4), v(12.4, -9.4, 12.4), 0.4),
        (v(9.4, -9.8, -0.4), v(12.6, -17.6, 9.6), 2.2),
        (v(6.4, -19.8, -0.4), v(6.9, -11.4, 9.8), 5.2),
    ] {
        timber(cfg, f, a, b, 1.0, 0.9, q, 3.6, 0.0, 0.08);
    }
    timber(cfg, f, v(-11.0, -20.0, -0.4), v(-12.6, -10.8, 7.6), 1.0, 0.9, 3.3, 3.4, 0.0, 0.08);
    timber(cfg, f, v(-14.6, -10.0, -0.4), v(-12.4, -17.4, 6.6), 1.0, 0.95, 6.1, 0.0, 0.9, 0.08);
    let u = v(-20.5, -5.4, -0.8).unit();
    for x in [11.6, 6.4, 1.6] {
        let c = v(15.6, -13.6, 4.8) + u * (15.6 - x) / -u[0];
        lash(cfg, f, c, u, 1.3, 3);
    }
    let vv = v(11.0, -5.0, -1.4).unit();
    lash(cfg, f, v(-16.6, -14.0, 2.9) + vv * 4.0, vv, 1.27, 3);
}

fn field_things(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    for [x, y] in [[4.0, 1.0], [-5.2, 4.6], [-10.0, 14.0], [-14.0, 4.0]] {
        // hoof prints
        let z = lay(f, x, y, 0.0, 3.0)[2];
        f.sub(Ellipsoid(v(x, y, z + 0.25), v(1.6, 1.8, 0.75), M3::ID), 0.12);
        f.add(
            limb(
                &linspace(-2.6, 0.2, 6)
                    .map(|t| t + 1.2)
                    .map(|a| v(x + 1.9 * a.cos(), y + 2.1 * a.sin(), z + 0.05))
                    .collect::<Vec<_>>(),
                &[0.35, 0.5, 0.45, 0.55, 0.4, 0.3],
                4,
            ),
            0.3,
        );
    }
    // clods thrown up round the hind hooves
    for [x, y] in [[4.0, 9.6], [-4.4, 14.8]] {
        for i in 0..9 {
            let a = 2.0 * PI * i as f64 / 9.0 + 0.3;
            let q = rng.uniform(0.6, 1.1);
            f.add(Ellipsoid(v(x + 2.3 * a.cos(), y + 0.3 + 2.3 * a.sin(), 0.35), v(q * 1.1, q, q * 0.9), M3::ID), 0.25);
        }
    }
    // arrows in the ground and in the saddle
    for (a, d, ll) in [
        (v(-17.6, 8.4, -0.2), v(0.25, 0.45, 1.0), 9.0),
        (v(-14.6, 11.4, -0.2), v(-0.1, 0.5, 1.0), 8.0),
        (SADDLE.p(v(-2.4, 1.6, -0.8)), v(-0.65, 0.55, 0.9), 7.0),
    ] {
        arrow(cfg, f, a, d.unit(), ll);
    }
    // splinters, stones, a lost kettle helm
    for _ in 0..12 {
        let a = rng.uniform(0.0, 2.0 * PI);
        let c = v(-5.0, -17.6, 0.0) + v(a.cos() * 4.5, a.sin() * 2.8, 0.0);
        if c[0].hypot(c[1]) > 22.0 {
            continue;
        }
        let w = rng.uniform(0.0, PI);
        let d = v(w.cos(), w.sin(), rng.uniform(-0.05, 0.25)) * rng.uniform(0.8, 1.6);
        let c = lay(f, c[0], c[1], 0.15, 1.5);
        f.add(limb(&[c - d, c + d], &[cfg.pick(0.5, 0.6), cfg.pick(0.32, 0.5)], 2), 0.08);
    }
    for (x, y, r) in [
        (-20.0, -2.0, 1.4),
        (-18.6, -4.4, 0.9),
        (-9.0, 20.0, 1.2),
        (18.8, -8.0, 1.2),
        (20.6, -5.6, 0.8),
        (1.8, -21.8, 0.9),
        (-11.4, 8.4, 0.8),
    ] {
        f.add(Ellipsoid(v(x, y, 0.3), v(r * 1.25, r, r * 0.8), rot(8.0, 10.0, 40.0 * x)), 0.12);
    }
    let hh = Local { c: v(-14.6, -3.2, 1.0), r: rot(-14.0, 12.0, 20.0), s: 1.0 };
    f.add(hh.ell(v(0.0, 0.0, 0.3), v(2.0, 2.2, 2.1), M3::ID), 0.0);
    f.add(hh.ell(v(0.0, 0.0, 0.1), v(3.3, 3.5, cfg.pick(0.5, 0.62)), M3::ID), 0.2);
    f.add(Ring(hh.p(v(0.0, 0.0, 0.1)), hh.r.0[2].unit(), 3.2, cfg.pick(0.36, 0.52)), 0.06);
    f.add(
        limb(
            &[
                hh.p(v(0.0, 2.1, 0.7)),
                hh.p(v(0.0, 1.3, 2.05)),
                hh.p(v(0.0, 0.0, 2.5)),
                hh.p(v(0.0, -1.3, 2.05)),
                hh.p(v(0.0, -2.1, 0.7)),
            ],
            &vec![0.34; 5],
            6,
        ),
        0.1,
    );
}

fn arrow(cfg: &Cfg, f: &mut Field, a: V3, d: V3, ll: f64) {
    let r = cfg.pick(0.42, 0.58);
    f.add(Cone(a, a + d * ll, r, r), 0.08);
    let u = axes(d, SKEW);
    for i in 0..3 {
        let w = 2.0 * PI * i as f64 / 3.0 + 0.4;
        let o = u.0[0] * w.cos() + u.0[1] * w.sin();
        f.add(
            FlatCone::new(a + d * (ll - 2.6) + o * 0.45, a + d * (ll - 0.5) + o * 0.6, 0.65, 0.62, cfg.pick(0.68, 1.1), o)
                .rounded(0.15),
            0.06,
        );
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1571;
    let diam = 50.0;
    let rr = base_dims(50.0).0;
    let mut rng = Rng::new(seed);
    let mut f = yokai::new_field(cfg, diam, 42.0, cfg.pick(0.115, 0.13));
    f.add(yokai::ground(rr, Style::Earth, seed, 0.0, 1.25), 0.0);
    field_things(cfg, &mut f, &mut rng);
    barricade(cfg, &mut f);
    ribs(cfg, &mut f);
    let (sp, u) = column(cfg, &mut f);
    girdles(cfg, &mut f);
    foreleg(cfg, &mut f, 1.0, v(5.2, -15.4, 20.8), v(5.6, -17.6, 15.6), v(5.6, -14.8, 13.2), v(0.0, -0.7, -0.8));
    foreleg(cfg, &mut f, -1.0, v(-4.1, -14.9, 14.8), v(-4.3, -17.8, 9.9), v(-4.3, -19.3, 5.2), v(0.0, -1.0, 0.2));
    hindleg(cfg, &mut f, 1.0, v(4.3, 4.6, 11.2), v(4.0, 11.8, 8.6), v(4.0, 10.9, 3.5), v(4.0, 9.4, 0.15), v(0.0, -1.0, 0.0));
    hindleg(
        cfg,
        &mut f,
        -1.0,
        v(-4.2, 5.8, 10.6),
        v(-4.2, 13.6, 9.6),
        v(-4.4, 16.0, 4.0),
        v(-4.4, 14.4, 0.15),
        v(0.0, -1.0, 0.0),
    );
    crinet(cfg, &mut f, &sp, &u);
    saddle(cfg, &mut f);
    rags(cfg, &mut f, &sp);
    rider(cfg, &mut f);
    head(cfg, &mut f);
    f.map(|_, d| d - cfg.pick(0.04, 0.09));
    let head_top = HD.p(v(0.0, -0.4, 2.3))[2];
    figure(yokai::finish(cfg, &mut f, diam, cfg.vox(0.015))?, &[("head_top", head_top)])
}

//! Kasa-obake, Small, 25 mm base: the haunted paper umbrella of Japanese folklore, a parasol thrown away after long
//! service that has come to life. It hides among ordinary umbrellas on wet nights, springs out on its one leg, and gives
//! whoever is passing a great wet lick.
use crate::bases::{base_dims, heightfield, Style};
use crate::geom::{linspace, modulo, rot, v, M3, V3};
use crate::kits::human;
use crate::kits::limbs::limb;
use crate::kits::monster::yokai;
use crate::kits::prims::{Posed, Strap};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Cuboid, Ellipsoid, Field, Func, Local, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::LazyLock;

const NRIB: f64 = 16.0;
const HC: f64 = 10.2;
/// Axes of the canopy: across, ahead and up.
static M: LazyLock<M3> = LazyLock::new(|| {
    let M3([x, y, z]) = rot(20.0, -9.0, 12.0);
    M3([x, -y, z])
});
const C0: V3 = v(-0.7, 1.3, 10.6);
const JIZO: V3 = v(6.7, -5.7, 0.0);
const EA: f64 = 0.0;
const EW: f64 = 5.75;
const ER: f64 = 2.2;
const MW: f64 = 2.0;
const MA: f64 = 0.6;
static FR: LazyLock<M3> = LazyLock::new(|| rot(11.0, 0.0, 6.0));
const ANK: V3 = v(-0.25, 1.75, 4.75);
const KNEE: V3 = v(0.25, -1.75, 8.1);
const FS: f64 = 1.22;
const PC: [f64; 2] = [0.05, -0.5];
fn at(x: f64, y: f64, z: f64) -> V3 {
    C0 + (*M * (v(x, y, z)))
}

/// Canopy radius at height w above the hem: a shallow bell that flares at the hem.
fn prof(w: f64) -> f64 {
    let t = (w / HC).clamp(0.0, 1.0);
    0.8 + 5.4 * (1.0 - t).powf(0.86) + 0.8 * (1.0 - t).powi(5)
}

/// Point on the canopy at angle a from straight ahead (positive to its left), height w, moved out along the normal.
fn on(a: f64, w: f64, out: f64) -> V3 {
    let r = prof(w);
    let s = (prof(w + 0.05) - prof(w - 0.05)) / 0.1;
    let n = v(a.sin(), a.cos(), -s).unit();
    at(r * a.sin(), r * a.cos(), w) + (*M * (n) * out)
}

fn nrm(a: f64, w: f64) -> V3 {
    (on(a, w, 1.0) - on(a, w, 0.0)).unit()
}

fn local(p: V3) -> V3 {
    M.inv(p - C0)
}

fn canopy(cfg: &Cfg, f: &mut Field) -> f64 {
    let wall = cfg.pick(1.05, 1.7);
    let nz = Noise3::new(1.3, 5);
    let fn_ = move |p: V3| {
        let V3([x, y, w]) = local(p);
        let (r, a) = ((x * x + y * y).sqrt(), x.atan2(y));
        let t = (w / HC).clamp(0.0, 1.0);
        let mid = (NRIB * a / 2.0).sin().abs(); // 0 on a rib, 1 between
        let face = (-(a / 0.62).powi(4)).exp();
        let rr = prof(w) * (1.0 - (0.035 + 0.055 * (1.0 - t)) * mid * (1.0 - 0.8 * face));
        let rr = rr + 0.35 * (1.0 - t).powi(4) * (2.0 * a + 0.9).sin(); // billowing hem
        let ring = cfg.pick(0.13, 0.2) * ((0.95 - (w - 5.4).abs()) / 0.12).clamp(0.0, 1.0) * (1.0 - face);
        let mut crease = cfg.pick(0.05, 0.0) * nz.at(p);
        let zz = (modulo(NRIB * a / PI, 2.0) - 1.0).abs(); // thread laced to and fro through the hem
        for q in [zz, 1.0 - zz] {
            crease = crease + cfg.pick(0.13, 0.0) * (-((w - 1.25 - 0.75 * q) / 0.13).powi(2)).exp() * (1.0 - face);
        }
        let out = ((r - rr - ring - crease) * 0.8).max(w - HC);
        let hem = (0.75 * mid.powf(1.6) + 0.3 * (3.0 * a + 1.0).sin() - w) * 0.8;
        let inn = smax((r - rr + wall) * 0.8, w - 5.6 + 0.4 * r, 0.3);
        let inn = smax(inn, y - 0.4 * prof(w), 0.5); // solid behind the face
        smax(smax(out, hem, cfg.pick(0.25, 0.4)), -inn, cfg.pick(0.25, 0.4))
    };
    f.add(Func(fn_, C0 - V3::splat(11.5), C0 + V3::splat(11.5)), 0.0);
    wall
}

fn ribs(cfg: &Cfg, f: &mut Field) {
    for j in 0..NRIB as usize {
        let a = 2.0 * PI * j as f64 / NRIB;
        let c = modulo(a + PI, 2.0 * PI) - PI;
        // one snapped rib; the middle ones end above the mouth
        let lo = if j == 11 {
            3.4
        } else {
            if c.abs() < 0.3 {
                2.6
            } else {
                -0.35
            }
        };
        let ws = linspace(lo, HC - 0.5, 9).collect::<Vec<_>>();
        let rr = |w: f64| prof(w) + 0.35 * (1.0 - (w / HC).clamp(0.0, 1.0)).powi(4) * (2.0 * a + 0.9).sin() - 0.06;
        if c.abs() > 0.3 {
            f.add(
                limb(
                    &ws.iter().copied().map(|w| at(rr(w) * a.sin(), rr(w) * a.cos(), w)).collect::<Vec<_>>(),
                    &vec![cfg.pick(0.33, 0.52); 9],
                    3,
                ),
                0.08,
            );
        }
        if j == 11 {
            // snapped, its lower half sticking out
            let p = on(a, 3.5, 0.0);
            f.add(
                limb(
                    &[p, p + nrm(a, 3.5) * 0.9 - M.0[2] * 0.9, p + nrm(a, 3.5) * 2.0 - M.0[2] * 1.5],
                    &[cfg.pick(0.4, 0.58), cfg.pick(0.38, 0.56), cfg.pick(0.31, 0.54)],
                    5,
                ),
                0.08,
            );
        }
        if j % 2 == 1 && c.abs() > 0.5 {
            // spreaders
            f.add(
                Cone(at(0.0, 0.0, 2.2), at(4.6 * a.sin(), 4.6 * a.cos(), 1.5), cfg.pick(0.36, 0.55), cfg.pick(0.36, 0.55)),
                0.12,
            );
        }
    }
    f.add(Cone(at(0.0, 0.0, 5.0), at(0.0, 0.0, 0.0), 0.8, 0.8), 0.3); // shaft
    f.add(Cone(at(0.0, 0.0, 2.7), at(0.0, 0.0, 1.7), 1.15, 1.15), 0.12); // runner
                                                                         // paper cap tied over the crown
    f.add(Cone(at(0.0, 0.0, HC - 1.9), at(0.0, 0.0, HC + 0.3), 1.75, 1.05), 0.1);
    for j in 0..8 {
        let a = 2.0 * PI * (j as f64 + 0.3) / 8.0;
        let d = v(a.sin(), a.cos(), 0.0);
        f.add(
            limb(
                &[
                    C0 + (*M * (d * 1.0 + v(0.0, 0.0, HC - 0.2))),
                    C0 + (*M * (d * 1.75 + v(0.0, 0.0, HC - 1.5))),
                    C0 + (*M * (d * 2.35 + v(0.0, 0.0, HC - 2.45 - 0.25 * (j % 2) as f64))),
                ],
                &[0.42, 0.55, cfg.pick(0.42, 0.55)],
                5,
            ),
            0.22,
        );
    }
    let up = M.0[2];
    f.add(Ring(at(0.0, 0.0, HC + 0.1), up.unit(), 1.0, cfg.pick(0.32, 0.5)), 0.05);
    f.add(limb(&[at(0.0, 0.0, HC), at(0.0, 0.0, HC + 1.0), at(0.05, -0.05, HC + 2.0)], &[0.85, 0.7, 0.62], 5), 0.15);
    f.add(Ellipsoid(at(0.5, 0.95, HC + 0.1), v(0.5, 0.42, 0.42), *M), 0.12); // knot
}

/// Two rents in the paper (left flank and back) with curling edges, and a stitched patch.
fn tears(cfg: &Cfg, f: &mut Field) {
    let rents = [[2.0 * PI * 4.5 / NRIB, 2.9, 1.5, 0.58], [2.0 * PI * 8.5 / NRIB, 2.6, 1.7, 0.62]];
    for [a, w, ln, wd] in cfg.choose(&rents[..], &[]).iter().copied() {
        let (n, u) = (nrm(a, w), (on(a, w + 0.5, 0.0) - on(a, w - 0.5, 0.0)).unit());
        let s = n.cross(u);
        let c = on(a, w, 0.0);
        let rr = M3([s, n, u]);
        for (q, e, z) in [([0.0, 0.3], ln * 0.62, 8.0), ([0.12, -0.75], ln * 0.55, -14.0)] {
            f.sub(Ellipsoid(c + s * q[0] + u * q[1], v(wd, 1.7, e), rr * rot(0.0, z, 0.0)), 0.14);
        }
        for [sg, z] in [[1.0, 0.3], [-1.0, -0.45]] {
            // curled flaps
            let b = c + s * sg * (wd + 0.05) + u * z - n * 0.35;
            f.add(
                limb(
                    &[b - u * 0.5, b + n * 0.42 + s * sg * 0.05, b + n * 0.5 + u * 0.4 + s * sg * 0.3],
                    &[cfg.pick(0.32, 0.5), cfg.pick(0.36, 0.52), cfg.pick(0.31, 0.5)],
                    5,
                ),
                0.12,
            );
        }
    }
    let (a, w) = (2.0 * PI * 6.5 / NRIB, 3.0);
    let (n, u) = (nrm(a, w), (on(a, w + 0.5, 0.0) - on(a, w - 0.5, 0.0)).unit());
    let rr = M3([n.cross(u), n, u]) * rot(0.0, 9.0, 0.0);
    let ll = Local { c: on(a, w, -0.12), r: rr, s: 1.0 };
    f.add(ll.cuboid(v(0.0, 0.0, 0.0), v(0.95, 0.38, 1.0), 0.12, M3::ID), 0.05);
    if !cfg.fdm {
        for [x, z] in
            [[-0.95_f64, 0.5_f64], [-0.95, -0.4], [0.95, 0.4], [0.95, -0.5], [-0.4, 1.0], [0.45, 1.0], [0.4, -1.0], [-0.45, -1.0]]
        {
            let e = if x.abs() > 0.9 { v(0.32, 0.0, 0.0) } else { v(0.0, 0.0, 0.32) };
            let q = v(x, 0.28, z);
            f.add(ll.cone(q - e, q + e, 0.16, 0.16), 0.05);
        }
    }
}

/// Outline of the mouth: s from -1 to 1 across it, sg 1 the upper lip, -1 the lower. Returns (a, w).
fn lip(s: f64, sg: f64) -> [f64; 2] {
    let b = (1.0 - s * s).max(0.0).sqrt();
    [s * MA, MW + 1.0 * s * s + (if sg > 0.0 { 0.68 } else { -1.4 }) * b]
}

fn face(cfg: &Cfg, f: &mut Field) {
    let mut ops = Vec::new();
    // flesh under the paper: muzzle, cheeks, brow
    let n = nrm(0.0, MW);
    let ff = M3([M.0[0], n, M.0[0].cross(n)]);
    ops.push(add(Ellipsoid(on(0.0, MW + 0.15, -0.75), v(3.3, 1.55, 1.9), ff), 0.6));
    for s in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(on(s * 0.62, MW + 1.35, -0.25), v(0.95, 0.8, 0.8), ff), 0.5));
    }
    // eye
    let look = (nrm(0.0, EW) + v(0.24, -0.35, -0.22)).unit(); // rolls down toward the statue
    let c = on(EA, EW, 0.15);
    let en = nrm(0.0, EW);
    let side = M.0[0];
    let upv = side.cross(en);
    let upv = if upv.dot(M.0[2]) > 0.0 { upv } else { -upv };
    ops.push(add(Ellipsoid(c - en * 0.75, v(2.75, 1.6, 2.6), M3([side, en, upv])), 0.7));
    ops.push(sub(Sphere(c + en * 0.5, ER + 0.05), 0.25));
    ops.push(add(Sphere(c, ER), 0.12));
    f.apply_ops(&ops);
    ops.clear();
    let mut lid = |ax: V3, r: f64, cutoff: f64, k: f64| {
        let ax = ax.unit();
        let fn_ = {
            let cfg = *cfg;
            move |p: V3| {
                let (x, y, z) = (p[0] - c[0], p[1] - c[1], p[2] - c[2]);
                let d = (x * x + y * y + z * z).sqrt();
                let vv = x * ax[0] + y * ax[1] + z * ax[2];
                let b = x * side[0] + y * side[1] + z * side[2];
                let rr = r + cfg.pick(0.07, 0.0) * (5.5 * vv).sin() * vv.clamp(0.0, 1.0);
                smax(d - rr, (cutoff + 0.07 * b * b - vv) * 0.9, 0.34)
            }
        };
        ops.push(add(Func(fn_, c - V3::splat(r) - V3::splat(0.2), c + V3::splat(r) + V3::splat(0.2)), k));
    };
    lid(upv + en * 0.42 + side * 0.1, ER + cfg.pick(0.42, 0.6), 1.18, 0.16);
    lid(-upv + en * 0.1, ER + cfg.pick(0.36, 0.55), 1.66, 0.16);
    let u1 = look.cross(upv).unit();
    let u2 = u1.cross(look);
    let lr = M3([u1, u2, look]);
    ops.push(add(Ring(c + look * (ER * 0.84), look.unit(), ER * 0.5, cfg.pick(0.17, 0.26)), 0.05)); // iris
    ops.push(sub(Ellipsoid(c + look * (ER + 0.02), v(0.6, 0.6, 0.5), lr), 0.05)); // pupil
    ops.push(add(Sphere(c + look * (ER - 0.1) + u2 * 0.42 - u1 * 0.4, cfg.pick(0.27, 0.0001)), 0.03)); // glint
                                                                                                       // brow: heavy folds over
                                                                                                       // the lid, meeting in a
                                                                                                       // frown
    for s in [-1.0, 1.0] {
        let q = [v(0.0, 2.35, 0.3), v(1.0, 2.85, 0.1), v(2.2, 2.35, -0.6), v(2.9, 1.1, -1.25)]
            .into_iter()
            .map(|V3([x, z, y])| c + side * s * x + upv * z + en * y)
            .collect::<Vec<_>>();
        ops.push(add(limb(&q, &[0.6, 0.72, 0.6, 0.45], 6), 0.6));
        if !cfg.fdm {
            for i in 0..3 {
                // crow's feet
                let d = (25.0 - 24.0 * i as f64).to_radians();
                let b = c + side * s * 2.35 - en * 0.62 + upv * (0.2 - 0.45 * i as f64);
                ops.push(add(limb(&[b, b + side * s * 0.7 * d.cos() - en * 0.45 + upv * 0.7 * d.sin()], &[0.2, 0.16], 3), 0.1));
            }
        }
    }
    // mouth
    for s in linspace(-0.93, 0.93, 13) {
        let ([a, w1], [_, w0]) = (lip(s, 1.0), lip(s, -1.0));
        let h = (w1 - w0) / 2.0;
        let nn = nrm(a, (w0 + w1) / 2.0);
        let t = (on(a + 0.05, 2.0, 0.0) - on(a - 0.05, 2.0, 0.0)).unit();
        ops.push(sub(
            Ellipsoid(
                on(a, (w0 + w1) / 2.0, 0.55),
                v(0.55, cfg.pick(1.6, 1.2), h * cfg.pick(1.12, 1.0)),
                M3([t, nn, t.cross(nn)]),
            ),
            0.08,
        ));
    }
    for sg in [1.0, -1.0] {
        let ll = linspace(-1.0, 1.0, 15).map(|s| lip(s, sg)).collect::<Vec<_>>();
        let rr = linspace(0.0, PI, 15).map(|tt| (0.33 + 0.16 * tt.sin()).max(cfg.pick(0.0, 0.6))).collect::<Vec<_>>();
        ops.push(add(
            limb(&ll.iter().map(|&[a, w]| on(a, w, 0.72 + (if sg < 0.0 { 0.1 } else { 0.0 }))).collect::<Vec<_>>(), &rr, 3),
            cfg.pick(0.18, 0.3),
        ));
    }
    for (s, ln, r) in
        [(-0.74, 0.55, 0.36), (-0.47, 0.8, 0.42), (-0.17, 0.6, 0.4), (0.15, 0.85, 0.43), (0.46, 0.62, 0.4), (0.74, 0.5, 0.35)]
    {
        let [a, w] = lip(s, 1.0);
        let t = (on(a + 0.05, w, 0.0) - on(a - 0.05, w, 0.0)).unit();
        let q = on(a, w - 0.2 - ln / 2.0, 0.65);
        let nn = nrm(a, w);
        ops.push(add(Cuboid(q, v(r, cfg.pick(0.32, 0.55), ln / 2.0 + 0.3), 0.14, M3([t, nn, t.cross(nn)])), cfg.pick(0.08, 0.2)));
    }
    for [s, ln] in cfg.choose(&[[-0.62, 0.5], [-0.36, 0.42]][..], &[][..]).iter().copied() {
        // two left below
        let [a, w] = lip(s, -1.0);
        let q = on(a, w + 0.2, 0.5);
        ops.push(add(Cone(q, q + M.0[2] * ln, cfg.pick(0.42, 0.6), cfg.pick(0.36, 0.55)), 0.15));
    }
    f.apply_ops(&ops);
}

fn tongue(cfg: &Cfg, f: &mut Field) {
    let h = JIZO + v(0.0, 0.0, 6.35); // centre of the statue's head
    let a = on(0.08, MW - 0.35, -0.9);
    let b = on(0.1, MW - 0.45, 0.8);
    let qq = vec![
        a,
        b,
        b * 0.6 + h * 0.4 + v(0.0, -1.5, 0.35),
        h + v(-1.35, -0.75, 1.3),
        h + v(0.15, -0.35, 1.85),
        h + v(1.55, -0.25, 0.75),
        h + v(1.95, -0.5, -0.75),
        h + v(2.75, -0.75, -1.35),
    ];
    let ss = vec![
        M.0[0],
        M.0[0],
        v(0.55, 0.75, 0.0),
        v(0.1, 1.0, -0.05),
        v(0.0, 1.0, 0.0),
        v(0.0, 1.0, 0.0),
        v(0.0, 1.0, 0.05),
        v(0.1, 1.0, 0.1),
    ];
    let mut thick = [cfg.pick(0.5, 0.65); 8];
    thick[7] = cfg.pick(0.42, 0.6);
    f.add(Strap::new(&qq, &ss, &[1.15, 1.3, 1.3, 1.25, 1.25, 1.15, 0.95, 0.62], &thick, 0.2), 0.12);
}

fn leg(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let hip = at(0.0, -0.1, 0.9);
    let d = (ANK - KNEE).unit();
    let th = (KNEE - hip).unit();
    let mut ops = vec![
        add(limb(&[hip, hip * 0.5 + KNEE * 0.5 + v(0.0, 0.1, 0.05), KNEE], &[1.65, 1.6, 1.08], 6), 0.3),
        add(limb(&[KNEE, KNEE * 0.62 + ANK * 0.38, ANK + d * -0.5, ANK], &[1.08, 1.12, 0.74, 0.74], 6), 0.35),
    ];
    let back = v(0.0, 1.0, 0.75).unit();
    let m = KNEE * 0.62 + ANK * 0.38;
    let x = d.cross(back).unit();
    for s in [-1.0, 1.0] {
        // calf heads, thigh muscles
        ops.push(add(Ellipsoid(m + back * 0.5 + x * s * 0.45, v(0.7, 0.75, 1.55), M3([x, d.cross(x), d])), 0.25));
        let t = hip * 0.35 + KNEE * 0.65;
        ops.push(add(
            Ellipsoid(t + x * s * 0.62 - th.cross(x).unit() * -0.3, v(0.62, 0.7, 1.35), M3([x, th.cross(x), th])),
            0.25,
        ));
    }
    // kneecap shin Achilles tendon
    ops.push(add(Ellipsoid(KNEE + v(0.0, -0.72, -0.05), v(0.72, 0.5, 0.78), rot(-12.0, 0.0, 0.0)), 0.18));
    ops.push(add(limb(&[KNEE + v(0.0, -0.6, -0.8), m - back * 0.95], &[0.4, 0.3], 4), 0.25));
    ops.push(add(limb(&[m + back * 0.7 + d * 0.9, ANK + v(0.0, 0.55, 0.3)], &[0.42, 0.36], 4), 0.25));
    let o = v(0.0, 0.0, 0.0);
    let (body, mut det) = human::bare_foot_ops(cfg, o, v(0.0, -1.0, 0.0), -1.5 * FS + 0.12, FS, 1.0);
    if cfg.fdm {
        det.retain(|q| !q.cut);
    }
    ops.extend(body.into_iter().chain(det).map(|q| Op { prim: Box::new(Posed(q.prim, *FR, ANK)), ..q }));
    f.apply_ops(&ops);
    // hair combed down the shin and calf
    if !cfg.fdm {
        for i in 0..40 {
            let t = 0.3 + 0.5 * modulo(i as f64 * 0.618, 1.0);
            let a = rng.uniform(0.0, 2.0 * PI);
            let q = KNEE + (ANK - KNEE) * t;
            let e = d.cross(v(0.2, 1.0, 0.3)).unit();
            let n = e * a.cos() + d.cross(e) * a.sin();
            if let Some(p) = f.surface_point(q, n, 2.6) {
                let j = n * 0.02 + d.cross(n).unit() * rng.uniform(-0.2, 0.2);
                f.add(
                    limb(
                        &[p - n * 0.16 - d * 0.25, p + d * 0.1 + j - n * 0.08, p + d * 0.5 + j * 2.0 - n * 0.06],
                        &[0.12, 0.17, 0.12],
                        4,
                    ),
                    0.06,
                );
            }
        }
    }
    // geta
    let gg = Local { c: ANK + *FR * v(0.0, -1.35 * FS, -1.5 * FS), r: *FR, s: 1.0 };
    let ht = cfg.pick(0.4, 0.55);
    let board = move |p: V3| {
        let dd = v(p[0] - gg.c[0], p[1] - gg.c[1], p[2] - gg.c[2]);
        let [xx, yy, z] = FR.inv(dd).0;
        let grain = cfg.pick(0.045, 0.0) * (9.0 * xx + 0.9 * (0.9 * yy).sin()).sin();
        let w = 1.42 - 0.02 * yy.powi(2);
        smax(smax(xx.abs() - w, yy.abs() - 3.15, 0.55), (z + ht).abs() - ht + grain, 0.12) * 0.9
    };
    f.add(Func(board, gg.c - V3::splat(4.2), gg.c + V3::splat(4.2)), 0.05);
    for y in [-1.35, 1.45] {
        f.add(gg.cuboid(v(0.0, y, -2.0 * ht - 0.75), v(1.3, cfg.pick(0.42, 0.58), 0.95), 0.08, M3::ID), 0.08);
    }
    let vv = v(0.2, -1.62 * FS + 0.4, 0.55);
    f.add(gg.cone(vv - v(0.0, 0.0, 0.7), vv + v(0.0, 0.0, 0.35), cfg.pick(0.32, 0.5), cfg.pick(0.32, 0.5)), 0.05);
    for s in [-1.0, 1.0] {
        f.add(
            limb(
                &[
                    gg.p(vv + v(0.0, 0.0, 0.35)),
                    gg.p(v(s * 0.85, -0.7, 1.28)),
                    gg.p(v(s * 1.22, 0.6, 0.75)),
                    gg.p(v(s * 1.12, 1.25, -0.1)),
                ],
                &[cfg.pick(0.33, 0.52), cfg.pick(0.4, 0.55), cfg.pick(0.4, 0.55), cfg.pick(0.36, 0.52)],
                6,
            ),
            0.06,
        );
    }
    /* `f64` value */
}

fn ground(cfg: &Cfg, f: &mut Field, r_top: f64, seed: u64) -> f64 {
    let height = heightfield(Style::Flagstone, seed);
    let fn_ = move |p: V3| {
        let r = (p[0] * p[0] + p[1] * p[1]).sqrt();
        let hf = height(p[0], p[1]);
        let top = -0.15 + (hf + 0.15) * ((r_top - 0.15 - r) / 0.9).clamp(0.0, 1.0);
        let (x, y) = (p[0] - PC[0], (p[1] - PC[1]) * 0.8);
        let (q, a) = ((x * x + y * y).sqrt(), y.atan2(x));
        let edge = 5.3 + 0.55 * (2.0 * a + 0.4).sin() + 0.35 * (5.0 * a).sin() + 0.2 * (9.0 * a + 1.0).sin();
        let water = 0.42 + cfg.pick(0.12, 0.1) * (4.6 * q).sin() * (1.25 - q / 6.0).clamp(0.0, 1.0);
        let g = (p[2] - top).min(smax(p[2] - water, (q - edge) * 0.6, 0.35));
        g * 0.8
    };
    f.add(Func(fn_, v(-12.5, -12.5, -0.7), v(12.5, 12.5, 1.0)), 0.0);
    r_top
}

/// Crown of water thrown up round the clog.
fn splash(cfg: &Cfg, f: &mut Field) {
    let th = cfg.pick(0.38, 0.62);
    let crown = move |p: V3| {
        let (x, y) = (p[0] - PC[0] + 0.1, (p[1] - PC[1]) * 0.68);
        let (q, a) = ((x * x + y * y).sqrt(), y.atan2(x));
        let lean = 2.6 + 0.42 * p[2].clamp(0.0, 3.0) + 0.1 * p[2] * p[2];
        let top = 1.45 + 0.35 * (2.0 * a + 2.2).sin() + 0.5 * (9.0 * a + 0.7 * (2.0 * a).sin()).cos();
        smax(((q - lean).abs() - th * (1.25 - 0.18 * p[2])) * 0.75, (p[2] - top) * 0.6, 0.25)
    };
    f.add(Func(crown, v(PC[0] - 5.0, PC[1] - 7.0, 0.0), v(PC[0] + 5.0, PC[1] + 7.0, 2.6)), 0.35);
    for i in 0..9 {
        // beads on the points
        let a0 = 2.0 * PI * i as f64 / 9.0;
        let mut a = a0;
        for _ in 0..8 {
            a = a0 - 0.7 * (2.0 * a).sin() / 9.0;
        }
        let z = 1.75 + 0.35 * (2.0 * a + 2.2).sin();
        let q = 2.6 + 0.42 * z + 0.1 * z * z;
        let p = v(PC[0] - 0.1 + q * a.cos(), PC[1] + q * a.sin() / 0.68, z);
        let o = v(a.cos(), a.sin(), 0.0).unit();
        f.add(
            limb(
                &[p - v(0.0, 0.0, 0.5) - o * 0.2, p + o * 0.12, p + o * 0.3 + v(0.0, 0.0, 0.3)],
                &[cfg.pick(0.4, 0.68), cfg.pick(0.34, 0.62), cfg.pick(0.38, 0.6)],
                5,
            ),
            0.2,
        );
    }
    /* `f64` value */
}

/// Stone Jizo: lotus seat, robe, a jewel held in both hands, cloth bib, a calm round face.
fn jizo(cfg: &Cfg, f: &mut Field) {
    let ll = Local { c: JIZO, r: rot(0.0, 0.0, 10.0), s: 1.0 };
    let nz = Noise3::new(0.8, 9);
    let seat = move |p: V3| {
        let (x, y) = (p[0] - JIZO[0], p[1] - JIZO[1]);
        let (r, a) = ((x * x + y * y).sqrt(), y.atan2(x));
        let pet = (5.0 * a).cos().abs();
        smax(r - 1.95 - 0.28 * pet * (p[2] / 1.2).clamp(0.0, 1.0), p[2] - 1.25 - 0.1 * pet, 0.25) * 0.8
    };
    f.add(Func(seat, JIZO - v(2.5, 2.5, 0.5), JIZO + v(2.5, 2.5, 1.6)), 0.1);
    let robe = move |p: V3| {
        let (x, y) = (p[0] - JIZO[0], p[1] - JIZO[1]);
        let (r, a) = ((x * x + (y * 1.12).powi(2)).sqrt(), y.atan2(x));
        let t = ((p[2] - 1.0) / 4.2).clamp(0.0, 1.0);
        let rr = 1.72 - 0.3 * t - 0.75 * t.powi(5) + cfg.pick(0.09, 0.0) * (9.0 * a).sin() * (1.0 - t);
        smax(r - rr - 0.04 * nz.at(p), p[2] - 5.15, 0.5) * 0.85
    };
    f.add(Func(robe, JIZO + v(-2.2, -2.2, 0.8), JIZO + v(2.2, 2.2, 5.4)), 0.08);
    for s in [-1.0, 1.0] {
        // sleeves to the joined hands
        f.add(
            limb(
                &[ll.p(v(s * 1.25, 0.0, 4.4)), ll.p(v(s * 1.45, -0.5, 3.2)), ll.p(v(s * 0.5, -1.75, 3.05))],
                &[0.55, 0.62, 0.46],
                6,
            ),
            0.12,
        );
        f.add(limb(&[ll.p(v(s * 0.95, -1.05, 2.6)), ll.p(v(s * 0.9, -1.3, 1.7))], &[0.5, 0.42], 4), 0.12);
    }
    let h = v(0.0, -0.1, 6.35);
    f.add(ll.ell(h, v(1.42, 1.42, 1.5), M3::ID), 0.12);
    f.add(ll.ell(h + v(0.0, -0.45, -0.55), v(1.12, 0.95, 0.85), M3::ID), 0.3);
    for s in [-1.0, 1.0] {
        f.add(ll.ell(h + v(s * 1.38, 0.05, -0.2), v(0.26, 0.36, 0.62), M3::ID), 0.08);
        // ears
    }
    // bib
    let bib = move |p: V3| {
        let q = (p[0] - JIZO[0], p[1] - JIZO[1], p[2]);
        let V3([x, y, _]) = ll.r.inv(v(q.0, q.1, 0.0));
        let r = x.hypot(y);
        let z = q.2 - 4.95 + 0.25 * r;
        let sh = 1.3 + 0.62 * (-z).clamp(-0.5, 2.0);
        smax(smax((r - sh).abs() - cfg.pick(0.32, 0.5), x.hypot(z * 1.05) - 1.45, 0.12), y - 0.2, 0.1) * 0.75
    };
    f.add(Func(bib, JIZO + v(-2.4, -2.8, 2.6), JIZO + v(2.4, 1.0, 5.4)), 0.05);
    f.add(ll.sphere(v(0.0, -2.05, 3.62), 0.72), 0.05); // wish-granting jewel in both hands
    for s in [-1.0, 1.0] {
        f.add(ll.ell(v(s * 0.58, -2.05, 3.3), v(0.36, 0.5, 0.42), rot(0.0, s * 35.0, 0.0)), 0.08);
    }
    f.add(Ring(ll.p(v(0.0, -0.05, 5.0)), v(0.0, 0.12, 1.0).unit(), 1.05, cfg.pick(0.33, 0.52)), 0.06);
    // face
    let e = h + v(0.0, -0.1, 0.0);
    for s in [-1.0, 1.0] {
        f.sub(
            limb(
                &[v(s * 0.22, -1.42, -0.2), v(s * 0.52, -1.33, -0.3), v(s * 0.85, -1.12, -0.17)]
                    .into_iter()
                    .map(|q| ll.p(e + q))
                    .collect::<Vec<_>>(),
                &[cfg.pick(0.09, 0.14), cfg.pick(0.14, 0.18), cfg.pick(0.09, 0.14)],
                5,
            ),
            0.05,
        );
    }
    if !cfg.fdm {
        f.add(ll.ell(e + v(0.0, -1.34, -0.5), v(0.2, 0.17, 0.3), M3::ID), 0.1);
    }
    f.sub(
        limb(
            &[v(-0.36, -1.33, -0.88), v(0.0, -1.45, -1.0), v(0.36, -1.33, -0.88)]
                .into_iter()
                .map(|q| ll.p(e + q))
                .collect::<Vec<_>>(),
            &vec![cfg.pick(0.09, 0.14); 3],
            5,
        ),
        0.05,
    );
}

/// Collapsible paper lantern (chochin) lying where the traveller dropped it, its carrying stick beside it.
fn lantern(cfg: &Cfg, f: &mut Field) {
    let rr = rot(0.0, 86.0, -36.0); // its axis lies along local z
    let c = v(-5.7, -6.1, 1.7);
    let body = move |p: V3| {
        let d = v(p[0] - c[0], p[1] - c[1], p[2] - c[2]);
        let [x, y, z] = rr.inv(d).0;
        let r = (x * x + y * y).sqrt();
        let t = (z.abs() / 2.0).clamp(0.0, 1.0);
        let s = 1.62 * (1.0 - 0.62 * t.powf(2.4)).sqrt()
            - cfg.pick(0.16, 0.14) * (PI * z / cfg.pick(0.62, 1.0)).sin().abs().powf(1.5) * -1.0
            - 0.16;
        smax(r - s, z.abs() - 2.0, 0.08) * 0.8
    };
    f.add(Func(body, c - V3::splat(2.8), c + V3::splat(2.8)), 0.05);
    let w = rr.0[2];
    for s in [-1.0, 1.0] {
        f.add(Cone(c + w * s * 1.9, c + w * s * 2.2, 0.98, 0.98), 0.08);
    }
    f.sub(Sphere(c + w * 3.45, 0.75), 0.15); // dished end
    let e = c - w * 2.2;
    f.add(limb(&[e + v(0.0, 0.0, 0.7), e - w * 0.95, e - v(0.0, 0.0, 0.75)], &vec![cfg.pick(0.32, 0.52); 3], 6), 0.06);
    f.add(Cone(v(-8.9, -2.6, 0.55), v(-4.9, -2.2, 0.55), cfg.pick(0.36, 0.52), cfg.pick(0.36, 0.52)), 0.06);
}

/// Straw sandal (waraji), lost in flight.
fn sandal(cfg: &Cfg, f: &mut Field) {
    let (c, rr) = (v(7.7, 3.4, 0.62), rot(5.0, 0.0, -28.0));
    let ll = Local { c: c, r: rr, s: 1.0 };
    let sole = move |p: V3| {
        let d = v(p[0] - c[0], p[1] - c[1], p[2] - c[2]);
        let [x, y, z] = rr.inv(d).0;
        let w = 1.12 - 0.12 * (1.5 * y).cos();
        let weave = cfg.pick(0.09, 0.0) * (6.5 * y).cos() * (5.6 * x).cos();
        smax(smax(x.abs() - w, y.abs() - 2.35, 0.8), z.abs() - cfg.pick(0.36, 0.5) - weave, 0.15) * 0.75
    };
    f.add(Func(sole, c - V3::splat(2.9), c + V3::splat(2.9)), 0.05);
    for s in [-1.0, 1.0] {
        f.add(
            limb(
                &[
                    ll.p(v(0.0, -1.45, 0.2)),
                    ll.p(v(s * 0.55, -0.6, 0.85)),
                    ll.p(v(s * 1.0, 0.5, 0.75)),
                    ll.p(v(s * 0.95, 1.0, 0.1)),
                ],
                &vec![cfg.pick(0.32, 0.52); 4],
                6,
            ),
            0.08,
        );
    }
    /* `f64` value */
}

/// Maple leaf lying on the wet stone: five pointed lobes, veins and a stem.
fn leaf(cfg: &Cfg, f: &mut Field, c: V3, rot_: f64, s: f64) {
    let lobes = [[0.0_f64, 1.75_f64], [48.0, 1.5], [-48.0, 1.5], [100.0, 1.05], [-100.0, 1.05]]
        .into_iter()
        .map(|[a, ll]| [a.to_radians() + rot_, ll * s])
        .collect::<Vec<_>>();
    let fn_ = move |p: V3| {
        let (x, y) = (p[0] - c[0], p[1] - c[1]);
        let mut g = [f64::INFINITY, 0.0];
        for &[a, ll] in &lobes {
            let (u, vv) = (x * a.cos() + y * a.sin(), (-x * a.sin() + y * a.cos()).abs());
            let t = (u / ll).clamp(0.0, 1.0);
            let d = (vv - 0.4 * s * (t * (1.0 - t) * 4.0).sqrt() * (1.25 - 0.5 * t) - cfg.pick(0.12, 0.2)).max((u - ll).max(-u));
            let vein = (if u > 0.0 { (-(vv / 0.11).powi(2)).exp() } else { 0.0 }) * (1.0 - t);
            g = [g[0].min(d), g[1].max(vein)];
        }
        let r2 = x * x + y * y;
        smax(g[0] * 0.7, p[2] - c[2] - 0.06 * r2 / s - cfg.pick(0.1, 0.0) * g[1], 0.08) * 0.85
    };
    f.add(Func(fn_, c - v(1.9 * s, 1.9 * s, 0.9), c + v(1.9 * s, 1.9 * s, 0.5)), 0.04);
    let e = -v(rot_.cos(), rot_.sin(), 0.0);
    f.add(
        limb(
            &[c - v(0.0, 0.0, 0.1), c + e * 0.8 * s, c + e * 1.4 * s + v(-e[1], e[0], 0.0) * 0.3],
            &vec![cfg.pick(0.28, 0.54); 3],
            4,
        ),
        0.15,
    );
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 100;
    let (rr, _, r_top) = base_dims(25.0);
    let mut rng = Rng::new(seed);
    let mut f = Field::new(v(-rr, -rr, -0.7), v(rr, rr, 24.0), cfg.vox(0.085));
    canopy(cfg, &mut f);
    ribs(cfg, &mut f);
    tears(cfg, &mut f);
    face(cfg, &mut f);
    leg(cfg, &mut f, &mut rng);
    let mut g = Field::new(v(-rr, -rr, -0.7), v(rr, rr, 24.0), f.h);
    ground(cfg, &mut g, r_top, seed);
    splash(cfg, &mut g);
    jizo(cfg, &mut g);
    lantern(cfg, &mut g);
    sandal(cfg, &mut g);
    for (c, a, s) in [
        (v(-9.3, 1.6, 0.5), 0.6, 1.0),
        (v(-4.6, 8.6, 0.5), 2.2, 1.15),
        (v(3.6, 9.0, 0.5), -0.5, 0.95),
        (v(1.2, -10.0, 0.5), 1.9, 0.9),
    ] {
        leaf(cfg, &mut g, c, a, s);
    }
    tongue(cfg, &mut g);
    yokai::merge(&mut f, &g, 0.08);
    let head_top = at(0.0, 0.0, HC + 2.6)[2];
    figure(yokai::finish(cfg, &mut f, 25.0, 0.0)?, &[("head_top", head_top)])
}

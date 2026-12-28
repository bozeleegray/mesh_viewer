//! Crawling Claw (#1051), Tiny, 25 mm base: a hanged murderer's hand prowling over the desk of whoever woke it.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{M3, UP, V3, linspace, rot, v};
use crate::kits::common::grain;
use crate::kits::monster::loft::{Loft, cord};
use crate::kits::monster::num::{FieldExt, cumsum, interp3, one_piece};
use crate::kits::props;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Func, Local, Sphere, Tube, smax, smin};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::Arc;

/// A row of a loft: center and three sizes.
fn at6(c: V3, a: f64, b: f64, d: f64) -> [f64; 6] {
    [c[0], c[1], c[2], a, b, d]
}

const BOOK: f64 = 3.3;
/// Three bones through the joints Q (root, middle joint, last joint, tip); creased joints and a long nail.
fn finger(cfg: &Cfg, f: &mut Field, qq: &[V3], r: f64, _sag: f64) {
    let rr = vec![r * 1.12, r * 1.04, r * 0.9, r * 0.72];
    for i in 0..3 {
        let (a, b) = (qq[i], qq[i + 1]);
        f.add(Cone(a, b, rr[i] * 0.95, rr[i + 1] * 0.95), 0.3);
    }
    let bend = (qq[1] - qq[0]).cross(qq[2] - qq[1]).unit();
    for i in [1, 2] {
        let (a, b) = ((qq[i] - qq[i - 1]).unit(), (qq[i + 1] - qq[i]).unit());
        let out = (a - b).unit();
        f.add(Ellipsoid(qq[i] + out * 0.12, v(1.13, 1.05, 1.1) * rr[i], M3([bend, out, bend.cross(out)])), 0.2);
        let ax = (a + b).unit();
        for t in [-0.42, 0.0, 0.42] {
            // creases over the joint
            let c = qq[i] + ax * t * rr[i];
            let ps = [-0.9, -0.45, 0.0, 0.45, 0.9]
                .into_iter()
                .map(|e| f.surface_point(c, (out + bend * e).unit(), 2.0 * r))
                .collect::<Vec<_>>();
            if let Some(ps) = ps.into_iter().collect::<Option<Vec<_>>>() {
                f.sub(
                    cord(&ps, &[0.06, 0.13, 0.16, 0.13, 0.06].into_iter().map(|q| q * cfg.pick(1.0, 0.8)).collect::<Vec<_>>()),
                    0.12,
                );
            }
        }
    }
    let d = (qq[3] - qq[2]).unit();
    let up = ((qq[2] - qq[1]).unit() - d * (qq[2] - qq[1]).unit().dot(d)).unit();
    let nn = Local { c: qq[3] + up * rr[3] * 0.55 + d * 0.3, r: M3([up.cross(d), up, d]), s: 1.0 };
    f.sub(nn.ell(v(0.0, 0.3, -0.55), v(rr[3] * 0.72, 0.2, 0.75), M3::ID), 0.1); // nail bed
    f.add(nn.ell(v(0.0, -0.02, 0.2), v(rr[3] * 0.68, cfg.pick(0.42, 0.55), 1.35), rot(10.0, 0.0, 0.0)), 0.05);
}

fn hand(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    // fore, middle, ring, little
    let roots = vec![v(2.75, -2.5, 9.1), v(0.9, -3.3, 9.55), v(-1.15, -3.0, 9.3), v(-2.95, -1.9, 8.6)];
    // palm: a lofted slab arched across, heel and ball of the thumb
    f.add(
        Loft::new(
            &[
                [0.0, 5.6, 9.35, 2.1, 1.5, 1.4],
                [0.0, 3.6, 9.0, 2.7, 1.45, 1.6],
                [0.0, 1.0, 8.9, 3.5, 1.4, 1.6],
                [0.0, -1.6, 8.9, 3.75, 1.35, 1.35],
                [0.0, -2.9, 8.9, 3.4, 1.1, 1.1],
            ],
            Some(v(0.0, 0.0, 1.0)),
            20,
        ),
        0.2,
    );
    f.add(Ellipsoid(v(2.5, 1.7, 7.7), v(1.6, 2.7, 1.35), rot(0.0, 12.0, 22.0)), 0.6);
    f.add(Ellipsoid(v(-2.3, 2.0, 7.8), v(1.2, 2.8, 1.2), rot(0.0, 0.0, -8.0)), 0.6);
    f.sub(Ellipsoid(v(0.0, 0.6, 6.4), v(1.5, 2.6, 1.0), M3::ID), 0.6);
    let fingers = vec![
        [roots[0], v(3.5, -6.3, 11.3), v(3.7, -8.3, 11.0), v(3.6, -9.6, 9.5)],
        [roots[1], v(1.0, -6.9, 9.4), v(0.9, -7.8, 6.3), v(0.7, -6.5, 4.15)],
        [roots[2], v(-1.7, -6.4, 9.0), v(-2.0, -7.1, 6.1), v(-1.9, -5.8, 4.1)],
        [roots[3], v(-4.2, -4.4, 8.0), v(-4.7, -5.2, 5.7), v(-4.3, -4.0, 4.0)],
    ];
    for (qq, r) in fingers.iter().copied().zip([1.12, 1.15, 1.1, 0.95].into_iter()) {
        f.add(Sphere(qq[0], r * 1.25), 0.45);
        f.add(Ellipsoid(qq[0] + v(0.0, 0.1, 0.6), v(r * 0.8, r, r * 0.75), M3::ID), 0.3);
        finger(cfg, f, &qq, r, 0.12);
    }
    f.add(Cone(v(2.2, 2.4, 7.9), v(5.2, -0.2, 7.5), 1.5, 1.3), 0.5);
    finger(cfg, f, &[v(3.4, 1.4, 7.9), v(5.6, -0.6, 7.6), v(6.3, -2.9, 6.2), v(4.9, -4.3, 4.2)], 1.18, 0.12);
    // wrist and stump
    f.add(
        Loft::new(
            &[
                [0.0, 4.6, 9.3, 2.25, 1.55, 1.5],
                [0.0, 6.6, 9.7, 2.1, 1.6, 1.6],
                [0.0, 8.4, 10.2, 2.25, 1.85, 1.8],
                [0.0, 9.6, 10.5, 2.3, 1.95, 1.9],
            ],
            Some(v(0.0, 0.0, 1.0)),
            16,
        )
        .cap(0.15),
        0.4,
    );
    f.add(Sphere(v(-1.75, 5.1, 10.2), 0.85), 0.35); // knob of the ulna
    let ax = v(0.0, 1.2, 0.33).unit();
    let bb = Local { c: v(0.0, 9.7, 10.55), r: M3([v(1.0, 0.0, 0.0), ax.cross(v(1.0, 0.0, 0.0)), ax]), s: 1.0 };
    f.sub(bb.ell(v(0.0, 0.0, 0.5), v(1.65, 1.3, 0.75), M3::ID), 0.15);
    let n = cfg.pick(9.0, 6.0);
    for i in 0..n as usize {
        // torn skin
        let a = 2.0 * PI * i as f64 / n + 0.2;
        let c = v(1.95 * a.cos(), 1.6 * a.sin(), -0.6);
        f.add(
            bb.cone(
                c,
                c.zip(v(1.06, 1.06, 0.0), |a, b| a * b) + v(0.0, 0.0, rng.uniform(0.0, 0.75)),
                cfg.pick(0.62, 0.75),
                cfg.pick(0.42, 0.65),
            ),
            0.2,
        );
    }
    for [x, y, l, r] in [[-0.85, 0.05, 1.35, 0.66], [0.8, -0.1, 0.85, 0.74]] {
        // ulna and radius, sawn off
        f.add(bb.cone(v(x, y, -1.5), v(x, y, l - r * 0.6), r, r), 0.05);
        f.add(props::cyl(&Local { c: bb.p(v(x, y, 0.0)), r: bb.r, s: 1.0 }, -1.0, l, r * 1.05, r * 1.05, 0.12), 0.05);
        if !cfg.fdm {
            f.sub(bb.sphere(v(x, y, l + 0.05), r * 0.55), 0.04); // marrow
        }
    }
    // tendons and veins over the back
    // a point of the skin above (x, y), raised by d
    let on = |f: &Field, x: f64, y: f64, d: f64| f.surface_point(v(x, y, 8.6), UP, 5.0).map(|p| p + UP * d);
    for q in roots.iter().copied() {
        let ps = [[0.98, q[1] + 0.6], [0.75, -0.2], [0.5, 2.2], [0.3, 4.6]]
            .into_iter()
            .map(|[k, y]| on(f, q[0] * k, y, 0.0))
            .collect::<Vec<_>>();
        if let Some(ps) = ps.into_iter().collect::<Option<Vec<_>>>() {
            f.add(cord(&ps, &[0.4, 0.3, 0.26, 0.24]), 0.35);
        }
    }
    for pts in [
        &[[2.6, 3.6], [2.5, 1.9], [1.9, 0.4], [1.9, -1.4]][..],
        &[[1.95, 0.6], [0.9, -0.5], [-0.1, -1.7]],
        &[[-1.8, 4.2], [-2.3, 2.6], [-1.9, 0.9], [-2.2, -0.8]],
    ] {
        let ps = pts.iter().map(|p| on(f, p[0], p[1], -0.02)).collect::<Vec<_>>();
        if let Some(ps) = ps.into_iter().collect::<Option<Vec<_>>>() {
            f.add(cord(&ps, &vec![cfg.pick(0.24, 0.32); ps.len()]), 0.12);
        }
    }
    // sewn-up gash across the back
    let ps = [[-3.0, 1.7], [-2.0, 1.2], [-0.8, 1.15], [0.5, 0.7], [1.7, 0.75]]
        .into_iter()
        .map(|[x, y]| on(f, x, y, 0.0))
        .collect::<Vec<_>>();
    if let Some(ps) = ps.into_iter().collect::<Option<Vec<_>>>() {
        f.sub(cord(&ps, &[0.16, 0.36, 0.4, 0.36, 0.16]), 0.1);
        let c = Loft::new(&ps.iter().copied().map(|p| [p[0], p[1], p[2], 1.0, 1.0, 1.0]).collect::<Vec<_>>(), None, 30).c;
        for i in [5, 12, 18, 25] {
            let t = (c[i + 1] - c[i - 1]).unit();
            let w = v(0.0, 0.0, 1.0).cross(t).unit();
            let [a, b] = [c[i] + w * 0.75, c[i] - w * 0.75].map(|q| on(f, q[0], q[1], 0.0));
            if let (Some(a), Some(b)) = (a, b) {
                f.add(cord(&[a, (a + b) / 2.0 + v(0.0, 0.0, 0.12), b], &vec![cfg.pick(0.23, 0.38); 3]), 0.05);
            }
        }
    }
    // signet ring
    let (q0, q1) = (fingers[2][0], fingers[2][1]);
    let d = (q1 - q0).unit();
    let side = d.cross(v(0.0, 0.0, 1.0)).unit();
    let rr = Local { c: q0 * 0.4 + q1 * 0.6, r: M3([side, d.cross(side), d]), s: 1.0 };
    f.add(props::ring(&rr, 0.0, 1.12, cfg.pick(0.36, 0.5), 0.0, 0.0, 1.0), 0.04);
    let s = if rr.r.0[1][2] > 0.0 { 1.0 } else { -1.0 };
    f.add(rr.ell(v(0.0, s * 1.4, 0.0), v(0.85, 0.42, 0.75), M3::ID), 0.05);
    f.sub(rr.ell(v(0.0, s * 1.88, 0.0), v(0.45, 0.2, 0.38), M3::ID), 0.04);
}

/// One oval chain link centred on c, long along d, lying in the plane with normal n.
fn link(f: &mut Field, c: V3, d: V3, n: V3, ll: f64, w: f64, r: f64) {
    let d = d.unit();
    let n = (n - d * n.dot(d)).unit();
    let s = n.cross(d);
    let ps = linspace(0.0, 2.0 * PI, 21).map(|t| c + d * ll * t.cos() + s * w * t.sin()).collect::<Vec<_>>();
    f.add(Tube::new(&ps, &vec![r; 21], false), 0.03);
}

fn manacle(cfg: &Cfg, f: &mut Field) {
    let ax = v(0.0, 1.0, 0.24).unit();
    let kk = Local { c: v(0.0, 7.2, 9.85), r: M3([v(1.0, 0.0, 0.0), ax.cross(v(1.0, 0.0, 0.0)), ax]), s: 1.0 };
    let band = move |p: V3| {
        let (x, y, z) = (p[0] - kk.c[0], p[1] - kk.c[1], p[2] - kk.c[2]);
        let q = kk.r.inv(v(x, y, z));
        let rim = ((q[2].abs() - 0.45) / 0.15).clamp(0.0, 1.0) * 0.2;
        let r = ((q[0] / 2.62).hypot(q[1] / 2.2) - 1.0) * 2.3;
        smax(r - rim, q[2].abs() - 1.05, 0.3) * 0.9
    };
    f.add(Func(band, kk.c - V3::splat(3.4), kk.c + V3::splat(3.4)), 0.03);
    for x in [-1.0, 1.0] {
        // hinge and riveted lug
        f.add(Cone(kk.p(v(x * 2.85, 0.0, -0.95)), kk.p(v(x * 2.85, 0.0, 0.95)), 0.55, 0.55), 0.06);
    }
    for a in [35.0_f64, 90.0, 145.0] {
        let a = a.to_radians();
        f.add(kk.sphere(v(2.68 * a.cos(), 2.26 * a.sin(), 0.0), cfg.pick(0.36, 0.48)), 0.04);
        f.add(kk.sphere(v(2.68 * a.cos(), -2.26 * a.sin(), 0.0), cfg.pick(0.36, 0.48)), 0.04);
    }
    // chain: from the lug down behind the book, along the desk, ending in a broken link
    let path = vec![
        kk.p(v(2.95, 0.0, 0.0)),
        v(4.9, 7.6, 8.4),
        v(5.9, 7.7, 6.0),
        v(6.4, 7.4, 3.4),
        v(7.2, 6.4, 1.35),
        v(8.7, 4.4, 0.95),
        v(9.5, 2.0, 0.95),
        v(9.2, -0.4, 0.95),
        v(8.1, -2.2, 0.95),
    ];
    let c = Loft::new(&path.iter().copied().map(|p| [p[0], p[1], p[2], 1.0, 1.0, 1.0]).collect::<Vec<_>>(), None, 120).c;
    let ll = [vec![0.0], cumsum(&c.windows(2).map(|w| (w[1] - w[0]).len()).collect::<Vec<_>>())].concat();
    let at = |t: f64| interp3(t, &ll, &c);
    let step = 1.62;
    let n = (ll[ll.len() - 1] / step) as usize;
    for i in 0..n {
        let t = 0.6 + i as f64 * step;
        let d = (at(t + 0.4) - at(t - 0.4)).unit();
        let flat = if d[2].abs() < 0.75 { v(0.0, 0.0, 1.0) } else { v(0.0, 1.0, 0.0) };
        let nrm = if i % 2 == 1 { flat } else { d.cross(flat) };
        link(f, at(t), d, nrm + d * 0.01, 1.12, 0.68, cfg.pick(0.36, 0.5));
    }
}

/// Closed spellbook lying on the desk: spine on its right (-x), clasps at +x.
fn book(cfg: &Cfg, f: &mut Field, n3: &Arc<Noise3>) {
    let kk = Local { c: v(0.1, 0.2, 0.0), r: rot(0.0, 0.0, -7.0), s: 1.0 };
    let (hx, hy) = (5.6, 7.3);
    let leather = |p: Cuboid| Displace(p, grain([(0.05, n3)]), 0.06);
    f.add(leather(kk.cuboid(v(0.0, 0.0, 0.45), v(hx, hy, 0.4), 0.2, M3::ID)), 0.02);
    f.add(leather(kk.cuboid(v(0.0, 0.0, BOOK - 0.4), v(hx, hy, 0.4), 0.2, M3::ID)), 0.02);
    let pages = move |p: V3| {
        let (x, y) = (p[0] - kk.c[0], p[1] - kk.c[1]);
        let (u, vv) = (kk.r.0[0][0] * x + kk.r.0[0][1] * y, kk.r.0[1][0] * x + kk.r.0[1][1] * y);
        let d = (u.abs() - hx + 0.5).max(vv.abs() - hy + 0.55).max((0.5 - p[2]).max(p[2] - BOOK + 0.5));
        d + cfg.pick(0.06, 0.05) * (p[2] * 2.0 * PI / cfg.pick(0.5, 0.65) + 0.5 * n3.at(v(p[0], p[1], 0.0))).cos()
    };
    f.add(Func(pages, kk.c - v(10.0, 10.0, 0.2), kk.c + v(10.0, 10.0, BOOK)), 0.0);
    f.add(
        Loft::new(
            &[
                at6(kk.p(v(-hx, -hy, BOOK / 2.0)), 0.75, 1.6, 1.6),
                at6(kk.p(v(-hx, 0.0, BOOK / 2.0)), 0.75, 1.6, 1.6),
                at6(kk.p(v(-hx, hy, BOOK / 2.0)), 0.75, 1.6, 1.6),
            ],
            Some(v(0.0, 0.0, 1.0)),
            8,
        )
        .cap(0.15),
        0.05,
    );
    for y in [-5.0, -1.7, 1.7, 5.0] {
        // raised bands
        f.add(
            Loft::new(
                &[
                    at6(kk.p(v(-hx, y - 0.42, BOOK / 2.0)), 0.98, 1.72, 1.6),
                    at6(kk.p(v(-hx, y + 0.42, BOOK / 2.0)), 0.98, 1.72, 1.6),
                ],
                Some(v(0.0, 0.0, 1.0)),
                4,
            )
            .cap(0.2),
            0.05,
        );
    }
    for y in [-1.0, 1.0] {
        // metal corners with a stud
        f.add(kk.cuboid(v(hx - 0.85, y * (hy - 0.85), BOOK - 0.35), v(1.0, 1.0, 0.52), 0.12, M3::ID), 0.02);
        f.add(kk.cuboid(v(hx - 0.85, y * (hy - 0.85), 0.5), v(1.0, 1.0, 0.5), 0.12, M3::ID), 0.02);
        f.add(kk.sphere(v(hx - 0.85, y * (hy - 0.85), BOOK + 0.12), 0.42), 0.05);
        f.add(kk.cuboid(v(-hx + 1.0, y * (hy - 0.85), BOOK - 0.35), v(0.9, 1.0, 0.52), 0.12, M3::ID), 0.02);
        f.add(kk.sphere(v(-hx + 1.0, y * (hy - 0.85), BOOK + 0.12), 0.42), 0.05);
        f.add(kk.cuboid(v(hx, y * 3.4, BOOK / 2.0), v(0.45, 0.75, BOOK / 2.0 + 0.1), 0.15, M3::ID), 0.02); // clasps
        f.add(kk.sphere(v(hx + 0.45, y * 3.4, BOOK / 2.0), 0.4), 0.05);
    }
    let r = cfg.pick(0.16, 0.22); // circle and seven-pointed star tooled in the cover, under the hand
    let ps = linspace(0.0, 2.0 * PI, 49).map(|a| kk.p(v(4.0 * a.sin(), 0.2 + 5.2 * a.cos(), BOOK))).collect::<Vec<_>>();
    f.sub(Tube::new(&ps, &vec![r; 49], false), 0.03);
    let st = (0..8)
        .map(|i| {
            kk.p(v(3.8 * (3.0 * i as f64 * 2.0 * PI / 7.0).sin(), 0.2 + 5.0 * (3.0 * i as f64 * 2.0 * PI / 7.0).cos(), BOOK))
        })
        .collect::<Vec<_>>();
    f.sub(Tube::new(&st, &vec![r; 8], false), 0.03);
}

fn candle(cfg: &Cfg, f: &mut Field, x: f64, y: f64, rng: &mut Rng) {
    let kk = Local { c: v(x, y, 0.2), r: M3::ID, s: 1.0 };
    f.add(props::cyl(&kk, 0.0, 0.75, 2.0, 1.85, 0.12), 0.05);
    f.add(props::ring(&kk, 0.75, 1.85, cfg.pick(0.32, 0.5), 0.0, 0.0, 1.0), cfg.pick(0.04, 0.2));
    f.add(props::cyl(&kk, 0.3, 9.0, 1.25, 1.15, 0.12), 0.15);
    f.add(props::ring(&kk, 9.0, 0.88, 0.42, 0.0, 0.0, 1.0), 0.15);
    for i in 0..8 {
        // wax running down
        let a = 2.0 * PI * i as f64 / 8.0 + rng.uniform(-0.2, 0.2);
        let ll = rng.uniform(2.5, 7.6);
        let d = v(a.cos(), a.sin(), 0.0);
        f.add(
            cord(
                &[
                    kk.p(d * 1.0 + v(0.0, 0.0, 9.2)),
                    kk.p(d * 1.25 + v(0.0, 0.0, 8.4)),
                    kk.p(d * 1.3 + v(0.0, 0.0, 9.0 - ll * 0.6)),
                    kk.p(d * 1.32 + v(0.0, 0.0, 9.0 - ll)),
                ],
                &[0.36, 0.36, 0.36, 0.5],
            ),
            0.12,
        );
    }
    let rows = vec![
        [0.0, 0.0, 9.0, 0.42],
        [0.0, 0.0, 10.0, 0.6],
        [0.1, -0.05, 10.8, 0.72],
        [0.3, -0.1, 11.9, 0.48],
        [0.15, 0.0, 13.0, cfg.pick(0.28, 0.48)],
    ];
    f.add(
        Loft::new(
            &rows.iter().copied().map(|q| at6(kk.p(v(q[0], q[1], q[2])), q[3], q[3], q[3])).collect::<Vec<_>>(),
            Some(v(0.0, 1.0, 0.0)),
            14,
        )
        .cap(1.0),
        0.1,
    );
}

fn inkpot(cfg: &Cfg, f: &mut Field) {
    // on its side, mouth to the viewer
    let kk = Local { c: v(-7.5, -6.2, 1.55), r: rot(0.0, 0.0, 38.0) * rot(90.0, 0.0, 0.0), s: 1.0 };
    f.add(props::cyl(&kk, -1.5, 0.7, 1.45, 1.45, 0.3), 0.05);
    f.add(props::cyl(&kk, 0.3, 1.7, 1.2, 0.75, 0.12), 0.15);
    f.add(props::ring(&kk, 1.8, 0.72, 0.36, 0.0, 0.0, 1.0), 0.05);
    f.sub(props::cyl(&kk, 1.75, 2.6, cfg.pick(0.5, 0.42), cfg.pick(0.5, 0.42), 0.12), 0.05);
    let m = kk.p(v(0.0, -0.9, 2.2));
    for [dx, dy, a, b] in [[0.0, -0.1, 1.2, 0.95], [1.3, -0.9, 1.7, 0.9], [3.2, -1.3, 1.6, 0.8], [4.9, -1.0, 0.85, 0.6]] {
        // the spill
        f.add(Ellipsoid(v(m[0] + dx, m[1] + dy, 0.35), v(a, b, cfg.pick(0.42, 0.5)), M3::ID), 0.4);
    }
}

/// Desk boards with grain, two joints and pegs.
fn desk(f: &mut Field, r_top: f64, seed: u64) {
    let n1 = Noise2::new(1.0, seed);
    let fn_ = move |p: V3| {
        let (xx, yy) = (p[0], p[1]);
        let b = xx / 5.8 + 0.42;
        let e = (0.5 - (b - b.floor() - 0.5).abs()) * 5.8;
        let h = 0.42 - 0.34 * (1.0 - (e - 0.12) / 0.2).clamp(0.0, 1.0) + 0.05 * (b.floor() % 2.0);
        let w = xx * 5.2 + 1.6 * n1.at(xx * 0.45, yy * 0.12) + b.floor() * 2.0;
        let h = h + 0.055 * w.sin() + 0.04 * (2.3 * w + 1.0).sin();
        (p[2] - (h * ((r_top - 0.2 - xx.hypot(yy)) / 0.6).clamp(0.0, 1.0) - 0.12)) * 0.8
    };
    f.add(Func(fn_, v(-r_top, -r_top, -0.6), v(r_top, r_top, 1.0)), 0.0);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1051;
    let mut rng = Rng::new(seed);
    let (r_b, hh, r_top) = base_dims(25.0);
    let mut f = Field::new(v(-r_b, -r_b, -0.6), v(r_b, r_b, 15.5), cfg.vox(0.085));
    let n3 = Arc::new(Noise3::new(0.7, seed));
    hand(cfg, &mut f, &mut rng);
    f.ripple(0.7, |p| cfg.pick(0.035, 0.02) * n3.at(p)); // dead, dry skin
    manacle(cfg, &mut f);
    let mut g = f.like();
    desk(&mut g, r_top, seed);
    book(cfg, &mut g, &n3);
    candle(cfg, &mut g, -8.3, 4.9, &mut rng);
    inkpot(cfg, &mut g);
    f.zip(&g, |_, d, e| smin(d, e, 0.08));
    f.map(|_, d| d - cfg.pick(0.02, 0.08));
    f.floor(-0.55);
    f.map(|p, d| {
        d.max(if p[2] < 0.4 {
            (p[0].powi(2) + p[1].powi(2)).sqrt() - (r_top - 0.15)
        } else {
            (p[0].powi(2) + p[1].powi(2)).sqrt() - (r_b - 0.15)
        })
    });
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    f.fill_voids();
    let m = one_piece(bevel_base(25.0, cfg).union(&f.to_solid()?.translate(0.0, 0.0, hh)))?;
    figure(m.simplify(cfg.vox(0.004)), &[("top", 11.3 + 1.2)])
}

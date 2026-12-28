//! Dire Worg, Huge, on the 50 mm Large base like the other Huge figures: the giant forebear of the worgs, up on a crag
//! over a wrecked war wagon, head swung round and jaws open at whoever comes next.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{M3, Pair, UP, V3, linspace, modulo, rot, smoothstep, v};
use crate::kits::common::arange;
use crate::kits::monster::black_shuck::{head, paw};
use crate::kits::monster::loft::{self, Loft};
use crate::kits::{bones, monster, parts};
use crate::mesh::largest;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Local, Sphere, smax};
use crate::{Built, Cfg, Manifold, Result, figure};
use std::f64::consts::PI;

/// A row of a loft: center and three sizes.
fn at6(c: V3, a: f64, b: f64, d: f64) -> [f64; 6] {
    [c[0], c[1], c[2], a, b, d]
}

/// Shards of the crag: x, y, radius, height, lean x, lean y.
const CRAG: [[f64; 6]; 7] = [
    [5.2, -12.4, 4.6, 7.4, -4.0, 5.0],
    [-5.0, -13.2, 4.8, 10.0, -5.0, -6.0],
    [0.4, -9.8, 4.4, 5.6, 4.0, 0.0],
    [-10.6, -10.4, 2.9, 5.0, 0.0, -12.0],
    [0.6, -17.6, 3.1, 3.6, -8.0, 3.0],
    [10.8, -12.6, 2.2, 3.2, -4.0, 12.0],
    [-7.6, -4.8, 2.4, 2.6, 8.0, -6.0],
];
/// Trampled earth with stones, level under the hind paws.
fn ground(f: &mut Field, hh: f64, r_top: f64, seed: u64, level: &[[f64; 3]]) {
    let (n1, n2, n3) = (Noise2::new(5.0, seed), Noise2::new(1.5, seed + 1), Noise2::new(0.6, seed + 2));
    let rr = r_top - 0.25;
    let fn_ = move |p: V3| {
        let mut h = 0.75 + 0.3 * n1.at(p[0], p[1]) + 0.18 * n2.at(p[0], p[1]) + 0.09 * n3.at(p[0], p[1]);
        for &[px, py, pr] in level {
            let w = smoothstep(pr + 1.0, pr, (p[0] - px).hypot(p[1] - py));
            h = h * (1.0 - w) + 0.7 * w;
        }
        let w = smoothstep(rr + 0.1, rr - 1.6, p[0].hypot(p[1])).powf(0.6);
        (p[2] - hh - (h * w - 0.15 * (1.0 - w))) * 0.8
    };
    f.add(Func(fn_, v(-r_top, -r_top, hh - 0.6), v(r_top, r_top, hh + 2.6)), 0.1);
}

/// Spoked wagon wheel, an iron tire round its felloes, with a bite out of the rim and two spokes gone. M: columns
/// across, along, axle.
fn wheel(cfg: &Cfg, f: &mut Field, c: V3, mm: M3, rr: f64) {
    let n = Noise3::new(1.1, 77);
    let fn_ = move |p: V3| {
        let d = v(p[0] - c[0], p[1] - c[1], p[2] - c[2]);
        let V3([x, y, z]) = mm.inv(d);
        let (r, th) = (x.hypot(y), y.atan2(x));
        let rim = smax((r - rr + 0.62).abs() - 0.62, z.abs() - cfg.pick(0.62, 0.8), 0.12);
        let joint = (modulo(th * 6.0 / (2.0 * PI) + 0.25, 1.0) - 0.5).abs() * 2.0 * PI * r / 6.0; // felloe joints
        let rim = rim + (if r < rr - 0.3 { 0.16 * (-(joint / 0.16).powi(2)).exp() } else { 0.0 });
        let rim = rim.min(smax((r - rr).abs() - 0.22, z.abs() - cfg.pick(0.78, 0.95), 0.1)); // tire
        let q = th * 10.0 / (2.0 * PI);
        let i = q.round_ties_even();
        let a = (q - i).abs() * 2.0 * PI / 10.0 * r;
        let gone = [1.0, 2.0].contains(&modulo(i, 10.0));
        let end = if gone { 2.6 + 0.8 * (z * 7.0 + i).sin() } else { rr - 0.6 };
        let spoke = smax(a.hypot(z) - cfg.pick(0.44, 0.58), r - end, 0.1);
        let hub = smax(r - 1.25 + 0.12 * (z * 5.0).cos(), z.abs() - 1.25, 0.2);
        let d = rim.min(spoke).min(hub);
        // smashed part of the rim
        let bite = ((th - 1.15).abs() * r - 1.9 - 0.45 * (3.2 * r + 1.4 * z).sin()).max(3.4 - r);
        d.max(-bite).max(-(r - 0.42)) * 0.8 + 0.04 * n.at(p)
    };
    f.add(Func(fn_, c - V3::splat(rr) - V3::splat(1.2), c + V3::splat(rr) + V3::splat(1.2)), 0.06);
}

/// Open-faced helmet with a nasal, a riveted brow band and a dent.
fn helmet(cfg: &Cfg, f: &mut Field, c: V3, mm: M3) {
    let ll = Local { c: c, r: mm, s: 1.0 };
    f.add(ll.ell(v(0.0, 0.0, 0.0), v(2.0, 2.25, 2.3), M3::ID), 0.05);
    f.sub(ll.cuboid(v(0.0, 0.0, -3.0), v(4.0, 4.0, 2.0), 0.0, M3::ID), 0.03);
    f.add(ll.cone(v(0.0, 0.0, 2.0), v(0.0, 0.0, 2.9), 0.5, cfg.pick(0.25, 0.42)), 0.12);
    f.sub(ll.ell(v(0.0, -0.4, -1.2), v(1.35, 1.75, 1.5), M3::ID), 0.08);
    f.add(
        loft::cord(
            &linspace(-2.6, 2.6, 15).map(|a| ll.p(v(2.05 * a.sin(), 2.3 * -a.cos(), -0.55))).collect::<Vec<_>>(),
            &vec![0.36; 15],
        ),
        0.05,
    );
    f.add(ll.cuboid(v(0.0, -2.2, -1.1), v(0.36, 0.34, 1.0), 0.12, M3::ID), 0.06);
    for a in linspace(-2.2, 2.2, 7) {
        f.add(ll.sphere(v(2.35 * a.sin(), -2.6 * a.cos(), -0.55), 0.28), 0.04);
    }
    f.sub(ll.sphere(v(1.9, -0.6, 1.9), 0.9), 0.25);
}

/// Lids and brows over the Shuck's saucer eyes: a slit each side, slanting up and out.
fn scowl(f: &mut Field, ll: &Local) {
    for sx in [-1.0, 1.0] {
        let e = v(sx * 1.42, -2.75, 0.78);
        let a = v(sx * 0.62, -1.0, 0.18).unit();
        let out = (v(sx * 1.0, 0.62, 0.42) - a * v(sx * 1.0, 0.62, 0.42).dot(a)).unit(); // along the slit
        let up = a.cross(out) * sx;
        let up = if up[2] > 0.0 { up } else { -up };
        let mm = M3([out, a, up]);
        f.add(ll.ell(e + up * 0.86 + a * 0.32, v(1.3, 0.85, 0.62), mm), 0.16); // upper lid under the brow
        f.add(ll.ell(e - up * 0.8 + a * 0.05, v(1.15, 0.75, 0.42), mm), 0.25);
        // brow drawn down to the nose
        f.add(
            loft::cord(
                &[v(-1.35, 0.5, 0.6), v(-0.5, 0.64, 0.8), v(0.4, 0.72, 0.5), v(1.2, 0.66, -0.2)]
                    .into_iter()
                    .map(|V3([q, h, d])| ll.p(e + up * h + a * d + out * q))
                    .collect::<Vec<_>>(),
                &[0.5, 0.52, 0.44, 0.3],
            ),
            0.28,
        );
    }
    for x in [-0.36, 0.36] {
        f.sub(
            loft::cord(&[ll.p(v(x * 0.8, -4.1, 1.35)), ll.p(v(x, -3.3, 1.65)), ll.p(v(x * 1.5, -2.3, 2.1))], &[0.12, 0.2, 0.12]),
            0.14,
        );
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 2025;
    let diam = 50.0;
    let (rr, hhh, r_top) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.185, 0.19));
    let mut rng = Rng::new(seed);
    let vv = |x: f64, y: f64, z: f64| v(x, y, hhh + z);
    let mut f = Field::new(v(-r_top - 0.5, -24.9, hhh - 0.6), v(r_top + 0.5, 24.9, hhh + 42.0), h);
    // barrel climbing from the croup to the withers, and a short, thick neck
    let up = v(0.0, 0.42, 1.0).unit();
    let barrel = Loft::new(
        &[
            at6(vv(0.0, 15.4, 16.2), 2.2, 2.2, 2.6),
            at6(vv(0.0, 12.6, 18.0), 4.0, 3.2, 3.8),
            at6(vv(0.0, 8.4, 19.6), 4.0, 2.9, 3.8),
            at6(vv(0.0, 3.8, 21.4), 4.7, 3.6, 5.2),
            at6(vv(0.0, -0.8, 23.6), 5.7, 4.8, 6.7),
            at6(vv(0.0, -4.8, 25.8), 5.3, 5.3, 6.6),
            at6(vv(0.0, -8.0, 27.4), 3.8, 4.0, 5.0),
        ],
        Some(up),
        36,
    );
    f.add(barrel.clone(), 0.0);
    let neck = Loft::new(
        &[
            at6(vv(0.0, -3.4, 27.6), 4.4, 4.2, 5.4),
            at6(vv(0.4, -7.0, 30.0), 4.1, 3.8, 4.7),
            at6(vv(1.2, -9.8, 31.4), 3.6, 3.2, 3.9),
            at6(vv(2.2, -11.8, 31.8), 3.0, 2.6, 3.1),
        ],
        Some(up),
        26,
    );
    f.add(neck.clone(), 1.8);
    // rock first, so that the paws are blended onto it
    for (i, [x, y, r, hh, lx, ly]) in CRAG.into_iter().enumerate() {
        f.add(
            monster::thunderbird::shard(
                &[x, y],
                hhh,
                r,
                hh,
                &[lx, ly],
                seed + (13 * i) as u64,
                5 + i % 3,
                if i < 2 { 0.06 } else { 0.25 },
            ),
            0.1,
        );
    }
    let q = |sx: f64, a: [V3; 4]| a.map(|p| vv(sx * p[0], p[1], p[2]));
    let (fl, fr) = ([5.3, -13.0], [-5.1, -14.2]);
    let top = |[x, y]: [f64; 2]| f.surface_point(vv(x, y, 4.05), UP, 14.0).map_or(0.0, |p| p[2] - hhh);
    let (zl, zr) = (top(fl) - 0.1, top(fr) - 0.1);
    let fore = Pair([
        q(-1.0, [v(3.7, -8.0, 23.4), v(5.5, -5.4, 19.4), v(5.3, -11.8, zr + 4.8), v(-fr[0], fr[1], zr)]),
        q(1.0, [v(3.7, -7.4, 23.0), v(5.4, -4.6, 18.6), v(5.4, -10.4, zl + 5.2), v(fl[0], fl[1], zl)]),
    ]);
    let hind = Pair([
        q(-1.0, [v(3.3, 12.2, 17.4), v(5.3, 9.2, 11.4), v(5.1, 17.4, 8.0), v(5.4, 16.6, 0.6)]),
        q(1.0, [v(3.3, 11.4, 17.4), v(5.3, 6.0, 12.6), v(5.1, 13.4, 7.8), v(5.4, 11.2, 0.6)]),
    ]);
    let ss = 1.22;
    for sx in [-1.0, 1.0] {
        let [sh, el, wr, pa] = fore[sx];
        let o = |x: f64, y: f64, z: f64| v(sx * x, y, z) * ss;
        // shoulder blade
        f.add(loft::muscle(barrel.surf(0.8, 24.0, sx, -0.9), sh + o(0.5, 0.0, -0.6), 1.75 * ss, 2.9 * ss, 0.62), 0.9);
        f.add(loft::muscle(sh + o(0.0, -1.0, 0.6), el, 1.75 * ss, 2.3 * ss, 0.75), 0.7);
        f.add(loft::muscle(barrel.surf(0.66, 82.0, sx, -0.6), el + o(0.0, 0.8, 0.3), 1.3 * ss, 1.9 * ss, 0.6), 0.7);
        f.add(Sphere(el + o(0.0, 0.7, 0.2), 1.1 * ss), 0.5);
        f.add(Cone(el, wr, 1.55 * ss, 1.12 * ss), 0.6);
        f.add(loft::muscle(el, el + (wr - el) * 0.75, 1.65 * ss, 1.9 * ss, 0.55), 0.5);
        f.add(Ellipsoid(wr, v(1.2, 1.2, 1.25) * ss, M3::ID), 0.3);
        f.add(
            loft::cord(
                &[wr + (el - wr) * 0.5 + o(0.0, -1.1, 0.0), wr + o(0.0, -0.95, 0.4), (wr + pa) / 2.0 + o(0.0, -0.7, 0.8)],
                &vec![0.32 * ss; 3],
            ),
            0.3,
        );
        paw(cfg, &mut f, wr, pa, sx * 7.0, 1.05 * ss);
        let [hp, st, ho, pa] = hind[sx];
        f.add(loft::muscle(hp + o(0.0, 1.0, 1.4), st + o(0.0, 0.5, 0.2), 2.35 * ss, 3.5 * ss, 0.62), 1.0);
        f.add(loft::muscle(hp + o(0.0, 2.2, 0.0), st + (ho - st) * 0.45 + o(0.0, 0.9, 0.5), 1.6 * ss, 1.8 * ss, 0.6), 0.8);
        f.add(Sphere(st, 1.5 * ss), 0.7);
        f.add(loft::muscle(barrel.surf(0.4, 112.0, sx, -1.0), st + o(-0.8, 0.2, 0.5), 0.9 * ss, 1.5 * ss, 0.6), 1.1);
        f.add(Cone(st, ho, 1.55 * ss, 0.95 * ss), 0.5);
        f.add(loft::muscle(st + o(0.2, 0.3, 0.1), st + (ho - st) * 0.65, 1.4 * ss, 1.7 * ss, 0.6), 0.5);
        f.add(Cone(ho + (st - ho) * 0.5 + o(0.0, 1.4, 0.9), ho + o(0.0, 0.85, 0.6), 0.5 * ss, 0.55 * ss), 0.3);
        f.add(Ellipsoid(ho, v(1.0, 1.2, 1.25) * ss, M3::ID), 0.3);
        let w = pa + o(0.0, 0.6, 2.1);
        f.add(Cone(ho, w, 1.02 * ss, 1.05 * ss), 0.3);
        paw(cfg, &mut f, w, pa, sx * 5.0, ss);
    }
    for i in 0..3 {
        // three old scars down the left haunch
        let a = hind[1.0][0] + v(0.0, 2.4 - 1.5 * i as f64, 3.4);
        let mut pts = Vec::new();
        for t in linspace(0.0, 1.0, 6) {
            let o = v(0.5, a[1] - 2.2 * t, a[2] - 5.6 * t);
            if let Some(hit) = f.surface_point(o, v(1.0, 0.0, 0.0), 14.0) {
                pts.push(hit);
            }
        }
        if pts.len() > 2 {
            let mut rs = vec![cfg.pick(0.36, 0.42); pts.len()];
            (rs[0], rs[pts.len() - 1]) = (0.2, 0.2);
            f.sub(loft::cord(&pts, &rs), 0.15);
        }
    }
    // short coat: fine streaks running back and down, on the animal only
    let (n1, n2) = (Noise3::new(0.7, seed), Noise3::new(1.9, seed + 5));
    f.ripple(0.5, |p| {
        if p[2] > hhh + 11.0 || p[1] > 2.0 && p[2] > hhh + 2.5 {
            let (al, ac) = (0.8 * p[1] - 0.6 * p[2], 0.6 * p[1] + 0.8 * p[2]);
            cfg.pick(0.14, 0.08) * n1.at(v(p[0], 0.22 * al, ac)) + 0.05 * n2.at(p)
        } else {
            0.0
        }
    });
    // the coat
    let mut tuft = |f: &mut Field, mut o: V3, nrm: V3, flow: V3, ll: f64, w: f64, lift: f64, k: f64, t: f64, droop: f64| {
        let nrm = nrm.unit();
        for _ in 0..3 {
            // root it on the surface
            o = o - nrm * f.sample(o).clamp(-0.25, 1.0);
        }
        let flow = (flow - nrm * flow.dot(nrm)).unit();
        let d = (flow + nrm * lift + V3(std::array::from_fn(|_| rng.uniform(-0.1, 0.1)))).unit();
        let b = (flow - nrm * 0.12 + v(0.0, 0.0, -droop) + V3(std::array::from_fn(|_| rng.uniform(-0.12, 0.12)))).unit();
        f.add(
            loft::lock(
                cfg,
                o - nrm * 0.25,
                d,
                ll * rng.uniform(0.85, 1.15),
                w * rng.uniform(0.85, 1.15),
                d.cross(nrm),
                b,
                t,
                9,
                rng.uniform(0.04, 0.1) * rng.choice(&[-1.0, 1.0]),
            ),
            k,
        );
    };
    let on = |lf: &Loft, t: f64, ang: f64, sx: f64| {
        let a = lf.surf(t, ang, sx, 0.0);
        (a, (lf.surf(t, ang, sx, 0.5) - a).unit(), lf.at_t(t).1)
    };
    let down = v(0.0, 0.0, -1.0);
    for (i, t) in linspace(0.1, 0.93, 8).enumerate() {
        // mane: rings of long locks, longest under the throat
        for sx in [-1.0, 1.0] {
            for j in 0..9 {
                let ang = 10.0 + (j as f64 + 0.5 * (i % 2) as f64) * 160.0 / 9.0;
                let (o, nr, tt) = on(&neck, t, ang, sx);
                let a = ang.to_radians();
                tuft(
                    &mut f,
                    o,
                    nr,
                    -tt + down * (0.35 + 0.6 * a.sin()),
                    4.9 + (if ang > 115.0 { 1.7 } else { 0.0 }),
                    1.2,
                    0.55,
                    0.18,
                    0.42,
                    0.35,
                );
            }
        }
    }
    for [t, a0, a1, n] in [[0.88, 45.0, 175.0, 7.0], [0.79, 30.0, 175.0, 9.0], [0.7, 22.0, 70.0, 4.0], [0.7, 125.0, 176.0, 3.0]] {
        // shoulders and brisket
        for sx in [-1.0, 1.0] {
            for ang in linspace(a0, a1, n as usize) {
                let (o, nr, tt) = on(&barrel, t, ang, sx);
                tuft(&mut f, if ang < 110.0 { o + nr * 0.4 } else { o }, nr, -tt + down * 0.7, 4.3, 1.15, 0.45, 0.18, 0.42, 0.35);
            }
        }
    }
    for t in linspace(0.3, 0.66, 9) {
        // belly fringe
        for sx in [-1.0, 1.0] {
            let (o, nr, tt) = on(&barrel, t + 0.012 * sx, 158.0, sx);
            tuft(&mut f, o, nr, -tt * 0.8 + down * 0.6, 3.5, 0.95, 0.5, 0.18, 0.42, 0.8);
        }
    }
    for (row, [off, n]) in [[0.0_f64, 17.0_f64], [15.0, 16.0], [-15.0, 16.0]].into_iter().enumerate() {
        // hackles
        for t in linspace(0.1, 0.93, n as usize).map(|ttt| ttt + 0.02 * (row % 2) as f64).collect::<Vec<_>>() {
            let (o, nr, tt) = on(&barrel, t.min(0.96), off.abs(), if off >= 0.0 { 1.0 } else { -1.0 });
            tuft(
                &mut f,
                o,
                nr,
                -tt,
                (2.8 + 2.8 * smoothstep(0.25, 0.75, t)) * (if row == 0 { 1.0 } else { 0.85 }),
                0.95,
                1.1,
                0.18,
                0.42,
                -0.1,
            );
        }
    }
    for (i, t) in linspace(0.05, 0.56, 10).enumerate() {
        // loins, rump and flanks
        for sx in [-1.0, 1.0] {
            for ang in arange(32.0 + 9.0 * (i % 2) as f64, if t > 0.36 { 62.0 } else { 100.0 }, 19.0).collect::<Vec<_>>() {
                let (o, nr, tt) = on(&barrel, t, ang, sx);
                tuft(&mut f, o, nr, -tt + down * 0.5, 2.5, 0.88, 0.16, 0.18, 0.36, 0.35);
            }
        }
    }
    for sx in [-1.0, 1.0] {
        // breeches, hocks, elbows
        let [hp, st, ho, _] = hind[sx];
        for i in 0..5 {
            for j in 0..3 {
                let o = hp
                    + (ho - hp) * (0.12 + 0.13 * i as f64)
                    + v(sx * (1.9 - 0.75 * j as f64), 1.9 + 0.35 * j as f64 - 0.1 * i as f64, 0.4) * ss;
                tuft(
                    &mut f,
                    o,
                    v(sx * (0.9 - 0.4 * j as f64), 0.8, 0.0),
                    v(0.0, 0.55, -1.0),
                    3.7 - 0.25 * i as f64,
                    1.0,
                    0.4,
                    0.18,
                    0.42,
                    0.35,
                );
            }
        }
        if sx < 0.0 {
            // the scarred haunch keeps its short coat
            for i in 0..5 {
                for j in 0..4 {
                    let o = hp
                        + (st - hp) * (-0.1 + 0.24 * i as f64)
                        + v(sx * 1.95, 2.0 - 1.35 * j as f64 - 0.6 * (i % 2) as f64, 1.4 - 0.3 * j as f64) * ss;
                    tuft(&mut f, o, v(sx * 1.0, -0.1 * j as f64, 0.15), v(0.0, 0.75, -0.8), 3.2, 1.0, 0.3, 0.18, 0.42, 0.35);
                }
            }
        }
        for i in 0..3 {
            tuft(
                &mut f,
                ho + (st - ho) * (0.05 + 0.2 * i as f64) + v(0.0, 0.8, 0.5) * ss,
                v(sx * 0.2, 1.0, 0.1),
                down,
                2.3,
                0.75,
                0.45,
                0.18,
                0.42,
                0.35,
            );
        }
        let [sh, el, wr, _] = fore[sx];
        for i in 0..5 {
            let o = el + (wr - el) * (0.17 * i as f64 - 0.05) + v(sx * 0.2 * (i % 2) as f64, 1.2, 0.1) * ss;
            tuft(&mut f, o, v(sx * 0.15, 1.0, -0.1), v(0.0, 0.4, -1.0), 3.3 - 0.3 * i as f64, 0.88, 0.5, 0.18, 0.42, 0.35);
        }
        for i in 0..3 {
            for j in 0..3 {
                let o = sh + (el - sh) * (0.1 + 0.3 * i as f64) + v(sx * 1.75, 1.2 - 1.2 * j as f64, 0.3) * ss;
                tuft(&mut f, o, v(sx * 1.0, 0.0, 0.1), v(0.0, 0.6, -1.0), 3.4, 1.0, 0.3, 0.18, 0.42, 0.35);
            }
        }
    }
    // brush: held out behind and curling to its left
    let tl = Loft::new(
        &[
            at6(vv(0.0, 15.0, 17.0), 1.6, 1.6, 1.6),
            at6(vv(0.4, 17.6, 17.4), 1.55, 1.55, 1.55),
            at6(vv(1.9, 19.2, 15.8), 1.6, 1.6, 1.6),
            at6(vv(4.4, 19.6, 13.4), 1.45, 1.45, 1.45),
            at6(vv(7.6, 18.6, 12.2), 1.1, 1.1, 1.1),
            at6(vv(10.2, 16.6, 12.8), 0.7, 0.7, 0.7),
        ],
        None,
        20,
    );
    f.add(tl.clone(), 0.8);
    for i in 0..44 {
        let t = 0.05 + 0.93 * i as f64 / 43.0;
        let (c, tt, uu, sss, r) = tl.at_t(t);
        let a = 2.4 * i as f64;
        let e = uu * a.cos() + sss * a.sin();
        let d = (tt + e * 0.5).unit();
        f.add(
            loft::lock(
                cfg,
                c + e * r[0] * 0.55,
                d,
                (3.7 + 1.4 * (PI * t).sin()) * rng.uniform(0.9, 1.1),
                1.05,
                d.cross(e),
                (tt + e * 0.1 + down * 0.15).unit(),
                0.42,
                9,
                0.07 * (if i % 2 == 1 { 1.0 } else { -1.0 }),
            ),
            0.18,
        );
    }
    // ground and wreckage (the helmet first: hollowing it must not dig up the ground)
    helmet(cfg, &mut f, vv(12.6, 14.6, 1.7), rot(24.0, 0.0, 0.0) * rot(0.0, -28.0, 35.0));
    ground(&mut f, hhh, r_top, seed, &[-1.0, 1.0].map(|sx| [hind[sx][3][0], hind[sx][3][1], 2.6]));
    let ax = v(0.8, -0.12, 0.58).unit(); // the wheel leans on the crag to the left of the beast
    let all = v(0.0, 0.0, 1.0).cross(ax).unit();
    wheel(cfg, &mut f, vv(14.6, -7.6, 4.3), M3([all, ax.cross(all), ax]), 5.4);
    for (a, b, r) in [(vv(12.0, 4.6, 1.0), vv(18.6, 9.4, 1.5), 0.85), (vv(-17.6, 8.6, 0.9), vv(-12.4, 15.6, 1.2), 0.7)] {
        // axle and shaft, snapped
        let d = (b - a).unit();
        f.add(Cone(a, b, r, r * 0.95), 0.1);
        let s = d.cross(v(0.0, 0.0, 1.0)).unit();
        for [u, w, ll] in [[0.45, 0.1, 1.7], [-0.4, 0.3, 1.1], [0.05, -0.35, 2.2]] {
            let o = b + s * u * r + v(0.0, 0.0, w * r);
            f.add(Cone(o - d * 0.5, o + d * ll, 0.42 * r + 0.12, cfg.pick(0.2, 0.42)), 0.08);
        }
        f.add(
            loft::cord(
                &linspace(0.0, 2.0 * PI, 13)
                    .map(|t| a + d * 1.4 + (s * t.cos() + d.cross(s) * t.sin()) * (r + 0.05))
                    .collect::<Vec<_>>(),
                &vec![0.28; 13],
            ),
            0.05,
        );
    }
    let (a, b) = (vv(-15.4, -1.6, 0.2), vv(-17.6, 1.4, 14.6)); // a spear driven into the ground, its shaft split
    let d = (b - a).unit();
    f.add(Cone(a, b, cfg.r_haft(0.52), cfg.r_haft(0.46)), 0.12);
    for u in [0.0_f64, 2.1, 4.2] {
        let o = b + v(u.cos(), u.sin(), 0.0) * 0.16;
        f.add(Cone(o - d * 0.6, o + d * (0.9 + 0.35 * u) + v(u.cos(), u.sin(), 0.0) * 0.25, 0.3, cfg.pick(0.18, 0.42)), 0.06);
    }
    for j in 0..2 {
        // its pennon, tied on and torn
        let s = v(0.5, 1.0, 0.0).unit();
        let o = b - d * (1.6 + 1.0 * j as f64);
        f.add(loft::lock(cfg, o, s, 4.6 - 1.2 * j as f64, 0.95, d, (s * 0.6 - v(0.0, 0.0, 0.9)).unit(), 0.42, 9, 0.12), 0.08);
    }
    f.add(
        loft::cord(
            &linspace(0.0, 2.0 * PI, 11)
                .map(|t| b - d * 1.6 + (d.cross(v(1.0, 0.0, 0.0)) * t.cos() + v(1.0, 0.0, 0.0) * t.sin()) * 0.55)
                .collect::<Vec<_>>(),
            &vec![0.3; 11],
        ),
        0.05,
    );
    f.apply_ops(&parts::small_skull(cfg, vv(-10.0, 3.0, 1.9), -38.0, -6.0, 10.0, 0.85, false, Some(5)));
    f.apply_ops(&bones::bone(cfg, vv(-12.6, -1.0, 0.95), vv(-8.0, -0.4, 1.0), 0.5, 0.8));
    f.apply_ops(&bones::bone(cfg, vv(-3.4, 20.0, 0.95), vv(1.6, 21.6, 0.9), 0.45, 0.75));
    for (x, y, s) in [
        (17.4, 2.0, 1.3),
        (-19.6, -6.0, 1.2),
        (-6.0, 21.0, 1.0),
        (15.0, -14.6, 1.1),
        (-13.8, -16.0, 1.2),
        (8.0, 19.4, 1.1),
        (-19.6, 4.6, 0.9),
        (0.6, 6.0, 1.0),
    ] {
        f.add(
            Cuboid(
                vv(x, y, 0.75),
                v(1.35 * s, 0.95 * s, 0.75 * s),
                0.18,
                rot(rng.uniform(-22.0, 22.0), rng.uniform(-22.0, 22.0), rng.uniform(0.0, 180.0)),
            ),
            0.12,
        );
    }
    // the face, on this grid and once more on a finer one
    let hl = Local { c: vv(2.7, -12.2, 32.2), r: rot(0.0, 0.0, 27.0) * rot(6.0, 0.0, 0.0) * rot(0.0, 6.0, 0.0), s: 1.36 };
    let face = |g: &mut Field| {
        let mut st = Rng::new(seed + 9);
        head(cfg, g, &hl);
        scowl(g, &hl);
        for sx in [-1.0, 1.0] {
            // cheek tufts
            for j in 0..6 {
                let o = hl.p(v(sx * (2.35 - 0.1 * j as f64), 0.6, 1.1 - 0.75 * j as f64));
                g.add(
                    loft::lock(
                        cfg,
                        o,
                        hl.r * v(sx * 0.65, 0.9, -0.25 - 0.1 * j as f64),
                        4.4 * st.uniform(0.9, 1.1),
                        1.05,
                        hl.r * v(0.0, 0.3, 1.0),
                        hl.r * v(sx * 0.15, 1.0, -0.5),
                        0.42,
                        9,
                        0.1,
                    ),
                    0.16,
                );
            }
        }
        for x in [-1.0, -0.35, 0.35, 1.0] {
            g.add(
                loft::lock(
                    cfg,
                    hl.p(v(x, -0.3, 1.9)),
                    hl.r * v(0.1 * x, 0.8, 0.8),
                    4.6,
                    0.95,
                    hl.r * v(1.0, 0.0, 0.0),
                    hl.r * v(0.1 * x, 1.0, -0.05),
                    0.42,
                    9,
                    0.1,
                ),
                0.16,
            );
        }
    };
    let (lo, hi) = (v(-3.0, -10.2, -8.4), v(3.0, -0.6, 3.0)); // the box (head frame) taken from the fine grid
    let cor = (0..8).map(|i| hl.p(V3(std::array::from_fn(|a| if i >> a & 1 == 0 { lo[a] } else { hi[a] })))).collect::<Vec<_>>();
    let (c0, c1) = cor.iter().fold((cor[0], cor[0]), |(a, b), &p| (a.min(p), b.max(p)));
    let mut g = Field::new(c0 - V3::splat(0.4), c1 + V3::splat(0.4), cfg.vox(0.11));
    g.map(|p, _| f.sample(p).min(5.0));
    face(&mut f);
    face(&mut g);
    let grow = cfg.pick(0.025, 0.055); // brings the tips of the locks and teeth over the minimum feature
    f.map(|_, d| d - grow);
    g.map(|_, d| d - grow);
    f.map(|p, d| d.max((hhh - 0.55 - p[2]).max(if p[2] < hhh + 1.5 { p[0].hypot(p[1]) - (r_top - 0.2) } else { -9.0 })));
    f.map(|p, d| d.max(p[0].hypot(p[1]) - (rr - 0.25)));
    // fill the air pockets left where locks and muscles overlap
    f.fill_voids();
    g.fill_voids();
    let head_top = hl.p(v(0.0, -0.2, 2.15))[2] - hhh;
    let window = |e: f64| {
        let ([x, y, z], c) = (hl.r.0, hl.p((lo + hi) / 2.0));
        let b = (hi - lo) * hl.s + V3::splat(2.0 * e);
        let at = [x, y, z, c];
        Manifold::cube(b[0], b[1], b[2], true).transform(&std::array::from_fn(|i| at[i / 3][i % 3]))
    };
    let m = largest(f.to_solid()?.difference(&window(-0.03)).union(&g.to_solid()?.intersection(&window(0.0))));
    figure(bevel_base(diam, cfg).union(&m), &[("head_top", head_top)])
}

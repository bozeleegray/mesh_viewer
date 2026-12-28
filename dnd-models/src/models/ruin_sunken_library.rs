//! ruin_sunken_library
use crate::geom::{V3, linspace, v};
use crate::kits::ruin::{Hole, PH, block, course, creeper, flags, gap, halfspace_cut, paving_plate, rubble, tuft, wall};
use crate::kits::ruin_props::{place, plan};
use crate::kits::village::{G, T, arange, bounds, bx, cyl, cyl_y, diff, hull, prism, sphere, union};
use crate::kits::village_arch::{arch_shape, voussoirs};
use crate::kits::village_masonry::ashlar_texture;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// half width and half depth of the building (outer faces)
const LY: f64 = 20.5;
/// half width and half depth of the building (outer faces)
const LX: f64 = 31.5;
/// degrees out of level, right side down
const TILT: f64 = 6.0;
/// height of the floor's middle
const LZ: f64 = 8.0;
/// foot of the walls below the tilted floor
const Z0L: f64 = -7.2;
/// vault rib radius and springing (above the tilted floor)
const RIB_Z: f64 = 22.0;
/// vault rib radius and springing (above the tilted floor)
const RIB_R: f64 = 30.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 213;
    Ok(Built { pieces: vec![("base", library(cfg, &mut Rng::new(seed as u64)))], info: Vec::new() })
}

fn tilt(m: &Manifold) -> Manifold {
    m.rotate(0.0, TILT, 0.0).translate(0.0, 0.0, LZ)
}

fn floor_z(x: f64) -> f64 {
    LZ - x * TILT.to_radians().tan()
}

/// Row of books, spines toward -Y, standing on z = 0 with their backs at y = 0.
fn books(cfg: &Cfg, w: f64, h: f64, d: f64, rng: &mut Rng, fill: f64) -> Manifold {
    let (mut out, mut x) = (Vec::new(), -w / 2.0);
    while x < w / 2.0 - 0.1 {
        let mut b = rng.uniform(cfg.choose([1.0, 1.8], [1.7, 2.6])[0], cfg.choose([1.0, 1.8], [1.7, 2.6])[1]).min(w / 2.0 - x);
        if w / 2.0 - x - b < cfg.pick(0.9, 1.6) {
            b = w / 2.0 - x;
        }
        if rng.unit() < fill {
            let (bh, bd) = (h * rng.uniform(0.62, 0.9), d * rng.uniform(0.6, 0.95));
            out.push(bx(x - 0.01, x + b + 0.01, -bd, 0.3, -0.2, bh));
            // raised bands on the spine
            if !cfg.fdm && b > 1.2 {
                out.extend([0.25, 0.68].into_iter().map(|f| bx(x + 0.1, x + b - 0.1, -bd - 0.22, 0.0, bh * f, bh * f + 0.45)));
            }
        }
        x += b;
    }
    union(&out)
}

/// Bookcase centered on x = 0, back at y = 0, front at -d, standing on z = 0.
fn bookcase(cfg: &Cfg, w: f64, h: f64, rng: &mut Rng, d: f64, rows: i64, fill: f64) -> Manifold {
    let e = cfg.pick(1.0, 1.4);
    let zs = linspace(e, h - e, (rows + 1) as usize).collect::<Vec<_>>();
    let m = bx(-w / 2.0, w / 2.0, -d, 0.0, 0.0, h);
    let mut cuts = Vec::new();
    let mut bk = Vec::new();
    for (za, zb) in zs[..zs.len() - 1].iter().copied().zip(zs[1..].iter().copied()) {
        let (lo, hi) = (za + (if za > e { e / 2.0 } else { 0.0 }), zb - (if zb < h - e { e / 2.0 } else { 0.0 }));
        cuts.push(bx(-w / 2.0 + e, w / 2.0 - e, -d - 1.0, -1.2, lo, hi));
        bk.push(books(cfg, w - 2.0 * e, hi - lo, d - 1.5, rng, fill).translate(0.0, -1.2, lo));
    }
    let cap = bx(-w / 2.0 - 0.5, w / 2.0 + 0.5, -d - 0.5, 0.0, h - 1.2, h);
    union(&[vec![diff(&union(&[m, cap]), &cuts)], bk].concat())
}

/// Closed book lying flat: boards, and pages set back on three sides.
fn book(cfg: &Cfg, x: f64, y: f64, z: f64, a: f64, rng: &mut Rng, s: f64, tilt: f64) -> Manifold {
    let (w, l, t) =
        (3.0 * s * rng.uniform(0.9, 1.15), 4.2 * s * rng.uniform(0.9, 1.1), cfg.pick(1.7, 1.8) * rng.uniform(1.0, 1.2));
    let mut m = bx(-w / 2.0, w / 2.0, -l / 2.0, l / 2.0, 0.0, t);
    if !cfg.fdm {
        m = diff(
            &m,
            &[&bx(-w / 2.0 + 0.6, w, -l, l, t * 0.34, t * 0.66) - &bx(-w, w / 2.0 - 0.3, -l / 2.0 + 0.3, l / 2.0 - 0.3, 0.0, t)],
        );
    }
    m.rotate(tilt, tilt * 0.6, a).translate(x, y, z)
}

/// Open book: two swelling pages on a cover.
fn open_book(cfg: &Cfg, x: f64, y: f64, z: f64, a: f64) -> Manifold {
    let s = cfg.seg(24);
    let pages = [-1.0, 1.0]
        .into_iter()
        .map(|k| {
            &cyl_y(0.0, 0.0, 1.0, -1.9, 1.9, s).scale(1.6, 1.0, 0.75).translate(k * 1.35, 0.0, 0.35)
                ^ &bx(-3.0, 3.0, -3.0, 3.0, 0.0, 3.0)
        })
        .collect::<Vec<_>>();
    diff(
        &union(&[vec![bx(-3.1, 3.1, -2.2, 2.2, -0.4, cfg.pick(0.5, 0.8))], pages].concat()),
        &if cfg.fdm { vec![] } else { vec![bx(-0.12, 0.12, -3.0, 3.0, 0.7, 3.0)] },
    )
    .rotate(0.0, 0.0, a)
    .translate(x, y, z)
}

/// Loose heap of books on a low core.
fn book_heap(cfg: &Cfg, cx: f64, cy: f64, z: f64, n: i64, r: f64, rng: &mut Rng) -> Manifold {
    let mut out = vec![sphere(1.0, 20).scale(r * 0.8, r * 0.7, r * 0.42).translate(cx, cy, z)];
    for _ in 0..n {
        let (a, q) = (rng.uniform(0.0, 2.0 * PI), r * rng.uniform(0.0, 1.0).sqrt());
        let (turn, tilt) = (rng.uniform(0.0, 360.0), rng.uniform(-18.0, 18.0));
        let up = z + 0.36 * r * (1.0 - (q / r).powi(2)).max(0.0) - 0.25;
        out.push(book(cfg, cx + q * a.cos(), cy + q * a.sin(), up, turn, rng, 1.0, tilt));
    }
    union(&out)
}

/// Vault rib springing at RIB_Z from the back (side 1) or front (-1) wall face, up to a1 degrees of its arc.
fn rib(cfg: &Cfg, x: f64, side: f64, a1: f64, w: f64, cut: bool) -> Manifold {
    let ys = LY - T;
    let yc = ys - RIB_R;
    let an = linspace(-2.0, a1, ((a1 / 3.0) as i64).max(4) as usize).map(f64::to_radians).collect::<Vec<_>>();
    let d = 2.6;
    let arc = |r: f64| an.iter().map(|a| [yc + r * a.cos(), RIB_Z + r * a.sin()]).collect::<Vec<_>>();
    let back = |r: f64| arc(r).into_iter().rev().collect::<Vec<_>>();
    let poly = [arc(RIB_R), back(RIB_R + d)].concat();
    let inner = [arc(RIB_R - 0.8), back(RIB_R + 1.0)].concat();
    let k = cfg.pick(0.7, 0.8);
    // rib with a roll below
    let mut m = union(&[prism(&poly, x - w / 2.0, x + w / 2.0), prism(&inner, x - k, x + k)]);
    if cut {
        let a = (a1 - 2.0).to_radians();
        let p = v(x, yc + (RIB_R + 1.0) * a.cos(), RIB_Z + (RIB_R + 1.0) * a.sin());
        m = diff(&m, &[-1.0, 1.0].into_iter().map(|s| halfspace_cut(p, v(s * 0.7, -a.sin(), a.cos()), 30.0)).collect::<Vec<_>>());
    }
    // corbelled springer with a capital, and a shaft stub under it
    let cor = hull(&[
        bx(x - 2.0, x + 2.0, ys - 2.4, ys + 0.3, RIB_Z - 1.6, RIB_Z),
        bx(x - 0.8, x + 0.8, ys - 0.2, ys + 0.3, RIB_Z - 6.4, RIB_Z - 6.2),
    ]);
    let m = union(&[m.clone(), cor, bx(x - 2.4, x + 2.4, ys - 2.8, ys + 0.3, RIB_Z - 1.4, RIB_Z)]);
    if side > 0.0 { m.clone() } else { m.mirror([0.0, 1.0, 0.0]) }
}

/// Sealed chest facing -Y: banded, padlocked, a chain crossed over it.
fn chest(cfg: &Cfg) -> Manifold {
    let s = cfg.seg(28);
    let m = union(&[
        bx(-4.2, 4.2, -2.5, 2.5, 0.0, 3.6),
        &cyl(0.0, 0.0, 0.0, 2.5, 8.4, s)
            .rotate(0.0, 90.0, 0.0)
            .translate(-4.2, 0.0, 0.0)
            .scale(1.0, 1.0, 0.8)
            .translate(0.0, 0.0, 3.6)
            ^ &bx(-5.0, 5.0, -3.0, 3.0, 3.5, 9.0),
    ]);
    let p = cfg.pick(0.35, 0.5);
    let mut b = [-3.4, 3.4]
        .into_iter()
        .map(|x| {
            union(&[
                bx(x - 0.6, x + 0.6, -2.5 - p, 2.5, 0.0, 3.6),
                &cyl(0.0, 0.0, 0.0, 2.5 + p, 1.2, s)
                    .rotate(0.0, 90.0, 0.0)
                    .translate(x - 0.6, 0.0, 0.0)
                    .scale(1.0, 1.0, 0.8)
                    .translate(0.0, 0.0, 3.6)
                    ^ &bx(-9.0, 9.0, -4.0, 4.0, 3.5, 9.0),
            ])
        })
        .collect::<Vec<_>>();
    b.push(bx(-4.2, 4.2, -2.5 - p, 0.0, 3.2, 3.2 + cfg.pick(0.6, 1.0)));
    let lock = union(&[
        bx(-0.95, 0.95, -2.5 - cfg.pick(1.0, 1.2), 0.0, 1.2, 3.2),
        diff(
            &cyl_y(0.0, 3.3, 0.95, -2.5 - cfg.pick(0.8, 1.1), 0.0, s),
            &if cfg.fdm { vec![] } else { vec![cyl_y(0.0, 3.4, 0.4, -5.0, -2.6, s)] },
        ),
    ]);
    let mut links = Vec::new();
    if !cfg.fdm {
        for sg in [-1.0, 1.0] {
            for f in linspace(0.12, 0.88, 7) {
                links.push(sphere(1.0, 14).scale(0.62, 0.42, 0.42).rotate(0.0, -sg * 24.0, 0.0).translate(
                    -2.9 + 5.8 * f,
                    -2.6,
                    1.7 + sg * 1.3 * (f - 0.5) * 2.0,
                ));
            }
        }
    }
    union(&[vec![m, lock], b, links].concat())
}

/// Vaulted reading alcove in the back left corner (front face at y = 7): pointed barrel vault under a
/// broken stone roof, lectern shelf with an open book, bench, sealed chest.
fn alcove(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (xa, xb, yf, yb) = (-LX + T - 0.2, -13.6, 7.0, LY - T + 0.2);
    let w = xb - T - (-LX + T);
    let u = (-LX + T + xb - T) / 2.0;
    let (h, top) = (28.0, 32.4);
    let c = course(cfg);
    let (nc, yi) = ((top / c + 0.01) as i64, yb - 1.7);
    let m = bx(xa, xb, yf, yb, -0.6, top);
    let tex =
        ashlar_texture(cfg, yb - yf, 0.0, nc as f64 * c, rng, 0, false, false, Some([c, c]), cfg.choose([4.0, 6.5], [6.0, 9.0]));
    let tex2 = ashlar_texture(
        cfg,
        xb - xa - 0.4,
        0.0,
        nc as f64 * c,
        rng,
        0,
        false,
        false,
        Some([c, c]),
        cfg.choose([4.0, 6.5], [6.0, 9.0]),
    );
    let m = union(&[m.clone(), place(&tex, "right", xb, (yf + yb) / 2.0), place(&tex2, "front", (xa + xb) / 2.0, yf)]);
    let brk = vec![
        bx(xb - 4.6, xb + 3.0, yf - 3.0, yf + 4.4, top - c, 60.0),
        bx(xb - 8.4, xb + 3.0, yf - 3.0, yf + 2.2, top - c * 0.55, 60.0),
    ];
    let cor = flags(cfg, xa, xb + 0.7, yf - 0.7, yb, top - 1.8, top, rng, 5.0, 0.12, 0.5, None);
    let m =
        diff(&union(&[m.clone(), cor]), &[vec![arch_shape(cfg, "pointed", u, 0.0, w, h, yf - 3.0, yi, 0.0, None)], brk].concat());
    let vs = &voussoirs(cfg, "pointed", u, 0.0, w, h, 2.0, -0.7, 0.3, None, true, true, None).translate(0.0, yf, 0.0)
        ^ &bx(xa, xb + 1.0, 0.0, 30.0, 0.0, 60.0);
    // inside: bench with an open book under a shelf of books
    let ins = vec![
        bx(u - w / 2.0 - 0.1, u + w / 2.0 + 0.1, yi - 3.4, yi + 0.2, -0.5, 7.4),
        bx(u - w / 2.0 - 0.1, u + w / 2.0 + 0.1, yi - 4.2, yi + 0.2, 7.4, 8.6),
        open_book(cfg, u - 1.6, yi - 1.9, 8.7, 6.0),
        book(cfg, u + 3.8, yi - 1.8, 8.5, 70.0, rng, 1.0, 0.0),
        bx(u - w / 2.0 - 0.1, u + w / 2.0 + 0.1, yi - 3.0, yi + 0.2, 13.0, 13.0 + cfg.pick(1.0, 1.4)),
        books(cfg, w - 0.4, 6.0, 2.6, rng, 0.8).translate(u, yi, 13.0 + cfg.pick(1.0, 1.4)),
    ];
    union(&[vec![m, vs], ins, vec![chest(cfg).rotate(0.0, 0.0, -6.0).translate(u + 0.2, yf + 2.2, -0.05)]].concat())
}

fn library(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let c = course(cfg);
    let (hx, hy) = (1.5 * G, G);
    let n = cfg.choose(12, 10);
    let t = Z0L + n as f64 * c;
    let hs = LY - T;
    // everything that sank with the building, in its own level frame
    let mut sunk = vec![
        flags(cfg, -LX + 1.0, LX - 1.0, -LY + 0.6, LY - 1.0, -1.2, 0.0, rng, 6.2, 0.12, 0.45, None),
        bx(-LX + 0.4, LX - 0.4, -LY + 0.4, LY - 0.4, -14.0, -0.9),
    ];
    let back = wall(
        cfg,
        2.0 * LX,
        Z0L,
        n,
        rng,
        &[[-31.5, 21.0], [-27.0, 27.0], [-23.0, 31.0], [-19.0, t], [-6.0, t], [-2.0, 33.0], [4.0, 32.0], [8.0, t], [31.5, t]],
        &[
            Hole { u: -10.6, z0: 23.0, w: 7.0, h: 10.0, arch: true, ..Default::default() },
            Hole { u: 21.4, z0: 13.0, w: 1.8, h: 10.0, ..Default::default() },
        ],
        1,
        2.4,
        2.4,
        &[
            vec![[-1.0, 32.0], [0.8, 27.0], [-1.4, 21.0], [0.6, 15.0], [-0.8, 9.0]],
            vec![[14.0, 36.0], [12.6, 30.0], [14.8, 24.0], [13.4, 17.0]],
        ],
        true,
    );
    let left = wall(
        cfg,
        2.0 * LY,
        Z0L,
        n,
        rng,
        &[[-20.5, t], [-9.0, t], [-5.0, 31.0], [0.0, 25.0], [5.0, 21.0], [10.0, 15.0], [15.0, 9.0], [20.5, 5.0]],
        &[Hole { u: -0.6, z0: 7.0, w: 6.4, h: 12.0, arch: true, ..Default::default() }],
        2,
        2.4,
        2.4,
        &[vec![[-8.0, 34.0], [-6.6, 28.0], [-8.6, 22.0], [-7.0, 15.0]]],
        true,
    );
    let right = wall(
        cfg,
        2.0 * LY,
        Z0L,
        n,
        rng,
        &[[-20.5, 8.0], [-14.0, 6.0], [-8.0, 11.0], [-2.0, 17.0], [5.0, 21.0], [11.0, 26.0], [16.0, 24.0], [20.5, 21.0]],
        &[Hole { u: 9.6, z0: 9.0, w: 6.4, h: 11.0, arch: true, ..Default::default() }],
        0,
        2.4,
        2.4,
        &[vec![[1.0, 19.0], [2.6, 14.0], [0.8, 9.0], [2.2, 5.0]]],
        true,
    );
    let front = wall(
        cfg,
        2.0 * LX,
        Z0L,
        n,
        rng,
        &[
            [-31.5, 6.0],
            [-27.4, 2.0],
            [-26.0, 0.0],
            [-5.4, 0.0],
            [-3.4, 4.0],
            [-3.2, RIB_Z],
            [3.2, RIB_Z],
            [3.4, 6.0],
            [8.0, 3.0],
            [17.0, 3.0],
            [18.6, 13.0],
            [24.6, 13.0],
            [26.0, 7.0],
            [31.5, 9.0],
        ],
        &[],
        0,
        2.4,
        2.4,
        &[],
        true,
    );
    sunk.extend([
        place(&back, "back", 0.0, LY),
        place(&left, "left", -LX, 0.0),
        place(&right, "right", LX, 0.0),
        place(&front, "front", 0.0, -LY),
    ]);
    // the pier under the whole rib, with a buttress outside
    sunk.push(bx(-3.2, 3.2, -LY + 0.1, -LY + T, Z0L, RIB_Z));
    let butt = |e: f64| {
        hull(&[
            bx(-1.9 + e, 1.9 - e, -LY - 2.6 + e, -LY + 0.3, -8.0, 7.0),
            bx(-1.9 + e, 1.9 - e, -LY - 0.2 + e, -LY + 0.3, 12.0, 13.0),
        ])
    };
    sunk.push(diff(
        &butt(0.0),
        &arange(Z0L + 2.0 * c, 11.0, c)
            .into_iter()
            .map(|z| &bx(-5.0, 5.0, -LY - 5.0, -LY + 0.1, z, z + gap(cfg)) - &butt(0.3))
            .collect::<Vec<_>>(),
    ));
    // ribs: one whole, one broken off high, one low; the springer of its other half on the front stub
    let apex = ((RIB_R - hs) / RIB_R).acos().to_degrees();
    let whole = union(
        &[1.0, -1.0]
            .into_iter()
            .map(|s| {
                &rib(cfg, 0.0, s, apex + 6.0, 2.4, false)
                    ^ &bx(-9.0, 9.0, if s > 0.0 { -0.01 } else { -60.0 }, if s > 0.0 { 60.0 } else { 0.01 }, 0.0, 99.0)
            })
            .collect::<Vec<_>>(),
    );
    let boss = union(&[sphere(2.3, cfg.seg(32)).scale(1.0, 1.0, 0.75), sphere(1.0, 16).translate(0.0, 0.0, -1.7)]).translate(
        0.0,
        0.0,
        RIB_Z + RIB_R * apex.to_radians().sin() + 0.6,
    );
    sunk.extend([whole, boss, rib(cfg, 21.6, 1.0, 44.0, 2.4, true), rib(cfg, -13.0 + 1.6, 1.0, 27.0, 2.4, true)]);
    // wall rib between the two back springers, in relief
    let wr = &diff(
        &arch_shape(cfg, "pointed", 10.8, RIB_Z - 1.0, 17.0, 15.7, 0.0, 0.9, 1.3, None),
        &[arch_shape(cfg, "pointed", 10.8, RIB_Z - 2.0, 17.0, 16.7, -1.0, 3.0, 0.0, None)],
    ) ^ &bx(0.0, 22.0, -1.0, 3.0, RIB_Z - 1.0, t - cfg.pick(0.5, 1.5));
    sunk.push(wr.translate(0.0, hs - 0.6, 0.0));
    // bookcases along the back wall, fallen against each other to the right
    let yb = hs + 0.25;
    // tipped to the right about the lower right corner at x
    let lean = |m: &Manifold, w: f64, x: f64, a: f64| {
        return m.translate(-w / 2.0, 0.0, 0.0).rotate(0.0, a, 0.0).translate(x, yb, -0.1);
    };
    sunk.extend([
        bookcase(cfg, 9.0, 21.0, rng, 4.8, 4, 0.85).translate(24.4, yb, -0.1),
        lean(&bookcase(cfg, 8.6, 20.0, rng, 4.8, 4, 0.7), 8.6, 10.6, 27.0),
        lean(&bookcase(cfg, 7.6, 16.0, rng, 4.8, 3, 0.55), 7.6, -8.2, 61.0),
    ]);
    sunk.extend([book_heap(cfg, 4.4, 15.4, 0.0, 12, 4.6, rng), book_heap(cfg, -9.4, 14.6, 0.0, 9, 3.6, rng)]);
    sunk.push(alcove(cfg, rng));
    sunk.extend([
        book_heap(cfg, 26.0, 9.8, 0.0, 15, 4.2, rng),
        book_heap(cfg, 0.2, -12.6, 0.0, 15, 4.2, rng),
        book_heap(cfg, -0.8, 6.6, 0.0, 9, 3.2, rng),
    ]);
    sunk.extend(
        [
            v(27.0, -12.4, 20.0),
            v(26.6, 1.8, 75.0),
            v(-27.2, 3.4, 100.0),
            v(12.6, 9.6, 40.0),
            v(-1.0, 0.0, 15.0),
            v(17.6, 10.2, 110.0),
        ]
        .into_iter()
        .map(|V3([x, y, a])| book(cfg, x, y, -0.1, a, rng, 1.0, 0.0)),
    );
    // pieces of the third rib on the floor
    let seg = &rib(cfg, 0.0, 1.0, 30.0, 2.4, true) ^ &bx(-9.0, 9.0, -60.0, 60.0, RIB_Z + 3.0, 99.0);
    let [x0, y0, z0, x1, y1, z1] = bounds(&seg);
    sunk.push(seg.translate(-(x0 + x1) / 2.0, -(y0 + y1) / 2.0, -(z0 + z1) / 2.0).rotate(0.0, 90.0, 24.0).translate(
        25.4,
        -8.8 - 6.4,
        1.0,
    ));
    sunk.extend(
        [
            v(4.8, -16.8, 3.2),
            v(22.6, -16.4, 2.4),
            v(-5.0, -15.6, 2.4),
            v(28.0, -4.4, 2.8),
            v(-27.4, -15.0, 3.2),
            v(-28.0, -11.4, 2.2),
        ]
        .into_iter()
        .map(|V3([x, y, s])| block(cfg, x, y, 0.5, s, rng, 25.0)),
    );
    let mut body = &tilt(&union(&sunk)) ^ &bx(-hx, hx, -hy, hy, PH - 0.8, 120.0);
    // level slabs for figures: broken pieces of paving that settled flat
    let mut pads = Vec::new();
    for V3([px, py, sd]) in [v(-15.2, -6.4, 0.0), v(13.8, -4.6, 1.0)] {
        let zp = floor_z(px) + 0.5;
        let r = 13.0;
        let an = vec![4.0, 40.0, 71.0, 104.0, 139.0, 178.0, 214.0, 251.0, 283.0, 322.0]
            .iter()
            .map(|q| (q + 17.0 * sd).to_radians())
            .collect::<Vec<_>>();
        let ro = r / 19.0_f64.to_radians().cos();
        let poly = an.iter().map(|a| [px + ro * a.cos(), py + ro * a.sin()]).collect::<Vec<_>>();
        let slab = &plan(&poly, PH, zp) ^ &bx(-LX + T + 0.6, LX - T, -LY + 0.6, 30.0, 0.0, 60.0);
        body = diff(&body, &[&cyl(px, py, zp, r, 5.0, cfg.seg(64)) ^ &bx(-60.0, 60.0, -LY + 0.6, 60.0, 0.0, 60.0)]);
        let q = &(&flags(cfg, px - 15.0, px + 15.0, py - 15.0, py + 15.0, zp - 1.5, zp + 0.001, rng, 7.4, 0.0, 0.5, None)
            ^ &plan(&poly, 0.0, 60.0))
            ^ &bx(-LX + T + 0.6, LX - T, -LY + 0.6, 30.0, 0.0, 60.0);
        pads.push(union(&[&slab ^ &bx(-60.0, 60.0, -60.0, 60.0, 0.0, zp - 1.4), q.clone()]));
    }
    // earth banked against the walls, highest at the back
    let (mx, my) = (hx - LX, hy - LY);
    let soil = |x: f64, y: f64| {
        let (qx, qy) = (x.abs() - LX, y.abs() - LY);
        let q = (qx / mx).max(qy / my);
        if qx.max(qy) < -1.4 {
            return -1.0;
        }
        let fl = floor_z(x.clamp(-LX, LX)) - PH;
        let s = ((y + LY) / (2.0 * LY)).clamp(0.0, 1.0);
        let top = (fl - 0.6) * (1.0 - s) + (15.0 + 1.6 * (x * 0.19).sin()) * s;
        return top * (1.0 - q.clamp(0.0, 1.0).powf(1.25))
            + 0.5 * (x * 0.9).sin() * (y * 1.1 + 1.0).sin() * (1.0 - q.clamp(0.0, 1.0))
            + 0.1;
    };
    let bank = rubble(cfg, &soil, [-hx + 0.6, hx - 0.6, -hy + 0.6, hy - 0.6], rng, 0, [1.8, 3.6], 2.0, &[], 0.3, &[]);
    let mut stones = Vec::new();
    while (stones.len() as i64) < cfg.choose(52, 24) {
        let (x, y) = (rng.uniform(-hx + 2.2, hx - 2.2), rng.uniform(-hy + 2.2, hy - 2.2));
        if (x.abs() - LX).max(y.abs() - LY) > 0.8 {
            stones.push(block(cfg, x, y, PH + soil(x, y).max(0.3), rng.uniform(1.8, 3.4), rng, 25.0));
        }
    }
    let mut parts = [
        vec![paving_plate(cfg, hx, hy, rng, 6.4), body],
        pads,
        vec![diff(&union(&[vec![bank], stones].concat()), &[bx(-LX + T, LX - T, -LY + T, LY - T, 0.0, 60.0)])],
    ]
    .concat();
    // growth
    let ivy = vec![
        place(&creeper(cfg, &[[-22.0, 6.0], [-20.4, 12.0], [-22.4, 18.0], [-21.0, 23.0]], rng, None, None, 1.7), "back", 0.0, LY),
        place(&creeper(cfg, &[[6.0, 5.0], [4.6, 12.0], [6.6, 19.0], [5.0, 26.0]], rng, None, None, 1.7), "back", 0.0, LY),
        place(
            &creeper(cfg, &[[28.0, 6.0], [26.8, 13.0], [28.6, 20.0], [27.2, 28.0], [28.4, 33.0]], rng, None, None, 1.7),
            "back",
            0.0,
            LY,
        ),
        place(
            &creeper(cfg, &[[-15.0, 3.0], [-16.0, 10.0], [-14.0, 17.0], [-15.6, 25.0]], rng, None, None, 1.7),
            "left",
            -LX,
            0.0,
        ),
        place(&creeper(cfg, &[[3.0, 1.0], [4.4, 7.0], [2.6, 13.0]], rng, None, None, 1.7), "right", LX, 0.0),
        &creeper(cfg, &[[1.0, 0.0], [-0.8, 5.0], [1.2, 10.0], [0.0, 16.0]], rng, None, None, 1.7).translate(0.0, -LY - 0.05, 0.0)
            ^ &bx(-2.6, 2.6, -40.0, 0.0, 8.5, 60.0),
    ];
    parts.extend(ivy.iter().map(|m| tilt(m)));
    for [x, y] in [
        [-20.0, -23.0],
        [-8.0, -23.0],
        [10.0, -22.8],
        [27.0, -22.8],
        [34.6, -9.0],
        [34.8, 12.0],
        [18.0, 23.4],
        [10.0, 22.0],
        [-6.0, 23.2],
        [-15.0, 22.2],
        [-24.0, 23.4],
        [28.0, 22.4],
        [-35.0, 6.0],
        [-34.8, -12.0],
    ] {
        parts.push(tuft(cfg, x, y, PH + soil(x, y).max(0.0) - 0.1, rng, 2.8, None));
    }
    &union(&parts) ^ &bx(-hx, hx, -hy, hy, 0.0, 120.0)
}

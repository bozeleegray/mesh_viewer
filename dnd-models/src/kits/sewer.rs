use crate::geom::{V3, interp, linspace, v};
use crate::kits::ruin::{SEWER_BED, SEWER_CLIP, SEWER_WALK, flags, gap, mound, rubble};
use crate::kits::village::{G, T, arange, at, bx, cyl, cyl_x, cyl_y, diff, hull, relief_slab, rod, sphere, union};
use crate::kits::village_join::dogbone_socket;
use crate::rng::Rng;
use crate::{Cfg, Manifold};
use std::f64::consts::PI;

/// tile side
pub const L: f64 = 2.0 * G;
/// tile half side
pub const H: f64 = G;
pub const WALK: f64 = SEWER_WALK;
pub const BED: f64 = SEWER_BED;
/// channel width
pub const CW: f64 = 12.6;
pub const HW: f64 = CW / 2.0;
/// kerb width
pub const KERB: f64 = 2.6;
/// mean water level
pub const WATER: f64 = BED + 1.8;
/// dog-bone socket offset from the channel axis
pub const SOCK: f64 = 13.5;
/// foot of loose things: a sunken flag lies 0.4 mm below the walkway
pub const SEAT: f64 = WALK - 0.42;
/// springing of the vault ribs
pub const ZS: f64 = 20.0;
/// rib depth in front of the wall
pub const RD: f64 = 1.6;
/// corner pier side
pub const PIER: f64 = 5.08;

/// Brick course height and length: both divide the tile (50.8) and the walkway height (8).
pub fn bond(cfg: &Cfg) -> [f64; 2] {
    [cfg.pick(8.0 / 3.0, 4.0), cfg.pick(L / 8.0, L / 5.0)]
}

/// Depth of the brick joints.
pub fn joint() -> f64 {
    0.28
}

/// Brick wall in stretcher bond, both faces jointed; face-local, centered on x = 0, y 0 .. t, from z = 0. prof:
/// [(u, z), ...] broken top (None = whole up to z1; default 14 courses, 9 with --fdm). A brick stands only on bricks, so the broken edge steps by half
/// bricks. spall: share of bricks that lost one face.
pub fn brick_wall(cfg: &Cfg, w: f64, prof: Option<&[[f64; 2]]>, rng: &mut Rng, t: f64, z1: Option<f64>, spall: f64) -> Manifold {
    let [c, bl] = bond(cfg);
    let z1 = z1.unwrap_or(cfg.choose(14, 9) as f64 * c);
    let (g, d) = (gap(cfg), joint());
    let mut line = prof.map_or(vec![[0.0, z1]], |p| p.to_vec());
    line.sort_by(|p, q| p[0].total_cmp(&q[0]));
    let (us, zs): (Vec<f64>, Vec<f64>) = line.iter().map(|p| (p[0], p[1])).unzip();
    let (mut out, mut below) = (Vec::new(), Vec::<[f64; 2]>::new());
    for k in 0..(z1 / c).round_ties_even() as i64 {
        let mut e = -w / 2.0 + (if k % 2 != 0 { bl / 2.0 } else { bl });
        let mut edges = vec![-w / 2.0];
        while e < w / 2.0 - 1.8 {
            if e > -w / 2.0 + 1.8 {
                edges.push(e);
            }
            e += bl;
        }
        edges.push(w / 2.0);
        let (za, zb) = (k as f64 * c, (k + 1) as f64 * c);
        let mut runs: Vec<[f64; 2]> = Vec::new();
        for (a, b) in edges[..edges.len() - 1].iter().copied().zip(edges[1..].iter().copied()) {
            let top = interp((a + b) / 2.0, &us, &zs);
            let held = k == 0 || below.iter().any(|&[p, q]| p <= a + 0.01 && q >= b - 0.01);
            if zb > top + 0.3 || !held {
                continue;
            }
            if !runs.is_empty() && (runs[runs.len() - 1][1] - a).abs() < 1e-06 {
                runs.last_mut().unwrap()[1] = b;
            } else {
                runs.push([a, b]);
            }
            let (ga, gb) = (if a == -w / 2.0 { 0.0 } else { g / 2.0 }, if b == w / 2.0 { 0.0 } else { g / 2.0 });
            let (mut y0, mut y1) = (rng.uniform(0.0, 0.12), t - rng.uniform(0.0, 0.12));
            let q = rng.unit();
            if k > 0 && q < spall {
                if q < spall / 2.0 {
                    y0 = d + 0.01;
                } else {
                    y1 = t - d - 0.01;
                }
            }
            out.push(bx(a + ga, b - gb, y0, y1, za + (if k != 0 { g / 2.0 } else { 0.0 }), zb - g / 2.0));
        }
        if runs.is_empty() {
            break;
        }
        // the core reaches 0.02 mm into the course below, so that no two courses only touch
        out.extend(runs.iter().map(|&[a, b]| bx(a, b, d, t - d, za - (if k != 0 { 0.02 } else { 0.0 }), zb - g / 2.0 - 0.01)));
        for &[a, b] in &runs {
            for &[p, q] in &below {
                if b.min(q) > a.max(p) {
                    out.push(bx(a.max(p), b.min(q), d, t - d, za - g / 2.0 - 0.02, za + 0.02));
                }
            }
        }
        below = runs;
    }
    union(&out)
}

/// Face-local solid -> the side that faces outward along ang (0 = +X, 90 = +Y, 180 = -X, 270 = -Y).
pub fn side(m: &Manifold, ang: f64, dist: f64) -> Manifold {
    m.translate(0.0, -dist, 0.0).rotate(0.0, 0.0, ang + 90.0)
}

/// Vault rib on the inner face of a wall (face-local): a brick pilaster with an impost, and the springer of the
/// vault, an arc of radius R that leans in and is broken off after `top` degrees. dist: outer face to the vault axis.
pub fn rib(cfg: &Cfg, u: f64, dist: f64, zs: f64, top: f64, w: f64, r: Option<f64>) -> Manifold {
    let r = r.unwrap_or(dist - T - RD);
    let y1 = T + RD;
    let [c, _] = bond(cfg);
    let g = gap(cfg);
    let th = top.to_radians();
    let zt = zs + r * th.sin();
    let ax = y1 + r;
    let pil = bx(u - w / 2.0, u + w / 2.0, T - 0.5, y1, WALK - 0.4, zs);
    let dj = joint();
    let core = bx(u - w / 2.0 + dj, u + w / 2.0 - dj, T - 0.5, y1 - dj, WALK - 0.4, zs);
    let mut js = arange(WALK + c, zs - 0.6, c)
        .into_iter()
        .map(|z| bx(u - w, u + w, 0.0, 20.0, z - g / 2.0, z + g / 2.0))
        .collect::<Vec<_>>();
    if !cfg.fdm {
        js.extend((0..((zs - WALK) / c) as i64).flat_map(|i| {
            (if i % 2 != 0 { vec![0.0] } else { [-1.1, 1.1].to_vec() })
                .into_iter()
                .map(move |o| bx(u + o - g / 2.0, u + o + g / 2.0, 0.0, 20.0, WALK + i as f64 * c, WALK + (i + 1) as f64 * c))
        }));
    }
    let imp = hull(&[
        bx(u - w / 2.0, u + w / 2.0, T - 0.5, y1, zs - 2.0, zs - 1.9),
        bx(u - w / 2.0 - 0.6, u + w / 2.0 + 0.6, T - 0.5, y1 + 0.6, zs - 1.2, zs),
    ]);
    let spr = &bx(u - w / 2.0, u + w / 2.0, T - 0.5, y1 + r * (1.0 - th.cos()), zs - 0.01, zt)
        - &cyl_x(ax, zs, r, u - w, u + w, cfg.seg(128));
    // FDM: plain ribs and rings, as in vkit_arch
    let n = if cfg.fdm { 0 } else { ((r * th / 3.0).round_ties_even() as i64).max(2) };
    let mut cut = Vec::new();
    for k in 1..n {
        let a = th * k as f64 / n as f64;
        cut.push(
            bx(u - w, u + w, r - 1.0, r + 0.4, -g / 2.0, g / 2.0)
                .rotate(-a.to_degrees(), 0.0, 0.0)
                .rotate(0.0, 0.0, 180.0)
                .translate(2.0 * u, ax, zs),
        );
    }
    // the last stone is split: half of the broken end stands one step lower
    if !cfg.fdm {
        cut.push(bx(u + 0.3, u + w, 0.0, 60.0, zt - 1.7, zt + 9.0));
    }
    union(&[diff(&pil, &js), core, imp, diff(&spr, &cut)])
}

/// Channel plan grown to half width w: arms from the center to every end. head: x of the channel head of a dead end.
pub fn arms(cfg: &Cfg, ends: &[V3], w: f64, z0: f64, h: f64, head: Option<f64>) -> Manifold {
    let mut out = vec![cyl(0.0, 0.0, z0, w, 20.0, cfg.seg(96))];
    out.extend(ends.iter().copied().map(|e| bx(0.0, h + 1.0, -w, w, z0, z0 + 20.0).rotate(0.0, 0.0, e[2])));
    if let Some(x) = head {
        out.extend([bx(x, 0.0, -w, w, z0, z0 + 20.0), cyl(x, 0.0, z0, w, 20.0, cfg.seg(96))]);
    }
    union(&out)
}

/// Vertical joint planes across both axes at the positions us.
pub fn planes(us: &[f64], za: f64, zb: f64, h: f64, g: f64) -> Vec<Manifold> {
    [
        us.iter().copied().map(|u| bx(u - g / 2.0, u + g / 2.0, -h - 1.0, h + 1.0, za, zb)).collect::<Vec<_>>(),
        us.iter().copied().map(|u| bx(-h - 1.0, h + 1.0, u - g / 2.0, u + g / 2.0, za, zb)).collect::<Vec<_>>(),
    ]
    .concat()
}

/// Tile body: flagged walkways with a kerb along the channel, the brick-lined channel and its water.
pub fn ground(cfg: &Cfg, ends: &[V3], rng: &mut Rng, head: Option<f64>, h: f64) -> Manifold {
    let g = gap(cfg);
    let [_, bl] = bond(cfg);
    let ch = arms(cfg, ends, HW, BED, h, head);
    let lim = bx(-h, h, -h, h, 0.0, 30.0);
    let base = bx(-h, h, -h, h, 0.0, WALK - 0.4);
    let pave = &flags(cfg, -h, h, -h, h, WALK - 1.4, WALK, rng, 6.4, 0.12, cfg.pick(0.25, 0.0), None)
        - &arms(cfg, ends, HW + KERB, 0.0, h, head);
    let us = arange(-h + bl / 2.0, h, bl);
    let kerb = &(&arms(cfg, ends, HW + KERB - g, WALK - 1.4, h, head) - &bx(-99.0, 99.0, -99.0, 99.0, WALK, 99.0)) ^ &lim;
    // kerb joints run across the arms; they start clear of the corners where two kerbs meet
    let dirs =
        [ends.iter().copied().map(|e| e[2]).collect::<Vec<_>>(), if head.is_some() { vec![180.0] } else { Vec::new() }].concat();
    let far = head.map_or(h, |x| h.max(-x));
    let mut kj = Vec::new();
    for &a in &dirs {
        let end = head.filter(|_| a == 180.0).map_or(far, |x| -x);
        for u in us.iter().copied().filter(|&u| HW + KERB + 0.8 < u && u < end) {
            kj.push(bx(u - g / 2.0, u + g / 2.0, -HW - KERB, HW + KERB, WALK - 0.4, WALK + 1.0).rotate(0.0, 0.0, a));
        }
    }
    if ends.len() == 2 && ends[1][2] == 180.0 {
        for u in us.iter().copied() {
            if u.abs() <= HW + KERB + 0.8 {
                kj.push(bx(u - g / 2.0, u + g / 2.0, -HW - KERB, HW + KERB, WALK - 0.4, WALK + 1.0));
            }
        }
    }
    let m = diff(&union(&[base, pave, diff(&kerb, &kj)]), &[ch]);
    let grown = &arms(cfg, ends, HW + 0.35, BED, h, head) ^ &bx(-h + 0.0, h, -h, h, 0.0, WALK - 1.0);
    let mut js;
    if cfg.fdm {
        js = planes(&us, WATER, WALK - 1.0, h, g);
    } else {
        js = [planes(&us, WATER, 6.0, h, g), vec![bx(-h - 1.0, h + 1.0, -h - 1.0, h + 1.0, 6.0 - g / 2.0, 6.0 + g / 2.0)]]
            .concat();
        js.extend(planes(&us.iter().map(|u| u + bl / 2.0).collect::<Vec<_>>(), 6.0, WALK - 1.0, h, g));
    }
    let m = diff(&m, &[&union(&js) ^ &grown]);
    let st = if cfg.draft { 1.2 } else { 0.5 };
    let xs = linspace(-h, h, ((2.0 * h / st) as i64 + 1) as usize).collect::<Vec<_>>();
    let water = relief_slab(&xs, &xs, BED - 0.5, |x, y| {
        // flat at the exits: tiles meet level
        let env = ((h - x.abs().max(y.abs())) / 2.0).clamp(0.0, 1.0);
        let wave = (x * 1.7 + (y * 0.8).sin()).sin() * (y * 1.3 + 0.6 * (x * 0.7).sin()).cos();
        // rings round the foot of the outfall
        let rings = head.map_or(0.0, |c| {
            let r = (x - (c + 3.0)).hypot(y);
            0.35 * (r * 1.9).cos() * (-r / 5.0).exp()
        });
        WATER + env * cfg.pick(0.2, 0.28) * wave + rings
    });
    let m = union(&[m.clone(), &water ^ &arms(cfg, ends, HW + 0.3, BED - 0.6, h, head)]);
    let mut cuts = vec![sockets(cfg, ends)];
    for a in [0.0, 90.0, 180.0, 270.0] {
        if !ends.iter().any(|e| e[2] == a) {
            cuts.push(foot(a, h, 2.0 * h, &[]));
        }
    }
    diff(&m, &cuts)
}

/// Cutter that sets the slab back behind the outer brick face of the wall on one side (its core closes the strip).
/// gaps: face-local (u0, u1) stretches that keep the slab, under an opening.
pub fn foot(ang: f64, dist: f64, w: f64, gaps: &[[f64; 2]]) -> Manifold {
    let m = bx(-w / 2.0 - 1.0, w / 2.0 + 1.0, -1.0, joint() + 0.02, -1.0, WALK + 0.1);
    side(&diff(&m, &gaps.iter().copied().map(|[a, b]| bx(a, b, -2.0, 1.0, -2.0, 20.0)).collect::<Vec<_>>()), ang, dist)
}

/// Two dog-bone sockets per end, in the walkways.
pub fn sockets(cfg: &Cfg, ends: &[V3]) -> Manifold {
    let mut out = Vec::new();
    for V3([x, y, ang]) in ends.iter().copied() {
        let t = ang.to_radians();
        for o in [-SOCK, SOCK] {
            out.push(dogbone_socket(
                cfg,
                [x - o * t.sin(), y + o * t.cos(), ang],
                WALK,
                3.0,
                SEWER_CLIP[0],
                SEWER_CLIP[1],
                SEWER_CLIP[2],
            ));
        }
    }
    union(&out)
}

/// Square brick pier in the corner (sx, sy) of a tile between two exits.
pub fn pier(cfg: &Cfg, sx: f64, sy: f64, prof: &[[f64; 2]], rng: &mut Rng) -> Manifold {
    brick_wall(cfg, PIER, Some(prof), rng, PIER, None, 0.05).translate(
        sx * (H - PIER / 2.0),
        sy * (H - PIER / 2.0) - PIER / 2.0,
        0.0,
    )
}

/// Brick wall m with a relieving arch of cut stone let into its outer face (flush): clear width w, height h.
pub fn relieving(cfg: &Cfg, m: &Manifold, u: f64, w: f64, h: f64, rw: f64) -> Manifold {
    let (s, g, dj) = (cfg.seg(96), gap(cfg), joint());
    let zs = h - w / 2.0;
    let arch = |k: f64, y0: f64, y1: f64, z0: f64| {
        union(&[bx(u - w / 2.0 - k, u + w / 2.0 + k, y0, y1, z0, zs), cyl_y(u, zs, w / 2.0 + k, y0, y1, s)])
    };
    let ring = &arch(rw, 0.0, 0.6, 0.0) - &arch(0.0, -1.0, 2.0, -1.0);
    let n = ((PI * (w + rw) / 2.0 / 3.4).round_ties_even() as i64 | 1).max(7);
    let mut js = (1..n)
        .map(|k| {
            bx(w / 2.0 - 1.0, w / 2.0 + rw + 1.0, -1.0, dj, -g / 2.0, g / 2.0)
                .rotate(0.0, -180.0 * k as f64 / n as f64, 0.0)
                .translate(u, 0.0, zs)
        })
        .collect::<Vec<_>>();
    js.extend(arange(4.0, zs + 0.1, 4.0).into_iter().map(|z| bx(u - w, u + w, -1.0, dj, z - g / 2.0, z + g / 2.0)));
    let js = if cfg.fdm { Vec::new() } else { js.clone() };
    union(&[m - &(&arch(rw + g, -1.0, dj + 0.01, 0.0) - &arch(-g, -2.0, 2.0, -1.0)), diff(&ring, &js)])
}

/// Iron ladder of staples in the inner face of a wall (face-local).
pub fn rungs(cfg: &Cfg, u: f64, z0: f64, z1: f64, w: f64) -> Manifold {
    let r = cfg.pick(0.5, 0.65);
    let (mut out, y) = (Vec::new(), T + 1.7);
    for z in arange(z0, z1, 3.4) {
        out.extend([rod(v(u - w / 2.0, y, z), v(u + w / 2.0, y, z), r, 12)]);
        out.extend([-1.0, 1.0].into_iter().map(|s| rod(v(u + s * w / 2.0, y, z), v(u + s * w / 2.0, T - 0.8, z - 0.6), r, 12)));
        out.extend([-1.0, 1.0].into_iter().map(|s| sphere(r * 1.02, 12).translate(u + s * w / 2.0, y, z)));
    }
    union(&out)
}

/// Clay drain pipe through a wall (face-local, along +y) with a socket collar: (solid, bore).
pub fn pipe(cfg: &Cfg, u: f64, z: f64, reach: f64, r: f64, bars: bool) -> (Manifold, Manifold, Vec<Manifold>) {
    let s = cfg.seg(64);
    let y1 = T + reach;
    let th = 1.2;
    let m = union(&[
        cyl_y(u, z, r, 0.4, y1, s),
        cyl_y(u, z, r + 0.8, y1 - 2.0, y1 - 0.4, s),
        cyl_y(u, z, r + 1.0, T - 0.2, T + 0.9, s),
    ]);
    let bore = cyl_y(u, z, r - th, T + 0.4, y1 + 1.0, s);
    let mut gr = Vec::new();
    if bars {
        let b = cfg.pick(0.45, 0.6);
        gr = [-1.3, 1.3]
            .into_iter()
            .map(|o| rod(v(u + o, y1 - 0.9, z - r + 0.6), v(u + o, y1 - 0.9, z + r - 0.6), b, 12))
            .collect::<Vec<_>>();
    }
    (m, bore, gr)
}

/// Water running along the points pts [(x, y, z), ...]: overlapping flattened balls, w wide across y.
pub fn stream(pts: &[(V3, f64)], w: f64, th: f64) -> Manifold {
    let b = pts.iter().copied().map(|(p, f)| at(&sphere(1.0, 24).scale(th, w / 2.0 * f, th), p)).collect::<Vec<_>>();
    union(&b[..b.len() - 1].iter().zip(&b[1..]).map(|(a, c)| hull(&[a.clone(), c.clone()])).collect::<Vec<_>>())
}

/// Sewer rat, about 6 mm long without the tail, its nose along +x before turning.
pub fn rat(cfg: &Cfg, x: f64, y: f64, z: f64, ang: f64, s: f64) -> Manifold {
    let ball = |p: V3, r: f64, k: V3| at(&sphere(r, 16).scale(k[0], k[1], k[2]), p);
    let one = V3::splat(1.0);
    let body = hull(&[ball(v(-1.3, 0.0, 1.15), 1.45, v(1.0, 0.95, 0.95)), ball(v(0.9, 0.0, 1.15), 1.05, one)]);
    let head = hull(&[ball(v(1.7, 0.0, 1.45), 0.95, one), ball(v(3.3, 0.0, 1.05), 0.42, one)]);
    let mut out = vec![body, head];
    out.extend([-1.0, 1.0].map(|e| ball(v(1.55, e * 0.75, 2.25), 0.6, v(cfg.pick(0.6, 0.85), 1.0, 1.0))));
    for fx in [-1.5, 1.2] {
        out.extend([-1.0, 1.0].map(|e| ball(v(fx, e * 0.95, 0.25), 0.55, v(1.4, 0.8, 0.8))));
    }
    let r = cfg.pick(0.4, 0.6);
    let tp = vec![v(-2.4, 0.0, 0.7), v(-3.6, 0.5, 0.3), v(-4.8, 0.2, 0.25), v(-5.9, -0.7, 0.25)];
    out.extend(tp.windows(2).map(|p| hull(&[ball(p[0], r, one), ball(p[1], r, one)])));
    union(&out).scale(s, s, s).rotate(0.0, 0.0, ang).translate(x, y, z - 0.25)
}

/// Loose bricks lying about.
pub fn bricks(cfg: &Cfg, pts: &[[f64; 2]], rng: &mut Rng, z: f64) -> Manifold {
    let mut out = Vec::new();
    for [x, y] in pts.iter().copied() {
        let V3([mut a, b, c]) = cfg.choose(v(4.2, 2.1, 1.7), v(4.8, 2.6, 2.2));
        a *= rng.uniform(0.6, 1.0);
        let m = bx(-a / 2.0, a / 2.0, -b / 2.0, b / 2.0, -c / 2.0, c / 2.0).rotate(
            rng.uniform(-9.0, 9.0),
            rng.uniform(-9.0, 9.0),
            rng.uniform(0.0, 180.0),
        );
        out.push(m.translate(x, y, z + c / 2.0 - 0.5));
    }
    union(&out)
}

/// Heap of rubble on a walkway, clear of the tile edge and of the channel side it is given for.
pub fn spill(cfg: &Cfg, cx: f64, cy: f64, rx: f64, ry: f64, h: f64, rng: &mut Rng, n: i64, lim: f64) -> Manifold {
    let (x0, x1, y0, y1) = ((cx - rx).max(-lim), (cx + rx).min(lim), (cy - ry).max(-lim), (cy + ry).min(lim));
    rubble(cfg, &mound(cx, cy, rx, ry, h), [x0, x1, y0, y1], rng, n as usize, [1.8, 3.2], WALK, &[], 0.35, &[])
}

/// Slime hanging down the inner face of a wall (face-local) from z0.
pub fn slime(u: f64, z0: f64, ln: f64, w: f64) -> Manifold {
    let b = |z: f64, r: f64, y: f64| sphere(1.0, 16).scale(r, 0.62, r).translate(u, T + y, z);
    union(&[
        hull(&[b(z0, w * 0.5, 0.0), b(z0 - ln * 0.6, w * 0.38, 0.0)]),
        hull(&[b(z0 - ln * 0.6, w * 0.38, 0.0), b(z0 - ln, w * 0.52, 0.0)]),
    ])
}

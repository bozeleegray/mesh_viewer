//! Rug of Smothering (new monster), Large, 50 mm base: an animated carpet rearing up off a manor
//! floor like a cobra, its back end still lying flat, the body rising in an S-curve and the front end
//! curling over at the top into a hood that leans forward to drop over a victim.
use crate::bases::{Style, base_dims, heightfield, textured_base};
use crate::figure;
use crate::geom::smoothstep;
use crate::geom::{M3, V3, linspace, modulo, rot, v};
use crate::kits::arthro::Podomere;
use crate::kits::common::arange;
use crate::kits::common::{Sites, arclen, gradient};
use crate::kits::monster::imp::Cyl;
use crate::kits::monster::num::interp3;
use crate::kits::undead::spline;
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Op, Sphere, Tube, add};
use crate::sdf::{Cuboid, bounds, sub};
use crate::{Built, Cfg, Result};
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::f64::consts::PI;

const PATH: [[f64; 2]; 13] = [
    [17.6, 0.6],
    [11.5, 0.6],
    [6.0, 0.75],
    [2.2, 2.5],
    [0.5, 7.0],
    [0.3, 13.0],
    [1.2, 19.0],
    [1.9, 24.8],
    [0.2, 29.8],
    [-4.0, 32.2],
    [-8.8, 31.0],
    [-12.0, 27.4],
    [-13.4, 23.0],
];
const WIDTH: f64 = 22.0;
const TWIST: f64 = 17.0;
/// Dense, evenly spaced points on a Catmull-Rom spline through PATH (x = 0), and its length.
fn smooth_path(hh: f64, n: usize) -> (Vec<V3>, f64) {
    let pts = spline(&PATH.map(|[y, z]| v(0.0, y, hh + z)), 20);
    let s = arclen(&pts);
    let ll = s[s.len() - 1];
    (linspace(0.0, ll, n).map(|t| interp3(t, &s, &pts)).collect(), ll)
}

/// 1 inside (d < 0), 0 outside, over a bevel w wide: the slope of a woven step.
fn step(d: f64, w: f64) -> f64 {
    let t = (0.5 - d / w).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Carpet design as a pile height (0..rel) at arc length sv along the rug and lateral xv, the same on both
/// faces. A main border of diamonds between two guard stripes; inside it a diagonal lattice with a bud in each
/// cell; over the lattice a stepped central medallion with a pendant at either end, a smaller medallion on the
/// lying end and on the hood, and quarter-medallion spandrels in the corners. FDM: fewer, broader motifs.
fn pattern(cfg: &Cfg, sv: f64, xv: f64, ll: f64, rel: f64) -> f64 {
    let fdm = cfg.fdm;
    let ax = xv.abs();
    let se = sv.min(ll - sv); // from the nearer end
    let g = (WIDTH / 2.0 - ax).min(se); // distance in from the edge of the rug
    let lw = if fdm { 0.5 } else { 0.26 }; // half width of a line
    let field = step(3.85 - g, 0.14); // 1 in the field
    let h = step((g - 0.95).abs() - lw, 0.14).max(step((g - 3.5).abs() - lw, 0.14)); // guard stripes
    let along = if (WIDTH / 2.0 - ax) < se { sv - ll / 2.0 } else { xv }; // position along the border
    let pitch = if fdm { 3.2 } else { 2.4 };
    let da = (modulo(along / pitch + 0.5, 1.0) - 0.5).abs() * pitch;
    let dia = da * 0.95 + (g - 2.22).abs();
    let mut h = h.max(step(dia - 0.78, 0.14) * (if fdm { 1.0 } else { 1.0 - 0.8 * step(dia - 0.32, 0.14) }));
    if !fdm {
        h = h.max(0.7 * step((da - pitch / 2.0).abs() + (g - 2.22).abs() - 0.3, 0.14));
    }
    let p = 4.4; // lattice
    let u = (modulo((sv - ll / 2.0 + xv) / p + 0.5, 1.0) - 0.5).abs() * p * 0.707;
    let vv = (modulo((sv - ll / 2.0 - xv) / p + 0.5, 1.0) - 0.5).abs() * p * 0.707;
    let mut lat = step(u.min(vv) - (if fdm { 0.42 } else { 0.16 }), 0.14) * 0.75;
    if !fdm {
        lat = lat.max(0.75 * step((p * 0.3535 - u).max(p * 0.3535 - vv) - 0.42, 0.14)); // bud in each cell
    }
    let medallion = |ds: f64, dx: f64, r: f64, k: f64| {
        let q = ds.abs() / k + dx.abs();
        let q = q - 0.22 * (PI * 4.0 * dx.abs() / r).cos();
        let hh = step(q - r, 0.14)
            * (1.0 - 0.9 * step(q - r + 0.75, 0.14) + 0.9 * step(q - 0.62 * r, 0.14) - 0.9 * step(q - 0.62 * r + 0.7, 0.14)
                + 0.9 * step(q - 0.28 * r, 0.14));
        [step(q - r - 0.45, 0.14), hh]
    };
    let mut motifs = vec![
        medallion(sv - ll / 2.0, xv, 6.1, 1.35),
        medallion(sv - 0.17 * ll, xv, 4.6, 1.1),
        medallion(sv - 0.86 * ll, xv, 4.6, 1.1),
    ];
    for sg in [-1.0, 1.0] {
        motifs.push(medallion(sv - ll / 2.0 - sg * 10.6, xv, 2.0, 1.0)); // pendants
    }
    motifs.push(medallion(se - 3.85, ax - (WIDTH / 2.0 - 3.85), 3.4, 1.2)); // spandrels
    let mut fh = lat;
    for [mask, hh] in motifs.iter() {
        fh = (fh * (1.0 - mask)).max(*hh);
    }
    h = h.max(field * fh);
    // wear: the pile trodden flat in patches
    for (s0, x0, rs, rx) in
        [(0.36 * ll, 4.5, 4.0, 2.6), (0.66 * ll, -5.5, 3.2, 3.0), (0.2 * ll, -6.5, 2.6, 3.4), (0.9 * ll, 6.5, 2.4, 2.6)]
    {
        h = h * (1.0 - 0.85 * (-((sv - s0) / rs).powi(2) - ((xv - x0) / rx).powi(2)).exp());
    }
    rel * h
}

/// (cut, dish): cut > 0 where the cloth is gone (a moth hole, a corner frayed away), as a distance; dish: the
/// depth of the scorch mark eaten into the pile (resin).
fn damage(sv: f64, xv: f64, ll: f64) -> [f64; 2] {
    let th = (sv - 0.79 * ll).atan2(xv - 6.0);
    let hole = 1.15 + 0.22 * (3.0 * th + 1.0).sin() + 0.12 * (5.0 * th).sin() - (sv - 0.79 * ll).hypot(xv - 6.0);
    let q = ll - sv + (WIDTH / 2.0 + xv); // front right corner
    let fray = 3.0 + 0.55 * (2.4 * (xv - ll + sv)).sin() + 0.3 * (5.1 * xv + 1.0).sin() - q;
    let th = (sv - 0.57 * ll).atan2(xv + 4.6);
    let r = (sv - 0.57 * ll).hypot((xv + 4.6) * 1.15);
    let rr = 2.5 + 0.35 * (3.0 * th + 0.5).sin() + 0.25 * (7.0 * th).sin();
    let dish =
        0.17 * step(r - rr, 0.5) + 0.1 * step((r - rr + 0.5).abs() - 0.12, 0.2) - 0.12 * step((r - rr - 0.3).abs() - 0.2, 0.25);
    [hole.max(fray * 0.707), dish]
}

/// Knotted tassel from the rug's edge at p along d: a knot, then a cord of two strands laid round each other
/// (one plain cord on FDM), bending toward `down`, its end free. Returns the cord's axis.
#[allow(clippy::too_many_arguments)]
fn tassel(cfg: &Cfg, f: &mut Field, p: V3, d: V3, down: V3, ll: f64, rng: &mut Rng, floor: Option<f64>) -> Vec<V3> {
    let r = cfg.pick(0.36, 0.5);
    let k0 = p + d * 0.85;
    let side = (if d.cross(down).len() > 0.2 { d.cross(down) } else { v(1.0, 0.0, 0.0) }).unit();
    let sway = rng.uniform(-0.45, 0.45);
    let c1 = k0 + d * 0.5 * ll + side * sway * 0.4 * ll;
    let c2 = k0 + d * 0.62 * ll + down * 0.42 * ll + side * sway * ll;
    let mut ax =
        linspace(0.0, 1.0, 15).map(|t| k0 * (1.0 - t).powi(2) + c1 * (2.0 * t * (1.0 - t)) + c2 * (t * t)).collect::<Vec<_>>();
    if let Some(floor) = floor {
        for q in &mut ax {
            let s = (23.6 / q[0].hypot(q[1])).min(1.0);
            *q = v(q[0] * s, q[1] * s, q[2].max(floor));
        }
    }
    f.add(Cone(p - d * 0.5, k0, r * 1.15, r * 1.15), 0.2);
    f.add(Sphere(k0, r * 1.7), 0.12);
    if cfg.fdm {
        f.add(Tube::new(&ax, &[r * 1.1; 15], false), 0.1);
    } else {
        let t = (ax[14] - ax[0]).unit();
        let e1 = t.cross(side + V3::splat(0.01)).unit();
        let e2 = t.cross(e1);
        let turn = rng.uniform(0.0, 3.0);
        for off in [0.0, PI] {
            let strand = linspace(0.0, 14.0, 43).map(|x| {
                let i = (x as usize).min(13);
                let ph = x / 14.0 * ll * 2.3 + turn + off;
                ax[i].lerp(ax[i + 1], x - i as f64) + (e1 * ph.cos() + e2 * ph.sin()) * 0.24
            });
            f.add(Tube::new(&strand.collect::<Vec<_>>(), &[0.33; 43], false), 0.04);
        }
        f.add(Sphere(ax[14], 0.46), 0.1);
    }
    ax
}

/// Paths of spilled wine from start to each goal along the low joints between the flagstones: the cheapest way
/// over the base's height field.
fn joint_runs(seed: u64, start: [f64; 2], goals: &[[f64; 2]]) -> Vec<Vec<[f64; 2]>> {
    const G: f64 = 0.2;
    let xs = arange(-24.0, 24.0 + G, G).collect::<Vec<_>>();
    let n = xs.len();
    let relief = heightfield(Style::Flagstone, seed);
    let cell = |i: usize| (xs[i / n], xs[i % n]);
    let cost = (0..n * n)
        .map(|i| {
            let (x, y) = cell(i);
            0.02 + (relief(x, y) + 0.05).max(0.0).powi(2) * 12.0 + if x.hypot(y) > 22.6 { 50.0 } else { 0.0 }
        })
        .collect::<Vec<_>>();
    let at = |p: [f64; 2]| p.iter().fold(0, |i, q| i * n + ((q + 24.0) / G).round_ties_even() as usize);
    // the cheapest way from the start to every cell (Dijkstra), diagonal steps included
    let (mut best, mut from) = (vec![f64::INFINITY; n * n], vec![0; n * n]);
    best[at(start)] = 0.0;
    let mut open = BinaryHeap::from([(Reverse(0), at(start))]);
    while let Some((Reverse(bits), i)) = open.pop() {
        if f64::from_bits(bits) > best[i] {
            continue;
        }
        for (dx, dy) in [(-1, -1), (-1, 0), (-1, 1), (0, -1), (0, 1), (1, -1), (1, 0), (1, 1)] {
            let (x, y) = ((i / n) as i32 + dx, (i % n) as i32 + dy);
            if x.min(y) < 0 || x.max(y) >= n as i32 {
                continue;
            }
            let j = x as usize * n + y as usize;
            let way = best[i] + f64::from(dx * dx + dy * dy).sqrt() * (cost[i] + cost[j]) / 2.0;
            if way < best[j] {
                (best[j], from[j]) = (way, i);
                open.push((Reverse(way.to_bits()), j)); // positive numbers sort as their bits do
            }
        }
    }
    let run = |e: &[f64; 2]| {
        let mut path = vec![at(*e)];
        while path[path.len() - 1] != at(start) {
            path.push(from[path[path.len() - 1]]);
        }
        let mut p = path.iter().rev().map(|&i| [xs[i / n], xs[i % n]]).collect::<Vec<_>>();
        for _ in 0..6 {
            let q = p.clone();
            for i in 1..p.len() - 1 {
                p[i] = [0, 1].map(|k| (q[i - 1][k] + 2.0 * q[i][k] + q[i + 1][k]) / 4.0);
            }
        }
        p
    };
    goals.iter().map(run).collect()
}

/// A dropped lantern on its side: base and cap plates, a glass with a flame's bulge between four bars, a vent
/// cone and a bail.
fn lantern(cfg: &Cfg, gops: &mut Vec<Op>, c: V3, yaw: f64) {
    let rr = rot(0.0, 0.0, yaw);
    let (ax, sd, up) = (rr * v(1.0, 0.0, 0.0), rr * v(0.0, 1.0, 0.0), v(0.0, 0.0, 1.0));
    gops.push(add(Cyl::new(c - ax * 2.4, ax, 1.75, cfg.pick(0.36, 0.55), 0.12), 0.0));
    gops.push(add(Cyl::new(c - ax * 1.9, ax, 1.35, 0.4, 0.12), 0.05));
    gops.push(add(Cyl::new(c + ax * 1.9, ax, 1.7, cfg.pick(0.36, 0.55), 0.12), 0.0));
    gops.push(add(Ellipsoid(c - ax * 0.1, v(2.1, 1.15, 1.15), rr), 0.05)); // glass
    for t in arange(PI / 4.0, 2.0 * PI, PI / 2.0) {
        let o = (sd * t.cos() + up * t.sin()) * 1.4;
        gops.push(add(Cone(c - ax * 2.3 + o, c + ax * 1.8 + o, cfg.pick(0.32, 0.5), cfg.pick(0.32, 0.5)), 0.04));
    }
    gops.push(add(Podomere::shaped(cfg, c + ax * 2.0, c + ax * 3.4, [1.45, 1.05, 0.62], 1.0, 1.0), 0.05)); // vent cone
    gops.push(add(Cone(c + ax * 3.3, c + ax * 3.7, 0.55, 0.55), 0.05));
    let bail = linspace(0.0, PI, 21).map(|t| c + ax * 1.9 + sd * t.cos() * 1.75 + (ax * 0.75 - up * 0.25) * 2.9 * t.sin());
    let bail = bail.map(|q| v(q[0], q[1], q[2].max(c[2] - 1.35))).collect::<Vec<_>>();
    gops.push(add(Tube::new(&bail, &vec![cfg.pick(0.34, 0.5); 21], false), 0.05));
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 33;
    let diam = 50.0;
    let (_, hh, _) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.13, 0.14));
    let th = cfg.pick(1.25, 1.6);
    let rel = cfg.pick(0.24, 0.4); // pattern relief
    const N: usize = 340;
    const NX: usize = 100;
    let (pts, ll) = smooth_path(hh, N);
    let s_of = linspace(0.0, ll, N).collect::<Vec<_>>();
    let xl = linspace(-WIDTH / 2.0, WIDTH / 2.0, NX).collect::<Vec<_>>();
    let tang = gradient(&pts);
    // the lying end settles onto the stones: their smoothed tops, sampled every 0.25 mm
    let mut tops = Field::new(v(-25.0, -25.0, 0.0), v(25.0, 25.0, 0.0), 0.25);
    let relief = heightfield(Style::Flagstone, seed);
    tops.map(|p, _| relief(p[0], p[1]));
    tops.blur(3.2);
    let ease = |a: f64, b: f64, t: f64| smoothstep(a, b, t);
    let row = |i: usize| {
        let s = s_of[i];
        let rear = ease(9.0, 22.0, s); // 0 on the floor, 1 once it rears
        let crown = (-((s - (ll - 19.0)) / 6.0).powi(2)).exp();
        let hood = ease(ll - 30.0, ll - 9.0, s);
        // toward the smothering face: forward, then down under the hood
        let nrm = v(1.0, 0.0, 0.0).cross(tang[i].unit()).unit();
        let lie = 1.0 - ease(7.0, 16.0, s);
        // twist: the body turns about the vertical as it rises
        let (sn, cs) = (TWIST.to_radians() * ease(8.0, ll - 16.0, s)).sin_cos();
        // the cross-section, bent to an arc of curvature kap (the hood cups forward and down), with waves across the
        // cloth, a deep fold along the crown and rolled edges
        let kap = (0.012 * rear + 0.108 * hood).max(1e-4);
        let (p0, tops) = (pts[i], &tops);
        xl.iter().map(move |&x| {
            let bump = |c: f64, w: f64| (-((x - c) / w).powi(2)).exp();
            let dep = (1.0 - (kap * x).cos()) / kap;
            let wave = (0.42 * rear + 0.12 * hood) * (2.0 * PI * x / 9.5 + 0.3 * s).sin() * (1.0 - 0.55 * hood);
            let fold = -1.5 * crown * (bump(0.6, 1.9) - 0.45 * bump(4.6, 2.0) - 0.45 * bump(-3.6, 2.0));
            let roll = 0.3 * rear * (2.0 * x / WIDTH).powi(6);
            let q = p0 + v((kap * x).sin() / kap, 0.0, 0.0) + nrm * (dep + wave + fold + roll);
            let z = q[2] + lie * (1.5 * (tops.sample(v(q[0], q[1], 0.0)) - 0.3) - 0.12); // it sinks in a little
            let y = q[1] - 1.0;
            v(q[0] * cs - y * sn, q[0] * sn + y * cs + 1.0, z)
        })
    };
    let sheet = (0..N).flat_map(row).collect::<Vec<V3>>();
    // local frame at each sample: unit vectors along the rug and across it, and mm per sample step, folds included
    let slope = |i: usize, n: usize, step: usize, at: usize| {
        let (a, b) = (if i > 0 { at - step } else { at }, if i + 1 < n { at + step } else { at });
        (sheet[b] - sheet[a]) * (if i == 0 || i == n - 1 { 1.0 } else { 0.5 })
    };
    let axes = (0..N * NX).map(|k| {
        let t = slope(k / NX, N, NX, k);
        let x = slope(k % NX, NX, 1, k).perp(t.unit());
        (t.unit(), x.unit(), t.len().max(1e-6), x.len().max(1e-6))
    });
    let axes = axes.collect::<Vec<_>>();
    // the cloth: exact thick-sheet distance to the mid-surface (nearest sample, then its tangent plane)
    let (lo, hi) = bounds(sheet.iter().map(|&p| (p, p)));
    let lo = (lo - V3::splat(1.6)).min(v(-13.0, -18.0, hh - 1.0));
    let mut f = Field::new(v(lo[0], lo[1], hh - 1.0), v(hi[0] + 1.6, 24.6, hi[2] + 1.6), h);
    let (ds, dx) = (ll / (N - 1) as f64, WIDTH / (NX - 1) as f64);
    let sites = Sites::new(sheet, 0.5);
    let cfg_ = *cfg;
    let cloth = |p: V3| {
        let [(k, dist)] = sites.nearest::<1>(p, 1.9);
        if dist > 1.9 {
            return 1.5; // outside the narrow band
        }
        let (i, j, r) = (k / NX, k % NX, p - sites.pts[k]);
        let (ts, tx, ls, lx) = axes[k];
        let inside =
            |a: f64, i: usize, n: usize, l: f64| a.clamp(if i == 0 { 0.0 } else { -l }, if i == n - 1 { 0.0 } else { l });
        let (a, b) = (inside(r.dot(ts), i, N, ls), inside(r.dot(tx), j, NX, lx)); // past an end or edge: real distance
        let d = (r - ts * a - tx * b).len();
        let (sv, xv) = (s_of[i] + a * ds / ls, xl[j] + b * dx / lx);
        let [cut, dish] = damage(sv, xv, ll);
        let mut pile = pattern(&cfg_, sv, xv, ll, rel);
        if !cfg_.fdm {
            pile = pile * (1.0 - (dish / 0.17).clamp(0.0, 1.0)) - dish;
            pile += 0.04 * (2.0 * PI * sv / 0.62).cos() * (2.0 * PI * xv / 0.62).cos(); // warp and weft
        }
        (d - th / 2.0 - pile).max(cut)
    };
    f.map(|p, _| cloth(p));
    // fringe: knotted tassels, uneven, splayed, a few tangled; loose threads at the frayed corner
    let mut rng = Rng::new(seed);
    let down = v(0.0, 0.0, -1.0);
    let mut tips = Vec::new();
    for (i, sg) in [(0, -1.0), (N - 1, 1.0)] {
        for u in linspace(-WIDTH / 2.0 + 0.8, WIDTH / 2.0 - 0.8, 13) {
            let k = i * NX + ((u + WIDTH / 2.0) / dx).round_ties_even() as usize;
            if i > 0 && u < -WIDTH / 2.0 + 3.3 {
                continue; // the frayed corner has lost its tassels
            }
            let d = (axes[k].0 * sg + axes[k].1 * 0.03 * u).unit();
            if i == 0 {
                let ln = rng.uniform(1.8, 3.4);
                tassel(cfg, &mut f, sites.pts[k], d, (d + v(0.0, 0.0, -0.2)).unit(), ln, &mut rng, Some(hh + 0.62));
            } else {
                let ln = rng.uniform(2.3, 4.6);
                tips.push(tassel(cfg, &mut f, sites.pts[k], d, down, ln, &mut rng, None));
            }
        }
    }
    for (aa, bb) in [(2, 3), (7, 8)] {
        // tangled pairs, a loop of cord wound round both
        let q = (tips[aa][8] + tips[bb][8]) / 2.0;
        let w = (tips[bb][8] - tips[aa][8]).unit();
        let gap = (tips[bb][8] - tips[aa][8]).len() / 2.0 + 0.25;
        f.add(
            Tube::new(
                &linspace(0.0, 2.0 * PI, 21)
                    .map(|t| q + w * gap * t.cos() + w.cross(down) * 0.55 * t.sin() + down * 0.25 * (t + 1.0).sin())
                    .collect::<Vec<_>>(),
                &vec![cfg.pick(0.32, 0.5); 21],
                false,
            ),
            0.12,
        );
    }
    for (sb, xb, ln) in [(2.7, 0.7, 2.3), (1.6, 1.7, 1.7), (0.6, 2.6, 2.6)] {
        // threads
        let k = ((ll - sb) / ds).round_ties_even() as usize * NX + (xb / dx).round_ties_even() as usize;
        let p = sites.pts[k];
        let o = (axes[k].0 - axes[k].1).unit();
        f.add(
            Tube::new(
                &[p, p + o * 0.8, p + o * 1.2 + down * 0.5 * ln, p + o * 1.3 + down * ln],
                &vec![cfg.pick(0.36, 0.55); 4],
                false,
            ),
            0.15,
        );
    }
    f.floor(hh - 0.6);
    let m_body = f.to_solid()?;
    // floor: an overturned goblet, wine running off along the joints, a dropped lantern, a dagger, coins
    let ttt = hh + 0.25;
    let mut gops = Vec::new();
    let gc = v(-9.6, -14.2, ttt + 1.5);
    let ga = v(1.0, -0.35, -0.1).unit(); // goblet lying on its side, mouth toward +x
    gops.push(add(Podomere::shaped(cfg, gc, gc + ga * 3.6, [1.25, 1.85, 1.6], 0.45, 1.03), 0.0)); // bowl
    // moulding
    gops.push(add(
        Tube::new(
            &linspace(0.0, 2.0 * PI, 31)
                .map(|t| gc + ga * 2.75 + (v(-ga[1], ga[0], 0.0) * t.cos() + ga.cross(v(-ga[1], ga[0], 0.0)) * t.sin()) * 1.68)
                .collect::<Vec<_>>(),
            &vec![cfg.pick(0.3, 0.45); 31],
            false,
        ),
        0.08,
    ));
    gops.push(sub(
        Podomere::shaped(
            cfg,
            gc + ga * cfg.pick(0.9, 2.6),
            gc + ga * 4.4,
            [0.7, cfg.pick(1.2, 0.9), cfg.pick(1.15, 0.95)],
            0.7,
            1.0,
        ),
        0.05,
    ));
    gops.push(add(Cone(gc - ga * 2.6, gc + ga * 0.2, cfg.pick(0.42, 0.55), cfg.pick(0.5, 0.65)), 0.25)); // stem
    gops.push(add(Sphere(gc - ga * 1.2, 0.8), 0.12)); // knop
    gops.push(add(Cyl::new(gc - ga * 2.8, ga, 1.6, cfg.pick(0.34, 0.5), 0.15), 0.2)); // foot
    let mouth = gc + ga * 4.6;
    // pool
    gops.push(add(Ellipsoid(v(mouth[0] + 0.6, mouth[1] - 0.2, hh + 0.15), v(3.2, 2.2, 0.75), rot(0.0, 0.0, -15.0)), 0.0));
    for pp in joint_runs(seed, [mouth[0] + 0.6, mouth[1] - 0.2], &[[6.5, -15.5], [-2.0, -21.4], [1.5, -6.5]]) {
        let m = pp.len();
        let mut rs = (0..m).map(|i| 0.85 - 0.3 * i as f64 / m as f64).collect::<Vec<_>>();
        rs[m - 1] = 0.8; // a bead at the end of each run
        let every_other = |i: usize| i % 2 == 0;
        let line = (0..m).filter(|&i| every_other(i)).map(|i| v(pp[i][0], pp[i][1], hh - 0.12)).collect::<Vec<_>>();
        let rs = (0..m).filter(|&i| every_other(i)).map(|i| rs[i]).collect::<Vec<_>>();
        gops.push(add(Tube::new(&line, &rs, false), 0.25));
    }
    lantern(cfg, &mut gops, v(13.6, -9.4, ttt + 1.65), 118.0);
    let (d0, d1) = (v(8.2, -20.0, ttt + 0.55), v(15.6, -15.4, ttt + 0.6)); // dagger
    let dd = (d1 - d0).unit();
    let side = v(0.0, 0.0, 1.0).cross(dd);
    // blade
    gops.push(add(Cuboid(d0 + dd * 2.6, v(0.8, 2.7, cfg.pick(0.32, 0.55)), 0.12, M3([side, dd, side.cross(dd)])), 0.0));
    // guard
    gops.push(add(Cone(d0 + dd * 5.2 + side * 1.7, d0 + dd * 5.2 - side * 1.7, cfg.pick(0.4, 0.55), cfg.pick(0.4, 0.55)), 0.05));
    gops.push(add(Cone(d0 + dd * 5.2, d1, 0.55, 0.55), 0.05)); // grip
    gops.push(add(Sphere(d1, 0.8), 0.05)); // pommel
    let ct = cfg.pick(0.32, 0.5);
    for (xx, y) in [(-16.4, -9.0), (-14.9, -7.6), (-19.0, 3.0), (18.6, 2.0)] {
        gops.push(add(Cyl::new(v(xx, y, ttt + ct), v(0.1, 0.06, 1.0).unit(), 1.0, ct, 0.06), 0.03));
    }
    let mut gf = Field::from_ops(&gops, cfg.vox(0.11), 0.6);
    gf.floor(hh - 0.6);
    let base = textured_base(diam, Style::Flagstone, seed, cfg)?;
    figure(base.union(&gf.to_solid()?).union(&m_body), &[])
}

//! Amphisbaena, Medium, 25 mm base: the two-headed serpent of Greek myth, with a head at each end of its body. It
//! winds up the stump of a ruined column: one head strikes forward from the ground with its fangs bared, the other
//! rears above the broken top and hisses to the side.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{basis, interp, linspace, modulo, rot, v, M3, UP, V3};
use crate::kits::common::{arclen, gradient, nearest};
use crate::kits::parts::tapered;
use crate::kits::snake;
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::sdf::{add, sub, smax, Cuboid, Ellipsoid, Field, Func, Op, Prim, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::Arc;

const DIAM: f64 = 25.0;
const SEED: u64 = 331;

const COL: (f64, f64) = (0.3, 1.2);
const CR: f64 = 2.75;

const PATH: [(V3, V3, f64); 18] = [
    (v(-2.9, -8.2, 8.6), v(0.0, 0.5, 1.0), 0.95),
    (v(-3.1, -7.6, 7.2), v(0.0, 1.0, 0.7), 0.95),
    (v(-3.8, -6.6, 4.6), v(0.0, 1.0, 0.45), 1.05),
    (v(-5.0, -4.9, 1.9), v(0.0, 0.8, 1.0), 1.2),
    (v(-6.2, -1.8, 1.15), v(-0.3, 0.0, 1.0), 1.3),
    (v(-5.5, 2.6, 1.2), v(-0.4, 0.2, 1.0), 1.35),
    (v(-2.0, 5.2, 1.3), v(-0.2, 0.6, 1.0), 1.35),
    (v(2.6, 4.7, 1.8), v(0.4, 0.6, 1.0), 1.35),
    (v(4.7, 1.0, 2.9), v(0.9, 0.1, 0.8), 1.35),
    (v(3.5, -2.6, 4.1), v(0.7, -0.6, 0.7), 1.32),
    (v(-0.4, -4.1, 5.2), v(0.0, -1.0, 0.7), 1.3),
    (v(-3.8, -1.7, 6.3), v(-0.9, -0.4, 0.7), 1.28),
    (v(-3.6, 1.9, 7.4), v(-0.8, 0.5, 0.7), 1.25),
    (v(-0.4, 3.9, 8.6), v(0.0, 1.0, 0.7), 1.2),
    (v(2.9, 2.6, 10.2), v(0.5, 0.9, 0.5), 1.15),
    (v(3.9, 0.2, 12.4), v(-0.1, 1.0, 0.3), 1.05),
    (v(4.0, -1.6, 14.4), v(-0.5, 0.9, 0.5), 0.95),
    (v(4.5, -2.6, 15.4), v(-0.4, 0.4, 1.0), 0.95),
];

/// The body: center line, tangents, up and side vectors, radii and length up to each point.
struct Body {
    p: Vec<V3>,
    t: Vec<V3>,
    u: Vec<V3>,
    s: Vec<V3>,
    r: Vec<f64>,
    len: Vec<f64>,
}

fn path(h: f64) -> Body {
    let p = spline(&PATH.map(|q| q.0 + v(COL.0, COL.1, h)), 14);
    let k: Vec<f64> = (0..PATH.len()).map(|i| i as f64).collect();
    let at = |ys: [f64; 18]| linspace(0.0, k[17], p.len()).map(|t| interp(t, &k, &ys)).collect::<Vec<_>>();
    let ups = [0, 1, 2].map(|i| at(PATH.map(|q| q.1[i])));
    let t: Vec<V3> = gradient(&p).into_iter().map(V3::unit).collect();
    let u: Vec<V3> = (0..p.len()).map(|i| v(ups[0][i], ups[1][i], ups[2][i])).zip(&t).map(|(u, &t)| (u - t * u.dot(t)).unit()).collect();
    let s = t.iter().zip(&u).map(|(t, u)| t.cross(*u)).collect();
    Body { t, u, s, r: at(PATH.map(|q| q.2)), len: arclen(&p), p }
}

fn step(a: f64, b: f64, x: f64) -> f64 {
    let q = ((x - a) / (b - a)).clamp(0.0, 1.0);
    q * q * (3.0 - 2.0 * q)
}

/// Overlapping keeled scales on an offset lattice, saddle marks, belly scutes.
fn scales(cfg: &Cfg, f: &mut Field, b: &Body) {
    let l = b.len[b.len.len() - 1];
    let ps = cfg.pick(0.95, 1.2);
    let n_around = (2.0 * PI * b.r.iter().copied().fold(0.0, f64::max) / cfg.pick(0.86, 1.1)).round_ties_even().max(6.0);
    let (amp, scutes) = (cfg.pick(0.12, 0.1), cfg.pick(0.85, 1.1));
    f.map(|p, field| {
        if field.abs() >= 0.45 {
            return field;
        }
        let (j, dist) = nearest(&b.p, p);
        let vv = p - b.p[j];
        let sv = b.len[j] + vv.dot(b.t[j]);
        let phi = vv.dot(b.s[j]).atan2(vv.dot(b.u[j]));
        let rr = b.r[j];
        let sgn = if sv < l / 2.0 { 1.0 } else { -1.0 }; // free edges point away from the nearer head
        let (uu, w) = (sv / ps, phi / (2.0 * PI) * n_around);
        let mut best = 9.0f64;
        let mut second = 9.0f64;
        let (mut lip, mut keel) = (0.0, 0.0f64);
        let r0 = uu.floor();
        for dr in [-1.0, 0.0, 1.0, 2.0] {
            let row = r0 + dr;
            let off = 0.5 * modulo(row, 2.0);
            let col = (w - off).round_ties_even();
            for dc in [-1.0, 0.0, 1.0] {
                let (du, dv) = (uu - row - 0.5, w - (col + dc + off));
                let d = du.abs() + dv.abs();
                let b = d < best;
                second = if b { best } else { second.min(d) };
                (lip, keel) = (if b { du * sgn } else { lip }, if b { dv.abs() } else { keel });
                best = if b { d } else { best };
            }
        }
        let gap = ((second - best) / 0.42).clamp(0.0, 1.0);
        let mut dorsal = amp * (0.5 - gap.powf(0.6)) - 0.09 * lip - 0.05 * (1.0 - keel / 0.16).clamp(0.0, 1.0) * gap;
        let saddle = (modulo(sv / 4.2, 1.0) - 0.5).abs() * 2.0 + phi.abs() / 1.15;
        dorsal -= 0.075 * step(1.05, 0.9, saddle);
        let ph = modulo(sv * sgn / scutes, 1.0);
        let scute = 0.14 * (0.5 - ph) + 0.05;
        let scute = if ph > 0.88 { scute + 0.14 * (ph - 0.88) / 0.12 } else { scute };
        let wb = step(2.1, 2.3, phi.abs());
        let mut disp = dorsal * (1.0 - wb) + scute * wb;
        disp *= (if dist < rr + 0.6 { 1.0 } else { 0.0 }) * step(0.2, 1.4, sv) * step(0.2, 1.4, l - sv);
        field + disp
    });
}

fn head(cfg: &Cfg, f: &mut Field, end: V3, fwd: V3, up_: V3, gape: f64, tongue: bool) {
    let fwd = fwd.unit();
    let up_ = (up_ - fwd * up_.dot(fwd)).unit();
    let side = up_.cross(fwd);
    let c = end + fwd * 0.5;
    let mut l = snake::head(cfg, c, fwd, up_, side, gape);
    f.add(Sphere(end, 0.9), 0.4);
    l.body[0].k = 0.45;
    f.apply_ops(&l.body);
    f.apply_ops(&l.detail);
    let (uu, ru) = (l.ru.0[1], l.ru);
    for (j, b) in linspace(-0.7, 2.5, 7).enumerate() {
        // crown scales, sunk so that they read as skin
        for a in linspace(-0.62, 0.62, if j < 4 { 5 } else { 3 })
            .map(|t| t * (if j < 2 { 1.35 } else { 1.0 }) + (if j % 2 != 0 { 0.15 } else { 0.0 }))
        {
            if let Some(q) = f.surface_point(l.upper(a, 0.0, b), uu, 2.5) {
                f.add(Ellipsoid(q - uu * 0.07, v(0.2, 0.15, 0.27), ru), 0.05);
            }
        }
    }
    for sx in [-1.0, 1.0] {
        // lip scales
        for zz in linspace(0.2, 3.0, 7) {
            if let Some(q) = f.surface_point(l.upper(0.0, -0.12, zz), side * sx, 2.5) {
                f.add(Ellipsoid(q - side * sx * 0.06, v(0.13, 0.2, 0.22), ru), 0.05);
            }
        }
    }
    if tongue {
        let rt = cfg.pick(0.31, 0.54);
        let a = l.lower(0.0, -0.05, 1.8);
        let m = l.lower(0.0, 0.22, 3.9);
        f.add(tapered(&[a, (a + m) / 2.0 + uu * 0.12, m], &[rt * 1.25, rt * 1.1, rt], 6), 0.08);
        for sx in [-1.0, 1.0] {
            f.add(
                tapered(&[m, m + fwd * 0.8 + side * sx * 0.16 + uu * 0.12, m + fwd * 1.7 + side * sx * 0.55 + uu * 0.45], &[rt, rt, rt], 3),
                0.05,
            );
        }
    }
}

/// Fluted stump on a torus and a square plinth, broken off at a slant.
fn column(cfg: &Cfg, h: f64, seed: u64) -> Vec<Op> {
    let (nz, nf) = (Noise3::new(1.3, seed), Noise3::new(0.5, seed + 1));
    let (cx, cy) = COL;
    let (rough, fine) = (cfg.pick(0.25, 0.15), cfg.pick(0.2, 0.05));
    let (nz, nf) = (Arc::new(nz), Arc::new(nf));
    let (na, nb) = (nz.clone(), nf.clone());
    let fn_ = move |p: V3| {
        let (xx, yy, zz) = (p[0] - cx, p[1] - cy, p[2] - h);
        let (a, r) = (yy.atan2(xx), (xx * xx + yy * yy).sqrt());
        let rr = CR - 0.035 * zz;
        let flute = 0.24 * (a * 8.0).cos().abs().powf(0.7);
        let crk = 0.25 * (1.0 - na.at(v(p[0] * 0.7, p[1] * 0.7, p[2] * 0.7)).abs() / 0.07).clamp(0.0, 1.0);
        let shaft = r - rr + flute + crk + 0.05 * nb.at(p);
        let top = 10.6 + 0.42 * xx + 0.25 * yy + rough * na.at(v(p[0], p[1], p[2] * 0.0)) + fine * nb.at(v(p[0], p[1], p[2] * 0.0));
        smax(shaft, zz - top, 0.3) * 0.75
    };
    let c = v(cx, cy, h);
    let mut ops = vec![
        add(Func(fn_, c + v(-3.3, -3.3, -0.5), c + v(3.3, 3.3, 13.2)), 0.0),
        add(Ring(c + v(0.0, 0.0, 0.95), UP, CR + 0.05, 0.42), 0.08),
        add(Cuboid(c + v(0.0, 0.0, 0.2), v(3.5, 3.5, 0.45), 0.12, rot(0.0, 0.0, 12.0)), 0.05),
    ];
    // the fallen chunk
    let m = basis(v(0.85, 0.5, 0.06).unit(), v(0.0, 0.0, 1.0));
    let q = v(-7.0, 6.6, h + 1.05);
    let chunk = move |p: V3| {
        let V3([u, vv, w]) = m.inv(p - q);
        let (a, r) = (vv.atan2(u), (u * u + vv * vv).sqrt());
        let side = r - 1.75 + 0.2 * (a * 6.0).cos().abs().powf(0.7) + 0.05 * nf.at(p);
        smax(side, (w + 0.3 * nz.at(p)).abs() - 1.7, 0.12) * 0.75
    };
    ops.push(add(Func(chunk, q - V3::splat(2.9), q + V3::splat(2.9)), 0.0));
    ops
}

/// Corinthian helmet: dome, cheek plates, nose guard and almond eye openings.
fn helmet(cfg: &Cfg, c: V3, m: M3) -> Vec<Op> {
    let l = |x: f64, y: f64, z: f64| c + m * v(x, y, z);
    let e = |x: f64, y: f64, z: f64, r: V3, rr: Option<M3>| Ellipsoid(l(x, y, z), r, rr.map_or(m, |rr| m * rr));
    let mut ops = vec![
        add(e(0.0, 0.1, 0.4, v(1.75, 2.1, 1.9), None), 0.0),
        add(e(0.0, -0.25, -1.2, v(1.55, 1.8, 1.7), None), 0.5),
        add(e(0.0, 1.7, -1.5, v(1.3, 0.8, 0.9), None), 0.4),
        sub(e(0.0, -2.2, -2.0, v(0.42, 1.2, 1.9), None), 0.12),
    ]; // the slot between the cheek plates
    for sx in [-1.0, 1.0] {
        ops.push(sub(e(sx * 0.78, -1.75, 0.0, v(0.62, 0.75, 0.36), Some(rot(0.0, sx * 14.0, -sx * 10.0))), 0.08));
        ops.push(add(
            tapered(&[l(sx * 0.15, -2.0, 0.75), l(sx * 0.85, -1.85, 0.62), l(sx * 1.55, -1.1, 0.25)], &[0.24, 0.24, 0.18], 6),
            0.08,
        )); // brow ridge
    }
    ops.push(add(tapered(&[l(0.0, -2.0, 0.6), l(0.0, -2.12, -0.2), l(0.0, -1.98, -1.0)], &[cfg.pick(0.36, 0.56); 3], 6), 0.08)); // nose guard
    ops.push(add(tapered(&[l(0.0, -1.5, 1.75), l(0.0, 0.0, 2.4), l(0.0, 1.5, 1.9), l(0.0, 2.2, 0.7)], &[0.26, 0.32, 0.3, 0.26], 6), 0.1)); // crest holder
    ops.push(sub(tapered(&[l(1.2, 0.2, 1.9), l(1.5, 0.6, 1.2), l(1.9, 0.4, 0.5)], &[0.12, 0.16, 0.1], 6), 0.05)); // a cut
    ops
}

fn sand(h: f64, r_top: f64, seed: u64) -> impl Prim {
    let nz = Noise3::new(3.2, seed + 5);
    let fn_ = move |p: V3| {
        let n = nz.at(v(p[0], p[1], p[2] * 0.0));
        let a = p[1].atan2(p[0]);
        let side = (0.35 + 0.8 * (a + 0.95).cos()).clamp(0.0, 1.0); // deepest at the front right of the base (its left)
        let hh = side * (0.95 + 0.35 * n) - 0.05;
        let mut hh = hh + 0.12 * (4.6 * (0.55 * p[0] + 0.85 * p[1] + 0.7 * n)).sin() * (hh * 2.0).clamp(0.0, 1.0);
        hh *= ((r_top - 0.3 - (p[0] * p[0] + p[1] * p[1]).sqrt()) / 1.4).clamp(0.0, 1.0).powf(0.7);
        (p[2] - h - hh - 0.3 * (hh * 3.0).clamp(0.0, 1.0) + 0.12) * 0.8
    };
    Func(fn_, v(-r_top, -r_top, h - 0.5), v(r_top, r_top, h + 1.9))
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let d = DIAM;
    let (_, h, r_top) = base_dims(d);
    let b = path(h);
    let (p, rr) = (&b.p, &b.r);
    let mut f = Field::new(v(-11.2, -14.0, h - 0.3), v(11.5, 9.5, h + 20.0), cfg.vox(0.085));
    for i in (0..(p.len() - 1)).step_by(6) {
        // short pieces, each over its own small window: one long tube takes two minutes
        f.add(Tube::new(&p[i..(i + 7).min(p.len())], &rr[i..(i + 7).min(p.len())], true), 0.0);
    }
    scales(cfg, &mut f, &b);
    head(cfg, &mut f, p[0], v(-0.05, -1.0, -0.1), v(0.0, 0.0, 1.0), 74.0, false);
    head(cfg, &mut f, p[p.len() - 1], v(0.62, -0.8, 0.12), v(0.0, 0.0, 1.0), 42.0, true);
    if cfg.fdm {
        // jaws, tongue and fangs over 1 mm
        f.map(|_, d| d - 0.05);
    }
    let head_top = p[p.len() - 1][2] + 1.1 - h;
    f.map(|p, d| d.max(h - 0.2 - p[2]));
    let m = f.to_solid()?;
    // column, chunk, sand, helmet
    let mut g = Field::new(v(-r_top, -r_top, h - 0.6), v(r_top, r_top, h + 13.5), cfg.vox(0.09));
    g.apply_ops(&column(cfg, h, SEED));
    g.add(sand(h, r_top, SEED), 0.15);
    g.apply_ops(&helmet(cfg, v(6.6, -5.6, h + 2.0), rot(-14.0, 16.0, 38.0)));
    for (x, y, q) in [(-8.9, -0.8, 0.7), (-9.4, 2.4, 0.5), (0.8, -8.8, 0.6), (8.8, 4.6, 0.75), (5.4, 8.4, 0.55)] {
        g.add(Cuboid(v(x, y, h + 0.4), v(q, q * 0.8, q * 0.6), 0.12, rot(14.0, 20.0, 50.0 * x)), 0.05);
    }
    g.map(|p, d| d.max(h - 0.5 - p[2]).max(p[0].hypot(p[1]) - (r_top - 0.25)));
    let base = textured_base(d, Style::Rocky, SEED, cfg)?;
    let m = base.union(&g.to_solid()?).union(&m);
    Ok(Built { info: vec![("head_top", head_top)], ..m.into() })
}

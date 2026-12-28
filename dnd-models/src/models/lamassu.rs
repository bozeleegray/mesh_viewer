//! Lamassu, Large, 50 mm base: the winged, human-headed bull that guards the gates of Assyria, standing on its
//! inscribed plinth.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, basis, interp, linspace, modulo, rot, v};
use crate::kits::common::{arange, arclen};
use crate::kits::limbs::FlatCone;
use crate::kits::undead::spline;
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cuboid, Ellipsoid, Field, Func, Prim, Ring, Sphere, Tube, add, smax, sub};
use crate::{Built, Cfg, Manifold, Result, figure};
use std::f64::consts::PI;

const PT: f64 = 2.4;
fn limb(pts: &[V3], rs: &[f64], n: usize) -> Tube {
    let qq = spline(pts, n);
    let ts = linspace(0.0, 1.0, rs.len()).collect::<Vec<_>>();
    let radii = linspace(0.0, 1.0, qq.len()).map(|t| interp(t, &ts, rs)).collect::<Vec<_>>();
    Tube::new(&qq, &radii, true)
}

/// A flattened boss with a spiral cut into it: one curl of hair or fleece. n: outward direction.
fn curl(cfg: &Cfg, c: V3, n: V3, r: f64, turn: f64, phase: f64) -> impl Prim + use<> {
    let m = basis(n, v(0.05, 0.1, 1.0));
    let core = Ellipsoid(c, v(r, r, r * 0.62), m);
    let (amp, pitch) = (cfg.pick(0.17, 0.1) * (r / 0.7).min(1.0), r * 0.72);
    let (lo, hi) = core.bbox();
    let shape = move |p: V3| {
        let V3([a, b, w]) = m.inv(p - c);
        let rho = a.hypot(b);
        let s = (2.0 * PI * rho / pitch + turn * b.atan2(a) + phase).cos();
        let cut = if w > -0.1 * r { amp * (0.5 - 0.5 * s) * (rho / (0.25 * r)).min(1.0) } else { 0.0 };
        (core.at(p) + cut) * 0.8
    };
    Func(shape, lo, hi)
}

/// A flat feather along a curve in the plane (m.0[0], m.0[1]) through o, with a quill and slanted barbs.
fn feather(cfg: &Cfg, o: V3, m: M3, pts: &[V3], w: f64, t: f64, off: f64) -> impl Prim + use<> {
    let q = spline(pts, 4);
    let acc = arclen(&q);
    let total = acc[acc.len() - 1];
    let barb = cfg.pick(0.075, 0.04);
    let (mut lo, mut hi) = (V3::splat(f64::INFINITY), V3::splat(f64::NEG_INFINITY));
    for p in &q {
        for s in [-t - 0.2, t + 0.2] {
            let c = o + m * v(p[0], p[1], off + s);
            (lo, hi) = (lo.min(c), hi.max(c));
        }
    }
    let shape = move |p: V3| {
        let V3([u, vv, n]) = m.inv(p - o);
        let (mut best, mut l) = (f64::INFINITY, 0.0);
        for i in 0..q.len() - 1 {
            let (seg, d) = (q[i + 1] - q[i], v(u, vv, 0.0) - q[i]);
            let k = (d.dot(seg) / seg.dot(seg)).clamp(0.0, 1.0);
            let e = (d - seg * k).len();
            if e < best {
                (best, l) = (e, acc[i] + k * (acc[i + 1] - acc[i]));
            }
        }
        let tip = 1.5 * w;
        let taper = (1.0 - ((l - (total - tip)).max(0.0) / tip).powi(2)).clamp(0.0, 1.0).sqrt();
        let hw = w * (0.72 + 0.28 * (l / (0.5 * total)).clamp(0.0, 1.0)) * taper;
        let saw = modulo((l - 0.9 * best) / 0.62, 1.0);
        let th = t * (1.0 - 0.22 * (best / w).powi(2)) + 0.15 * (-(best / 0.17).powi(2)).exp()
            - barb * saw * ((best - 0.12) / 0.15).clamp(0.0, 1.0) * ((hw - best) / 0.25).clamp(0.0, 1.0);
        smax(best - hw, (n - off).abs() - th, 0.22) * 0.85
    };
    Func(shape, lo - V3::splat(w), hi + V3::splat(w))
}

/// Cloven hoof standing at c (sole centre), toes toward -Y.
fn hoof(c: V3, r: f64, ht: f64) -> impl Prim + use<> {
    let fn_ = move |p: V3| {
        let (x, z) = (p[0] - c[0], p[2] - c[2]);
        let q = (z / ht).clamp(0.0, 1.0);
        let y = p[1] - c[1] - 0.55 * q;
        let k = ((x / (r * (1.0 - 0.2 * q))).powi(2) + (y / (r * (1.18 - 0.36 * q))).powi(2)).sqrt();
        let d = smax((k - 1.0) * r * 0.85, (z - ht).max(-z - 0.3), 0.35);
        let ring = 0.03 * (2.0 * PI * z / 0.62).cos();
        let slit = (x.abs() - (0.13 + 0.12 * (1.0 - q))).max(y + 0.1);
        smax(d + ring, -slit, 0.15) * 0.85
    };
    let e = v(r * 1.1, r * 1.5, 0.0);
    Func(fn_, c - e - v(0.0, 0.0, 0.3), c + e + v(0.0, 0.6, ht))
}

/// Raised daisy rosette of the Assyrian palaces.
fn rosette(c: V3, n: V3, r: f64, up: V3, petals: f64, h: f64) -> impl Prim {
    let mm = basis(n, up);
    let fn_ = move |at: V3| {
        let V3([a, b, w]) = mm.inv(at - c);
        let (rho, th) = ((a * a + b * b).sqrt(), b.atan2(a));
        let p = (petals * th / 2.0).cos().abs();
        let top = h * (if rho < 0.27 * r { 1.15 } else { (0.35 + 0.65 * p.sqrt()) * ((rho - 0.27 * r) / 0.12).clamp(0.2, 1.0) });
        smax(rho - r * (0.88 + 0.12 * p), (w - top).max(-w - 0.5), 0.1) * 0.7
    };
    let hz = h * 1.2 + 0.5;
    let e = V3(std::array::from_fn(|i| (mm.0[0][i].abs() + mm.0[1][i].abs()) * r + mm.0[2][i].abs() * hz));
    Func(fn_, c - e, c + e)
}

/// Rows of wedges pressed into the plane through o (centre) with axes ux, uz and normal n.
fn cuneiform(cfg: &Cfg, g: &mut Field, o: V3, ux: V3, uz: V3, n: V3, width: f64, rows: &[f64], rng: &mut Rng, s: f64) {
    let (gap, depth) = (cfg.pick(1.0, 1.75), cfg.pick(0.6, 0.36)); // FDM: wider lands, shallower cuts
    for z in rows.iter().copied() {
        let mut x = -width / 2.0 + 0.4 * s;
        while x < width / 2.0 - 0.5 * s * gap.powi(2) {
            let kind = rng.integers(0, 4) as usize;
            for V3([dx, dz, ang]) in [
                vec![v(0.0_f64, 0.0_f64, -90.0_f64)],
                vec![v(0.0, 0.05, -90.0), v(0.62, 0.05, -90.0)],
                vec![v(0.1, 0.25, 0.0), v(0.1, -0.3, 0.0)],
                vec![v(0.0, 0.3, -45.0), v(0.5, 0.05, -90.0)],
            ][kind]
                .iter()
                .copied()
            {
                let a = ang.to_radians();
                let d = ux * a.cos() + uz * a.sin();
                let p = o + ux * (x + dx * s * gap) + uz * (z + dz * s) - d * 0.42 * s;
                g.sub(FlatCone::new(p, p + d * 0.85 * s, 0.24 * s, 0.09 * s, depth, n.cross(d)).rounded(0.02), 0.03);
            }
            x += [0.95, 1.5, 1.35, 1.4][kind] * s * gap;
        }
    }
}

fn base_props(cfg: &Cfg, hh: f64, r_top: f64, seed: u64) -> Result<Manifold> {
    let mut rng = Rng::new(seed);
    let pp = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let mut g = Field::new(v(-r_top, -r_top, hh - 0.6), v(r_top, r_top, hh + 6.0), cfg.vox(0.125));
    let n1 = &Noise3::new(1.6, seed);
    let (hx, hy) = (7.7, 17.6);
    g.add(Cuboid(pp(0.0, 0.4, PT / 2.0 - 0.4), v(hx, hy, PT / 2.0 + 0.4), 0.16, M3::ID), 0.0);
    // broken corner, front right: a fractured face and the piece that came off
    let cn = v(-0.8, -0.72, 0.3).unit();
    g.sub(
        Func(
            move |p: V3| -(cn[0] * (p[0] + 6.3) + cn[1] * (p[1] + 15.8) + cn[2] * (p[2] - hh - 1.5) + 0.35 * n1.at(p)) * 0.8,
            pp(-9.0, -19.0, 0.1),
            pp(-3.4, -13.0, 3.2),
        ),
        0.05,
    );
    for [c, e, r] in [
        [v(-9.4, -18.6, 0.6), v(1.4, 1.0, 0.75), v(14.0, -10.0, 33.0)],
        [v(-11.8, -17.2, 0.4), v(0.8, 0.65, 0.5), v(-10.0, 12.0, 70.0)],
        [v(-7.4, -20.6, 0.35), v(0.6, 0.8, 0.45), v(8.0, 14.0, 15.0)],
    ] {
        g.add(Cuboid(pp(c[0], c[1], c[2]), e, 0.12, rot(r[0], r[1], r[2])), 0.05);
    }
    let (rows, cs) = ([0.0], 1.3);
    for sx in [-1.0, 1.0] {
        let y0 = if sx < 0.0 { 1.6 } else { 0.4 };
        cuneiform(
            cfg,
            &mut g,
            pp(sx * hx, y0, PT / 2.0),
            v(0.0, sx, 0.0),
            UP,
            v(sx, 0.0, 0.0),
            32.0 - (if sx < 0.0 { 2.4 } else { 0.0 }),
            &rows,
            &mut rng,
            cs,
        );
    }
    cuneiform(cfg, &mut g, pp(1.4, 0.4 - hy, PT / 2.0), v(1.0, 0.0, 0.0), UP, v(0.0, -1.0, 0.0), 11.4, &rows, &mut rng, cs);
    cuneiform(cfg, &mut g, pp(0.0, 0.4 + hy, PT / 2.0), v(-1.0, 0.0, 0.0), UP, v(0.0, 1.0, 0.0), 14.0, &rows, &mut rng, cs);
    let rules: &[f64] = cfg.choose(&[PT / 2.0 - 0.86, PT / 2.0 + 0.86], &[]);
    for &z in rules {
        // rules above and below the line (too close for FDM)
        let q = vec![pp(-hx, 0.4 - hy, z), pp(hx, 0.4 - hy, z), pp(hx, 0.4 + hy, z), pp(-hx, 0.4 + hy, z)];
        for i in 0..4 {
            g.sub(limb(&[q[i], q[(i + 1) % 4]], &[0.13, 0.13], 1), 0.05);
        }
    }
    let bd = cfg.pick(0.9, 1.7);
    let q = [[bd - hx, 0.4 + bd - hy], [hx - bd, 0.4 + bd - hy], [hx - bd, 0.4 + hy - bd], [bd - hx, 0.4 + hy - bd]]
        .into_iter()
        .map(|[x, y]| pp(x, y, PT))
        .collect::<Vec<_>>();
    for i in 0..4 {
        // incised border on top
        g.sub(limb(&[q[i], q[(i + 1) % 4]], &vec![cfg.pick(0.2, 0.16); 2], 1), 0.06);
    }
    for [x, y, z, e] in
        [[hx, 7.4, PT, 0.55], [-hx, -3.0, PT, 0.6], [hx, 17.9, PT, 0.9], [-hx, 11.0, PT, 0.45], [2.6, 0.4 - hy, PT, 0.5]]
    {
        // chips
        g.sub(Ellipsoid(pp(x, y, z), v(e, e * 1.5, e * 0.7), rot(0.0, 20.0, 30.0 * x)), 0.08);
    }
    // fallen block with a rosette, on its left
    let mm = rot(0.0, 14.0, 24.0);
    let bc = pp(14.6, -9.6, 1.5);
    g.add(Cuboid(bc, v(3.5, 3.5, 1.5), 0.2, mm), 0.0);
    g.sub(Cuboid(bc + mm * v(0.0, 0.0, 1.6), v(cfg.pick(2.95, 2.5), cfg.pick(2.95, 2.5), 0.42), 0.1, mm), 0.05);
    g.add(rosette(bc + mm * v(0.0, 0.0, 1.1), mm.0[2], cfg.pick(2.6, 2.3), mm.0[1], 10.0, 0.5), 0.03);
    let fn_ = mm * v(0.8, 0.7, 0.35).unit();
    let fp = bc + mm * v(2.6, 2.6, 0.8);
    g.sub(
        Func(
            move |p: V3| -((p[0] - fp[0]) * fn_[0] + (p[1] - fp[1]) * fn_[1] + (p[2] - fp[2]) * fn_[2] + 0.4 * n1.at(p)) * 0.8,
            fp - V3::splat(3.2),
            fp + V3::splat(3.2),
        ),
        0.05,
    );
    for [c, e, r] in [
        [v(18.4, -4.6, 0.5), v(1.1, 0.8, 0.6), v(12.0, 9.0, 50.0)],
        [v(15.6, -3.8, 0.35), v(0.6, 0.7, 0.45), v(-9.0, 12.0, 10.0)],
        [v(19.4, -7.4, 0.3), v(0.5, 0.6, 0.4), v(9.0, 2.0, 80.0)],
    ] {
        g.add(Cuboid(pp(c[0], c[1], c[2]), e, 0.12, rot(r[0], r[1], r[2])), 0.05);
    }
    // clay tablet leaning on the plinth, on its right
    let tt = rot(0.0, -58.0, 0.0) * rot(0.0, 0.0, 90.0);
    let tc = pp(-9.6, -5.4, 2.05);
    g.add(Cuboid(tc, v(2.1, 2.9, 0.62), 0.45, tt), 0.05);
    cuneiform(
        cfg,
        &mut g,
        tc + tt.0[2] * 0.62,
        tt.0[0],
        tt.0[1],
        tt.0[2],
        3.7,
        cfg.choose(&[1.9, 0.65, -0.6, -1.85], &[1.1, -1.0]),
        &mut rng,
        cfg.pick(0.85, 1.2),
    );
    // offering bowl with dates
    let bw = pp(-13.6, 5.6, 0.0);
    g.add(limb(&[bw + v(0.0, 0.0, 0.2), bw + v(0.0, 0.0, 0.9)], &[1.4, 1.0], 2), 0.2);
    g.add(Ellipsoid(bw + v(0.0, 0.0, 2.3), v(2.7, 2.7, 1.8), M3::ID), 0.3);
    g.sub(Cuboid(bw + v(0.0, 0.0, 4.0), v(3.4, 3.4, 1.5), 0.0, M3::ID), 0.0);
    g.add(Ring(bw + v(0.0, 0.0, 2.45), UP, 2.45, cfg.r_feature(0.34)), 0.08);
    g.sub(Ellipsoid(bw + v(0.0, 0.0, 2.9), v(2.1, 2.1, 0.9), M3::ID), 0.08);
    for j in 0..9 {
        let (a, r) = (2.4 * j as f64, 0.55 * (j as f64).sqrt());
        g.add(
            Ellipsoid(bw + v(r * a.cos(), r * a.sin(), 2.55 - 0.1 * r), v(0.72, 0.48, 0.45), rot(0.0, 12.0, 50.0 * j as f64)),
            0.04,
        );
    }
    g.map(|p, d| d.max((hh - 0.5 - p[2]).max((p[0].powi(2) + p[1].powi(2)).sqrt() - (r_top - 0.3))));
    g.to_solid()
}

/// Curls on the surface: rows of (origin inside, outward direction). Points are found before any curl is added.
fn fleece(cfg: &Cfg, f: &mut Field, rows: &[Vec<(V3, V3)>], r: f64, k: f64) {
    let mut pts = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        for (j, &(o, d)) in row.iter().enumerate() {
            if let Some(p) = f.surface_point(o, d, 9.0) {
                let gr = V3(M3::ID.0.map(|a| f.sample(p + a * 0.25) - f.sample(p - a * 0.25)));
                pts.push((p, gr.unit(), if (i + j) % 2 == 1 { 1.0 } else { -1.0 }, 1.7 * j as f64 + i as f64));
            }
        }
    }
    for (p, n, t, ph) in pts {
        f.add(curl(cfg, p + n * 0.08, n, r, t, ph), k);
    }
}

fn body(cfg: &Cfg, hh: f64) -> Field {
    let pp = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let mut f = Field::new(v(-8.0, -17.0, hh + PT - 0.4), v(8.0, 19.0, hh + 31.0), cfg.vox(0.15));
    // rib cage belly rump breast crest
    let mut ops = vec![
        add(Ellipsoid(pp(0.0, -2.2, 17.4), v(4.9, 7.4, 5.7), M3::ID), 0.0),
        add(Ellipsoid(pp(0.0, 4.4, 17.2), v(4.6, 7.0, 5.0), M3::ID), 2.0),
        add(Ellipsoid(pp(0.0, 10.2, 18.2), v(4.4, 4.4, 4.7), M3::ID), 1.8),
        add(Ellipsoid(pp(0.0, -8.4, 17.4), v(4.3, 3.7, 5.5), M3::ID), 1.8),
        add(Ellipsoid(pp(0.0, -6.6, 22.4), v(3.8, 4.6, 4.0), rot(24.0, 0.0, 0.0)), 2.0),
        add(limb(&[pp(0.0, -7.0, 22.0), pp(0.0, -8.8, 28.0)], &[3.6, 2.8], 2), 1.6),
    ];
    let mut hooves = Vec::new();
    let mut fore = |sx: f64, x: f64, y: f64, sy: f64| {
        let (kn, fl, hf) = (pp(x, y + 0.55, 9.6), pp(x, y + 0.7, PT + 2.6), pp(x, y, PT));
        let el = pp(sx * 3.4, sy + 0.9, 14.0);
        // shoulder extensor tendon
        ops.extend([
            add(Ellipsoid(pp(sx * 3.3, sy + 0.8, 18.6), v(1.9, 3.0, 4.5), rot(-12.0, 0.0, 0.0)), 0.9),
            add(Ellipsoid(pp(sx * 3.7, sy + 0.4, 15.2), v(1.6, 2.1, 2.9), M3::ID), 0.7),
            add(limb(&[el, (el + kn) / 2.0 + v(sx * 0.15, -0.15, 0.3), kn], &[2.0, 1.65, 1.2], 4), 0.7),
            add(Ellipsoid(el * 0.6 + kn * 0.4 + v(sx * 0.55, -0.5, 0.2), v(0.95, 1.0, 2.1), M3::ID), 0.35),
            add(Ellipsoid(kn + v(0.0, -0.25, 0.0), v(1.3, 1.25, 1.2), M3::ID), 0.35),
            add(limb(&[kn, fl], &[1.12, 0.98], 2), 0.4),
            add(limb(&[kn + v(0.0, 0.65, -0.4), fl + v(0.0, 0.55, 0.3)], &[0.6, 0.62], 2), 0.25),
        ]);
        hooves.push((hf, fl));
    };
    fore(-1.0, -2.75, -11.2, -8.0);
    fore(1.0, 2.75, -11.2, -8.0);
    fore(1.0, 3.35, -3.4, -5.2); // the fifth leg
    let mut hind = |sx: f64, x: f64, y: f64| {
        let (hp, st, hk) = (pp(sx * 2.6, 10.6, 18.6), pp(sx * 3.7, y - 0.6 + 0.35 * (10.4 - y), 13.6), pp(x, y + 2.2, 9.0));
        let (fl, hf) = (pp(x, y + 0.9, PT + 2.6), pp(x, y, PT));
        // thigh stifle Achilles tendon
        ops.extend([
            add(Ellipsoid((hp + st) / 2.0 + v(sx * 0.35, 0.8, 0.2), v(2.1, 3.6, 4.6), rot(16.0, 0.0, 0.0)), 1.0),
            add(Ellipsoid(st + v(0.0, -0.2, 0.2), v(1.5, 1.6, 1.8), M3::ID), 0.8),
            add(limb(&[st + v(0.0, 0.7, 0.4), (st + hk) / 2.0 + v(0.0, 0.3, 0.2), hk], &[2.1, 1.7, 1.05], 4), 0.7),
            add(limb(&[st + v(0.0, 2.8, 0.2), hk + v(0.0, 0.75, 0.5)], &[0.95, 0.6], 2), 0.4),
            add(Ellipsoid(hk + v(0.0, 0.35, 0.05), v(1.12, 1.3, 1.2), M3::ID), 0.35),
            add(limb(&[hk, fl], &[1.12, 1.0], 2), 0.4),
            add(limb(&[hk + v(0.0, 0.75, -0.3), fl + v(0.0, 0.6, 0.3)], &[0.58, 0.6], 2), 0.25),
        ]);
        hooves.push((hf, fl));
    };
    hind(1.0, 3.2, 6.6);
    hind(-1.0, -3.2, 12.6);
    for (hf, fl) in hooves.iter().copied() {
        ops.push(add(Ellipsoid(fl + v(0.0, -0.1, 0.0), v(1.25, 1.3, 1.0), M3::ID), 0.3));
        ops.push(add(limb(&[fl, hf + v(0.0, 0.35, 1.5)], &[1.1, 1.1], 2), 0.3));
    }
    f.apply_ops(&ops);
    for (hf, fl) in hooves.iter().copied() {
        f.sub(Ring(hf + v(0.0, 0.45, 2.15), UP, 1.5, 0.13), 0.12);
        f.add(hoof(hf, 1.5, 2.1), 0.08);
        for q in [-1.0, 1.0] {
            f.add(Ellipsoid(fl + v(q * 0.55, 1.15, -0.1), v(0.42, 0.45, 0.6), M3::ID), 0.12); // dewclaws
        }
    }
    for sx in [-1.0, 1.0] {
        // engraved ribs and the flank fold
        for j in 0..5 {
            let y = 0.6 + 1.35 * j as f64;
            let pts = linspace(0.0, 1.0, 7)
                .filter_map(|q| f.surface_point(pp(0.0, y + 1.3 * q * q, 17.6), v(sx, 0.0, 0.55 - 1.2 * q), 8.0))
                .collect::<Vec<_>>();
            if pts.len() > 3 {
                f.sub(
                    Tube::new(
                        &pts,
                        &linspace(0.0, 1.0, pts.len())
                            .map(|t| interp(t, &[0.0, 0.5, 1.0], &[0.1, 0.27, 0.1]))
                            .collect::<Vec<_>>(),
                        false,
                    ),
                    0.35,
                );
            }
        }
    }
    // fleece
    let r = cfg.pick(0.74, 0.95);
    let st = r * 1.72;
    let mut rows = Vec::new();
    // n places at the given distance, centred on 0
    let centred = |n: usize, gap: f64| (0..n).map(move |i| (i as f64 - (n as f64 - 1.0) / 2.0) * gap);
    for i in 0..(10.5 / st) as usize {
        // breast, between the shoulders
        let z = 12.6 + i as f64 * st;
        let w = if z > 15.0 { 2.9 } else { 1.9 };
        let n = (2.0 * w / st) as usize + 1 + i % 2;
        rows.push(centred(n, st).map(|x| (pp(x * 0.8, -7.4, z), v(0.13 * x, -1.0, 0.0))).collect::<Vec<_>>());
    }
    for sx in [-1.0, 1.0] {
        // along the belly
        for i in [0.0, 1.0] {
            let d = v(sx * (0.55 + 0.42 * i), 0.0, -1.0);
            rows.push(arange(-0.6 + 0.5 * st * i, 5.0, st).map(|y| (pp(0.0, y, 16.4), d)).collect());
        }
        // back of the haunch
        rows.push(arange(13.0, 21.5, st).map(|z| (pp(0.0, 10.0, z), v(sx * 0.62, 1.0, 0.0))).collect());
    }
    for i in 0..3 {
        // spine
        let d = v(0.27 * (i as f64 - 1.0), 0.0, 1.0);
        rows.push(arange(0.6 + 0.5 * st * (i % 2) as f64, 13.5, st).map(|y| (pp(0.0, y, 18.6), d)).collect());
    }
    let cr = spline(&[pp(0.0, -8.6, 28.6), pp(0.0, -7.0, 25.8), pp(0.0, -5.0, 22.8), pp(0.0, -1.6, 19.6)], 8);
    let al = arclen(&cr);
    let len = al[al.len() - 1];
    for (i, a) in arange(0.0, len, st * 0.8).enumerate() {
        // crest, from the hair to the withers
        let o = V3(std::array::from_fn(|k| interp(a, &al, &cr.iter().map(|p| p[k]).collect::<Vec<_>>())));
        let q = a / len;
        let d = |t: f64| v(t.sin(), 0.95 * (1.0 - q) * t.cos() + 0.1, (0.35 + 0.65 * q) * t.cos());
        rows.push(centred(5 - i % 2, 0.4).map(|t| (o - v(0.0, 0.4, 0.8), d(t))).collect());
    }
    fleece(cfg, &mut f, &rows, r, 0.1);
    // tail: a plait down the back of the right leg, ending in a tuft of curls
    let tl =
        spline(&[pp(0.0, 13.6, 20.6), pp(-0.3, 15.9, 19.6), pp(-1.2, 16.6, 16.0), pp(-2.2, 16.3, 12.0), pp(-2.8, 15.9, 9.4)], 8);
    f.add(Tube::new(&tl, &linspace(1.0, 0.72, tl.len()).collect::<Vec<_>>(), true), 0.6);
    for i in (3..tl.len() - 1).step_by(2) {
        let t = (tl[i + 1] - tl[i - 1]).unit();
        let s = t.cross(v(0.0, 1.0, 0.1)).unit();
        for q in [-1.0, 1.0] {
            f.add(
                Ellipsoid(
                    tl[i] + s * q * 0.36 + v(0.0, 0.1, 0.0),
                    v(0.62, 0.78, 0.92),
                    basis((t - s * q * 0.7).unit(), v(0.0, 1.0, 0.0)),
                ),
                0.05,
            );
        }
    }
    let e = tl[tl.len() - 1];
    f.add(Ellipsoid(e + v(-0.1, -0.2, -1.6), v(1.15, 1.15, 2.3), M3::ID), 0.3);
    for i in 0..4 {
        for j in 0..6 {
            let a = 2.0 * PI * (j as f64 + 0.5 * (i % 2) as f64) / 6.0;
            let rr = 1.05 * (1.0 - ((i as f64 - 1.4) / 2.6).powi(2)).max(0.1).sqrt();
            let o = v(a.cos(), a.sin(), -0.1);
            f.add(
                curl(
                    cfg,
                    e + v(-0.1, -0.2, -0.3 - 0.95 * i as f64) + o * rr,
                    o,
                    r * 0.82,
                    if j % 2 == 1 { 1.0 } else { -1.0 },
                    j as f64,
                ),
                0.06,
            );
        }
    }
    f.floor(hh + PT - 0.3);
    f
}

/// Upright wing: primaries, secondaries, coverts and shoulder scales on both faces.
fn wing(cfg: &Cfg, hh: f64, sx: f64) -> Result<Manifold> {
    let pp = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let mut f = Field::new(
        pp(if sx < 0.0 { -15.0 } else { 1.5 }, -9.5, 12.0),
        pp(if sx < 0.0 { -1.5 } else { 15.0 }, 19.5, 45.0),
        cfg.vox(0.135),
    );
    let o = pp(sx * 4.5, -4.4, 18.0);
    let e1 = v(sx * 0.13, 1.0, 0.0).unit(); // back
    let e2 = v(sx * 0.25, 0.0, 1.0);
    let e2 = (e2 - e1 * e2.dot(e1)).unit(); // up and out
    let mut n = e1.cross(e2) * sx; // outward
    if (n[0] * sx) < 0.0 {
        n = -n;
    }
    let mm = M3([e1, e2, n]);
    let t = cfg.pick(0.46, 0.62);
    let mut tier = |count: usize, [a0, a1]: [f64; 2], [l0, l1]: [f64; 2], w: f64, off: f64, root: [f64; 4], curve: f64| {
        let sides: &[f64] = if off == 0.0 { &[0.0] } else { &[-1.0, 1.0] };
        for side in sides {
            for i in 0..count {
                let q = i as f64 / (count - 1) as f64;
                let a = (a0 + (a1 - a0) * q).to_radians();
                let d = v(a.cos(), a.sin(), 0.0) * (l0 + (l1 - l0) * q.powf(1.3));
                let up = v(-a.sin(), a.cos(), 0.0) * curve;
                let r0 = v(root[0] + (root[2] - root[0]) * q, root[1] + (root[3] - root[1]) * q, 0.0);
                let pts = [r0, r0 + d * 0.35 - up * 0.8, r0 + d * 0.7 - up * 0.75, r0 + d];
                f.add(feather(cfg, o, mm, &pts, w, t, side * off + if i % 2 == 1 { 0.16 } else { -0.16 }), 0.03);
            }
        }
    };
    tier(12, [66.0, 7.0], [19.0, 12.5], 1.15, 0.0, [1.2, 6.2, 3.4, -0.8], 1.2);
    tier(10, [70.0, 6.0], [11.5, 8.2], 1.05, 0.5, [0.9, 5.2, 2.4, -1.0], 0.8);
    tier(8, [74.0, 4.0], [6.6, 5.2], 0.98, 0.95, [0.5, 3.8, 1.4, -1.0], 0.4);
    // leading edge and the shoulder pad under the scales
    let ww = |u: f64, vv: f64, w: f64| o + mm * v(u, vv, w);
    f.add(
        limb(
            &[ww(0.2, -2.6, 0.0), ww(-0.5, 1.2, 0.0), ww(0.4, 5.2, 0.0), ww(2.2, 9.4, 0.0), ww(4.6, 14.2, 0.0)],
            &[1.7, 1.75, 1.35, 0.95, 0.6],
            5,
        ),
        0.3,
    );
    f.add(Ellipsoid(ww(0.8, 0.4, 0.0), v(3.3, 4.0, 1.7), mm), 0.6);
    let mut sc = Vec::new();
    for i in 0..7 {
        for j in 0..6 {
            let (u, vv) = (3.7 - 1.0 * i as f64, -3.1 + 1.36 * j as f64 + 0.68 * (i % 2) as f64);
            for side in [-1.0, 1.0] {
                if let Some(p) = f.surface_point(ww(u, vv, 0.0), n * side, 3.0) {
                    if (u - 0.8).hypot(0.86 * (vv - 0.4)) < 3.5 {
                        sc.push((p, side));
                    }
                }
            }
        }
    }
    for (p, side) in sc.iter().copied() {
        // overlapping scales, tips to the back
        let nn = (n * side - e1 * 0.3).unit();
        f.add(Ellipsoid(p, v(1.42, 0.86, 0.36), M3([e2.cross(nn).unit(), e2, nn])), 0.03);
    }
    if cfg.fdm {
        f.map(|_, d| d - 0.05);
    }
    f.to_solid()
}

/// Width of a plait or curl in the beard and hair.
fn lock_width(cfg: &Cfg) -> f64 {
    cfg.pick(1.08, 1.3)
}

/// Hair relief height over (u across, v down): wavy plaits, or rows of spiral curls. cw: width of a lock.
fn relief(cw: f64, u: f64, vv: f64, plait: bool) -> f64 {
    let q = modulo(u / cw, 1.0) - 0.5;
    let twist = (modulo(vv / 0.8 + q.abs() * 1.1, 1.0) - 0.5).abs() * 2.0;
    let pl = 0.3 * (1.0 - (q / 0.5).powi(2)).clamp(0.0, 1.0).sqrt() - 0.13 * (1.0 - twist);
    let rv = modulo(vv / cw, 1.0) - 0.5;
    let rho = (q * q + rv * rv).sqrt() * cw;
    let sg = if modulo((u / cw).floor(), 2.0) == 0.0 { 1.0 } else { -1.0 };
    let cu = 0.42 * (1.0 - (rho / (0.52 * cw)).powi(2)).clamp(0.0, 1.0).sqrt()
        - 0.13 * (0.5 - 0.5 * (2.0 * PI * rho / (0.46 * cw) + sg * rv.atan2(q)).cos());
    if plait { pl } else { cu }
}

fn head(cfg: &Cfg, hc: V3) -> Field {
    let ll = |x: f64, y: f64, z: f64| hc + v(x, y, z);
    let mut f = Field::new(hc + v(-7.0, -6.4, -12.6), hc + v(7.0, 6.2, 11.6), cfg.vox(0.105));
    let ee = |c: V3, r: V3, rr: M3| Ellipsoid(ll(c[0], c[1], c[2]), r, rr);
    f.apply_ops(&[
        add(ee(v(0.0, 0.4, 0.4), v(3.0, 3.1, 3.5), M3::ID), 0.0),
        add(ee(v(0.0, -1.2, -1.0), v(2.55, 2.35, 3.0), M3::ID), 0.6),
        add(ee(v(0.0, 1.0, -4.4), v(3.0, 3.0, 4.6), M3::ID), 0.8),
    ]);
    let mut ops = Vec::new();
    for sx in [-1.0, 1.0] {
        // cheeks
        ops.push(add(ee(v(sx * 1.4, -2.55, -1.05), v(0.95, 0.85, 0.85), M3::ID), 0.45));
        ops.push(sub(ee(v(sx * 1.2, -3.55, 0.12), v(0.86, 0.5, 0.5), M3::ID), 0.25));
    }
    ops.push(add(limb(&[ll(0.0, -3.2, 0.75), ll(0.0, -3.85, -0.2), ll(0.0, -4.05, -0.95)], &[0.42, 0.46, 0.55], 5), 0.18));
    ops.push(add(ee(v(0.0, -3.45, -2.1), v(1.1, 0.5, 0.75), M3::ID), 0.35));
    for sx in [-1.0, 1.0] {
        // nostril wings eyeball lids joined brows moustache
        ops.push(add(ee(v(sx * 0.45, -3.62, -1.08), v(0.36, 0.42, 0.32), M3::ID), 0.1));
        ops.push(add(ee(v(sx * 1.2, -2.98, 0.1), v(0.74, 0.52, 0.44), rot(0.0, sx * -5.0, 0.0)), 0.03));
        ops.push(add(
            limb(
                &[ll(sx * 0.42, -3.3, 0.0), ll(sx * 1.15, -3.56, 0.5), ll(sx * 2.05, -2.9, 0.14)],
                &vec![cfg.pick(0.3, 0.27); 3],
                5,
            ),
            0.06,
        ));
        ops.push(add(
            limb(
                &[ll(sx * 0.42, -3.3, 0.0), ll(sx * 1.2, -3.46, -0.36), ll(sx * 2.05, -2.9, 0.14)],
                &vec![cfg.pick(0.3, 0.23); 3],
                5,
            ),
            0.06,
        ));
        ops.push(add(
            limb(
                &[ll(0.0, -3.55, 0.95), ll(sx * 0.95, -3.5, 1.32), ll(sx * 1.85, -3.0, 1.12), ll(sx * 2.45, -2.3, 0.6)],
                &[0.3, 0.36, 0.32, 0.25],
                5,
            ),
            0.08,
        ));
        ops.push(add(
            limb(
                &[ll(0.0, -4.0, -1.62), ll(sx * 0.8, -3.95, -1.78), ll(sx * 1.6, -3.5, -2.1), ll(sx * 1.95, -3.3, -1.75)],
                &[0.36, 0.4, 0.34, 0.24],
                5,
            ),
            0.08,
        ));
    }
    // lower lip
    ops.push(add(limb(&[ll(-0.8, -3.75, -2.2), ll(0.0, -4.0, -2.3), ll(0.8, -3.75, -2.2)], &[0.18, 0.32, 0.18], 5), 0.05));
    f.apply_ops(&ops);
    for sx in [-1.0, 1.0] {
        f.sub(Sphere(ll(sx * 1.17, -3.62, 0.12), 0.2), 0.04); // pupil
    }
    // squared beard: plaits, two rows of curls, plaits, three rows of curls
    let cw = lock_width(cfg);
    let nb = cfg.pick(7.0, 6.0); // rows in the beard
    let beard = move |p: V3| {
        let (x, y, z) = (p[0] - hc[0], p[1] - hc[1], p[2] - hc[2]);
        let vv = -z - 2.75;
        let hwid = 2.75 - 0.05 * vv;
        let yf = -3.55 - 0.1 * vv + 0.07 * x * x;
        let core = smax(x.abs() - hwid, (yf - y).max(y + 0.6), 0.5);
        let vb = vv / cw;
        let plait = vb < 1.0 || (vb > 2.0 && vb < 4.0);
        let side = x.abs() > hwid - 0.1;
        let rel = relief(cw, if side { y } else { x }, vv, plait);
        let step = if plait { 0.0 } else { 0.16 };
        smax(core - rel - step + 0.15, (-vv).max(vv - nb * cw), 0.3) * 0.75
    };
    f.add(Func(beard, hc + v(-3.6, -5.6, -2.75 - nb * cw - 0.5), hc + v(3.6, -0.2, -2.3)), 0.08);
    for sx in [-1.0, 1.0] {
        // curls up the cheeks to the ears
        for (j, V3([x, y, z])) in
            [v(1.75, -3.05, -2.95), v(2.35, -2.35, -2.35), v(2.6, -1.75, -1.45), v(2.75, -1.35, -0.5), v(0.75, -3.8, -3.0)]
                .into_iter()
                .enumerate()
        {
            f.add(
                curl(
                    cfg,
                    ll(sx * x, y, z),
                    v(sx * x, if [0, 4].contains(&j) { -2.6 } else { -1.2 }, 0.0),
                    cfg.pick(0.6, 0.72),
                    sx,
                    j as f64,
                ),
                0.05,
            );
        }
    }
    // hair: waves off the brow and down behind the ears to a roll of curls on each shoulder
    let hair = move |p: V3| {
        let (x, y, z) = (p[0] - hc[0], p[1] - hc[1], p[2] - hc[2]);
        let q = (-z / 8.0).clamp(0.0, 1.0);
        let (ax, ay) = (3.05 + 1.75 * q.powf(1.2), 2.7 + 0.9 * q);
        let yy = y - 1.0 - 0.4 * q;
        let k = ((x / ax).powi(2) + (yy / ay).powi(2)).sqrt();
        let th = x.atan2(yy);
        let core = (k - 1.0) * ax.min(ay);
        let d = core - relief(cw, th * 3.9, -z - 8.2, z > -8.2 + 3.0 * cw) + 0.1;
        smax(d, (z - 1.8).max(-z - 8.2), 0.3).max(-y - 1.05) * 0.72
    };
    f.add(Func(hair, hc + v(-5.6, -1.2, -8.8), hc + v(5.6, 5.6, 2.2)), 0.06);
    for sx in [-1.0, 1.0] {
        // bull's ears with pendants
        let (b0, tip) = (ll(sx * 2.9, -0.7, 0.35), ll(sx * 6.0, -1.25, -0.35));
        let t = cfg.pick(0.95, 1.2);
        let nn = v(sx * -0.15, -1.0, 0.25).unit();
        let sd = nn.cross(tip - b0);
        f.add(FlatCone::new(b0, tip, 0.95, 0.42, t, sd).rounded(0.3), 0.2);
        f.sub(
            FlatCone::new(b0 + (tip - b0) * 0.22 + nn * t * 0.62, b0 + (tip - b0) * 0.86 + nn * t * 0.62, 0.52, 0.16, 0.7, sd)
                .rounded(0.2),
            0.1,
        );
        f.add(
            limb(&[ll(sx * 3.7, -1.2, -0.5), ll(sx * 3.75, -1.35, -1.6)], &[cfg.r_feature(0.32), cfg.r_feature(0.36)], 2),
            0.08,
        );
        f.add(Ellipsoid(ll(sx * 3.75, -1.3, -2.2), v(0.55, 0.55, 0.8), M3::ID), 0.06);
    }
    // crown
    f.add(
        Func(
            move |p: V3| {
                smax(
                    (((p[0] - hc[0]).powi(2) + (p[1] - hc[1] - 0.2).powi(2)).sqrt() - (3.2 + 0.05 * (p[2] - hc[2] - 1.5))) * 0.95,
                    (p[2] - hc[2] - 8.4).max(hc[2] + 1.35 - p[2]),
                    0.25,
                )
            },
            hc + v(-3.7, -3.6, 1.3),
            hc + v(3.7, 4.0, 8.5),
        ),
        0.05,
    );
    let cc = ll(0.0, 0.2, 0.0);
    let ring = |a: f64, r: f64, z: f64| cc + v(a.sin() * r, -a.cos() * r, z);
    f.add(Ring(cc + v(0.0, 0.0, 1.65), UP, 3.2, 0.36), 0.05);
    for z in [6.05, 7.75] {
        f.add(Ring(cc + v(0.0, 0.0, z), UP, 3.42, cfg.r_feature(0.27)), 0.05);
    }
    let nr = cfg.choose(14, 10);
    for j in 0..nr {
        let a = 2.0 * PI * j as f64 / nr as f64;
        f.add(rosette(ring(a, 3.4, 6.9), v(a.sin(), -a.cos(), 0.0), cfg.pick(0.66, 0.85), UP, 6.0, cfg.pick(0.3, 0.36)), 0.03);
    }
    let nf = cfg.choose(18, 13);
    for j in 0..nf {
        // feathers standing round the top
        let a = 2.0 * PI * (j as f64 + 0.5) / nf as f64;
        let rd = v(a.sin(), -a.cos(), 0.0);
        f.add(
            FlatCone::new(
                ring(a, 3.0, 8.0),
                ring(a, 3.25, 9.5),
                cfg.pick(0.5, 0.66),
                cfg.pick(0.48, 0.6),
                cfg.pick(0.75, 1.1),
                rd.cross(UP),
            )
            .rounded(0.2),
            0.04,
        );
        f.sub(limb(&[ring(a, 3.62, 8.2), ring(a, 3.78, 9.6)], &[0.13, 0.13], 2), 0.05);
    }
    f.add(ee(v(0.0, 0.2, 8.2), v(3.0, 3.0, 1.2), M3::ID), 0.1);
    for i in 0..3 {
        // three pairs of horns, sweeping from the back to points at the front
        let z = 2.35 + 1.05 * i as f64;
        let path = [
            (165.0, 3.42, 0.0),
            (120.0, 3.42, -0.05),
            (80.0, 3.42, -0.1),
            (48.0, 3.42, 0.0),
            (27.0, 3.52, 0.42),
            (15.0, 3.52, 1.05),
        ];
        for sx in [-1.0, 1.0] {
            f.add(
                limb(
                    &path.map(|(a, r, up)| ring(sx * f64::to_radians(a), r, z + up)),
                    &[0.5, 0.52, 0.5, 0.45, 0.36, cfg.r_feature(0.22)],
                    5,
                ),
                0.04,
            );
        }
    }
    if cfg.fdm {
        f.map(|_, d| d - 0.04);
    }
    f
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 705;
    let diam = 50.0;
    let (_, hh, r_top) = base_dims(diam);
    let hc = v(0.0, -10.4, hh + 29.6);
    let head_top = hc[2] + 3.9 - hh;
    let m =
        body(cfg, hh).to_solid()?.union(&wing(cfg, hh, -1.0)?).union(&wing(cfg, hh, 1.0)?).union(&head(cfg, hc).to_solid()?);
    let base = textured_base(diam, Style::Flagstone, seed, cfg)?;
    let m = base.union(&base_props(cfg, hh, r_top, seed)?).union(&m);
    let m = largest(m);
    figure(m, &[("head_top", head_top)])
}

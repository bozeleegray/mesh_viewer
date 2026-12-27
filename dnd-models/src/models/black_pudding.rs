//! Black Pudding, Large, 50 mm base: a black, corrosive tide of slime rearing off a dungeon floor like a breaking
//! wave, about to close over what is left of an adventurer, a skeleton half sunk in the slick that still claws at the
//! flagstones. A smaller pudding is budding off behind.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{modulo, rot, v, M3, UP, V3};
use crate::kits::monster::undead::skull_ops;
use crate::kits::common::largest;
use crate::kits::parts::tapered;
use crate::kits::skeleton::{arm_ops, ribcage_ops, shoulder, spine_ops, thorax_spine};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, smax, Ellipsoid, Field, Func, Op, Prim, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;

const DIAM: f64 = 50.0;
const SEED: u64 = 1627;

/// A solid sheet of slime with a lobed, rounded edge.
fn slick(h: f64, seed: u64) -> impl Prim {
    let nz = Noise3::new(4.0, seed);
    let fn_ = move |p: V3| {
        let (a, r) = ((p[1] - 0.5).atan2(p[0]), (p[0] * p[0] + (p[1] - 0.5).powi(2)).sqrt());
        let edge = 18.6 + 1.6 * (3.0 * a + 0.9).sin() + 1.2 * (5.0 * a + 2.4).sin() + 0.8 * (8.0 * a + 0.3).sin();
        let q = (1.0 - r / edge).clamp(0.0, 1.0);
        let top = h
            + 0.4
            + 2.3 * q.powf(0.45)
            + (0.35 * nz.at(v(p[0], p[1], p[2] * 0.0)) + 0.16 * (1.5 * r + 2.5 * (2.0 * a).sin()).sin()) * (q * 5.0).min(1.0);
        smax((p[2] - top) * 0.7, (r - edge) * 0.7, 0.7)
    };
    Func(fn_, v(-23.5, -23.5, h - 0.8), v(23.5, 23.5, h + 4.2))
}

/// Round shield with a rim, a boss and planks, eaten through in ragged holes. Columns of M: across, up, out.
fn shield(cfg: &Cfg, c: V3, m: M3, seed: u64) -> impl Prim {
    let nz = Noise3::new(1.2, seed);
    let t = cfg.pick(0.42, 0.6);
    let fn_ = move |p: V3| {
        let V3([u, vv, w]) = m.inv(p - c);
        let r = (u * u + vv * vv).sqrt();
        let w = w + 0.045 * r * r - 0.4; // dished
        let plank = 0.09 * (1.0 - (modulo(u / 1.5, 1.0) - 0.5).abs() / 0.09).clamp(0.0, 1.0);
        let rim = 0.24 * ((r - 4.1) / 0.15).clamp(0.0, 1.0);
        let body = (r - 4.9).max(w.abs() - t + plank - rim);
        let mut eaten: f64 = 10.0;
        for (hu, hv, hr) in [(2.3f64, 1.6f64, 1.25f64), (-1.9, 2.9, 0.8), (3.9, -1.6, 1.2), (-2.6, -1.4, 0.65)] {
            eaten = eaten.min(((u - hu).powi(2) + (vv - hv).powi(2)).sqrt() - hr);
        }
        let body = smax(body, -(eaten + 0.45 * nz.at(p)), 0.2);
        let boss = (u * u + vv * vv + (w * 1.1).powi(2)).sqrt() - 1.35;
        body.min(boss) * 0.8
    };
    Func(fn_, c - V3::splat(5.4), c + V3::splat(5.4))
}

/// The victim from the ribs up, leaning out of the slick. Returns ops.
fn skeleton(cfg: &Cfg, h: f64) -> Vec<Op> {
    let c = v(1.2, -11.8, h + 4.9);
    let r = rot(34.0, 6.0, 12.0);
    let mut ops = ribcage_ops(cfg, c, r, 1.0, 0.4, 0.0);
    let sp = thorax_spine(c, r, 1.0);
    let nk = sp[sp.len() - 1] + r * v(0.0, -0.7, 1.5);
    ops.extend(spine_ops(cfg, &[&[sp[0] - r * v(0.0, 0.0, 1.2)][..], &sp[..], &[nk][..]].concat(), r * v(0.0, 1.0, 0.0), 0.72, 0.42, 0.62));
    let sk = nk + v(0.1, -1.5, 2.1);
    ops.extend(skull_ops(cfg, sk, rot(-20.0, 6.0, 24.0), 0.98, 26.0, !cfg.fdm).0);
    ops.push(add(tapered(&[nk, sk + v(0.0, 0.7, -1.0)], &[0.6, 0.6], 2), 0.15));
    for (sx, el, wr, f, up_) in [
        (1.0, v(7.2, -14.6, 3.4), v(7.0, -18.6, 2.0), v(-0.12, -1.0, -0.1), v(0.0, 0.0, 1.0)),
        (-1.0, v(-4.6, -14.4, 6.8), v(-6.4, -16.2, 11.0), v(-0.3, -0.45, 1.0), v(0.0, 1.0, 0.3)),
    ] {
        let (e, w) = (el + v(0.0, 0.0, h), wr + v(0.0, 0.0, h));
        ops.extend(arm_ops(cfg, shoulder(c, r, 1.0, sx), e, w, v(sx, 0.0, 0.0), 0.5));
        let ff = f.unit();
        let u = (up_ - ff * up_.dot(ff)).unit();
        let s = ff.cross(u);
        ops.push(add(Ellipsoid(w + ff * 0.45, v(0.8, 0.42, 0.6), M3([s, u, ff])), 0.12));
        for x in [-0.75, -0.25, 0.25, 0.75] {
            // metacarpals and clawing fingers
            let k = w + ff * 1.8 + s * x * 1.15 + u * 0.15;
            let m = k + ff * 0.95 + s * x * 0.4 + u * 0.35;
            let t = m + ff * 0.75 + s * x * 0.2 - u * 0.75;
            ops.extend([
                add(Tube::new(&[w + ff * 0.5 + s * x * 0.7, k], &[cfg.r_feature(0.33), cfg.r_feature(0.36)], false), 0.05),
                add(Sphere(k, cfg.r_feature(0.43)), 0.05),
                add(Tube::new(&[k, m], &[cfg.r_feature(0.33), cfg.r_feature(0.37)], false), 0.04),
                add(Tube::new(&[m, t], &[cfg.r_feature(0.36), cfg.pick(0.28, 0.5)], false), 0.04),
            ]);
        }
        let k = w + ff * 0.7 - s * sx * 1.05 + u * 0.1;
        ops.push(add(
            tapered(&[w + ff * 0.2, k, k + ff * 0.9 - s * sx * 0.5], &[cfg.r_feature(0.34), cfg.r_feature(0.38), cfg.pick(0.29, 0.5)], 3),
            0.05,
        ));
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let d = DIAM;
    let (_, h, r_top) = base_dims(d);
    let p = |x: f64, y: f64, z: f64| v(x, y, h + z);
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, h + 31.0), cfg.vox(cfg.pick(0.15, 0.16)));
    // slick, mound and crest
    let mut ops = vec![
        add(slick(h, SEED), 0.0),
        add(Ellipsoid(p(0.0, 4.5, 2.0), v(13.5, 10.5, 6.5), M3::ID), 3.0),
        add(Ellipsoid(p(0.5, 7.0, 7.0), v(10.5, 6.8, 6.5), M3::ID), 3.0),
    ];
    let mut tips = Vec::new();
    for (x, hh, reach, drop) in [
        (-8.6, 17.5, -1.5, 3.4),
        (-5.2, 22.5, -5.0, 5.6),
        (-1.4, 26.0, -8.2, 4.0),
        (2.6, 26.4, -9.4, 6.4),
        (6.4, 22.0, -6.4, 4.2),
        (9.4, 16.5, -2.2, 4.6),
    ] {
        let q = x * 0.9;
        let pts = [
            p(x, 8.5, 4.0),
            p(x, 9.4, hh * 0.45),
            p(x * 0.96, 7.6, hh * 0.78),
            p(q, 2.6, hh - 1.6),
            p(q, reach * 0.6, hh - 1.9),
            p(q * 0.97, reach, hh - 4.6),
            p(q * 0.95, reach + 0.2, hh - 5.6 - drop),
        ];
        ops.push(add(tapered(&pts, &[5.0, 4.4, 3.5, 2.9, 2.3, 1.55, 0.75], 3), if !tips.is_empty() { 2.6 } else { 3.0 }));
        tips.push([&[p(q, reach * 0.35, hh - 2.2)][..], &pts[pts.len() - 2..]].concat());
    }
    // hollow the crest from the front
    ops.push(sub(Ellipsoid(p(0.0, -4.2, 12.2), v(7.6, 7.0, 7.4), rot(-10.0, 0.0, 0.0)), 2.5));
    // pseudopods
    ops.extend([
        add(
            tapered(
                &[p(-9.0, 1.0, 4.0), p(-14.0, -3.0, 6.4), p(-15.4, -9.0, 6.8), p(-12.4, -14.4, 5.4), p(-8.4, -16.8, 5.6)],
                &[4.2, 2.9, 2.1, 1.6, 1.35],
                4,
            ),
            2.2,
        ),
        add(Ellipsoid(p(-7.6, -17.0, 5.6), v(2.0, 1.7, 1.7), M3::ID), 0.9),
        add(
            tapered(
                &[p(9.0, 2.0, 5.0), p(14.6, 0.6, 9.0), p(17.6, -2.4, 14.4), p(16.4, -6.2, 18.4), p(13.4, -7.4, 18.0)],
                &[4.0, 2.7, 1.95, 1.5, 1.1],
                4,
            ),
            2.2,
        ),
        add(Ellipsoid(p(12.8, -7.4, 17.4), v(1.6, 1.5, 1.7), M3::ID), 0.8),
    ]);
    // bud and its neck
    ops.push(add(Ellipsoid(p(-13.4, 11.4, 2.6), v(5.4, 5.0, 4.8), M3::ID), 1.8));
    ops.push(add(tapered(&[p(-12.5, 10.5, 4.0), p(-9.5, 9.0, 4.6), p(-5.0, 7.5, 7.0)], &[3.2, 2.5, 4.0], 6), 1.8));
    f.apply_ops(&ops);
    // skin: ropes of slime running down with the flow
    let (n1, n2, wp) = (Noise3::with_size(1.0, SEED + 1, 64), Noise3::with_size(1.0, SEED + 2, 64), Noise3::new(7.0, SEED + 3));
    f.map(|p, d| {
        if d.abs() >= 1.0 {
            return d;
        }
        let [x, y, z] = p.0;
        let w = wp.at(p);
        let r1 = 0.5 - n1.at(v((x + 1.6 * w) / 2.3, (y + 1.6 * w) / 6.0, z / 11.0)).abs();
        let r2 = 0.5 - n2.at(v((x + w) / 1.15, y / 3.2, z / 5.0)).abs();
        d - ((z - h - 1.0) / 2.5).clamp(0.15, 1.0) * (0.85 * (r1 - 0.28) + 0.28 * (r2 - 0.28))
    });
    // strands from the lip to the mound, drips off the pseudopods: after the skin, whose furrows would cut them
    let mut ops = Vec::new();
    for t in &tips {
        // the fingers of the lip
        ops.push(add(tapered(t, &[2.0, 1.45, 0.75], 4), 0.9));
        ops.push(add(Ellipsoid(t[t.len() - 1] - v(0.0, 0.0, 0.3), v(0.95, 0.95, 1.4), M3::ID), 0.6));
    }
    for (a, b, sag) in [
        (v(-4.6, -2.0, 15.6), v(-3.0, 0.4, 7.6), -0.6),
        (v(3.6, -4.4, 18.0), v(4.6, -1.6, 6.4), 0.8),
        (v(0.6, 1.8, 18.4), v(0.2, 2.2, 8.0), 0.0),
    ] {
        let (a, b) = (a + v(0.0, 0.0, h), b + v(0.0, 0.0, h));
        let m = (a + b) / 2.0 + v(sag, 0.0, 0.0);
        ops.push(add(tapered(&[a, (a + m) / 2.0, m, (m + b) / 2.0, b], &[1.7, 0.85, 0.62, 0.85, 1.9], 6), 1.0));
    }
    for (x, yy, zz, ln) in [
        (-15.2, -8.0, 5.4, 3.4),
        (-13.0, -13.6, 4.4, 2.6),
        (17.4, -2.6, 12.8, 4.2),
        (16.0, -6.4, 17.2, 4.6),
        (13.0, -7.8, 16.2, 3.6),
        (15.6, -0.8, 8.0, 4.0),
    ] {
        let q = p(x, yy, zz);
        ops.push(add(tapered(&[q, q - v(0.0, 0.0, ln * 0.45), q - v(0.0, 0.0, ln * 0.8)], &[1.2, 0.62, 0.55], 6), 0.8));
        ops.push(add(Ellipsoid(q - v(0.0, 0.0, ln * 0.95), v(0.85, 0.85, 1.15), M3::ID), 0.4));
    }
    f.apply_ops(&ops);
    // blisters, craters
    let mut rng = Rng::new(SEED);
    for i in 0..46 {
        let a = rng.uniform(0.0, 2.0 * PI);
        let o = if i % 4 != 0 { p(0.0, 5.0, 6.0) } else { p(-13.4, 11.4, 3.0) };
        let dd = v(a.cos(), a.sin(), rng.uniform(-0.15, 0.9)).unit();
        let Some(tp) = f.surface_point(o, dd, if i % 4 != 0 { 16.0 } else { 7.5 }) else {
            continue;
        };
        if tp[2] < h + 1.6 {
            continue;
        }
        let mut rr = rng.uniform(0.45, 1.25);
        if i % 5 == 0 {
            rr = rr.max(0.95);
            f.add(Ring(tp - dd * 0.1, dd.unit(), rr, 0.46), 0.5);
            f.sub(Ellipsoid(tp + dd * 0.3, V3::splat(rr * 0.75), M3::ID), 0.25);
        } else {
            f.add(Sphere(tp - dd * rr * 0.35, rr), 0.4);
        }
    }
    for _ in 0..18 {
        // bubbles in the slick
        let (a, rr) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(11.0, 17.0));
        if let Some(tp) = f.surface_point(p(rr * a.cos(), rr * a.sin(), 0.2), v(0.0, 0.0, 1.0), 6.0) {
            f.add(Sphere(tp, rng.uniform(0.4, 0.85)), 0.25);
        }
    }
    let tp = f.surface_point(p(2.2, 0.5, 22.0), v(0.0, 0.0, 1.0), 8.0);
    let top = tp.map_or(25.0, |q| q[2] - h);
    f.map(|p, d| d.max((h - 0.5 - p[2]).max(p[0].hypot(p[1]) - (r_top - 0.3))));
    let slime = f.to_solid()?;
    // the victim and gear, on a finer grid
    let mut g = Field::new(v(-20.5, -23.4, h - 0.4), v(21.5, -4.5, h + 18.0), cfg.vox(0.115));
    g.apply_ops(&skeleton(cfg, h));
    if cfg.fdm {
        g.map(|_, d| d - 0.12);
    }
    g.add(Ellipsoid(p(1.0, -10.6, 1.6), v(4.6, 3.6, 2.0), M3::ID), 0.8); // slime closing over the ribs
    for (aa, bb) in [(v(-1.4, -9.4, 2.5), v(-1.6, -12.4, 7.2)), (v(3.6, -9.6, 2.4), v(3.4, -13.2, 7.4))] {
        g.add(
            tapered(
                &[(aa + v(0.0, 0.0, h)), ((aa + v(0.0, 0.0, h)) + (bb + v(0.0, 0.0, h))) / 2.0 + v(0.0, 0.3, 0.0), (bb + v(0.0, 0.0, h))],
                &[1.3, 0.65, 0.8],
                6,
            ),
            0.5,
        );
    }
    let out = v(0.45, -0.72, 0.62).unit();
    let right = v(0.0, 0.0, 1.0).cross(out).unit();
    g.add(shield(cfg, p(14.6, -11.4, 3.9), M3([right, out.cross(right), out]), SEED + 4), 0.1);
    // sword, point down
    let sb = p(-3.6, -20.4, 0.3);
    let sd = v(-0.16, 0.05, 1.0).unit();
    let sf = sd.cross(v(0.2, 1.0, 0.0)).unit();
    let sm = M3([sf, sd.cross(sf), sd]);
    let nb = Noise3::new(0.9, SEED + 6);
    let th = cfg.pick(0.42, 0.58);
    let blade = |p: V3| {
        let V3([u, vv, ww]) = sm.inv(p - sb);
        let e = (nb.at(p) * 1.5 - 0.1).clamp(0.0, 1.0) * ((8.0 - ww) / 3.0).clamp(0.0, 1.0);
        let full = if ww > 2.0 { 0.14 * (-(u / 0.24).powi(2)).exp() } else { 0.0 };
        smax(u.abs() - 1.0 + 0.55 * e, (vv.abs() - th * (1.0 - 0.3 * u.abs()) + full).max((-ww - 0.5).max(ww - 9.0)), 0.1) * 0.8
    };
    g.add(Func(blade, sb - v(4.0, 3.0, 1.0), sb + v(4.0, 3.0, 10.5)), 0.05);
    let g0 = sb + sd * 9.0;
    g.add(tapered(&[g0 - sf * 2.3 - sd * 0.4, g0, g0 + sf * 2.3 - sd * 0.4], &[0.62, 0.56, 0.62], 6), 0.06);
    g.add(Tube::new(&[g0, g0 + sd * 3.0], &[0.5, 0.45], false), 0.05);
    for j in 0..5 {
        g.add(Ring(g0 + sd * (0.6 + 0.5 * j as f64), sd.unit(), 0.42, 0.2), 0.04);
    }
    g.add(Sphere(g0 + sd * 3.4, 0.85), 0.05);
    g.add(Ellipsoid(sb + v(0.0, 0.0, 0.3), v(2.6, 2.0, 1.1), M3::ID), 0.6);
    // dented helmet with a nose guard, on its side
    let hc = p(9.0, -19.0, 1.9);
    let hm = rot(24.0, -28.0, 35.0);
    let l = |x: f64, yy: f64, zz: f64| hc + hm * v(x, yy, zz);
    g.add(Ellipsoid(l(0.0, 0.0, 0.2), v(2.0, 2.3, 2.1), hm), 0.0);
    g.sub(Ellipsoid(l(0.0, -0.3, -1.6), v(1.55, 1.8, 1.5), hm), 0.12);
    g.sub(Ellipsoid(l(1.4, -0.6, 2.2), v(1.2, 1.2, 0.7), hm), 0.4);
    g.add(Ring(l(0.0, 0.0, -0.5), (hm * UP).unit(), 2.12, 0.42), 0.12);
    g.add(tapered(&[l(0.0, -2.1, 0.6), l(0.0, -2.5, -0.6), l(0.0, -2.45, -1.7)], &[0.42, 0.45, 0.42], 6), 0.1);
    g.add(tapered(&[l(0.0, -2.0, 1.1), l(0.0, 0.0, 2.45), l(0.0, 2.1, 0.9)], &[0.35, 0.38, 0.35], 6), 0.12);
    g.map(|p, d| d.max(h - 0.3 - p[2]));
    let base = textured_base(d, Style::Flagstone, SEED, cfg)?;
    // acid-eaten pits
    let mut pits = Field::new(v(-r_top, -r_top, h - 0.35), v(r_top, r_top, h + 1.2), cfg.vox(0.16));
    for (x, yy, a, s) in
        [(-17.5, -12.5, 0.0, 1.0), (19.4, 4.0, 40.0, 1.1), (11.5, 18.2, 70.0, 1.0), (-3.0, 21.2, 15.0, 0.9), (-20.6, 2.6, 80.0, 0.9)]
    {
        pits.add(Ellipsoid(p(x, yy, 0.45), v(1.9, 1.3, 0.75) * s, rot(0.0, 0.0, a)), 0.3);
        for j in 0..3 {
            pits.add(
                Ellipsoid(
                    p(x + 1.6 * (a + 2.0 * j as f64).cos(), yy + 1.6 * (a + 2.0 * j as f64).sin(), 0.45),
                    v(0.8, 0.7, 0.6) * s,
                    M3::ID,
                ),
                0.3,
            );
        }
    }
    let m = base.difference(&pits.to_solid()?).union(&slime).union(&g.to_solid()?);
    Ok(Built { info: vec![("head_top", top)], ..largest(m).into() })
}

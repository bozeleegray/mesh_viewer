//! Rokurokubi, Medium, 25 mm base: the long-necked woman of Japanese folklore, an ordinary woman by day
//! whose neck stretches out while she sleeps, so her head can wander the house and lap the oil from the lamps.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{linspace, rot, v, M3, V3};
use crate::kits::monster::num::{arange, arclen, cumsum, interp3, FieldExt};
use crate::kits::place::Local;
use crate::kits::undead::spline;
use crate::noise::Noise2;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Displace, Ellipsoid, Field, Func, Op, Prim, Sphere, Tube};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

const DIAM: f64 = 25.0;
const BODY: [f64; 2] = [-2.3, 2.3];
const LAMP: [f64; 2] = [5.3, -6.0];
const LAMP_H: f64 = 7.4;

/// Upright elliptic drum in the frame L: centre c, radii (rx, ry), half height; fn(angle, z) adds relief.
fn cyl(l: &Local, c: V3, radii: [f64; 2], half: f64, rnd: f64, relief: impl Fn(f64, f64) -> f64 + Send + Sync + 'static) -> impl Prim {
    let (l, s) = (*l, l.s);
    let ext = radii[0].hypot(radii[1]) * s + 0.4;
    let f = move |p: V3| {
        let q = l.r.inv(p - l.c) / s - c;
        let d = ((q[0] / radii[0]).hypot(q[1] / radii[1]) - 1.0) * radii[0].min(radii[1]) + relief(q[0].atan2(-q[1]), q[2]);
        let (a, b) = (d + rnd, q[2].abs() - half + rnd);
        (a.max(b).min(0.0) + a.max(0.0).hypot(b.max(0.0)) - rnd) * s
    };
    let r = v(ext, ext, ext + half * s);
    Func(f, l.at(c) - r, l.at(c) + r)
}

/// Slim hand: wrist, finger direction, palm normal; side puts the thumb on +/- the cross axis.
fn hand(cfg: &Cfg, o: &mut Vec<Op>, wrist: V3, along: V3, palm: V3, s: f64, curl: f64, side: f64) {
    let a = along / along.len();
    let n = palm;
    let mut n = n - a * n.dot(a);
    n = n / n.len();
    let c = a.cross(n) * side;
    let r = M3([c, n, a]);
    o.push(add(Ellipsoid(wrist + a * 0.65 * s, v(0.72, 0.42, 0.95) * s, r), 0.25));
    for (_, (off, ln)) in [(-0.55, 1.05), (-0.18, 1.3), (0.2, 1.35), (0.56, 1.15)].into_iter().enumerate() {
        let k = wrist + a * 1.25 * s + c * off * s;
        let m = k + a * ln * 0.55 * s + n * curl * 0.4 * s + c * off * 0.12;
        let t = m + a * ln * 0.5 * s + n * curl * 1.1 * s;
        o.push(add(Cone(k, m, cfg.r_feature(0.3 * s), cfg.r_feature(0.28 * s)), 0.08));
        o.push(add(Cone(m, t, cfg.r_feature(0.28 * s), cfg.r_feature(0.24 * s)), 0.05));
    }
    let k = wrist + a * 0.5 * s + c * 0.6 * s;
    o.push(add(Cone(k, k + (a * 0.75 + c * 0.45 + n * 0.3) * s, cfg.r_feature(0.32 * s), cfg.r_feature(0.27 * s)), 0.12));
}

/// Hanging cloth between two edge lines: n round-edged pleats, alternate ones pushed out by wave.
fn panel(o: &mut Vec<Op>, top: &[V3; 2], bot: &[V3; 2], n: usize, r0: f64, r1: f64, k: f64, wave: f64, nrm: V3) {
    for i in 0..n {
        let t = i as f64 / (n as f64 - 1.0);
        let w = nrm * wave * (if i % 2 != 0 { 1.0 } else { -1.0 });
        o.push(add(Cone(top[0] + (top[1] - top[0]) * t, bot[0] + (bot[1] - bot[0]) * t + w, r0, r1), k));
    }
}

/// Kimono, sash, collar and arms; returns (ops for the cloth, ops added after the blossoms).
fn body(cfg: &Cfg, l: &Local) -> [Vec<Op>; 2] {
    let mut o = Vec::new();
    // legs folded under her, the cloth stretched over thighs and knees
    o.push(add(l.ell([0.0, 1.5, 2.2], [2.9, 2.7, 1.5]), 0.3));
    for sx in [-1.0, 1.0] {
        o.push(add(l.cone([sx * 1.25, 0.8, 3.7], [sx * 1.55, -4.0, 2.75], 1.95, 1.5), 0.6));
        o.push(add(l.cone([sx * 1.75, -4.0, 1.7], [sx * 1.9, 1.8, 1.7], 1.0, 1.2), 0.6));
        o.push(add(l.ell_r([sx * 0.85, 4.3, 1.55], [0.62, 1.25, 0.6], rot(-8.0, 0.0, sx * -10.0)), 0.12)); // tabi soles
        o.push(sub(l.cone([sx * 0.85 - sx * 0.12, 5.7, 1.5], [sx * 0.85 - sx * 0.1, 5.0, 2.0], 0.1, 0.1), 0.05));
    }
    o.push(add(l.ell([0.0, -2.9, 2.5], [1.6, 2.2, 1.7]), 0.7)); // cloth drawn between the knees

    // hem: overlapping front edge lying across the lap and spilling off the cushion
    o.push(add(l.ell_r([-2.4, -3.6, 1.2], [1.6, 2.2, 0.55], rot(0.0, 0.0, 25.0)), 0.5));
    o.push(add(l.ell_r([2.9, -1.6, 1.2], [1.5, 2.6, 0.5], rot(0.0, 0.0, -12.0)), 0.5));
    // torso
    o.push(add(l.ell([0.0, 0.9, 5.0], [2.65, 2.2, 2.1]), 0.6));
    o.push(add(l.cone([0.0, 0.7, 6.0], [0.0, 0.65, 9.4], 1.85, 1.75), 0.5));
    o.push(add(l.ell([0.0, 0.35, 9.9], [2.25, 1.65, 1.75]), 0.5));
    for sx in [-1.0, 1.0] {
        o.push(add(l.cone([sx * 0.7, 0.8, 11.5], [sx * 2.05, 0.8, 10.7], 0.75, 1.0), 0.7));
    }
    // pull folds: from hip to knee, across the lap, and off the bust
    for sx in [-1.0, 1.0] {
        for (x0, x1, z0, z1, r) in [(1.9, 2.9, 5.0, 2.2, 0.16), (2.7, 3.1, 4.0, 1.5, 0.15), (0.9, 1.9, 5.6, 4.1, 0.13)] {
            let c = spline(
                &[l.p(sx * x0, -0.4, z0), l.p(sx * (x0 + x1) / 2.0 + sx * 0.35, -2.4, (z0 + z1) / 2.0 + 0.25), l.p(sx * x1, -4.6, z1)],
                6,
            );
            o.push(sub(Tube::new(&c, &vec![r * 1.4; c.len()], false), 0.35));
        }
    }
    let c = spline(&[l.p(0.9, -1.2, 5.75), l.p(0.1, -3.2, 5.0), l.p(-0.5, -4.9, 3.2), l.p(-0.6, -5.2, 1.3)], 6);
    o.push(add(Tube::new(&c, &vec![0.42; c.len()], false), 0.45)); // the overlapped edge, with a crease beside it
    o.push(sub(Tube::new(&c.iter().copied().map(|q| q + l.r * v(0.5, 0.0, 0.12)).collect::<Vec<_>>(), &vec![0.2; c.len()], false), 0.15));
    // sleeves: arm, then the long bag hanging from it
    let mut late = Vec::new();
    let sr = l.p(-2.3, 0.7, 10.6);
    let er = l.p(-3.5, -0.4, 7.3);
    let wr = l.p(-1.7, -3.0, 5.75);
    let sl = l.p(2.3, 0.7, 10.6);
    let el = l.p(3.9, -0.6, 7.7);
    let wl = l.p(3.0, -3.3, 9.0);
    for (a, b, c) in [(sr, er, wr), (sl, el, wl)] {
        late.push(add(Cone(a, b, 1.1, 0.95), 0.45));
        late.push(add(Cone(b, b + (c - b) * 0.82, 0.95, 0.95), 0.3));
    }
    let out = l.r * v(1.0, 0.0, 0.0);
    panel(&mut late, &[er, er + (wr - er) * 0.72], &[l.p(-3.7, 2.3, 1.5), l.p(-3.5, -3.3, 1.6)], 7, 0.7, 0.85, 0.35, 0.2, out);
    panel(&mut late, &[el, el + (wl - el) * 0.8], &[l.p(3.8, 2.2, 1.6), l.p(3.7, -3.5, 1.9)], 7, 0.7, 0.85, 0.35, 0.2, out);
    for (b, c) in [(er, wr), (el, wl)] {
        // open cuff
        let ax = (c - b) / (c - b).len();
        late.push(sub(Cone(b + (c - b) * 0.97, c + ax * 0.6, 0.55, 0.55), 0.1));
        late.push(add(Cone(b + (c - b) * 0.5, c, 0.42, 0.38), 0.05));
    }
    let fwd = l.r * v(0.0, -1.0, 0.0);
    hand(cfg, &mut late, wr, fwd * 1.0 + l.r * v(0.45, 0.0, -0.35), v(0.0, 0.0, -1.0), 0.92, 0.25, -1.0);
    // sash: diaper pattern, cord with a knot, drum bow
    let lozenge = |a: f64, z: f64| {
        let (u, vv) = (a * 3.82 + z * 2.3, a * 3.82 - z * 2.3);
        let g = u.sin().abs().min(vv.sin().abs());
        0.13 * f64::clamp(1.0 - g / 0.42, 0.0, 1.0)
    };
    late.push(add(cyl(l, v(0.0, 0.62, 7.35), [2.3, 1.95], 1.3, 0.2, lozenge), 0.03));
    late.push(add(cyl(l, v(0.0, 0.62, 7.35), [2.45, 2.1], 0.3, 0.25, |_, _| 0.0), 0.04));
    late.push(add(cyl(l, v(0.0, 0.62, 8.65), [2.3, 1.95], 0.32, 0.25, |_, _| 0.0), 0.06)); // scarf along the top edge
    for sx in [-1.0, 1.0] {
        late.push(add(l.ell_r([sx * 0.38, -1.52, 7.35], [0.42, 0.3, 0.3], rot(0.0, sx * 20.0, 0.0)), 0.05));
    }
    late.push(add(l.cuboid([0.0, 3.1, 7.7], [1.85, 0.85, 1.6], 0.6), 0.12));
    late.push(sub(l.cuboid([0.0, 4.05, 6.75], [2.2, 0.35, 0.12], 0.05), 0.08));
    late.push(add(l.cuboid([0.0, 3.1, 5.75], [1.45, 0.6, 0.75], 0.25), 0.12));
    blossom(&mut late, l.p(0.0, 3.93, 8.05), l.r * v(0.0, 1.0, 0.0), 0.95, 0.5);
    // bare chest and nape in the opening, then the crossed collar bands, set back from the nape
    late.push(add(l.cone([0.0, 0.7, 10.6], [0.0, 0.85, 12.6], 1.15, 0.85), 0.25));
    for (sx, lift) in [(1.0, 0.0), (-1.0, 0.14)] {
        // her left side over her right
        let c = spline(
            &[
                l.p(0.0, 2.2, 11.75),
                l.p(sx * 1.15, 1.75, 11.95),
                l.p(sx * 1.35, 0.4, 11.65),
                l.p(sx * 0.75, -0.95 - lift, 10.4),
                l.p(-sx * 0.35, -1.45 - lift, 9.2),
            ],
            8,
        );
        late.push(add(Tube::new(&c, &vec![cfg.r_feature(0.36); c.len()], false), 0.08));
        let c2 = c.iter().copied().map(|p| p + l.r * v(sx * 0.42, 0.0, -0.5)).collect::<Vec<_>>();
        late.push(add(Tube::new(&c2, &vec![cfg.r_feature(0.36); c.len()], false), 0.06));
    }
    // open folding fan held up before her chest
    let tip = wl + l.r * v(-0.15, -0.55, 0.45);
    hand(cfg, &mut late, wl, l.r * v(-0.35, -0.75, 0.55), l.r * v(-1.0, 0.1, 0.2), 0.92, 0.75, -1.0);
    let f = Local::new(tip + l.r * v(-0.6, -0.6, 0.1), l.r * rot(-14.0, -12.0, -14.0), 1.0);
    late.push(add(fan(cfg, &f, 3.2), 0.02));
    [o, late]
}

/// Open fan in the local xz plane, pivot at the origin: pleated leaf, bare sticks below.
fn fan(cfg: &Cfg, ff: &Local, rad: f64) -> Box<dyn Prim> {
    let th = cfg.fdm_min(0.72, 1.0) / 2.0;
    let f = {
        let ff = ff.clone();
        move |p: V3| {
            let (dx, dy, dz) = (p[0] - ff.c[0], p[1] - ff.c[1], p[2] - ff.c[2]);
            let x = ff.r.0[0][0] * dx + ff.r.0[0][1] * dy + ff.r.0[0][2] * dz;
            let y = ff.r.0[1][0] * dx + ff.r.0[1][1] * dy + ff.r.0[1][2] * dz;
            let z = ff.r.0[2][0] * dx + ff.r.0[2][1] * dy + ff.r.0[2][2] * dz;
            let (r, a) = ((x * x + z * z).sqrt(), x.atan2(z));
            let fold = 0.17 * (a * 13.0).sin() * ((r - 1.0) / 1.0).clamp(0.0, 1.0);
            let d = ((y - fold).abs() - th).max(r - rad).max((a.abs() - 1.12) * r.max(0.35));
            let step = if r > 1.65 { 0.0 } else { 0.12 };
            (d + step) * 0.9
        }
    };
    Box::new(Func(f, ff.c - V3::splat(rad) - V3::splat(0.6), ff.c + V3::splat(rad) + V3::splat(0.6)))
}

/// Combed strands: ridges running from the pole `axis` of the head frame, around it.
fn comb(prim: impl Prim + 'static, l: &Local, axis: V3, n: f64, amp: f64) -> impl Prim {
    let u = axis.cross(v(1.0, 0.0, 0.0)).unit();
    let (c, uu, vv) = (l.c, l.r * u, l.r * axis.cross(u));
    let f = move |p: V3| {
        let (a, b) = ((p - c).dot(vv), (p - c).dot(uu));
        let fade = (a.hypot(b) * 6.28 / n / 0.35 - 0.5).clamp(0.0, 1.0); // no strands finer than they can print
        amp * (n * a.atan2(b)).sin() * fade
    };
    Displace(prim, f, amp)
}

fn head(cfg: &Cfg, l: &Local, o: &mut Vec<Op>) {
    // face
    o.push(add(l.ell([0.0, 0.3, 0.6], [1.7, 1.9, 1.75]), 0.2));
    o.push(add(l.ell([0.0, -0.5, -0.35], [1.42, 1.5, 1.85]), 0.4));
    o.push(add(l.ell([0.0, -1.25, -1.75], [0.6, 0.55, 0.45]), 0.4));
    for sx in [-1.0, 1.0] {
        o.push(add(l.ell([sx * 0.72, -1.3, -0.65], [0.55, 0.5, 0.55]), 0.35));
        o.push(sub(l.ell_r([sx * 0.7, -2.05, 0.12], [0.55, 0.32, 0.26], rot(0.0, sx * -12.0, 0.0)), 0.18));
        o.push(add(l.ell_r([sx * 0.68, -1.6, 0.08], [0.46, 0.33, 0.24], rot(0.0, sx * -12.0, sx * 12.0)), 0.02));
        let lid = [(0.22, -1.86, 0.12), (0.62, -1.95, 0.35), (1.18, -1.6, 0.42)]
            .into_iter()
            .map(|(x, y, z)| l.p(sx * x, y, z))
            .collect::<Vec<_>>();
        o.push(add(Tube::new(&spline(&lid, 4), &vec![0.13 * l.s; spline(&lid, 4).len()], false), 0.05));
        o.push(sub(l.cone([sx * 0.35, -2.05, 0.04], [sx * 1.02, -1.86, 0.14], 0.07, 0.07), 0.03)); // slit of the eye
        o.push(add(l.ell_r([sx * 0.62, -1.7, 1.02], [0.36, 0.2, 0.17], rot(0.0, sx * -14.0, 0.0)), 0.08));
        // smudged brow
    }
    o.push(add(l.cone([0.0, -1.72, 0.35], [0.0, -2.12, -0.45], 0.2, 0.26), 0.2));
    for sx in [-1.0, 1.0] {
        o.push(add(l.sphere([sx * 0.2, -1.98, -0.5], 0.17), 0.08));
    }
    // mouth, open in a sly smile
    o.push(sub(l.ell([0.0, -1.95, -1.1], [0.55, 0.5, 0.24]), 0.08));
    let up = spline(
        &[v(-0.72, -1.55, -0.92), v(-0.25, -1.96, -0.9), v(0.0, -2.0, -0.95), v(0.25, -1.96, -0.9), v(0.72, -1.55, -0.92)]
            .into_iter()
            .map(|vv| l.at(vv))
            .collect::<Vec<_>>(),
        4,
    );
    o.push(add(Tube::new(&up, &vec![0.13 * l.s; up.len()], false), 0.05));
    let lo = spline(
        &[v(-0.68, -1.55, -0.98), v(-0.3, -1.85, -1.35), v(0.3, -1.85, -1.35), v(0.68, -1.55, -0.98)]
            .into_iter()
            .map(|vv| l.at(vv))
            .collect::<Vec<_>>(),
        4,
    );
    o.push(add(Tube::new(&lo, &vec![0.14 * l.s; lo.len()], false), 0.05));
    // shimada: front roll, side wings, nape loop, topknot
    let ax = v(0.0, 0.55, 0.83);
    o.push(add(comb(l.ell([0.0, 0.75, 1.3], [2.15, 2.0, 1.75]), l, ax, 26.0, 0.09), 0.05));
    o.push(add(comb(l.ell_r([0.0, -0.65, 1.95], [1.65, 0.95, 0.85], rot(20.0, 0.0, 0.0)), l, ax, 26.0, 0.08), 0.12));
    for sx in [-1.0, 1.0] {
        o.push(add(comb(l.ell_r([sx * 1.75, 0.25, 0.05], [0.75, 1.25, 1.25], rot(0.0, sx * -14.0, 0.0)), l, ax, 26.0, 0.08), 0.15));
    }
    o.push(add(comb(l.ell([0.0, 2.2, -0.3], [1.15, 1.1, 0.95]), l, ax, 26.0, 0.08), 0.2));
    o.push(add(l.cone([0.0, 0.9, 2.7], [0.0, 0.8, 3.3], 0.75, 0.75), 0.12));
    let knot = l.ell_r([0.0, 0.85, 3.65], [0.95, 1.75, 0.72], rot(-8.0, 0.0, 0.0));
    o.push(add(comb(knot, &Local::new(l.p(0.0, 0.85, 3.65), l.r, 1.0), v(0.0, 1.0, 0.0), 12.0, 0.07), 0.08));
    o.push(add(l.ell([0.0, 0.85, 3.65], [1.14, 0.42, 0.9]), 0.04)); // paper tie
    o.push(add(l.cuboid_r([0.0, -0.55, 2.95], [1.0, 0.24f64.max(cfg.r_feature(0.3) / l.s), 0.5], 0.2, rot(-24.0, 0.0, 0.0)), 0.05)); // comb
    for sx in [-1.0, 1.0] {
        for (dz, ln) in [(0.0, 2.5), (0.75, 2.2)] {
            let (a, b) = (l.p(sx * 0.8, 0.55, 2.45 + dz * 0.6), l.p(sx * (0.6 + ln), 0.15, 2.75 + dz * 1.5));
            o.push(add(Cone(a, b, cfg.r_feature(0.32), cfg.r_feature(0.32)), 0.05));
            o.push(add(Sphere(b, 0.46), 0.05));
        }
    }
    for i in 0..5 {
        // flower on her left temple
        let t = 2.0 * PI * i as f64 / 5.0;
        o.push(add(l.sphere([1.75, -0.95 + 0.38 * t.cos(), 1.6 + 0.38 * t.sin()], 0.3), 0.03));
    }
    o.push(add(l.sphere([1.98, -0.98, 1.6], 0.24), 0.02));
}

/// Five-petalled plum blossom in low relief at surface point p with normal n.
fn blossom(o: &mut Vec<Op>, p: V3, n: V3, r: f64, petal: f64) {
    let n = n / n.len();
    let mut u = n.cross(v(0.3, 0.1, 1.0));
    u = u / u.len();
    let vv = n.cross(u);
    for i in 0..5 {
        let t = 2.0 * PI * i as f64 / 5.0;
        o.push(add(Sphere(p + (u * t.cos() + vv * t.sin()) * r * 0.62 - n * (petal - 0.13), petal), 0.02));
    }
    o.push(sub(Sphere(p + n * 0.22, 0.24), 0.03));
}

/// Blossoms on the lap, thighs and hips, spaced apart, each on the surface along its own ray.
fn scatter(f: &Field, l: &Local, o: &mut Vec<Op>) {
    for (q, d) in [
        (v(-1.4, -1.6, 3.4), v(-0.2, 0.0, 1.0)),
        (v(1.5, -3.2, 3.0), v(0.1, -0.1, 1.0)),
        (v(-1.7, -3.7, 2.8), v(-0.3, -1.0, 0.5)),
        (v(1.7, -3.8, 2.4), v(0.2, -1.0, 0.0)),
        (v(-0.4, 1.4, 4.6), v(-0.6, 1.0, 0.1)),
        (v(1.4, 1.2, 4.2), v(0.8, 1.0, 0.0)),
        (v(1.2, 0.6, 10.4), v(0.6, 1.0, 0.1)),
        (v(-1.2, 0.6, 10.2), v(-0.6, 1.0, 0.1)),
        (v(0.0, 1.6, 2.6), v(1.0, 0.7, -0.1)),
        (v(0.0, 1.6, 2.6), v(-1.0, 0.7, -0.1)),
    ] {
        let dd = l.r * d;
        let Some(p) = f.surface_point(l.at(q), dd, 8.0) else {
            continue;
        };
        let e = 0.12;
        blossom(o, p, f.grad(p, e), 0.62, 0.37);
    }
}

fn props(cfg: &Cfg, h: f64, o: &mut Vec<Op>) {
    // cushion
    let c = Local::new(v(BODY[0], BODY[1] - 0.2, h), rot(0.0, 0.0, 8.0), 1.0);
    o.push(add(c.cuboid([0.0, 0.0, 0.55], [4.6, 5.0, 0.62], 0.55), 0.0));
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            o.push(add(c.cone([sx * 4.35, sy * 4.75, 0.55], [sx * 4.9, sy * 5.25, 0.35], 0.42, 0.5), 0.1));
        }
    }
    // lantern: foot, posts, paper panels behind a lattice, open top with the oil dish
    let a = Local::new(v(LAMP[0], LAMP[1], h), M3::ID, 1.0);
    let b = 1.75;
    let hh = LAMP_H;
    o.push(add(a.cuboid([0.0, 0.0, 0.45], [2.15, 2.15, 0.5], 0.15), 0.0));
    o.push(add(a.cuboid([0.0, 0.0, (hh + 0.9) / 2.0 + 0.2], [b - 0.22, b - 0.22, (hh - 0.9) / 2.0 - 0.1], 0.1), 0.0));
    let pr = cfg.fdm_min(0.62, 1.0) / 2.0;
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            o.push(add(a.cuboid([sx * b, sy * b, hh / 2.0], [0.4, 0.4, hh / 2.0 + 0.15], 0.08), 0.0));
        }
    }
    for z in [1.6, hh - 0.35] {
        o.push(add(a.cuboid([0.0, 0.0, z], [b + 0.12, b + 0.12, 0.36], 0.08), 0.0));
    }
    for z in [3.45, 5.55] {
        o.push(add(a.cuboid([0.0, 0.0, z], [b - 0.02, b - 0.02, pr], 0.05), 0.0));
    }
    o.push(add(a.cuboid([0.0, 0.0, hh / 2.0], [pr, b - 0.02, hh / 2.0 - 0.4], 0.05), 0.0));
    o.push(add(a.cuboid([0.0, 0.0, hh / 2.0], [b - 0.02, pr, hh / 2.0 - 0.4], 0.05), 0.0));
    o.push(sub(a.cone([0.0, 0.0, hh + 0.9], [0.0, 0.0, hh + 1.0], 1.5, 1.5), 0.05)); // oil dish sunk in the open top

    // sake flask and cup
    let s = Local::new(v(-6.2, -6.3, h), M3::ID, 1.0);
    o.push(add(s.ell([0.0, 0.0, 1.15], [1.15, 1.15, 1.3]), 0.0));
    o.push(add(s.cone([0.0, 0.0, 2.0], [0.0, 0.0, 3.0], 0.62, 0.5), 0.5));
    o.push(add(s.cone([0.0, 0.0, 3.15], [0.0, 0.0, 3.25], 0.72, 0.72), 0.12));
    o.push(sub(s.cone([0.0, 0.0, 3.7], [0.0, 0.0, 3.9], 0.4, 0.4), 0.05));
    let k = Local::new(v(-3.6, -8.4, h), M3::ID, 1.0);
    o.push(add(k.cone([0.0, 0.0, 0.2], [0.0, 0.0, 0.45], 0.55, 0.85), 0.1));
    o.push(sub(k.sphere([0.0, 0.0, 1.35], 0.68), 0.05));
    // box pillow: a flared lacquer stand under a tied roll
    let p = Local::new(v(6.3, 5.2, h), rot(0.0, 0.0, -38.0), 1.0);
    for i in 0..16 {
        let t = i as f64 / 15.0;
        o.push(add(p.cuboid([0.0, 0.0, 0.3 + 1.6 * t], [1.9 - 0.5 * t, 1.05 - 0.25 * t, 0.3], 0.1), 0.0));
    }
    o.push(add(p.cone([-1.35, 0.0, 2.6], [1.35, 0.0, 2.6], 0.85, 0.85), 0.05));
    for x in [-1.45, 1.45] {
        o.push(add(p.cone([x, 0.0, 2.6], [x * 1.32, 0.0, 2.6], 0.45, 0.6), 0.1));
    }
}

/// Two mats meeting under her: woven rush ribs, cloth borders, a gap between.
fn tatami(cfg: &Cfg, d: f64, seed: u64) -> Result<Manifold> {
    let (_, h, r_top) = base_dims(d);
    let rp = r_top - 0.15;
    let mut f = Field::new(v(-rp - 0.3, -rp - 0.3, h - 0.6), v(rp + 0.3, rp + 0.3, h + 0.7), cfg.vox(0.11));
    let (c, s) = (14.0f64.to_radians().cos(), 14.0f64.to_radians().sin());
    let nz = Noise2::new(1.4, seed);
    f.map(|p, _| {
        let (x, y) = (p[0] * c + p[1] * s, -p[0] * s + p[1] * c);
        let e = (x - 1.6).abs(); // from the joint
        let mut hf = if e < 1.35 {
            0.36 + 0.07 * f64::from((2.0 * PI * y / 1.5).cos() * (PI * (e - 0.7) / 0.9).cos() > 0.35)
        } else {
            0.22 + 0.09 * (PI * y / 0.62).sin().abs() + 0.03 * (PI * (y / 0.62).floor() + PI * x / 0.9).cos()
        };
        hf += 0.03 * nz.at(p[0], p[1]) - 0.4 * (1.0 - e / 0.2).clamp(0.0, 1.0);
        let r = p[0].hypot(p[1]);
        let top = h - 0.15 + (hf + 0.15) * ((rp - r) / 0.7).clamp(0.0, 1.0);
        (p[2] - top).max(h - 0.5 - p[2]).max(r - rp)
    });
    Ok(bevel_base(d, cfg).union(&f.to_solid()?))
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1212;
    let d = DIAM;
    let (_, h, r_top) = base_dims(d);
    let l = Local::new(v(BODY[0], BODY[1], h + 0.55), rot(0.0, 0.0, 8.0), 1.0);
    let hl = Local::new(v(4.7, -2.6, h + 14.4), rot(12.0, 0.0, 6.0), 1.12);
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, h + 28.5), cfg.vox(0.09));
    let [cloth, late] = body(cfg, &l);
    f.apply_ops(&cloth);
    let mut o = Vec::new();
    scatter(&f, &l, &mut o);
    o.extend(late);
    // the neck: out of the collar, up, over, down behind the head and up into it
    let ctrl = vec![
        l.p(0.0, 0.75, 11.2),
        l.p(0.0, 0.8, 13.0),
        v(-4.0, 3.6, h + 16.6),
        v(-5.3, 3.9, h + 20.2),
        v(-3.6, 3.6, h + 24.0),
        v(0.4, 3.2, h + 25.6),
        v(4.2, 3.2, h + 24.0),
        v(5.4, 3.9, h + 20.4),
        v(6.7, 3.8, h + 16.6),
        v(5.8, 1.5, h + 12.7),
        hl.p(0.0, 0.3, -2.1),
        hl.p(0.0, 0.2, -0.6),
    ];
    let neck = spline(&ctrl, 30);
    let seg = arclen(&neck);
    let fine = arange(0.0, seg[seg.len() - 1], 0.16).collect::<Vec<_>>();
    let pts: Vec<V3> = fine.iter().map(|&s| interp3(s, &seg, &neck)).collect();
    let rings = cumsum(&Rng::new(seed).uniforms(1.1, 2.9, 40));
    let rad: Vec<f64> = fine
        .iter()
        .map(|&s| {
            let u = s / fine[fine.len() - 1];
            let near = rings.iter().map(|r| (s - r).abs()).fold(f64::INFINITY, f64::min);
            let crease = 0.03 * (-(near / 0.16).powi(2)).exp(); // fine creases round it
            0.94 - 0.16 * (PI * u).sin().powi(2) + 0.25 * (-(u / 0.06).powi(2)).exp() - crease
        })
        .collect();
    o.push(add(Tube::new(&pts, &rad, false), 0.2));
    head(cfg, &hl, &mut o);
    props(cfg, h, &mut o);
    // tongue, from the mouth down into the oil
    let dish = v(LAMP[0], LAMP[1], h + LAMP_H - 0.6);
    let m = hl.p(0.0, -1.5, -1.15);
    let tg =
        spline(&[m, hl.p(0.02, -2.5, -1.25), hl.p(0.1, -3.05, -2.2), (dish + hl.p(0.1, -3.0, -2.6)) / 2.0 + v(-0.15, 0.1, 0.0), dish], 6);
    let side = hl.r * v(0.25, 0.0, 0.0); // two rolls side by side: a flat tongue with a groove down the middle
    for sx in [-1.0, 1.0] {
        o.push(add(
            Tube::new(
                &tg.iter().copied().map(|q| q + side * sx).collect::<Vec<_>>(),
                &linspace(0.42, 0.36, tg.len()).collect::<Vec<_>>(),
                false,
            ),
            0.05,
        ));
    }
    f.apply_ops(&o);
    if cfg.fdm {
        f.map(|_, d| d - 0.12); // everything 0.24 mm thicker for a 0.4 mm nozzle
    }
    f.map(|p, d| d.max(h - 0.6 - p[2]));
    f.map(|p, d| d.max((p[0] * p[0] + p[1] * p[1]).sqrt() - (r_top - 0.25)));
    f.fill_voids();
    let head_top = rad.iter().zip(&pts).map(|(r, p)| p[2] + r).fold(f64::MIN, f64::max) - h; // -> info
    let fig = f.to_solid()?;
    let solid = tatami(cfg, d, seed)?.union(&fig);
    Ok(Built { pieces: vec![("", solid)], info: vec![("head_top", head_top)] })
}

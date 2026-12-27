//! Nemean Lion, Large, 50 mm base: the invulnerable lion of Greek myth whose golden hide no weapon could
//! pierce. It stands on the rocks over its den and roars, among the weapons that failed on it.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{basis, linspace, rot, v, M3, V3};
use crate::kits::limbs::{limb, FlatCone};
use crate::kits::monster::nemean_lion::lock;
use crate::kits::monster::num::{gradient, largest};
use crate::kits::monster::pelt::{fur_pass, Pelt};
use crate::kits::monster::{canine, lion, undead};
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, smax, Cuboid, Ellipsoid, Field, Func, Prim, Sphere, Tube};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;
use std::sync::Arc;

const DIAM: f64 = 50.0;

/// A fractured limestone block: planes with bedding steps. half: rough (x, y, z) half sizes; top_n: normal of the top.
fn block(cfg: &Cfg, c: V3, half: V3, top_n: V3, seed: u64, crust: impl Fn(V3) -> f64 + Send + Sync + 'static) -> impl Prim {
    let cfg = *cfg;
    let mut rng = Rng::new(seed);
    let mut planes = vec![(top_n.unit(), half[2])];
    for j in 0..9 {
        let a = 2.0 * PI * j as f64 / 9.0 + rng.uniform(-0.25, 0.25);
        let n = v(a.cos(), a.sin(), rng.uniform(-0.05, 0.3)).unit();
        planes.push((n, rng.uniform(0.86, 1.04) / ((a.cos() / half[0]).powi(2) + (a.sin() / half[1]).powi(2)).sqrt()));
    }
    for _ in 0..3 {
        // knocked-off corners
        let a = rng.uniform(0.0, 2.0 * PI);
        let n = v(a.cos(), a.sin(), 1.0).unit();
        planes.push((n, (half[2] + 1.0 / ((a.cos() / half[0]).powi(2) + (a.sin() / half[1]).powi(2)).sqrt()) * 0.655));
    }
    let func_ = {
        let planes = planes.clone();
        move |p: V3| {
            let (x, y, z) = (p[0] - c[0], p[1] - c[1], p[2] - c[2]);
            let mut d = -1e9;
            let bed = cfg.pick(0.28, 0.18) * ((2.0 * PI * (p[2] + 0.12 * p[0] - 0.1 * p[1]) / 2.7).sin() * 3.0).clamp(-1.0, 1.0);
            for (i, (n, r)) in planes.iter().copied().enumerate() {
                let vv = n[0] * x + n[1] * y + n[2] * z - r + (if 0 < i && i < 10 { bed } else { 0.0 });
                d = smax(d, vv, 0.2);
            }
            (d + crust(p)) * 0.8
        }
    };
    let e = half + V3::splat(2.2);
    Func(func_, c - e, c + e)
}

/// Bronze hoplite shield: dished, rimmed, torn by three claws. Columns of M: across, up, out.
fn shield(cfg: &Cfg, c: V3, m: M3) -> impl Prim {
    let cfg = *cfg;
    let t = cfg.pick(0.58, 0.8);
    let func_ = move |p: V3| {
        let d = vec![p[0] - c[0], p[1] - c[1], p[2] - c[2]];
        let u = m.0[0][0] * d[0] + m.0[0][1] * d[1] + m.0[0][2] * d[2];
        let vv = m.0[1][0] * d[0] + m.0[1][1] * d[1] + m.0[1][2] * d[2];
        let w = m.0[2][0] * d[0] + m.0[2][1] * d[1] + m.0[2][2] * d[2];
        let r = (u * u + vv * vv).sqrt();
        let dome = w - 1.5 * (1.0 - (r / 5.0).powi(2)).clamp(0.0, 1.0).sqrt() * f64::from(r < 4.3) - 0.76 * f64::from(r >= 4.3);
        let key = 0.16 * (-((r - 3.75) / 0.17).powi(2)).exp().max((-((r - 1.0) / 0.2).powi(2)).exp()); // raised rings
        let rim = 0.2 * ((r - 4.25) / 0.1).clamp(0.0, 1.0);
        let body = (r - 5.2).max(dome.abs() - t - rim - key);
        let mut tear = 10.0;
        for k in 0..3 {
            let uu = u - (-1.9 + 1.95 * k as f64) - 0.22 * vv;
            let wd = 0.33 * (1.0 - ((vv + 0.4 - 0.3 * k as f64) / 3.1).powi(2)).clamp(0.0, 1.0).sqrt();
            tear = f64::min(tear, (uu.abs() - wd).max((vv + 0.4 - 0.3 * k as f64).abs() - 3.1));
        }
        let lips = 0.24 * (-(f64::clamp(tear, 0.0, 9.0) / 0.3).powi(2)).exp(); // torn edges curl out
        (body - lips).max(-tear) * 0.7
    };
    Func(func_, c - V3::splat(6.2), c + V3::splat(6.2))
}

fn rocks(cfg: &Cfg, h: f64, r_top: f64, seed: u64) -> Field {
    let ridge = cfg.pick(0.18, 0.08);
    let (n1, n2) = (Arc::new(Noise3::new(2.4, seed)), Arc::new(Noise3::new(0.7, seed + 1)));
    let crust = move |p: V3| {
        let a = n1.at(p);
        0.32 * a + 0.12 * n2.at(p) + ridge * (1.0 - a.abs() / 0.07).clamp(0.0, 1.0)
    };
    let p0 = |x: f64, y: f64, z: f64| v(x, y, h + z);
    let mut g = Field::new(v(-r_top, -r_top, h - 0.6), v(r_top, r_top, h + 13.5), cfg.vox(0.15));
    g.add(block(cfg, p0(0.4, 8.5, 0.0), v(10.5, 11.5, 4.2), v(0.0, -0.05, 1.0), seed + 2, crust.clone()), 0.0);
    g.add(block(cfg, p0(0.2, -5.6, 1.5), v(8.6, 7.6, 7.2), v(0.03, 0.1, 1.0), seed + 3, crust.clone()), 0.15);
    g.add(block(cfg, p0(-10.8, -1.0, 0.0), v(4.8, 6.0, 3.4), v(-0.2, 0.1, 1.0), seed + 4, crust.clone()), 0.15);
    g.add(block(cfg, p0(10.6, 1.2, 0.0), v(4.6, 5.4, 2.5), v(0.2, -0.15, 1.0), seed + 5, crust.clone()), 0.15);
    // the den: a dark mouth under the front block
    g.sub(Ellipsoid(p0(0.9, -12.4, 1.9), v(4.9, 6.4, 3.7), rot(0.0, 7.0, 0.0)), 0.35);
    let mut rng = Rng::new(seed);
    for _ in 0..13 {
        // spalls
        let (a, r, s) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(17.0, 21.5), rng.uniform(0.6, 1.4));
        g.add(
            Cuboid(
                p0(r * a.cos(), r * a.sin(), 0.3),
                v(s, s * 0.8, s * 0.6),
                0.1,
                rot(rng.uniform(-22.0, 22.0), rng.uniform(-22.0, 22.0), rng.uniform(0.0, 180.0)),
            ),
            0.08,
        );
    }
    g.map(|p, d| d.max((h - 0.5 - p[2]).max((p[0] * p[0] + p[1] * p[1]).sqrt() - (r_top - 0.3))));
    g
}

/// Weapons, shield and bones round the foot of the rocks.
fn relics(cfg: &Cfg, h: f64, r_top: f64) -> Result<Manifold> {
    let rh = cfg.r_haft(0.46);
    let p0 = |x: f64, y: f64, z: f64| v(x, y, h + z);
    let mut g = Field::new(v(-r_top, -r_top, h - 0.3), v(r_top, 3.0, h + 11.5), cfg.vox(0.115));
    g.add(
        shield(
            cfg,
            p0(-14.0, -11.2, 4.4),
            M3([
                v(0.78, -0.62, 0.05).unit(),
                v(-0.42, -0.62, 0.66).unit().cross(v(0.78, -0.62, 0.05).unit()).unit(),
                v(-0.42, -0.62, 0.66).unit(),
            ]),
        ),
        0.0,
    );
    // skull and long bones in the den mouth
    g.apply_ops(&undead::skull_ops(cfg, p0(3.0, -14.6, 2.3), rot(-6.0, 16.0, 18.0), 0.95, 0.0, !cfg.fdm).0);
    for (a, b) in [(v(-3.0, -16.4, 0.8), v(0.4, -18.2, 0.9)), (v(-1.6, -13.2, 0.9), v(1.0, -16.0, 1.2))] {
        let (a, b) = (p0(a[0], a[1], a[2]), p0(b[0], b[1], b[2]));
        let d = (b - a).unit();
        let sd = d.cross(v(0.0, 0.0, 1.0));
        g.add(Tube::new(&[a, (a + b) / 2.0, b], &[0.55, 0.42, 0.55], false), 0.1);
        for e in [a, b] {
            for sg in [-1.0, 1.0] {
                g.add(Sphere(e + sd * sg * 0.38, 0.55), 0.15);
            }
        }
    }
    // spear in three pieces, the ends splintered, the head crumpled back on itself
    for (a, b) in
        [(v(8.4, -18.6, 0.6), v(15.0, -14.0, 0.75)), (v(16.6, -11.8, 0.6), v(20.0, -5.6, 0.85)), (v(5.4, -20.6, 0.6), v(0.4, -21.2, 0.6))]
    {
        let (a, b) = (p0(a[0], a[1], a[2]), p0(b[0], b[1], b[2]));
        let d = (b - a).unit();
        g.add(Tube::new(&[a, b], &[rh, rh], false), 0.05);
        for j in 0..3 {
            let q = 2.1 * j as f64 + a[0];
            let o = d.cross(v(0.0, 0.0, 1.0)).unit() * q.cos() + v(0.0, 0.0, 1.0) * q.sin().abs();
            g.add(limb(&[b + o * 0.12, b + d * 0.9 + o * 0.35], &[0.36, cfg.r_feature(0.3)], 2), 0.05);
        }
    }
    let (hp, hd) = (p0(0.4, -21.2, 0.6), v(-1.0, -0.05, 0.0).unit());
    let hs = hd.cross(v(0.0, 0.0, 1.0));
    let th = cfg.pick(0.36, 0.55);
    g.add(Tube::new(&[hp, hp + hd * 1.6], &[0.72, 0.6], false), 0.06);
    g.add(Cuboid(hp + hd * 2.6, v(1.3, 0.95, th), 0.25, M3([hd, hs, v(0.0, 0.0, 1.0)])), 0.1);
    g.add(
        limb(
            &[hp + hd * 3.4, hp + hd * 4.2 + v(0.0, 0.0, 0.5), hp + hd * 3.7 + v(0.0, 0.0, 1.5), hp + hd * 2.7 + v(0.0, 0.0, 1.9)],
            &[0.72, 0.6, 0.5, cfg.r_feature(0.34)],
            6,
        ),
        0.12,
    );
    // sword leaning on the rock, blade bent
    let sb = p0(9.4, -11.6, 0.9);
    let pts = vec![sb + v(0.0, 0.0, 0.0), sb + v(0.5, 1.4, 3.2), sb + v(0.1, 1.9, 5.2), sb + v(-1.0, 0.7, 6.8), sb + v(-1.6, -1.2, 6.2)];
    let qq = spline(&pts, 5);
    let tt = gradient(&qq);
    for i in 0..qq.len() - 1 {
        let t = tt[i].unit();
        let s_ = (v(1.0, 0.1, 0.0) - t * v(1.0, 0.1, 0.0).dot(t)).unit();
        let w = 0.95 * (1.0 - 0.55 * 0.0f64.max(i as f64 / (qq.len() as f64 - 1.0) - 0.7) / 0.3);
        g.add(Cuboid((qq[i] + qq[i + 1]) / 2.0, v(w, th * 0.95, (qq[i + 1] - qq[i]).len() * 0.62), 0.12, M3([s_, t.cross(s_), t])), 0.1);
    }
    let d = (pts[0] - pts[1]).unit();
    g.add(Tube::new(&[sb + v(-1.6, 0.0, 0.2), sb + v(1.6, 0.0, 0.2)], &[0.5, 0.5], false), 0.06);
    g.add(Tube::new(&[sb, sb + d * 0.4 + v(1.2, -1.2, -0.2), sb + v(2.0, -2.0, -0.2)], &[0.45, 0.45, 0.45], false), 0.06);
    g.add(Sphere(sb + v(2.2, -2.2, -0.2), 0.75), 0.06);
    // snapped arrows
    for (x, y, a, ln) in [(-6.6, -18.0, 0.4, 3.6), (-8.6, -16.4, 2.2, 2.8), (12.6, -17.2, 1.0, 3.2), (17.6, -3.4, 1.9, 3.0)] {
        let u = v(f64::cos(a), f64::sin(a), 0.06);
        let a0 = p0(x, y, 0.34);
        g.add(Tube::new(&[a0, a0 + u * ln], &vec![cfg.r_feature(0.36); 2], false), 0.04);
        let vv = u.unit().cross(v(0.0, 0.0, 1.0));
        for sg in [-1.0, 1.0] {
            g.add(
                limb(
                    &[
                        a0 + u * 0.3 + vv * sg * 0.25,
                        a0 + u * 0.1 + vv * sg * 0.75,
                        a0 + u * 1.1 + vv * sg * 0.7,
                        a0 + u * 1.4 + vv * sg * 0.25,
                    ],
                    &vec![cfg.r_feature(0.3); 4],
                    2,
                ),
                0.08,
            );
        }
    }
    if cfg.fdm {
        g.map(|_, d| d - 0.12);
    }
    g.map(|p, d| d.max((h - 0.2 - p[2]).max((p[0] * p[0] + p[1] * p[1]).sqrt() - (r_top - 0.3))));
    g.to_solid()
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1212;
    let dd = DIAM;
    let (_, h, r_top) = base_dims(dd);
    let pp = |x: f64, y: f64, z: f64| v(x, y, h + z);
    let mut rng = Rng::new(seed);
    let rocks = rocks(cfg, h, r_top, seed);
    let ground = |x: f64, y: f64| {
        let q = rocks.surface_point(pp(x, y, 0.6), v(0.0, 0.0, 1.0), 11.0);
        q.map_or(0.4, |q| q[2] - h) - 0.12
    };
    let mut f = Field::new(v(-9.5, -21.5, h + 2.0), v(12.5, 22.0, h + 38.5), cfg.vox(cfg.pick(0.145, 0.155)));
    // ---- trunk
    let mut ops = vec![
        add(
            limb(
                &[pp(0.0, 11.4, 17.0), pp(0.0, 6.4, 18.0), pp(0.0, 1.0, 19.4), pp(0.0, -3.6, 21.6), pp(0.4, -7.2, 24.4)],
                &[3.3, 3.1, 3.5, 3.6, 3.0],
                3,
            ),
            0.0,
        ),
        add(Ellipsoid(pp(0.0, -1.8, 18.0), v(3.7, 5.6, 4.9), rot(-14.0, 0.0, 0.0)), 1.6),
        add(Ellipsoid(pp(0.0, -6.6, 19.0), v(3.1, 2.7, 4.4), rot(-14.0, 0.0, 0.0)), 1.4),
        add(Ellipsoid(pp(0.0, 10.6, 17.0), v(3.4, 3.4, 3.3), M3::ID), 1.4),
    ]; // rib cage; chest
    let mut paws = Vec::new();
    for (sx, wx, wy) in [(-1.0, -3.1, -6.8), (1.0, 3.4, -10.4)] {
        let gz = ground(wx, wy - 1.0);
        let (sh, el, wr) = (pp(sx * 2.9, -5.0, 20.6), pp(sx * 3.5, -3.6 + 0.35 * (wy + 6.8), 15.8), pp(wx, wy + 0.5, gz + 2.6));
        let pw = pp(wx, wy, gz + 1.0);
        let vv = (wr - el).unit();
        ops.push(add(Ellipsoid(pp(sx * 2.7, -3.4, 20.8), v(1.35, 2.6, 3.9), rot(-24.0, sx * 6.0, 0.0)), 1.0)); // shoulder blade
        ops.push(add(Ellipsoid(pp(sx * 3.2, -5.6, 18.4), v(1.7, 2.3, 2.9), rot(16.0, 0.0, 0.0)), 0.8)); // upper arm
        ops.push(add(Ellipsoid(pp(sx * 3.3, -3.0, 17.6), v(1.5, 1.8, 2.8), rot(-24.0, 0.0, 0.0)), 0.6)); // triceps
        ops.push(add(limb(&[sh, el], &[2.2, 1.55], 2), 0.7));
        ops.push(add(Sphere(el + v(0.0, 0.9, 0.2), 0.95), 0.6));
        ops.push(add(limb(&[el, el + (wr - el) * 0.35, wr], &[1.6, 1.6, 1.15], 3), 0.6));
        ops.push(add(Ellipsoid(el + vv * 2.6 + v(0.0, -0.35, 0.0), v(1.45, 1.5, 2.7), basis(vv, v(0.0, -1.0, 0.0))), 0.5));
        ops.push(add(limb(&[wr, pw], &[1.2, 1.15], 2), 0.4));
        paws.push((pp(wx, wy - 0.4, gz - 0.15), true, sx, 2.15));
    }
    for (sx, wx, wy) in [(-1.0, -3.3, 8.8), (1.0, 3.4, 12.6)] {
        let gz = ground(wx, wy - 0.6);
        let (hp, st, hk, pw) =
            (pp(sx * 2.4, 10.4, 16.8), pp(sx * 3.5, wy - 4.2, gz + 8.4), pp(wx, wy + 2.4, gz + 5.2), pp(wx, wy + 0.6, gz + 1.0));
        ops.push(add(Ellipsoid((hp + st) / 2.0 + v(sx * 0.2, 0.7, 0.8), v(2.0, 3.6, 4.4), rot(28.0, 0.0, 0.0)), 1.0)); // thigh
        ops.push(add(limb(&[hp, st], &[2.7, 1.8], 2), 0.8));
        ops.push(add(Sphere(st + v(0.0, -0.35, 0.0), 1.35), 0.6));
        ops.push(add(limb(&[st, st + (hk - st) * 0.35, hk], &[1.75, 1.6, 0.95], 3), 0.6));
        ops.push(add(limb(&[st + (hk - st) * 0.35 + v(0.0, 1.0, 0.7), hk + v(0.0, 0.7, 0.4)], &[0.8, 0.6], 2), 0.5)); // tendon
        ops.push(add(Sphere(hk + v(0.0, 0.55, 0.1), 0.95), 0.4));
        ops.push(add(limb(&[hk, pw], &[1.1, 1.1], 2), 0.4));
        paws.push((pp(wx, wy, gz - 0.15), false, sx, 2.0));
    }
    let mut det = Vec::new();
    for (c, front, sx, s) in &paws {
        let [b, d] = canine::paw_ops(cfg, *c, v(0.0, -1.0, 0.0), v(0.0, 0.0, 1.0), *s, *front, *sx, false, 1.0);
        ops.extend(b);
        det.extend(d);
    }
    f.apply_ops(&ops);
    // ---- coat
    let side = Pelt::locks(cfg, &[(pp(0.0, 10.0, 16.5), pp(0.0, -2.0, 18.5), 5.0)], v(0.0, 0.85, -0.52), 0.95, 2.6, 0.17, seed);
    let haunch = Pelt::locks(
        cfg,
        &[-1.0, 1.0].into_iter().map(|sx| (pp(sx * 2.8, 9.0, 15.5), pp(sx * 3.4, 6.8, 12.0), 2.8)).collect::<Vec<_>>(),
        v(0.0, 0.3, -0.95),
        0.9,
        2.4,
        0.16,
        seed + 1,
    );
    fur_pass(
        &mut f,
        &[side, haunch],
        &Pelt::locks(cfg, &[], v(0.0, 0.12, -1.0), 0.75, 2.0, 0.11, seed + 2),
        &paws.iter().map(|(c, ..)| (*c + v(0.0, -0.4, 0.5), *c + v(0.0, -2.4, 0.4), 1.6)).collect::<Vec<_>>(),
        0.6,
    );
    for sx in [-1.0, 1.0] {
        // ribs just showing
        for j in 0..4 {
            let pts = linspace(0.0, 1.0, 6)
                .map(|q| f.surface_point(pp(0.0, 2.6 - 1.7 * j as f64 - 1.4 * q, 19.4 - 3.6 * q), v(sx, 0.0, -0.35 * q), 6.0))
                .collect::<Vec<_>>();
            let pts = pts.iter().copied().flatten().map(|p| p + v(sx * 0.12, 0.0, 0.0)).collect::<Vec<_>>();
            if pts.len() > 3 {
                f.sub(Tube::new(&pts, &vec![0.24; pts.len()], false), 0.6);
            }
        }
    }
    f.apply_ops(&det);
    // ---- tail
    let tail =
        vec![pp(0.0, 13.6, 17.4), pp(0.6, 16.6, 15.6), pp(2.4, 18.6, 12.8), pp(5.4, 18.8, 12.6), pp(7.6, 16.8, 15.4), pp(7.4, 14.4, 18.4)];
    f.add(limb(&tail, &[1.25, 0.95, 0.85, 0.8, 0.72, 0.7], 6), 0.9);
    let (te, td) = (tail[tail.len() - 1], (tail[tail.len() - 1] - tail[tail.len() - 2]).unit());
    f.add(Ellipsoid(te + td * 1.0, v(1.05, 1.05, 1.8), basis(td, v(1.0, 0.0, 0.0))), 0.4);
    let u = td.cross(v(1.0, 0.0, 0.0)).unit();
    let vv = td.cross(u);
    for j in 0..15 {
        let a = 2.4 * j as f64;
        let o = u * a.cos() + vv * a.sin();
        f.add(
            lock(
                cfg,
                te + td * (0.11 * j as f64 - 0.5) + o * 0.62,
                td + o * 0.22,
                td * 0.5 - o * 0.45 + v(0.3, -0.35, 0.0),
                2.5,
                0.6,
                None,
            ),
            0.14,
        );
    }
    // ---- mane
    let s = 2.05;
    let hc = pp(1.9, -11.4, 27.6);
    let hm = rot(12.0, 0.0, 24.0);
    let l = |x: f64, y: f64, z: f64| hc + hm * v(x, y, z) * s;
    let mops = vec![
        add(Ellipsoid(l(0.0, 1.0, 0.1), v(2.15, 1.7, 2.1) * s, hm), 1.2),
        add(Ellipsoid(pp(0.7, -6.6, 24.4), v(4.7, 4.3, 5.2), rot(20.0, 0.0, 10.0)), 1.6),
        add(Ellipsoid(pp(0.4, -7.4, 19.6), v(3.9, 3.4, 4.6), rot(-12.0, 0.0, 0.0)), 1.6),
    ];
    f.apply_ops(&mops);
    let (ax0, ax1) = (l(0.0, 0.35, 0.0), pp(0.2, -1.8, 23.0));
    let n_ring = 7;
    let mut locks = Vec::new(); // roots are found on the bare mass first: a root found on another lock starts a chain of them
    for i in (0..n_ring).rev() {
        // from the shoulders forward, so the front rings lie on top
        let q = i as f64 / (n_ring as f64 - 1.0);
        let o = ax0 + (ax1 - ax0) * q;
        let ax = (hm * v(0.0, 1.0, 0.0) * (1.0 - q) + v(0.0, 0.75, -0.4).unit() * q).unit();
        let uu = v(0.0, 0.0, 1.0).cross(ax).unit();
        let vv = ax.cross(uu);
        let n = 17 + i % 2;
        for j in 0..n {
            let a = 2.0 * PI * (j as f64 + 0.5 * (i % 2) as f64) / n as f64 + rng.uniform(-0.08, 0.08);
            let rd = uu * a.cos() + vv * a.sin();
            let Some(p) = f.surface_point(o, rd, 9.0) else {
                continue;
            };
            let low = 0.0f64.max(-rd[2]);
            let d = ax * (0.95 - 0.35 * low) + rd * (0.42 - 0.2 * q) + v(0.0, 0.0, -0.35 - 0.75 * low);
            let ln = (3.6 + 1.5 * q + 1.0 * low) * rng.uniform(0.85, 1.15);
            locks.push(Box::new(lock(cfg, p - rd * 0.5, d, v(rng.uniform(-0.5, 0.5), 0.2, -0.6), ln, 0.92 * rng.uniform(0.85, 1.1), None)));
        }
    }
    let mut chest = Vec::new();
    for (i, z) in linspace(15.2, 23.5, 7).enumerate() {
        // down the chest, the upper rows on top
        for x in linspace(-3.0, 3.0, 6).map(|a| a + (if i % 2 != 0 { 0.3 } else { -0.3 })) {
            let p = f.surface_point(pp(0.4 + 0.5 * x, -5.0, z), v(0.16 * x, -1.0, 0.0), 9.0);
            if let Some(p) = p {
                chest.push(Box::new(lock(
                    cfg,
                    p + v(0.0, 0.35, 0.0),
                    v(0.1 * x, -0.12, -1.0),
                    v(rng.uniform(-0.45, 0.45), 0.75, -0.2),
                    rng.uniform(2.9, 3.9),
                    0.86,
                    None,
                )));
            }
        }
    }
    for q in chest.iter().chain(&locks) {
        f.add(q, 0.16);
    }
    for sx in [-1.0, 1.0] {
        // elbow tufts
        for j in 0..4 {
            f.add(
                lock(
                    cfg,
                    pp(sx * 3.4, -2.2 - 0.3 * j as f64, 16.4 - 0.7 * j as f64),
                    v(sx * 0.1 * (j as f64 - 1.5), 0.6, -0.9),
                    v(0.0, 0.1, -0.4),
                    2.0,
                    0.55,
                    None,
                ),
                0.2,
            );
        }
    }
    // ---- head
    let (hb, hd, _) = lion::head_ops(cfg, hc, hm, s, 42.0, V3::splat(1.0));
    f.apply_ops(&hb);
    f.apply_ops(&hd);
    for sx in [-1.0, 1.0] {
        // cheek and brow locks framing the face
        for j in 0..9 {
            let a = (-100.0 + 23.0 * j as f64).to_radians();
            let p = l(sx * 1.45 * a.cos() * (if j < 3 { 0.9 } else { 1.0 }), 0.1, 0.05 + 1.35 * a.sin());
            let d = hm * v(sx * 0.95 * a.cos(), 0.75, 0.9 * a.sin() - 0.2);
            f.add(lock(cfg, p, d, hm * v(0.0, 0.8, -0.35), 3.3, 0.85, None), 0.16);
        }
    }
    for sx in [-1.0, 1.0] {
        // round ears standing out of the mane
        let (b0, tip) = (l(sx * 1.05, 0.25, 1.05), l(sx * 1.72, 0.55, 2.0));
        let op = hm * v(sx * 0.35, -0.9, 0.2).unit();
        let sd = op.cross(tip - b0);
        let t = cfg.pick(1.0, 1.25);
        f.add(FlatCone::new(b0, tip, 1.5, 1.15, t, sd).rounded(0.35), 0.25);
        f.sub(Ellipsoid(tip - (tip - b0) * 0.15 + op * (t * 0.5 + 0.12), v(0.85, 0.85, 0.62), basis(op, tip - b0)), 0.15);
    }
    for j in 0..5 {
        // beard
        f.add(
            lock(
                cfg,
                l(-0.7 + 0.35 * j as f64, -0.35 + 0.1 * (j as f64 - 2.0).abs(), -1.75),
                hm * v(0.15 * (j as f64 - 2.0), -0.1, -1.0),
                v(0.0, 0.9, -0.2),
                3.0 - 0.3 * (j as f64 - 2.0).abs(),
                0.75,
                None,
            ),
            0.2,
        );
    }
    if cfg.fdm {
        f.map(|_, d| d - 0.06);
    }
    let top = pp(0.0, -3.6, 25.2)[2] - h; // -> info
    let m = f.to_solid()?;
    let base = textured_base(dd, Style::Rocky, seed, cfg)?;
    let mut m = base.union(&rocks.to_solid()?).union(&relics(cfg, h, r_top)?).union(&m);
    let parts = m.decompose();
    if parts.len() > 1 {
        m = largest(m);
    }
    let solid = m;
    Ok(Built { pieces: vec![("", solid)], info: vec![("top", top)] })
}

//! Nekomata, Medium, 25 mm base: the forked-tailed cat yokai of Japanese folklore, an old cat grown into
//! a sorcerous spirit that raises the dead and commands ghost-fire. It arches its back in an old graveyard,
//! fur on end, one forepaw raised to rake, its two bottle-brush tails curling apart.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, basis, interp, linspace, rot, v};
use crate::kits::fur::{LockFur, fur_pass, paw_ops};
use crate::kits::limbs::{FlatCone, limb};
use crate::kits::monster::lion::head_ops;
use crate::kits::monster::num::sorted;
use crate::kits::undead::spline;
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cuboid, Ellipsoid, Field, Func, Op, Ring, Sphere, Tube, add};
use crate::{Built, Cfg, Manifold, Result, figure};
use std::f64::consts::PI;

/// A pointed lock of fur from p along d, its tip carried by `bend`.
fn lock(cfg: &Cfg, p: V3, d: V3, bend: V3, ln: f64, r: f64) -> Tube {
    let d = d.unit();
    limb(&[p - d * 0.25, p + d * ln * 0.5 + bend * 0.25, p + d * ln + bend], &[r * 1.05, r * 0.92, cfg.pick(0.31, 0.46)], 4)
}

/// Ghost-fire: a round flame with a drawn-out tip, on a trail that curls up from the ground.
fn hitodama(cfg: &Cfg, c0: V3, sway: V3, h: f64, s: f64) -> Vec<Op> {
    let up = v(0.0, 0.0, 1.0);
    let b = c0 + up * h;
    let mut ops = vec![
        add(
            limb(
                &[c0 - up * 0.3, c0 + sway * 0.9 + up * h * 0.22, c0 - sway * 0.7 + up * h * 0.55, b],
                &[0.85 * s, 0.52 * s, 0.55 * s, 0.95 * s],
                6,
            ),
            0.0,
        ),
        add(
            limb(
                &[b, b + up * 0.9 * s + sway * 0.25, b + up * 2.3 * s + sway * 0.2, b + up * 3.9 * s - sway * 0.45],
                &[1.3 * s, 1.12 * s, 0.68 * s, cfg.pick(0.31, 0.48)],
                6,
            ),
            0.3,
        ),
    ];
    for (a, z, l) in [(0.4_f64, 0.1_f64, 1.9_f64), (2.5, 0.5, 1.9), (4.4, -0.2, 1.7)] {
        // licks lying against the main flame
        let d = v(a.cos(), a.sin(), 0.0);
        ops.push(add(
            limb(
                &[b + d * 0.55 * s + up * z, b + d * 0.95 * s + up * (z + 0.8), b + d * 0.72 * s + up * (z + l)],
                &[0.75 * s, 0.55 * s, cfg.pick(0.31, 0.5)],
                4,
            ),
            0.25,
        ));
    }
    ops
}

/// Skeletal forearm and clawing hand breaking out of a mound of earth.
fn bone_arm(cfg: &Cfg, c: V3) -> Vec<Op> {
    let w = c + v(-0.5, 0.5, 4.3);
    let mut ops = vec![add(Ellipsoid(c, v(2.0, 1.8, 0.9), M3::ID), 0.0)];
    for sg in [-1.0, 1.0] {
        ops.push(add(
            limb(
                &[c + v(sg * 0.45, 0.0, -0.2), c + v(sg * 0.55 - 0.2, 0.15, 2.0), w + v(sg * 0.36, 0.0, 0.0)],
                &[0.42, 0.34, 0.42],
                5,
            ),
            0.05,
        ));
    }
    ops.push(add(Ellipsoid(w + v(0.0, -0.1, 0.35), v(0.75, 0.45, 0.5), M3::ID), 0.12));
    for (j, x) in [-0.72_f64, -0.26, 0.24, 0.7].into_iter().enumerate() {
        let k = w + v(x * 1.1, -0.25, 1.3 - 0.12 * x.abs());
        let m = k + v(x * 0.45, -0.75, 0.85 - 0.2 * (j as f64 - 1.4).abs());
        let t = m + v(x * 0.2, -0.95, -0.35);
        ops.push(add(limb(&[w + v(x * 0.6, -0.1, 0.4), k], &[cfg.r_feature(0.36), cfg.r_feature(0.4)], 2), 0.06));
        ops.push(add(Sphere(k, cfg.r_feature(0.36)), 0.05));
        ops.push(add(limb(&[k, m], &[cfg.r_feature(0.34), cfg.r_feature(0.3)], 2), 0.05));
        ops.push(add(limb(&[m, t], &[cfg.r_feature(0.3), cfg.pick(0.31, 0.48)], 2), 0.05));
    }
    let k = w + v(1.0, -0.35, 0.5);
    ops.push(add(
        limb(
            &[w + v(0.4, -0.1, 0.2), k, k + v(0.55, -0.6, 0.6)],
            &[cfg.r_feature(0.3), cfg.r_feature(0.32), cfg.pick(0.31, 0.48)],
            3,
        ),
        0.05,
    ));
    ops
}

fn graveyard(cfg: &Cfg, hh: f64, r_top: f64, seed: u64) -> Result<Manifold> {
    let mut rng = Rng::new(seed);
    let nz = Noise3::new(0.9, seed + 3);
    let mut g = Field::new(v(-r_top, -r_top, hh - 0.6), v(r_top, r_top, hh + 13.0), cfg.vox(0.09));
    // gravestone: a square pillar with a pyramid top on a plinth, leaning, one corner broken off
    let mm = rot(5.0, -9.0, 24.0);
    let o = v(-5.6, 7.0, hh);
    let ll = |x: f64, y: f64, z: f64| o + mm * v(x, y, z);
    g.add(Cuboid(ll(0.0, 0.0, 0.6), v(1.95, 1.7, 0.75), 0.12, mm), 0.0);
    g.add(Cuboid(ll(0.0, 0.0, 1.55), v(1.5, 1.3, 0.4), 0.1, mm), 0.03);
    g.add(Cuboid(ll(0.0, 0.0, 4.6), v(1.15, 0.95, 3.2), 0.1, mm), 0.03);
    let roof = move |p: V3| {
        let [u, vv, w] = mm.inv(p - o).0;
        ((u.abs() / 1.15).max(vv.abs() / 0.95) + (w - 7.7) / 1.0 - 1.0).max(7.4 - w) * 0.65
    };
    g.add(Func(roof, ll(0.0, 0.0, 8.0) - V3::splat(2.2), ll(0.0, 0.0, 8.0) + V3::splat(2.2)), 0.02);
    g.sub(Cuboid(ll(0.0, -0.98, 4.7), v(0.72, 0.13, 2.5), 0.04, mm), 0.03); // panel with three carved signs
    for z in [6.2, 4.7, 3.2] {
        for [a, b] in [
            [[-0.42, 0.42], [0.42, 0.42]],
            [[0.0, 0.62], [0.0, -0.55]],
            [[-0.42, -0.1], [0.4, -0.1]],
            [[-0.05, -0.05], [-0.45, -0.55]],
            [[0.05, -0.05], [0.45, -0.55]],
        ] {
            g.add(
                Tube::new(&[ll(a[0], -0.86, z + a[1]), ll(b[0], -0.86, z + b[1])], &vec![cfg.pick(0.13, 0.17); 2], false),
                0.02,
            );
        }
    }
    let q = ll(1.5, -1.0, 8.0);
    g.sub(
        Func(
            move |p: V3| {
                (p[0] - q[0]).abs() * 0.7 + (p[1] - q[1]).abs() * 0.6 + (p[2] - q[2]).abs() * 0.6 - 1.15 + 0.2 * nz.at(p)
            },
            q - V3::splat(2.4),
            q + V3::splat(2.4),
        ),
        0.03,
    );
    g.sub(
        limb(&[ll(-1.2, -1.0, 5.6), ll(-0.5, -1.05, 5.0), ll(0.2, -1.0, 5.2), ll(1.25, -1.0, 4.4)], &[0.1, 0.13, 0.12, 0.09], 3),
        0.03,
    );
    // arm out of the earth, broken clods round it
    let a0 = v(6.9, -6.0, hh + 0.35);
    g.apply_ops(&bone_arm(cfg, a0));
    for j in 0..9 {
        let a = 2.0 * PI * j as f64 / 9.0 + 0.2;
        let r = 1.9 + 0.35 * rng.unit();
        g.add(
            Cuboid(
                a0 + v(r * a.cos(), r * a.sin(), 0.2 + 0.2 * rng.unit()),
                v(0.55, 0.45, 0.35) * rng.uniform(0.8, 1.25),
                0.15,
                {
                    let r = rng.uniforms(-35.0, 35.0, 2);
                    rot(r[0], r[1], a.to_degrees())
                },
            ),
            0.12,
        );
    }
    // toppled paper lantern: ribbed, torn open at the side
    let lc = v(-7.0, -5.4, hh + 1.75);
    let ax = v(0.75, 0.66, -0.06).unit();
    let lm = basis(ax, v(0.0, 0.0, 1.0));
    g.add(Ellipsoid(lc, v(1.6, 1.6, 2.25), lm), 0.03);
    for t in linspace(-1.75, 1.75, 8) {
        g.add(Ring(lc + ax * t, ax.unit(), 1.6 * (1.0 - (t / 2.25).powi(2)).sqrt(), 0.2), 0.06);
    }
    for sg in [-1.0, 1.0] {
        g.add(Tube::new(&[lc + ax * sg * 1.95, lc + ax * sg * 2.45], &[0.85, 0.85], false), 0.03);
        g.add(Ring(lc + ax * sg * 2.45, ax.unit(), 0.8, cfg.r_feature(0.26)), 0.03);
    }
    let td = v(0.15, -0.75, 0.75).unit();
    g.sub(Ellipsoid(lc + td * 1.55, v(0.85, 0.75, 1.2), lm), 0.06); // the tear
    g.add(
        limb(
            &[
                lc + td * 0.8,
                lc + td * 1.5 + v(0.0, 0.0, 0.4),
                lc + td * 1.6 + v(0.1, 0.0, 1.6),
                lc + td * 1.4 + v(-0.2, 0.1, 2.5),
            ],
            &[0.65, 0.55, 0.4, cfg.pick(0.31, 0.5)],
            6,
        ),
        0.12,
    );
    g.add(
        limb(
            &[
                lc + td * 0.9 + ax * 0.6,
                lc + td * 1.6 + ax * 0.55 + v(0.0, 0.0, 0.5),
                lc + td * 1.6 + ax * 0.8 + v(0.0, 0.0, 1.3),
            ],
            &[0.5, 0.42, cfg.pick(0.31, 0.5)],
            4,
        ),
        0.12,
    );
    // ghost-fires
    g.apply_ops(&hitodama(cfg, v(8.6, 2.6, hh), v(0.9, 0.5, 0.0), 5.2, 0.92));
    g.apply_ops(&hitodama(cfg, v(-9.3, 1.0, hh), v(-0.35, 0.95, 0.0), 3.6, 0.8));
    // grass and stones
    for [cx, cy] in [[2.6, -9.6], [-2.6, 9.6], [4.6, 8.8], [-3.0, -9.0]] {
        for _ in 0..6 {
            let (a, ln) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(1.3, 2.1));
            let d = v(a.cos(), a.sin(), 0.0);
            let p = v(cx, cy, hh - 0.1) + d * 0.35;
            g.add(
                limb(
                    &[p, p + d * 0.3 + v(0.0, 0.0, ln * 0.6), p + d * 1.0 + v(0.0, 0.0, ln)],
                    &[0.36, cfg.r_feature(0.3), cfg.pick(0.3, 0.46)],
                    3,
                ),
                0.08,
            );
        }
    }
    for (x, y, r) in [(0.6, -10.0, 0.7), (9.8, -2.0, 0.65), (1.4, 10.2, 0.6), (-10.2, -2.6, 0.5)] {
        g.add(Ellipsoid(v(x, y, hh + 0.2), v(r, r * 0.8, r * 0.6), M3::ID), 0.1);
    }
    if cfg.fdm {
        g.map(|_, d| d - 0.17);
    }
    g.floor(hh - 0.5);
    g.within(r_top - 0.25);
    g.to_solid()
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1777;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let g = hh + 0.2;
    let pp = |x: f64, y: f64, z: f64| v(x, y, g + z);
    let mut rng = Rng::new(seed);
    let mut f = Field::new(v(-8.2, -11.2, hh - 0.3), v(9.2, 11.4, hh + 23.0), cfg.vox(cfg.pick(0.096, 0.105)));
    // arched trunk
    let back = vec![
        pp(0.7, -5.4, 9.3),
        pp(0.35, -3.9, 9.9),
        pp(0.0, -2.0, 10.6),
        pp(0.0, 0.4, 11.5),
        pp(0.0, 2.7, 10.9),
        pp(0.0, 4.4, 9.2),
    ];
    // rib cage breast
    let mut ops = vec![
        add(limb(&back, &[1.35, 1.55, 1.85, 1.65, 1.6, 1.65], 6), 0.0),
        add(Ellipsoid(pp(0.0, -2.2, 9.3), v(1.75, 2.3, 2.6), rot(12.0, 0.0, 0.0)), 0.8),
        add(Ellipsoid(pp(0.2, -4.0, 8.4), v(1.35, 1.2, 1.7), M3::ID), 0.7),
        add(Ellipsoid(pp(0.0, 1.0, 9.9), v(1.3, 1.9, 1.3), M3::ID), 0.8),
    ];
    // forelegs: right one planted, left one raised to rake
    let fr = [pp(-1.2, -2.9, 8.4), pp(-1.55, -2.1, 5.2), pp(-1.4, -3.3, 2.0), pp(-1.4, -3.8, 0.95)];
    let fl = [pp(1.3, -3.2, 8.8), pp(2.5, -3.5, 6.4), pp(4.3, -5.4, 6.3), pp(5.0, -6.3, 7.1)];
    for jt in [fr, fl] {
        let [sh, el, wr, pw] = jt;
        ops.push(add(Ellipsoid((sh + el) / 2.0 + v(0.0, 0.2, 0.7), v(0.85, 1.3, 1.9), rot(-12.0, 0.0, 0.0)), 0.5));
        ops.push(add(limb(&[sh, el], &[1.0, 0.72], 6), 0.4));
        ops.push(add(Sphere(el + v(0.0, 0.35, 0.0), 0.5), 0.3));
        ops.push(add(limb(&[el, el + (wr - el) * 0.35, wr], &[0.74, 0.76, 0.56], 6), 0.3));
        ops.push(add(limb(&[wr, pw], &[0.56, 0.56], 6), 0.2));
    }
    let mut hind = [[UP; 4]; 2]; // right, left
    for (i, sx) in [-1.0, 1.0].into_iter().enumerate() {
        let dy = if sx > 0.0 { 0.0 } else { -1.2 };
        let jt =
            [pp(sx * 1.2, 4.0, 8.4), pp(sx * 1.65, 2.3 + dy, 5.7), pp(sx * 1.6, 5.3 + dy, 3.3), pp(sx * 1.6, 4.7 + dy, 0.95)];
        hind[i] = jt;
        let [hp, st, hk, pw] = jt;
        ops.push(add(Ellipsoid(pp(sx * 1.25, 3.5 + dy * 0.4, 7.7), v(1.05, 1.9, 2.3), rot(24.0, 0.0, 0.0)), 0.6));
        ops.push(add(limb(&[hp, st], &[1.35, 0.95], 6), 0.5));
        ops.push(add(limb(&[st, st + (hk - st) * 0.35, hk], &[0.9, 0.82, 0.5], 6), 0.35));
        ops.push(add(Sphere(hk + v(0.0, 0.25, 0.05), 0.48), 0.2));
        ops.push(add(limb(&[hk, pw], &[0.52, 0.52], 6), 0.2));
    }
    let mut det = Vec::new();
    for (jt, side, front) in [(fr, -1.0, true), (hind[1], 1.0, false), (hind[0], -1.0, false)] {
        let (b, d) = paw_ops(
            cfg,
            jt[3].zip(v(1.0, 1.0, 0.0), |a, b| a * b) + v(0.0, -0.35, g + 0.0),
            v(0.0, -1.0, 0.0),
            v(0.0, 0.0, 1.0),
            0.98,
            front,
            side,
            false,
            1.0,
        );
        ops.extend(b);
        det.extend(d);
    }
    let (b, _) = paw_ops(cfg, fl[3] + v(0.1, -0.35, 0.1), v(0.15, -0.72, 0.68), v(0.1, 0.7, 0.7), 1.2, true, 1.0, false, 1.0);
    ops.extend(b);
    f.apply_ops(&ops);
    // tails: two thick brushes
    let root = pp(0.0, 5.2, 9.4);
    let tails = vec![
        vec![
            root,
            pp(0.9, 6.9, 10.4),
            pp(2.6, 8.2, 12.8),
            pp(4.2, 7.9, 15.6),
            pp(4.6, 6.6, 18.2),
            pp(3.2, 5.4, 19.6),
            pp(1.9, 5.8, 18.6),
        ],
        vec![
            root,
            pp(-0.9, 7.2, 10.2),
            pp(-2.4, 8.8, 12.0),
            pp(-4.2, 9.0, 14.0),
            pp(-5.6, 7.8, 16.0),
            pp(-5.4, 6.3, 17.9),
            pp(-4.0, 5.9, 18.3),
        ],
    ];
    let mut tq = Vec::new();
    for tt in tails.iter() {
        let qq = spline(&tt, 7);
        let rs = linspace(0.0, 1.0, qq.len())
            .map(|t| interp(t, &[0.0, 0.12, 0.4, 0.75, 0.92, 1.0], &[1.0, 0.72, 0.85, 1.15, 0.9, 0.5]))
            .collect::<Vec<_>>();
        f.add(Tube::new(&qq, &rs, true), 0.3);
        tq.push((qq, rs));
    }
    // coat
    let aa = cfg.pick(0.17, 0.17);
    let mut regs = vec![
        LockFur::new(cfg, vec![(pp(0.0, -4.2, 9.4), pp(0.0, -0.5, 10.6), 2.6)], v(0.0, 0.75, -0.66), 0.62, 1.7, aa, seed),
        LockFur::new(cfg, vec![(pp(0.0, 0.4, 10.6), pp(0.0, 3.4, 9.6), 2.6)], v(0.0, 0.45, -0.9), 0.62, 1.7, aa, seed + 1),
        LockFur::new(cfg, vec![(pp(0.2, -4.5, 8.4), pp(0.0, -3.6, 6.8), 1.5)], v(0.0, 0.1, -1.0), 0.6, 1.8, aa * 1.2, seed + 2),
    ];
    for sx in [-1.0, 1.0] {
        regs.push(LockFur::new(
            cfg,
            vec![(pp(sx * 1.4, 3.4, 8.0), pp(sx * 1.6, 2.6, 6.0), 1.6)],
            v(0.0, 0.35, -0.94),
            0.58,
            1.6,
            aa,
            (seed as f64 + 3.0 + sx) as u64,
        ));
    }
    let mut n0 = 10;
    for (qq, rs) in &tq {
        for i in (0..qq.len() - 6).step_by(6) {
            let j = (i + 6).min(qq.len() - 1);
            regs.push(LockFur::new(
                cfg,
                vec![(qq[i], qq[j], rs[i..=j].iter().fold(0.0, |a: f64, &b| a.max(b)) + 0.25)],
                (qq[j] - qq[i]).unit(),
                0.55,
                1.5,
                aa * 1.25,
                seed + n0,
            ));
            n0 += 1;
        }
    }
    let quiet = [fr, fl, hind[1], hind[0]].into_iter().map(|jt| (jt[3], jt[3] + v(0.0, -1.2, -0.5), 1.0)).collect::<Vec<_>>();
    fur_pass(&mut f, &regs, &LockFur::new(cfg, Vec::new(), v(0.0, 0.15, -1.0), 0.45, 1.2, 0.08, seed + 50), &quiet, 0.6);
    // raised hackles along the back, tufts on the tails
    let line = spline(&[&back[1..], &[root]].concat(), 6);
    for i in 1..line.len() - 1 {
        let t = (line[i + 1] - line[i - 1]).unit();
        let nrm = t.cross(v(1.0, 0.0, 0.0)).unit();
        let nrm = if nrm[2] > 0.0 { nrm } else { -nrm };
        let Some(tp) = f.surface_point(line[i], nrm, 3.5) else { continue };
        for sx in [-0.42_f64, 0.0, 0.42] {
            let q = tp + v(sx, 0.0, -0.16 - 0.2 * sx.abs()) + t * rng.uniform(-0.2, 0.2);
            f.add(
                lock(
                    cfg,
                    q,
                    nrm + v(sx * 0.8, 0.0, 0.0) + t * 0.35,
                    t * 0.35,
                    (1.15 - 0.8 * sx.abs()) * rng.uniform(0.85, 1.25),
                    cfg.pick(0.48, 0.56),
                ),
                0.12,
            );
        }
    }
    for (qq, rs) in &tq {
        for i in 8..qq.len() - 1 {
            let t = (qq[i] - qq[i - 1]).unit();
            let u = t.cross(v(0.3, 0.2, 1.0)).unit();
            let vv = t.cross(u);
            for j in 0..4 {
                let a = 2.0 * PI * (j as f64 + 0.5 * (i % 2) as f64) / 4.0 + rng.uniform(-0.3, 0.3);
                let d = u * a.cos() + vv * a.sin();
                f.add(
                    lock(
                        cfg,
                        qq[i] + d * rs[i] * 0.8,
                        d * 0.55 + t,
                        d * 0.05,
                        0.95 * rng.uniform(0.85, 1.25),
                        cfg.pick(0.44, 0.54),
                    ),
                    0.12,
                );
            }
        }
        let t = (qq[qq.len() - 1] - qq[qq.len() - 3]).unit();
        f.add(lock(cfg, qq[qq.len() - 1], t, v(0.0, 0.0, 0.3), 1.6, 0.55), 0.2);
    }
    // feathering at the elbows, hocks and belly
    for [q, d] in [
        [fr[1] + v(0.0, 0.5, 0.0), v(0.0, 0.8, -0.6)],
        [fl[1] + v(0.1, 0.5, -0.1), v(0.2, 0.7, -0.7)],
        [hind[1][2] + v(0.0, 0.3, 0.4), v(0.0, 0.8, -0.5)],
        [hind[0][2] + v(0.0, 0.3, 0.4), v(0.0, 0.8, -0.5)],
    ] {
        for sx in [-0.3, 0.0, 0.3] {
            f.add(
                lock(cfg, q + v(sx, 0.0, 0.0), d + v(sx * 0.6, 0.0, 0.0), v(0.0, 0.0, -0.2), 1.0 + 0.2 * rng.unit(), 0.36),
                0.15,
            );
        }
    }
    f.apply_ops(&det);
    // spread claws and pads of the raised paw
    let pc = fl[3] + v(0.1, -0.35, 0.1);
    let (pf, pu) = (v(0.15, -0.72, 0.68).unit(), v(0.1, 0.7, 0.7).unit());
    let ps = pf.cross(pu);
    for x in [-0.66_f64, -0.22, 0.22, 0.66] {
        let q = pc + ps * x * 1.15 + pf * (1.35 - 0.3 * x.abs()) + pu * 0.35;
        f.add(
            limb(
                &[q - pf * 0.2, q + pf * 0.55 + ps * x * 0.25, q + pf * 1.0 + ps * x * 0.35 - pu * 0.55],
                &[cfg.r_feature(0.36), cfg.r_feature(0.32), cfg.pick(0.31, 0.5)],
                3,
            ),
            0.05,
        );
    }
    // head
    let s = 1.24;
    let c = pp(1.15, -7.3, 9.3);
    let hm = rot(-4.0, 0.0, 26.0);
    // leaner cheeks than the panther's; ears of its own
    let (hb, hd, _) = head_ops(cfg, c, hm, s, 34.0, v(0.72, 0.9, 0.8));
    f.add(limb(&[pp(0.5, -4.6, 9.4), c + hm * v(0.0, 0.9, -0.1)], &[1.5, 1.45], 3), 0.5);
    f.apply_ops(&hb);
    let ll = |x: f64, y: f64, z: f64| c + hm * v(x, y, z) * s;
    f.apply_ops(&hd);
    for sx in [-1.0, 1.0] {
        // ears: tall, laid out and back, the edge torn
        let t = cfg.pick(0.95, 1.25);
        let (b0, tip) = (ll(sx * 0.98, 0.35, 0.8), ll(sx * 2.25, 1.0, 2.35));
        let op = hm * v(sx * 0.55, -0.75, 0.25).unit();
        let side = op.cross(tip - b0);
        f.add(FlatCone::new(b0, tip, 0.85 * s, cfg.pick(0.14, 0.4), t, side).rounded(0.3 * t), 0.22);
        let cut = op * (t * 0.5 + 0.1);
        f.sub(FlatCone::new(b0 + (tip - b0) * 0.12 + cut, b0 + (tip - b0) * 0.8 + cut, 0.56 * s, 0.1, 0.55, side), 0.1);
        f.sub(
            Ellipsoid(
                b0 + (tip - b0) * 0.55 + side.unit() * 0.62 * (if sx > 0.0 { 1.0 } else { -1.0 }),
                v(0.2, 0.2, 0.2),
                M3::ID,
            ),
            0.04,
        );
        for j in 0..6 {
            // cheek ruff
            let a = (-75.0 + 27.0 * j as f64).to_radians();
            let d = hm * v(sx * 0.75, 0.75, -0.25 + 0.55 * a.sin());
            f.add(
                lock(
                    cfg,
                    ll(sx * (1.25 - 0.12 * (j as f64 - 3.0).abs()), 0.15, -0.35 + 0.95 * a.sin()),
                    d,
                    v(0.0, 0.0, -0.3),
                    1.25,
                    0.46,
                ),
                0.18,
            );
        }
        for j in 0..3 {
            // brow whiskers
            let q = ll(sx * (0.55 + 0.25 * j as f64), -1.15, 0.72);
            f.add(
                lock(
                    cfg,
                    q,
                    hm * v(sx * (0.2 + 0.3 * j as f64), 0.45, 0.9),
                    v(0.0, 0.0, 0.0),
                    0.75,
                    if !cfg.fdm { 0.36 } else { 0.46 },
                ),
                0.08,
            );
        }
    }
    for j in 0..9 {
        // bib under the jaw
        let x = -1.0 + 0.25 * j as f64;
        let q = pp(0.55 + x * 1.0, -5.0 + 0.5 * x.abs(), 8.2 + 0.5 * x.abs());
        f.add(lock(cfg, q, v(0.15 * x, -0.4, -1.0), v(0.0, 0.3, 0.0), 1.7 - 0.5 * x.abs(), 0.44), 0.16);
    }
    // cord collar and bell
    let n0 = pp(0.55, -4.95, 9.3);
    let ax = (c - pp(0.2, -3.4, 9.6)).unit();
    let u = ax.cross(v(0.0, 0.0, 1.0)).unit();
    let vv = u.cross(ax);
    let mut ring = Vec::new();
    for a in linspace(0.0, 2.0 * PI, 37) {
        let d = u * a.cos() + vv * a.sin();
        let tp = f.surface_point(n0, d, 2.9);
        ring.push(tp.unwrap_or(n0 + d * 1.9));
    }
    let rr = ring[..ring.len() - 1].iter().copied().map(|q| (q - n0).len()).collect::<Vec<_>>();
    let n = rr.len();
    // the middle one of seven neighbors
    let rr = (0..n).map(|i| sorted(&std::array::from_fn::<_, 7, _>(|k| rr[(i + n + k - 3) % n]))[3]).collect::<Vec<_>>();
    let pts = ring
        .iter()
        .copied()
        .zip(rr.iter().chain(&rr[..1]))
        .map(|(q, r)| n0 + (q - n0) / (q - n0).len() * (r + 0.05))
        .collect::<Vec<_>>();
    f.add(Tube::new(&pts, &vec![cfg.r_feature(0.34); pts.len()], false), 0.05);
    let low = |q: &V3| q[2] + 0.25 * (q[0] - 1.0).abs();
    let bl = pts.iter().copied().min_by(|a, b| low(a).total_cmp(&low(b))).ok_or("no cord")? + v(0.15, -0.55, -0.5);
    f.add(Sphere(bl, 0.82), 0.05);
    f.add(Ring(bl, UP, 0.82, 0.14), 0.03);
    f.sub(limb(&[bl + v(-0.45, -0.75, -0.35), bl + v(0.0, -0.9, -0.42), bl + v(0.45, -0.75, -0.35)], &vec![0.12; 3], 3), 0.03);
    if cfg.fdm {
        f.map(|_, d| d - 0.09);
    }
    f.floor(hh - 0.2);
    let top = f.surface_point(pp(0.0, 0.4, 11.5), v(0.0, 0.0, 1.0), 5.0).map_or(13.5, |p| p[2] - hh);
    let m = largest(f.to_solid()?);
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    figure(base.union(&graveyard(cfg, hh, r_top, seed)?).union(&m), &[("top", top)])
}

//! Glabrezu, Large, 50 mm base: a towering four-armed demon of the Abyss, its two huge arms ending in
//! great serrated pincers raised wide and open, its two smaller arms held low before its chest weaving a
//! spell, its horned, dog-like head lowered in a fanged snarl.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, frame, linspace, rot, v};
use crate::kits::arthro::chela;
use crate::kits::pose::{Pose, Sides};
use crate::kits::{bones, claws, fiend, parts, pose};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Ring, Sphere, add};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

/// Jagged stone: a convex polyhedron cut by nine random planes, taller than wide, leaning.

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1577;
    let diam = 50.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(0.15);
    let zz = |z: f64| hh + z;
    let mut rng = Rng::new(seed);
    let pose = Pose {
        scale: 1.6,
        pelvis: v(0.0, 2.0, zz(18.0)),
        pelvis_rot: v(10.0, 0.0, 0.0),
        chest_rot: v(16.0, 0.0, 0.0),
        head_rot: v(-18.0, 0.0, 0.0),
        span_mul: 1.1,
        head_scale: 1.0,
        leg_mul: 0.95,
        ankle: Sides(v(-5.6, 5.0, zz(3.0)), v(5.6, 0.0, zz(3.0))),
        toe: Sides(v(-0.3, -1.0, 0.0), v(0.3, -1.0, 0.0)),
        knee_pole: Sides(v(-0.5, -1.0, 0.0), v(0.5, -1.0, 0.0)),
        hand: Sides(v(-3.0, -8.0, zz(24.0)), v(3.0, -8.0, zz(24.0))),
        elbow_pole: Sides(v(-1.0, 0.2, -0.8), v(1.0, 0.2, -0.8)),
        ..Pose::default()
    };
    let jt = pose.solve();
    let s = jt.s;
    let mut ops = pose::torso(&jt, 0.2, 1.3);
    let mut leg = Vec::new();
    let pc = |q: V3| jt.chest + jt.rc * (q * s);
    ops.push(add(Ellipsoid(pc(v(0.0, 1.0, 1.6)), v(4.0, 2.2, 2.4) * s, jt.rc), 1.0)); // hunched shoulders
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jt, sx, 0.85, true)); // the small arms
        // goat-like digitigrade leg: thigh forward to the knee, shin back to a raised hock, cannon down to the fetlock
        let (an, tf) = (jt.ankle[sx], jt.toe[sx].unit());
        let sd = tf.cross(v(0.0, 0.0, 1.0));
        let hip = jt.hip[sx];
        let g = v(an[0], an[1], zz(0.0));
        let hock = g - tf * 2.8 + v(0.0, 0.0, 6.6);
        let fet = g + tf * 0.2 + v(0.0, 0.0, 1.6);
        let knee = hip + (hock - hip) * 0.42 + tf * 4.2 + v(sx * 0.6, 0.0, 0.8);
        ops.push(add(Cone(hip, knee, 3.1, 2.2), 0.8));
        ops.push(add(Cone(knee, hock, 2.1, 1.25), 0.5));
        ops.push(add(Cone(hock, fet, 1.2, 1.0), 0.4));
        ops.push(add(Sphere(hock, 1.35), 0.4));
        ops.push(add(Sphere(knee, 2.1), 0.5));
        let ta = (knee - hip).unit();
        // quadriceps
        ops.push(add(Ellipsoid(hip + (knee - hip) * 0.45 + tf * 0.8, v(2.7, 2.6, 4.2), M3([ta.cross(sd), sd, ta])), 0.8));
        let sa = (hock - knee).unit();
        // calf
        ops.push(add(Ellipsoid(knee + (hock - knee) * 0.35 - tf * 0.9, v(1.6, 1.7, 2.6), M3([sa.cross(sd), sd, sa])), 0.6));
        leg.push((sx, fet, hock, tf));
        let fc = v(fet[0], fet[1], zz(0.9)) + tf * 1.0;
        ops.push(add(Cone(fet, fc, 1.1, 1.15), 0.5));
        for a in [-1.0, 1.0] {
            // cloven, clawed hoof
            let d = (tf + sd * a * 0.25).unit();
            ops.push(add(
                Ellipsoid(fc + d * 1.2 + sd * a * 0.5, v(0.8, 1.3, 0.75), M3([d.cross(v(0.0, 0.0, 1.0)), d, v(0.0, 0.0, 1.0)])),
                0.3,
            ));
            ops.push(add(
                Cone(fc + d * 2.2 + sd * a * 0.5, fc + d * 3.0 + sd * a * 0.6 + v(0.0, 0.0, -0.5), 0.45, cfg.tip(0.18)),
                0.08,
            ));
        }
    }
    // the great arms rising from the shoulders, ending in huge pincers
    let mut great = Vec::new();
    for sx in [-1.0, 1.0] {
        let sh = pc(v(sx * 3.4, 0.8, 3.0));
        let el = sh + v(sx * 7.0, -1.5, 3.4);
        let wr = el + v(sx * 0.4, -6.5, 5.0);
        ops.push(add(Sphere(sh, 2.6), 0.8));
        ops.push(add(Cone(sh, el, 2.2, 1.8), 0.5));
        ops.push(add(Sphere(el, 1.9), 0.4));
        ops.push(add(Cone(el, wr, 1.8, 1.5), 0.4));
        ops.push(add(Sphere(wr, 1.6), 0.3));
        great.push((sx, sh, el, wr));
    }
    let (mut gops, mut det) = (Vec::new(), Vec::new());
    let mut pincers = Vec::new();
    for (sx, _, _, wr) in great.iter().copied() {
        let d = v(-sx * 0.2, -0.7, 0.75).unit();
        let up = v(-sx * 1.0, 0.0, 0.3).unit();
        pincers.push(chela(cfg, &mut gops, &mut det, wr, d, up, 6.0, 3.2, 5.2, 40.0));
    }
    // the head: a long canine muzzle, heavy brow, open fanged jaw, thick curving horns
    let rh = jt.rh;
    let hc = jt.head + rh * v(0.0, -0.6, -0.4);
    let g_s = 1.4; // the head enlarged against the body
    let hc = hc + rh * v(0.0, -0.5, 0.9);
    let pp = |q: V3| hc + rh * (q * g_s);
    let ee = |q: V3, r: V3| Ellipsoid(pp(q), r * g_s, rh);
    // skull, muzzle dropped jaw
    ops.push(add(ee(v(0.0, 0.3, 0.3), v(2.6, 2.8, 2.5)), 0.6));
    ops.push(add(ee(v(0.0, -2.8, -0.6), v(1.6, 2.6, 1.3)), 0.8));
    ops.push(add(ee(v(0.0, -2.6, -2.1), v(1.4, 2.2, 0.7)), 0.5));
    let mut hops = Vec::new();
    for sx in [-1.0, 1.0] {
        let wr = jt.wrist[sx];
        claws::hand(
            cfg,
            &mut hops,
            wr,
            (jt.hand[sx] - jt.elbow[sx]).unit(),
            v(sx * -1.0, 0.0, 0.3),
            s * 1.0,
            24.0,
            36.0,
            0.9,
            18.0,
        );
    }
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, zz(56.0)), h);
    ops.extend(gops);
    f.apply_ops(&ops);
    // rough, warty hide texture
    let n1 = Noise3::new(0.9, seed);
    f.ripple(0.6, |p| 0.08 * n1.at(p).abs());
    f.apply_each(&det);
    f.apply_each(&hops);
    f.sub(ee(v(0.0, -3.6, -1.3), v(1.2, 2.0, 0.42)), 0.15); // the gape
    f.add(ee(v(0.0, -1.9, 1.2), v(2.2, 0.7, 0.6)), 0.3); // heavy brow
    for j in 0..4 {
        // the snarl: skin wrinkled up across the top of the muzzle
        let y = -2.7 - 0.55 * j as f64;
        f.add(
            Cone(
                pp(v(-0.95 + 0.1 * j as f64, y, 0.45 - 0.08 * j as f64)),
                pp(v(0.95 - 0.1 * j as f64, y - 0.15, 0.45 - 0.08 * j as f64)),
                cfg.r_feature(0.28),
                cfg.r_feature(0.28),
            ),
            0.15,
        );
    }
    for sx in [-1.0, 1.0] {
        f.add(Sphere(pp(v(sx * 1.2, -2.1, 0.6)), 0.6), 0.05); // small eyes
        f.add(ee(v(sx * 0.62, -5.2, -0.3), v(0.42, 0.35, 0.3)), 0.12); // flared nostril wings
        f.sub(Sphere(pp(v(sx * 0.6, -5.3, -0.4)), cfg.r_feature(0.25)), 0.03); // nostrils
        for j in 0..4 {
            let y = -5.0 + 0.85 * j as f64;
            let ln = if j == 3 { 1.0 } else { 0.7 };
            // upper fangs
            f.add(Cone(pp(v(sx * 1.1, y, -0.95)), pp(v(sx * 1.05, y, -0.95 - ln)), cfg.r_feature(0.42), cfg.tip(0.16)), 0.04);
            // lower fangs
            f.add(
                Cone(
                    pp(v(sx * 1.0, y + 0.3, -1.75)),
                    pp(v(sx * 0.98, y + 0.3, -1.75 + ln * 0.85)),
                    cfg.r_feature(0.38),
                    cfg.tip(0.16),
                ),
                0.04,
            );
        }
        f.add(ee(v(sx * 1.3, -3.7, -0.7), v(0.32, 1.7, 0.3)), 0.2); // the upper lip drawn back off the fangs
        // brows knotted in a scowl
        f.add(Cone(pp(v(sx * 1.05, -1.6, 1.25)), pp(v(sx * 0.3, -2.25, 0.85)), cfg.r_feature(0.45), cfg.r_feature(0.38)), 0.2);
        // thick curving horns
        f.apply_ops(&bones::bezier_tube(
            pp(v(sx * 1.4, -1.0, 2.0)),
            pp(v(sx * 4.2, 0.0, 4.0)),
            pp(v(sx * 3.4, 2.6, 6.0)),
            cfg.r_feature(1.0 * g_s),
            cfg.tip(0.3),
            12,
            0.25,
        ));
        for t in linspace(0.12, 0.7, 6) {
            // their ridges
            let (p0, p1, p2) = (pp(v(sx * 1.4, -1.0, 2.0)), pp(v(sx * 4.2, 0.0, 4.0)), pp(v(sx * 3.4, 2.6, 6.0)));
            let c = p0 * (1.0 - t).powi(2) + p1 * (2.0 * (1.0 - t) * t) + p2 * (t * t);
            let dv = ((p1 - p0) * (2.0 * (1.0 - t)) + (p2 - p1) * (2.0 * t)).unit();
            f.add(Ring(c, dv.unit(), cfg.r_feature(1.0 * g_s) * (1.0 - t) + 0.3 * t, cfg.r_feature(0.22)), 0.08);
        }
        // pointed ears
        f.add(Cone(pp(v(sx * 2.4, 0.4, 0.4)), pp(v(sx * 3.6, 1.2, 1.4)), cfg.r_feature(0.7), cfg.tip(0.2)), 0.2);
    }
    // a crackling orb between the small hands, spines down the back
    let oc = (jt.hand[-1.0] + jt.hand[1.0]) / 2.0 + v(0.0, -1.0, 1.2);
    f.add(Sphere(oc, 1.6), 0.3);
    for j in 0..9 {
        // jagged bolts of crackling energy, three arcing to the fingers
        let d = rng.normal3(0.0, 1.0).unit();
        let mut q = oc + d * 1.5;
        let tgt = if j < 3 { jt.hand[[-1.0, 1.0][j % 2]] } else { oc + d * 3.4 };
        for kk in 0..4 {
            let nq = q + (tgt - q) / (4.0 - kk as f64) + rng.normal3(0.0, 1.0).unit() * 0.45;
            f.add(Cone(q, nq, cfg.r_feature(0.36), cfg.r_feature(0.32)), 0.05);
            q = nq;
        }
    }
    for _ in 0..6 {
        // crackle hugging the orb
        let a0 = rng.uniform(0.0, 2.0 * PI);
        let ax = rng.normal3(0.0, 1.0).unit();
        let (u, vv, _) = frame(ax, UP);
        let pts = (0..4)
            .map(|i| {
                oc + (u * (a0 + 0.5 * i as f64).cos() + vv * (a0 + 0.5 * i as f64).sin()) * 1.62
                    + ax * (if i % 2 == 1 { 0.3 } else { -0.3 })
            })
            .collect::<Vec<_>>();
        for (q0, q1) in pts.windows(2).map(|w| (w[0], w[1])) {
            f.add(Cone(q0, q1, cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.04);
        }
    }
    for sx in [-1.0, 1.0] {
        // muscle on the small arms
        let (shh, ell, wrr) = (jt.sh[sx], jt.elbow[sx], jt.wrist[sx]);
        let (a1, a2) = ((ell - shh).unit(), (wrr - ell).unit());
        // biceps
        f.add(
            Ellipsoid(
                shh + (ell - shh) * 0.5 + v(0.0, -0.5, 0.3),
                v(1.45, 1.45, 2.4),
                M3([frame(a1, UP).0, frame(a1, UP).1, a1]),
            ),
            0.6,
        );
        // deltoid
        f.add(Ellipsoid(shh + (ell - shh) * 0.18, v(1.9, 1.9, 1.7), M3([frame(a1, UP).0, frame(a1, UP).1, a1])), 0.6);
        // forearm
        f.add(Ellipsoid(ell + (wrr - ell) * 0.3, v(1.15, 1.15, 2.0), M3([frame(a2, UP).0, frame(a2, UP).1, a2])), 0.5);
    }
    // a massive chest and abdomen: pectorals over the breastbone, a ridged six-pack
    let fwd = (jt.rc * v(0.0, -1.0, 0.0)).unit();
    for sx in [-1.0, 1.0] {
        if let Some(q) = f.surface_point(jt.chest, (fwd + jt.rc * v(sx * 0.5, 0.0, 0.25)).unit(), 12.0) {
            f.add(
                Ellipsoid(q - fwd * 0.9, v(2.6, 1.3, 1.9) * 1.0, M3([jt.rc.0[0], fwd, jt.rc.0[2]]) * rot(0.0, sx * 12.0, 0.0)),
                0.8,
            );
        }
    }
    for rrr in 0..3 {
        for sx in [-1.0, 1.0] {
            let o = jt.chest + (jt.pelvis - jt.chest) * (0.42 + 0.17 * rrr as f64) + jt.rc.0[0] * sx * 1.05;
            if let Some(q) = f.surface_point(o, fwd, 10.0) {
                f.add(Ellipsoid(q - fwd * 0.35, v(1.0, 0.55, 0.8), M3([jt.rc.0[0], fwd, jt.rc.0[2]])), 0.35);
            }
        }
    }
    // demon hide plates over the back and shoulders
    let bk = -fwd;
    for rrr in 0..4 {
        for cx in (if rrr % 2 == 0 { &[-2.7, -1.4, 1.4, 2.7][..] } else { &[-2.05, 2.05] }).iter().copied() {
            let o = jt.chest + (jt.pelvis - jt.chest) * (0.05 + 0.2 * rrr as f64) + jt.rc.0[0] * cx * 1.1;
            let Some(q) = f.surface_point(o, bk, 12.0) else { continue };
            let nrm = (q - o).unit();
            f.add(Ellipsoid(q - nrm * 0.2, v(1.9, 1.7, 0.55), M3([jt.rc.0[0], nrm.cross(jt.rc.0[0]).unit(), nrm])), 0.15);
        }
    }
    for (_, sh, el, wr) in great.iter().copied() {
        // plated segments down the great arms
        for (aa, b, ra, rb) in [(sh, el, 2.2, 1.8), (el, wr, 1.8, 1.5)] {
            let ax = (b - aa).unit();
            for t in linspace(0.22, 0.8, 3) {
                let c = aa + (b - aa) * t;
                f.add(Ring(c - ax * 0.5, ax.unit(), ra + (rb - ra) * t + 0.1, cfg.r_feature(0.45)), 0.15); // segment joint
                let top = (v(0.0, 0.0, 1.0) - ax * ax[2]).unit();
                // its plate
                f.add(
                    Ellipsoid(c + ax * 0.6 + top * (ra + (rb - ra) * t) * 0.75, v(1.9, 1.6, 0.6), M3([top.cross(ax), ax, top])),
                    0.3,
                );
            }
        }
    }
    for (fixed, dact) in &pincers {
        // serrated cutting edges, sharp saw teeth along each finger
        for [pts, other] in [[fixed, dact], [dact, fixed]] {
            for (i, q) in pts[..pts.len() - 1].iter().copied().enumerate() {
                let tgt = other.iter().copied().min_by(|a, b| (*a - q).len().total_cmp(&(*b - q).len())).unwrap();
                let dv = (tgt - q).unit();
                f.add(
                    Cone(
                        q + dv * 0.5,
                        q + dv * (1.35 - 0.06 * i as f64) + (pts[i + 1] - q).unit() * 0.25,
                        cfg.r_feature(0.42),
                        cfg.tip(0.12),
                    ),
                    0.05,
                );
            }
        }
    }
    for (_, fet, hock, tf) in leg.iter().copied() {
        // shaggy goat fur at the fetlocks and hocks
        for j in 0..9 {
            let a = 2.0 * PI * j as f64 / 9.0;
            let dv = v(a.cos(), a.sin(), 0.0);
            f.add(
                Cone(fet + dv * 0.9 + v(0.0, 0.0, 0.6), fet + dv * 1.5 + v(0.0, 0.0, -0.9), cfg.r_feature(0.4), cfg.tip(0.15)),
                0.15,
            );
        }
        for j in 0..4 {
            let q = hock - tf * 1.0 + v(0.0, 0.0, -0.6 * j as f64);
            f.add(Cone(q, q - tf * 1.2 + v(0.0, 0.0, -0.8), cfg.r_feature(0.45), cfg.tip(0.15)), 0.15);
        }
    }
    let rc = jt.rc;
    for j in 0..8 {
        let q = jt.chest + rc * (v(0.0, 0.8, 2.8 - 0.9 * j as f64) * s);
        if let Some(tp) = f.surface_point(q, (rc * v(0.0, 1.0, 0.25)).unit(), 8.0) {
            let d = (rc * v(0.0, 1.0, 0.8)).unit();
            f.add(Cone(tp - d * 0.3, tp + d * (2.0 - 0.15 * j as f64), cfg.r_feature(0.7), cfg.tip(0.2)), 0.15);
        }
    }
    f.floor(hh - 0.6);
    f.within(r_top - 0.3);
    let tp = f.surface_point(hc, v(0.0, 0.0, 1.0), 6.0);
    let head_top = tp.map(|tp| tp[2] - hh).ok_or("no surface at the head")?;
    let m_fig = f.to_solid()?;
    // broken Abyssal stone, bones, a skull
    let mut gops2 = Vec::new();
    for (c, r) in [([-17.0, -11.0], 2.4), ([16.5, -12.5], 2.0), ([-19.0, 4.0], 2.0), ([17.5, 9.0], 2.3), ([-6.0, 19.0], 2.0)] {
        for kk in 0..3 {
            // jagged Abyssal stone: clusters of leaning shards
            let off = if kk > 0 { v(rng.uniform(-1.6, 1.6), rng.uniform(-1.6, 1.6), 0.0) } else { V3::default() };
            let sz = r * (1.0 - 0.28 * kk as f64);
            let lean = [rng.uniform(-18.0, 18.0), rng.uniform(-18.0, 18.0)];
            gops2.push(add(fiend::shard(cfg, v(c[0], c[1], zz(-0.3)) + off, sz * 0.7, &mut rng, lean), 0.15));
        }
    }
    // a ritual circle on the floor: two raised rings, runes between them, and a five-pointed star within
    for rr in [15.2, 16.8] {
        gops2.push(add(Ring(v(0.0, 0.0, zz(0.05)), UP, rr, cfg.pick(0.35, 0.5)), 0.1));
    }
    for j in 0..20 {
        let a = 2.0 * PI * (j as f64 + 0.5) / 20.0;
        let q = v(16.0 * a.cos(), 16.0 * a.sin(), zz(0.1));
        let (tg, rd) = (v(-a.sin(), a.cos(), 0.0), v(a.cos(), a.sin(), 0.0));
        let g = j % 4;
        let strokes = vec![
            [-rd * 0.5, rd * 0.5],
            if g == 0 { [-rd * 0.5 - tg * 0.35, rd * 0.5 + tg * 0.35] } else { [rd * 0.1 - tg * 0.4, rd * 0.4 + tg * 0.3] },
            if [1, 3].contains(&g) {
                [rd * 0.2 + tg * 0.45, -rd * 0.4 + tg * 0.1]
            } else {
                [-rd * 0.3 - tg * 0.4, -rd * 0.3 + tg * 0.4]
            },
        ];
        for [a0, a1] in strokes.iter().copied() {
            gops2.push(add(Cone(q + a0, q + a1, cfg.pick(0.3, 0.5), cfg.pick(0.3, 0.5)), 0.05));
        }
    }
    let star = (0..6)
        .map(|j| {
            v(
                15.2 * (-90.0 + 144.0 * j as f64).to_radians().cos(),
                15.2 * (-90.0 + 144.0 * j as f64).to_radians().sin(),
                zz(0.05),
            )
        })
        .collect::<Vec<_>>();
    for (q0, q1) in star.windows(2).map(|w| (w[0], w[1])) {
        gops2.push(add(Cone(q0, q1, cfg.pick(0.3, 0.5), cfg.pick(0.3, 0.5)), 0.05));
    }
    gops2.extend(bones::bone(cfg, v(-5.0, -11.0, zz(0.6)), v(-1.0, -13.5, zz(0.6)), 0.7, 1.2));
    gops2.extend(parts::small_skull(cfg, v(6.5, -12.0, zz(1.8)), -30.0, -10.0, 0.0, 1.0, false, None));
    let mut ground = Field::from_ops(&gops2, cfg.vox(0.12), 0.6);
    ground.floor(hh - 0.6);
    ground.within(r_top - 0.3);
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&m_fig), &[("head_top", head_top)])
}

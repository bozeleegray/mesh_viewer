//! Tsuchinoko, Small, 25 mm base: the fat snake cryptid of Japanese folklore, a short, stout serpent as thick as a
//! beer bottle with a thin neck and a rat-like tail, said to leap a metre into the air, roll down slopes with its
//! tail in its mouth, snore, chirp, and drink sake. It lies draped over a mossy stump in a mountain meadow, head up
//! and grinning, a toppled sake bottle beside it, under a villager's reward poster nailed to a post.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{interp, linspace, rot, v, M3, UP, V3};
use crate::kits::common::{arclen, clip, crust, gradient, largest, nearest};
use crate::kits::limbs::{limb, FlatCone};
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{smax, Cone, Cuboid, Displace, Ellipsoid, Field, Func, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Manifold, Result};
use std::f64::consts::TAU;

/// 0 to 1, eased at both ends.
fn smooth(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Diamond scales in the body's own frame: `around` scales in a ring whatever the girth, so they shrink with
/// the body; scutes across the belly. blotch: depth of the saddle marks.
fn snakeskin(f: &mut Field, qs: &[V3], rs: &[f64], around: f64, amp: f64, blotch: f64) {
    let (s, pitch) = (arclen(qs), rs.iter().map(|r| TAU * r / around).collect::<Vec<_>>());
    let mut turns = vec![0.0; qs.len()]; // the length in scales
    for i in 1..qs.len() {
        turns[i] = turns[i - 1] + (s[i] - s[i - 1]) / ((pitch[i] + pitch[i - 1]) / 2.0);
    }
    let axes: Vec<[V3; 3]> = gradient(qs)
        .into_iter()
        .map(|t| {
            let t = t.unit();
            let x = t.cross(UP).unit();
            [t, x, x.cross(t)]
        })
        .collect();
    f.ripple(0.45, |pt| {
        let j = nearest(qs, pt).0;
        let [va, vx, vz] = axes[j].map(|a| a.dot(pt - qs[j]));
        let ang = vx.atan2(vz); // 0 along the back
        let vs = (turns[j] + va / pitch[j]) / 1.25;
        let u = ang / TAU * around;
        // diamond lattice
        let (p, q) = (u + vs, vs - u);
        let (fp, fq) = (p - p.floor(), q - q.floor());
        let edge = fp.min(1.0 - fp).min(fq.min(1.0 - fq));
        let scale = smooth(edge / 0.36) * (0.75 + 0.25 * (fp + fq) / 2.0);
        let fs = vs * 0.9 - (vs * 0.9).floor();
        let scute = (fs / 0.7).clamp(0.0, 1.0) * smooth((1.0 - fs) / 0.28);
        let belly = ((ang.abs() - 2.05) / 0.2).clamp(0.0, 1.0);
        let size = (rs[j] / 1.6).clamp(0.35, 1.0);
        let rel = amp * size * ((1.0 - belly) * (scale - 0.6) + belly * (scute - 0.6));
        let c = s[j] / 2.7 - (s[j] / 2.7).round();
        // saddles along the back
        let sad = (1.25 - (c / 0.3).hypot(ang / 0.95)).clamp(0.0, 0.25) * 4.0;
        blotch * size * sad - rel
    });
}

/// A tuft of flat, pointed blades leaning out from a common root.
fn grass(cfg: &Cfg, f: &mut Field, x: f64, y: f64, z: f64, n: usize, rng: &mut Rng) {
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    for i in 0..n {
        let a = TAU * (i as f64 + rng.uniform(-0.3, 0.3)) / n as f64;
        let d = v(a.cos(), a.sin(), 0.0);
        let b = v(x, y, z - 0.2) + d * 0.45;
        let l = 2.6 * rng.uniform(0.65, 1.1);
        let m = b + d * 0.2 + v(0.0, 0.0, l * 0.55);
        let (t, side) = (fp(0.62, 1.1), d.cross(UP));
        f.add(FlatCone::new(b, m, 0.55, 0.48, t, side).rounded(0.15), 0.08);
        f.add(FlatCone::new(m, m + d * 0.75 + v(0.0, 0.0, l * 0.45), 0.48, fp(0.3, 0.55), t, side).rounded(0.15), 0.05);
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 6161;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let (_, h, r_top) = base_dims(DIAM);
    let mut rng = Rng::new(SEED);
    let gs = h + 0.2;
    let st = gs + 3.0;
    let boxs = (v(-r_top, -r_top, h - 0.7), v(r_top, r_top, h + 13.5));

    // the body, meshed on its own field so the skin touches nothing else
    let mut f = Field::new(boxs.0, boxs.1, cfg.vox(0.072));
    let ctrl = [
        v(6.6, 5.4, gs + 0.7),
        v(5.4, 6.4, gs + 1.2),
        v(3.6, 5.6, gs + 2.6),
        v(2.6, 3.4, st + 1.7),
        v(1.9, 0.8, st + 1.95),
        v(0.2, -1.3, st + 2.0),
        v(-2.0, -1.5, st + 2.3),
        v(-3.0, -2.4, st + 3.7),
        v(-2.4, -3.9, st + 5.0),
    ];
    let rad = [0.42, 0.55, 0.85, 1.9, 2.45, 2.4, 1.6, 0.98, 0.95];
    let qs = spline(&ctrl, 14);
    let rs = linspace(0.0, 1.0, qs.len())
        .map(|u: f64| interp(u, &linspace(0.0, 1.0, rad.len()).collect::<Vec<_>>(), &rad))
        .collect::<Vec<_>>();
    let rs: Vec<f64> = (0..rs.len() as i64)
        .map(|i| (-6..=6).map(|j| rs[(i + j).clamp(0, rs.len() as i64 - 1) as usize]).sum::<f64>() / 13.0)
        .collect();
    let rs: Vec<f64> = rs.into_iter().enumerate().map(|(i, r)| if i < 14 { r.max(fp(0.38, 0.52)) } else { r }).collect();
    // in short runs, each evaluated only near itself
    for i in (0..(qs.len() - 1)).step_by(6) {
        let j = (i + 7).min(qs.len());
        f.add(Tube::new(&qs[i..j], &rs[i..j], true), 0.0);
    }
    snakeskin(&mut f, &qs, &rs, fp(20.0, 14.0), fp(0.17, 0.12), fp(0.14, 0.1));

    // head
    let hc = qs[qs.len() - 1] + v(0.25, -1.0, 0.35);
    let ms = rot(6.0, 0.0, 14.0);
    let ps = |x: f64, y: f64, z: f64| hc + ms * v(x, y, z);
    let e = |c: V3, r: V3, rx: f64, rz: f64| Ellipsoid(hc + ms * c, r, ms * rot(rx, 0.0, rz));
    f.add(e(v(0.0, 0.1, 0.25), v(1.6, 1.6, 0.95), 0.0, 0.0), 0.5);
    // snout
    f.add(e(v(0.0, -1.5, 0.12), v(1.05, 1.5, 0.62), 8.0, 0.0), 0.45);
    for sx in [-1.0, 1.0] {
        // venom glands: the triangle's corners
        f.add(e(v(sx * 1.25, 0.55, -0.05), v(0.85, 1.15, 0.75), 0.0, sx * 14.0), 0.4);
    }
    // lower jaw, dropped
    f.add(e(v(0.0, -0.9, -0.85), v(1.15, 1.75, fp(0.42, 0.62)), -14.0, 0.0), 0.25);
    // the grin
    f.sub(e(v(0.0, -1.9, -0.42), v(0.95, 1.55, 0.34), -6.0, 0.0), 0.12);
    for sx in [-1.0, 1.0] {
        // corners turned up
        f.sub(
            limb(
                &[ps(sx * 0.75, -1.9, -0.4), ps(sx * 1.25, -0.8, -0.3), ps(sx * 1.75, 0.05, 0.12)],
                &[fp(0.2, 0.22), fp(0.18, 0.2), fp(0.12, 0.14)],
                6,
            ),
            0.06,
        );
        // eye
        f.add(e(v(sx * 0.98, -0.75, 0.62), v(0.52, 0.55, 0.5), 0.0, 0.0), 0.05);
        // slit pupil
        f.sub(Cuboid(ps(sx * 1.42, -0.95, 0.66), v(0.16, 0.12, 0.32), 0.05, ms * rot(0.0, 0.0, -sx * 25.0)), 0.02);
        // brow
        f.add(
            limb(
                &[ps(sx * 0.62, -1.5, 0.62), ps(sx * 1.0, -0.85, 0.92), ps(sx * 1.35, 0.1, 0.72)],
                &[fp(0.3, 0.42), fp(0.4, 0.48), 0.4],
                6,
            ),
            0.3,
        );
        // nostril
        f.sub(Sphere(ps(sx * 0.35, -2.85, 0.35), 0.15), 0.03);
        // fang
        f.add(Cone(ps(sx * 0.55, -2.25, -0.05), ps(sx * 0.52, -2.2, -0.95), fp(0.32, 0.5), rf(fp(0.2, 0.45))), 0.04);
    }
    // head shields
    for i in 0..3 {
        if !cfg.fdm {
            let i = i as f64;
            f.add(e(v(0.0, 0.35 - 0.85 * i, 1.12 - 0.13 * i), v(0.55 - 0.08 * i, 0.4, 0.16), 0.0, 0.0), 0.05);
        }
    }
    let tr = rf(fp(0.31, 0.58));
    let (t0, t1) = (ps(0.0, -1.6, -0.62), ps(0.0, -3.6, -0.7));
    f.add(limb(&[t0, ps(0.0, -2.7, -0.55), t1], &[tr * 1.3, tr * 1.1, tr], 6), 0.05);
    for sx in [-1.0, 1.0] {
        f.add(limb(&[t1, ps(sx * 0.3, -4.1, -0.55), ps(sx * 0.75, -4.6, -0.2)], &[tr, tr, tr], 6), 0.04);
    }
    let head_top = hc[2] + 1.2 - h;

    // stump
    let mut g = Field::new(boxs.0, boxs.1, cfg.vox(0.08));
    let sc = v(0.6, 0.9, 0.0);
    let (bark, nz) = (crust(SEED, 0.18, 0.09, 0.7), Noise3::new(0.8, SEED));
    let stump = |p: V3| {
        let (x, y) = (p[0] - sc[0], p[1] - sc[1]);
        let (r, a) = ((x * x + y * y).sqrt(), y.atan2(x));
        let rr = 4.0 + 0.2 * (3.0 * a + 1.0).sin() + 1.1 * (-(p[2] - gs) / 0.9).exp() * (0.65 + 0.35 * (5.0 * a).cos());
        let ridge = 0.2 * (9.0 * a + 1.5 * nz.at(v(p[0], p[1], p[2] * 0.4))).sin().abs();
        let rings =
            if r < 3.6 { 0.1 * (1.0 - (r * 4.4 + 0.3 * (2.0 * a).sin()).sin().abs() / 0.35).clamp(0.0, 1.0) } else { 0.0 };
        let top = st - rings;
        smax((r - rr + ridge + 0.5 * bark(p)) * 0.8, p[2] - top, 0.12)
    };

    g.add(Func(&stump, v(sc[0] - 6.5, sc[1] - 6.5, gs - 0.8), v(sc[0] + 6.5, sc[1] + 6.5, st + 0.3)), 0.0);
    for (a, l) in [(-155.0_f64, 3.6), (-95.0, 2.8), (-35.0, 3.4), (35.0, 3.2), (105.0, 3.4), (170.0, 3.0)] {
        let d = v(a.to_radians().cos(), a.to_radians().sin(), 0.0);
        let b = v(sc[0], sc[1], gs) + d * 4.0;
        g.add(limb(&[b + UP, b + d * l * 0.5 + v(0.3, 0.2, 0.35), b + d * l + v(0.0, 0.0, -0.15)], &[1.05, 0.75, 0.5], 6), 0.45);
    }
    let moss = |p: V3| 0.16 * nz.at(p * 3.0);
    for (x, y, z, r) in [(-3.2, 2.6, st - 0.2, 1.1), (-2.4, 3.6, st - 0.7, 1.0), (4.3, -1.2, st - 0.5, 0.9)] {
        g.add(Displace(Ellipsoid(v(x, y, z), v(r * 1.15, r, r * 0.55), M3::ID), &moss, 0.2), 0.2);
    }

    // sake bottle, spill, cup
    let (sb, ax) = (v(-6.4, -5.0, gs + 1.0), v(0.85, -0.5, 0.05).unit());
    g.add(
        limb(
            &[sb - ax * 1.0, sb, sb + ax * 0.9, sb + ax * 1.7, sb + ax * 2.4, sb + ax * 2.9],
            &[1.05, 1.2, 1.0, 0.55, 0.5, 0.62],
            5,
        ),
        0.05,
    );
    g.sub(Cone(sb + ax * 2.9, sb + ax * 4.0, fp(0.18, 0.12), fp(0.28, 0.2)), 0.03);
    for t in [1.45, 1.75] {
        // rope round the neck
        g.add(Ring(sb + ax * t, ax.unit(), 0.62, rf(fp(0.2, 0.3))), 0.03);
    }
    // spilt sake
    g.add(Ellipsoid(sb + ax * 4.1 + v(0.0, -0.1, -0.95), v(1.5, 1.0, fp(0.3, 0.6)), rot(0.0, 0.0, -25.0)), 0.2);
    let cc = v(1.4, -7.9, gs - 0.1);
    g.add(Cone(cc, cc + v(0.0, 0.0, 0.75), 0.62, 0.8), 0.05);
    g.sub(Ellipsoid(cc + v(0.0, 0.0, 1.6), v(fp(0.55, 0.45), fp(0.55, 0.45), 0.62), M3::ID), 0.06);

    // reward poster on its post
    let pp = v(-6.6, 4.6, gs);
    let yaw = rot(0.0, 0.0, -18.0);
    let l = |x: f64, y: f64, z: f64| pp + yaw * v(x, y, z);
    g.add(
        Displace(
            Cuboid(l(0.0, 0.0, 4.1), v(0.62, 0.62, 4.6), 0.12, yaw),
            |p: V3| 0.06 * (9.0 * p[0] + 7.0 * p[1] + 1.5 * nz.at(v(p[0], p[1], p[2] * 0.3))).sin(),
            0.07,
        ),
        0.0,
    );
    g.add(Ellipsoid(l(0.0, 0.0, 0.1), v(1.4, 1.4, 0.6), M3::ID), 0.4);
    // paper with curling lower corners
    let sheet = |p: V3| {
        let V3([u, vs, w]) = yaw.inv(p - pp);
        let vs = vs + 0.95 + 0.35 * ((5.4 - w) / 1.5).clamp(0.0, 1.0).powi(2) * u.abs();
        smax(smax(u.abs() - 1.75, (w - 6.2).abs() - 2.0, 0.1), vs.abs() - fp(0.42, 0.56), 0.12) * 0.85
    };

    g.add(Func(&sheet, pp + v(-3.0, -3.0, 3.8), pp + v(3.0, 3.0, 8.6)), 0.05);
    let fy = -0.95 - fp(0.42, 0.56);
    for (x, z0, ns) in [(1.25, 7.5, 5), (0.75, 7.5, 6)] {
        for i in 0..ns {
            if !cfg.fdm {
                g.add(Cuboid(l(x, fy, z0 - 0.42 * i as f64), v(0.17, 0.12, 0.13), 0.03, yaw), 0.02);
            }
        }
    }
    // the drawing
    g.add(
        limb(
            &[l(-1.35, fy, 5.3), l(-0.8, fy, 5.7), l(-0.2, fy, 5.5), l(0.35, fy, 5.8)],
            &[fp(0.16, 0.25), fp(0.42, 0.5), fp(0.4, 0.5), fp(0.22, 0.32)],
            6,
        ),
        0.05,
    );
    g.add(Cuboid(l(-0.45, fy, 7.45), v(0.75, 0.12, 0.22), 0.04, yaw), 0.02);
    for sx in [-1.0, 1.0] {
        g.add(Sphere(l(sx * 1.4, fy, 7.95), 0.2), 0.02);
    }

    // grass, mushroom
    for (x, y, n) in [(6.9, -4.2, 6), (8.6, 0.4, 5), (-2.4, 8.0, 6), (-9.2, 0.0, 5), (4.6, -7.8, 5)] {
        grass(cfg, &mut g, x, y, gs, n, &mut rng);
    }
    let mc = v(7.2, 2.6, gs - 0.2);
    g.add(limb(&[mc, mc + v(0.1, 0.0, 0.9), mc + v(0.0, 0.0, 1.6)], &[0.5, 0.42, 0.42], 6), 0.05);
    g.add(Ellipsoid(mc + v(0.0, 0.0, 1.75), v(1.05, 1.05, fp(0.6, 0.8)), M3::ID), 0.08);
    clip(&mut f, h, r_top - 0.3);
    clip(&mut g, h, r_top - 0.3);
    let base = textured_base(DIAM, Style::Earth, SEED, cfg)?;
    figure(largest(Manifold::batch_union(&[base, g.to_solid()?, f.to_solid()?])), &[("head_top", head_top)])
}

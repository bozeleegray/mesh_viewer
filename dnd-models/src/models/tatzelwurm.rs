//! Tatzelwurm, Medium, 25 mm base: the "clawed worm" of Alpine folklore rearing from its hole in a scree slope, a
//! thick, scaly serpent with only two stout clawed forelegs and a hissing cat's head, ears flat and jaws wide.
//!
//! Detail pass:
//! - Head: a real cat's skull with a broad muzzle, wrinkled nose, brows drawn down over slit eyes, cheek ruffs, ears
//!   laid back, and jaws open on long fangs and a curled tongue (it was a smooth ball with a mouse's face).
//! - Neck and forelegs: shaggy lock fur that thins out into scales over the shoulders; the paws have separate toes and
//!   hooked claws, one braced on a rock, the other raised to swipe.
//! - Body: overlapping diamond scales that shrink with the body, belly scutes and a low spiny crest down the back (it
//!   had a few loose studs).
//! - Base (rocky): split, tilted slabs of scree that the coils push aside, edelweiss with woolly star petals, and the
//!   horned skull of a chamois it has eaten.
//!
//! Folklore creature (no SRD statistics).
//!
//! Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{interp, linspace, rot, v, M3, UP, V3};
use crate::kits::common::{crust, gradient, largest, nearest};
use crate::kits::fur::{fur_pass, LockFur};
use crate::kits::limbs::{limb, FlatCone};
use crate::kits::undead::spline;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Sphere, Tube};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

fn smooth(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Diamond scales in the body's own frame: `around` scales in a ring whatever the girth, so they shrink with
/// the body; scutes across the belly. weight: a factor per spine sample (0 where the fur takes over).
fn snakeskin(f: &mut Field, pts: &[V3], rs: &[f64], around: f64, amp: f64, weight: &[f64]) {
    let tang: Vec<V3> = gradient(pts).into_iter().map(V3::unit).collect();
    let pitch: Vec<f64> = rs.iter().map(|r| 2.0 * PI * r / around).collect();
    let mut cum = vec![0.0];
    for i in 1..pts.len() {
        cum.push(cum[i - 1] + (pts[i] - pts[i - 1]).len() / ((pitch[i] + pitch[i - 1]) / 2.0));
    }
    f.map(|p, d| {
        if (d as f32).abs() >= 0.45 {
            return d;
        }
        let (j, _) = nearest(pts, p);
        let (t, w) = (tang[j], p - pts[j]);
        let x = t.cross(UP);
        let x = x / x.len().max(1e-9);
        let ang = w.dot(x).atan2(w.dot(x.cross(t))); // 0 on the back, +/- pi along the belly
        let s = (cum[j] + w.dot(t) / pitch[j]) / 1.25;
        let u = ang / (2.0 * PI) * around;
        let (a, b) = (u + s, s - u); // diamond lattice
        let (fa, fb) = (a - a.floor(), b - b.floor());
        let edge = fa.min(1.0 - fa).min(fb.min(1.0 - fb));
        let scale = smooth(edge / 0.36) * (0.75 + 0.25 * (fa + fb) / 2.0);
        let fs = s * 0.9 - (s * 0.9).floor();
        let scute = (fs / 0.7).clamp(0.0, 1.0) * smooth((1.0 - fs) / 0.28);
        let belly = ((ang.abs() - 2.05) / 0.2).clamp(0.0, 1.0);
        let size = (rs[j] / 1.6).clamp(0.35, 1.0);
        d - amp * size * ((1.0 - belly) * (scale - 0.6) + belly * (scute - 0.6)) * weight[j]
    });
}

/// A broad cat's paw at wr pointing along d: pad, four toes with hooked claws.
fn paw(cfg: &Cfg, f: &mut Field, wr: V3, d: V3, up: V3, spread: f64, claw: f64) {
    let (rf, pick) = (|r| cfg.r_feature(r), |a, b| cfg.pick(a, b));
    let side = d.cross(up).unit();
    let m = M3([side, d, up]);
    f.add(Ellipsoid(wr + d * 0.5, v(1.15, 1.15, 0.8), m), 0.35);
    for a in [-1.5, -0.5, 0.5, 1.5] {
        let t = (d + side * a * spread).unit();
        let k0 = wr + d * 0.95 + side * a * 0.5 + t * 0.35;
        f.add(Ellipsoid(k0, v(0.46, 0.72, 0.52), M3([t.cross(up).unit(), t, t.cross(up).unit().cross(t).unit()])), 0.1);
        let c = k0 + t * 0.5 + up * 0.12;
        let r = rf(pick(0.33, 0.5));
        f.add(limb(&[c, c + t * 0.55 + up * 0.08, c + t * (0.6 + claw) - up * 0.55], &[r * 1.15, r, r * 0.92], 4), 0.05);
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 1779;
    let dd = DIAM;
    let (_, h, r_top) = base_dims(dd);
    let mut rng = Rng::new(SEED);
    let pick = |a, b| cfg.pick(a, b);
    let vv = |x: f64, y: f64, z: f64| v(x, y, h + z);
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, h + 21.5), cfg.vox(0.097));
    // serpent body: tail tip, one coil over the rocks, up into the rearing chest
    let ctrl = vec![
        vv(3.2, -8.4, 0.7),
        vv(7.6, -5.0, 0.9),
        vv(8.4, 1.0, 1.5),
        vv(5.4, 6.4, 2.2),
        vv(-0.6, 7.6, 2.5),
        vv(-4.6, 4.0, 2.9),
        vv(-2.8, 0.6, 5.0),
        vv(-0.4, 0.2, 8.6),
        vv(0.4, -1.4, 12.2),
        vv(0.4, -2.6, 14.0),
    ];
    let rad = vec![0.45, 0.85, 1.35, 1.85, 2.2, 2.4, 2.5, 2.5, 1.95, 1.7];
    let qq = spline(&ctrl, 14);
    let rs = linspace(0.0, 1.0, qq.len())
        .map(|q| interp(q, &linspace(0.0, 1.0, rad.len()).collect::<Vec<_>>(), &rad))
        .collect::<Vec<_>>();
    // a running mean over 13 samples, the ends held
    let n = rs.len() as i64;
    let rs: Vec<f64> = (0..n).map(|i| (i - 6..=i + 6).map(|j| rs[j.clamp(0, n - 1) as usize]).sum::<f64>() / 13.0).collect();
    let rs: Vec<f64> = rs.iter().map(|r| r.max(pick(0.45, 0.55))).collect();
    // in short runs, each evaluated only near itself
    for i in (0..(qq.len() - 1)).step_by(6) {
        f.add(Tube::new(&qq[i..i + 7], &rs[i..i + 7], true), 0.0);
    }
    let wt: Vec<f64> = qq.iter().map(|q| ((h + 9.4 - q[2]) / 2.4).clamp(0.0, 1.0)).collect();
    snakeskin(&mut f, &qq, &rs, pick(19.0, 13.0), pick(0.2, 0.12), &wt);
    let tg = gradient(&qq);
    let last = qq.iter().position(|q| q[2] > h + 8.6).filter(|&i| i > 0).unwrap_or(qq.len() - 20);
    let (mut s_run, mut nxt) = (0.0, 0.8);
    // low crest of back-raked spines
    for i in 1..last {
        s_run += (qq[i] - qq[i - 1]).len();
        if s_run < nxt {
            continue;
        }
        let t = tg[i].unit();
        let up = v(0.0, 0.45 * (t[2] * 2.0).clamp(0.0, 1.0) + 0.001, 1.0);
        let up = (up - t * t.dot(up)).unit();
        let ht = 0.35 + 0.42 * rs[i];
        nxt = s_run + 0.55 + 0.42 * rs[i];
        let b = qq[i] + up * (rs[i] - 0.25);
        f.add(
            FlatCone::new(b, b + up * (ht + 0.25) - t * ht * 0.7, 0.3 + 0.25 * rs[i], pick(0.28, 0.5), pick(0.62, 0.95), t)
                .rounded(0.15),
            0.12,
        );
    }
    // shoulders and forelegs: right braced on a rock, left raised
    f.add(Ellipsoid(vv(0.2, -1.0, 9.6), v(2.7, 2.1, 2.9), rot(-14.0, 0.0, 0.0)), 1.0);
    let (sr, er, wr) = (vv(-1.9, -1.0, 9.4), vv(-4.4, -1.4, 6.6), vv(-3.6, -4.6, 3.7));
    let (sl, el, wl) = (vv(2.4, -1.2, 9.8), vv(5.0, -2.2, 8.4), vv(5.4, -5.0, 11.0));
    for (a, b, c) in [(sr, er, wr), (sl, el, wl)] {
        f.add(limb(&[a, (a + b) / 2.0, b, (b + c) / 2.0, c], &[1.7, 1.5, 1.1, 1.05, 0.8], 6), 0.6);
        f.add(Ellipsoid(b + v(0.0, 0.35, 0.0), v(0.95, 0.95, 0.95), M3::ID), 0.3);
    }
    // head
    let hc = vv(0.5, -4.0, 15.6);
    let mm = rot(-2.0, 0.0, 12.0);
    let pp = |x: f64, y: f64, z: f64| hc + mm * v(x, y, z);
    let ee = |c: V3, r: V3, rx: f64, ry: f64, rz: f64| Ellipsoid(pp(c[0], c[1], c[2]), r, mm * rot(rx, ry, rz));
    f.add(ee(v(0.0, 0.3, 0.2), v(2.15, 2.1, 1.85), 0.0, 0.0, 0.0), 0.8);
    f.add(ee(v(0.0, -1.75, -0.1), v(1.15, 1.35, 0.85), 10.0, 0.0, 0.0), 0.45); // muzzle
    for sx in [-1.0, 1.0] {
        f.add(ee(v(sx * 1.65, -0.1, -0.7), v(0.95, 1.25, 1.35), 0.0, 0.0, sx * 12.0), 0.5); // cheeks

        // whisker pads, lifted in the snarl
        f.add(ee(v(sx * 0.62, -2.55, -0.38), v(0.72, 0.72, 0.58), 0.0, 0.0, 0.0), 0.12);
    }
    f.add(ee(v(0.0, -1.35, -2.35), v(1.1, 1.6, 0.55), -26.0, 0.0, 0.0), 0.4); // dropped jaw
    f.add(ee(v(0.0, -0.2, -1.75), v(1.45, 1.1, 0.95), 0.0, 0.0, 0.0), 0.5); // its hinge
    f.sub(ee(v(0.0, -2.1, -1.42), v(0.98, 1.6, 0.68), -12.0, 0.0, 0.0), 0.15); // the open mouth

    // curled tongue
    f.add(
        limb(
            &[pp(0.0, -0.7, -1.95), pp(0.0, -1.7, -2.0), pp(0.0, -2.45, -2.05), pp(0.0, -2.75, -1.75)],
            &[0.6, 0.52, 0.45, pick(0.32, 0.5)],
            6,
        ),
        0.12,
    );
    for sx in [-1.0, 1.0] {
        // upper fangs
        f.add(Cone(pp(sx * 0.68, -2.55, -0.6), pp(sx * 0.62, -2.65, -1.95), pick(0.4, 0.52), pick(0.25, 0.46)), 0.05);
        // lower fangs
        f.add(Cone(pp(sx * 0.62, -2.5, -2.75), pp(sx * 0.6, -2.7, -1.95), pick(0.36, 0.5), pick(0.24, 0.46)), 0.05);
        f.add(ee(v(sx * 1.02, -1.35, 0.62), v(0.56, 0.5, 0.5), 0.0, 0.0, 0.0), 0.05); // eye
        if !cfg.fdm {
            f.sub(Cuboid(pp(sx * 1.18, -1.86, 0.62), v(0.11, 0.24, 0.36), 0.05, mm * rot(0.0, 0.0, sx * 18.0)), 0.02);
        }
        // brow
        f.add(
            limb(
                &[pp(sx * 0.32, -1.95, 0.72), pp(sx * 1.0, -1.6, 1.12), pp(sx * 1.75, -0.75, 1.3)],
                &[pick(0.36, 0.45), pick(0.45, 0.55), pick(0.35, 0.5)],
                6,
            ),
            0.2,
        );
        // wrinkles of the snarl
        for j in (0..2).map(f64::from) {
            if !cfg.fdm {
                f.sub(
                    limb(
                        &[pp(sx * 0.12, -2.3 + 0.42 * j, 0.62 + 0.18 * j), pp(sx * 0.62, -2.2 + 0.42 * j, 0.32 + 0.16 * j)],
                        &[0.12, 0.09],
                        6,
                    ),
                    0.05,
                );
            }
        }
        let (b0, tip) = (pp(sx * 1.35, 0.35, 1.25), pp(sx * 3.3, 2.0, 1.75));
        let op = (mm * v(sx * 0.5, -0.75, 0.75)).unit();
        // ears flat
        f.add(FlatCone::new(b0, tip, 1.15, pick(0.32, 0.5), pick(0.85, 1.25), op.cross(tip - b0).unit()).rounded(0.3), 0.25);
        f.sub(limb(&[b0 + op * 0.55 + (tip - b0) * 0.12, b0 + op * 0.6 + (tip - b0) * 0.62], &[0.55, 0.22], 6), 0.15);
    }
    f.add(ee(v(0.0, -3.0, 0.08), v(0.5, 0.34, 0.32), 0.0, 0.0, 0.0), 0.07); // nose
    f.sub(ee(v(0.0, -3.25, -0.4), v(0.09, 0.3, 0.35), 0.0, 0.0, 0.0), 0.08);
    // fur over the head, neck and forelegs
    let aa = pick(0.68, 0.55);
    // mane down the neck
    let mut reg = vec![
        LockFur::new(cfg, vec![(pp(0.0, 1.4, 0.6), vv(0.2, -0.6, 11.2), 2.7)], v(0.0, 0.5, -1.0), 0.8, 2.1, 0.5 * aa, SEED + 1),
        LockFur::new(
            cfg,
            vec![(pp(-1.7, 0.2, -0.9), pp(-1.9, 0.9, -1.4), 1.3)],
            mm * v(-0.7, 0.7, -0.8),
            0.6,
            1.6,
            0.42 * aa,
            SEED + 2,
        ),
        LockFur::new(
            cfg,
            vec![(pp(1.7, 0.2, -0.9), pp(1.9, 0.9, -1.4), 1.3)],
            mm * v(0.7, 0.7, -0.8),
            0.6,
            1.6,
            0.42 * aa,
            SEED + 3,
        ),
        LockFur::new(
            cfg,
            vec![(pp(0.0, -0.6, 1.2), pp(0.0, 0.8, 1.6), 1.6)],
            mm * v(0.0, 1.0, 0.1),
            0.45,
            1.1,
            0.14 * aa,
            SEED + 4,
        ),
    ];
    for (i, (a, b, c)) in [(sr, er, wr), (sl, el, wl)].into_iter().enumerate() {
        reg.extend([
            LockFur::new(cfg, vec![(a, b, 1.9)], (b - a).unit(), 0.7, 1.8, 0.42 * aa, SEED + 5 + 2 * i as u64),
            LockFur::new(cfg, vec![(b, c, 1.3)], (c - b).unit(), 0.55, 1.4, 0.28 * aa, SEED + 6 + 2 * i as u64),
        ]);
    }
    let none = LockFur::new(cfg, vec![], v(0.0, 0.0, -1.0), 1.0, 1.0, 0.0, SEED);
    let quiet = vec![
        (pp(0.0, -2.2, -0.2), pp(0.0, -3.2, -2.4), 1.5),
        (pp(-1.05, -1.6, 0.7), pp(1.05, -1.6, 0.7), 0.75),
        (pp(-1.7, 0.7, 1.5), pp(-3.3, 2.0, 1.75), 1.0),
        (pp(1.7, 0.7, 1.5), pp(3.3, 2.0, 1.75), 1.0),
    ];
    fur_pass(&mut f, &reg, &none, &quiet, 0.7);
    paw(cfg, &mut f, wr, v(0.05, -1.0, -0.25).unit(), v(0.0, -0.25, 1.0).unit(), 0.18, 0.25);
    paw(cfg, &mut f, wl, v(-0.12, -0.85, 0.5).unit(), v(0.0, 0.5, 0.85).unit(), 0.3, 0.45);
    let head_top = hc[2] + 1.9 - h;
    // scree, skull, edelweiss
    let mut g = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, h + 6.0), cfg.vox(0.097));
    let rock = crust(SEED, 0.16, 0.07, 1.5);
    for (x, y, z, ex, ey, ez, ax, ay, az) in [
        (-3.7, -5.4, 1.3, 2.6, 1.9, 1.4, 6.0, -5.0, 12.0),
        (1.6, 2.4, 1.0, 3.4, 2.6, 1.3, 12.0, 8.0, 30.0),
        (2.6, 3.4, 2.6, 2.4, 1.9, 0.9, -14.0, 12.0, 70.0),
        (-8.0, 1.0, 0.7, 1.9, 1.5, 0.8, 16.0, 14.0, 40.0),
        (-7.0, 7.0, 0.6, 1.8, 1.4, 0.7, -16.0, -10.0, 10.0),
        (3.6, 9.4, 0.5, 1.6, 1.2, 0.7, -18.0, 6.0, 60.0),
        (10.0, 4.6, 0.4, 1.1, 1.3, 0.6, 5.0, 18.0, 20.0),
        (-8.2, -3.4, 0.4, 1.2, 1.0, 0.6, 14.0, 0.0, 75.0),
        (0.6, -6.6, 0.3, 1.2, 0.9, 0.6, 8.0, -12.0, 35.0),
    ] {
        g.add(Displace(Cuboid(vv(x, y, z), v(ex, ey, ez), 0.3, rot(ax, ay, az)), rock.clone(), 0.2), 0.12);
    }
    // small rubble
    for _ in 0..26 {
        let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(3.0, 10.6));
        let e = rng.uniform(0.35, 0.7);
        let turn = [rng.uniform(-30.0, 30.0), rng.uniform(-30.0, 30.0), rng.uniform(0.0, 90.0)];
        g.add(Cuboid(vv(r * a.cos(), r * a.sin(), 0.15), v(e * 1.2, e, e * 0.8), 0.12, rot(turn[0], turn[1], turn[2])), 0.06);
    }
    let sc = vv(-0.6, -8.9, 1.15); // chamois skull
    let n = rot(12.0, 0.0, -62.0);
    let s = |x: f64, y: f64, z: f64| sc + n * v(x, y, z);
    g.add(Ellipsoid(s(0.0, 0.9, 0.2), v(1.0, 1.1, 0.95), n), 0.1);
    g.add(limb(&[s(0.0, 0.6, 0.1), s(0.0, -0.8, -0.2), s(0.0, -1.8, -0.45)], &[0.85, 0.6, 0.48], 6), 0.2);
    for sx in [-1.0, 1.0] {
        g.sub(Sphere(s(sx * 0.85, 0.25, 0.4), 0.42), 0.06);
        g.sub(Ellipsoid(s(sx * 0.24, -2.1, -0.2), v(0.15, 0.45, 0.2), n), 0.04);
        let r = pick(0.42, 0.55);
        // hooked horns
        g.add(
            limb(
                &[s(sx * 0.45, 0.9, 0.9), s(sx * 0.6, 0.9, 2.3), s(sx * 0.75, 1.5, 3.1), s(sx * 0.8, 2.3, 2.9)],
                &[r, r * 0.95, r * 0.85, pick(0.3, 0.5)],
                6,
            ),
            0.08,
        );
    }
    for (x, y, z, r) in [(-6.6, -7.4, 1.7, 1.25), (7.2, 8.0, 1.6, 1.05), (-9.6, 4.2, 1.6, 1.15)] {
        let b = vv(x, y, -0.1);
        g.add(limb(&[b, b + v(0.1, 0.0, z * 0.5), b + v(0.0, 0.0, z)], &[0.45, pick(0.36, 0.5), 0.45], 6), 0.05);
        for i in 0..7 {
            let a = 2.0 * PI * i as f64 / 7.0;
            let d = v(a.cos(), a.sin(), if i % 2 != 0 { 0.12 } else { 0.4 });
            g.add(
                FlatCone::new(
                    b + v(0.0, 0.0, z),
                    b + v(0.0, 0.0, z) + d * r,
                    0.42,
                    pick(0.3, 0.5),
                    pick(0.64, 1.2),
                    v(-a.sin(), a.cos(), 0.0),
                )
                .rounded(0.2),
                0.06,
            );
        }
        for i in (0..4).map(f64::from) {
            let a = PI / 2.0 * i;
            g.add(Sphere(b + v(0.24 * a.cos(), 0.24 * a.sin(), z + 0.38), 0.28), 0.05);
        }
        g.add(Ellipsoid(b + v(0.0, 0.0, z + 0.1), v(0.6, 0.6, 0.35), M3::ID), 0.05);
    }
    let base = textured_base(dd, Style::Rocky, SEED, cfg)?;
    let mut parts = vec![base];
    for mut q in [g, f] {
        q.map(|p, d| d.max(h - 0.6 - p[2]));
        q.map(|p, d| d.max(p[0].hypot(p[1]) - (r_top - 0.25)));
        parts.push(q.to_solid()?);
    }
    Ok(Built { info: vec![("head_top", head_top)], ..largest(Manifold::batch_union(&parts)).into() })
}

//! Mezzoloth, Medium, 25 mm base: a beetle-shelled, four-armed fiend soldier who fights for whoever pays.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, V3, interp, linspace, rot, v};
use crate::kits::arthro::{Shell, jointed_plated};
use crate::kits::monster::undead::ik;
use crate::kits::undead::spline;
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::sdf::{Cone, Displace, Ellipsoid, Field, Func, Local, Prim, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

fn taper(r0: f64, r1: f64, n: usize, p: f64) -> Vec<f64> {
    linspace(0.0, 1.0, n).map(|t| r0 + (r1 - r0) * t.powf(p)).collect()
}

/// 0 to 1 over each unit of t, with a short return.
fn saw(t: f64) -> f64 {
    let q = t - t.floor();
    if q < 0.84 { q / 0.84 } else { (1.0 - q) / 0.16 }
}

/// A function of the coordinates in the frame r at c.
fn local(c: V3, r: M3, shape: impl Fn(V3) -> f64) -> impl Fn(V3) -> f64 {
    move |p| shape(r.inv(p - c))
}

/// Smooth taper through pts to a point of radius r1; n points per span.
fn horn(cfg: &Cfg, f: &mut Field, pts: &[V3], r0: f64, r1: f64, k: f64, p: f64, n: usize) -> Vec<V3> {
    let q = spline(pts, n);
    f.add(Tube::new(&q, &taper(r0, cfg.tip(r1), q.len(), p), false), k);
    q
}

fn limb(cfg: &Cfg, f: &mut Field, pts: &[V3], prof: &[[f64; 4]], up: V3, k: f64) {
    let mut ops = Vec::new();
    let shell = Shell { flat: 0.88, square: 2.5, keels: 4, amp: cfg.pick(0.13, 0.0), phase: 0.0 };
    jointed_plated(cfg, &mut ops, pts, prof, |_| up, shell, 0.95, (k, 0.12));
    f.apply_ops(&ops);
}

/// Leaf blade of diamond section from c along the frame's third axis: half width w, half thickness t, length ln.
fn blade(cfg: &Cfg, c: V3, m: M3, w: f64, t: f64, ln: f64) -> impl Prim {
    let edge = cfg.pick(0.33, 0.6); // half thickness kept at the edge
    let shape = move |p: V3| {
        let q = (p[2] / ln).clamp(0.0, 1.0);
        let hw = interp(q, &[0.0, 0.12, 0.32, 0.6, 0.85, 1.0], &[0.3, 0.7, 1.0, 0.8, 0.42, 0.16]) * w;
        let ht = (t * (1.0 - p[0].abs() / (w * 1.15))).max(edge) * interp(q, &[0.0, 0.8, 1.0], &[1.0, 1.0, 0.75]);
        ((p[0].abs() - hw).max(p[1].abs() - ht) * 0.85).max((-p[2]).max(p[2] - ln))
    };
    let (end, e) = (c + m.0[2] * ln, V3::splat(w + 0.3));
    Func(local(c, m, shape), c.min(end) - e, c.max(end) + e)
}

/// Claw closed round a haft (radius r) at p: a palm on the wrist's side, three fingers and an opposed thumb.
fn grip(cfg: &Cfg, f: &mut Field, p: V3, axis: V3, wrist: V3, r: f64) {
    let a = axis.unit();
    let w = wrist - p;
    let w = (w - a * w.dot(a)).unit();
    let s = a.cross(w);
    let fr = cfg.pick(0.42, 0.55);
    let rr = r + fr * 0.75;
    f.add(Ellipsoid(p + w * (r + 0.6), v(0.85, 0.75, 1.35), M3([s, w, a])), 0.3);
    for (dz, sg, a1) in [(0.98, 1.0, 235.0), (0.0, 1.0, 245.0), (-0.98, 1.0, 235.0), (0.45, -1.0, 120.0)] {
        let q = linspace(20.0, a1, 14)
            .map(f64::to_radians)
            .map(|t| p + a * dz + (w * t.cos() + s * sg * t.sin()) * rr)
            .collect::<Vec<_>>();
        f.add(Tube::new(&q, &taper(fr * 1.12, fr * 0.8, q.len(), 1.4), false), 0.06);
        let t = 80.0_f64.to_radians();
        f.add(Sphere(p + a * dz + (w * t.cos() + s * sg * t.sin()) * (rr + 0.08), fr * 1.25), 0.08); // knuckle
    }
}

/// Open claw: three spread, hooked fingers along d and a thumb, curling toward `palm`.
fn claw(cfg: &Cfg, f: &mut Field, wr: V3, d: V3, palm: V3, ln: f64) {
    let d = d.unit();
    let n = (palm - d * palm.dot(d)).unit();
    let s = d.cross(n);
    f.add(Ellipsoid(wr + d * 0.95, v(1.35, 0.8, 1.35), M3([s, n, d])), 0.35);
    for (sp, off, l) in [(-0.55, -0.85, 0.92), (0.0, 0.0, 1.05), (0.55, 0.85, 0.92)] {
        let b = wr + d * 1.7 + s * off;
        let e = (d + s * sp).unit();
        let k1 = b + e * ln * 0.42 - n * 0.25;
        let k2 = k1 + (e + n * 0.45).unit() * ln * 0.3 * l;
        f.add(Cone(b, k1, 0.62, 0.52), 0.15);
        f.add(Sphere(k1 - n * 0.05, 0.64), 0.08);
        horn(cfg, f, &[k1, k2, k2 + (e * 0.6 + n).unit() * ln * 0.34 * l], 0.55, 0.2, 0.06, 1.4, 6);
    }
    for sg in [1.0] {
        let b = wr + d * 0.7 + s * sg * 1.1;
        let k1 = b + (s * sg + n * 0.6 + d * 0.2).unit() * ln * 0.34;
        f.add(Cone(b, k1, 0.62, 0.52), 0.15);
        f.add(Sphere(k1, 0.6), 0.08);
        horn(
            cfg,
            f,
            &[k1, k1 + (s * sg * 0.3 + n + d * 0.5).unit() * ln * 0.25, k1 + (n + d).unit() * ln * 0.5],
            0.52,
            0.2,
            0.06,
            1.4,
            6,
        );
    }
}

/// Trident from butt a to collar b; the tines spread along `tines`.
fn trident(cfg: &Cfg, f: &mut Field, a: V3, b: V3, tines: V3) {
    let d = (b - a).unit();
    let s = (tines - d * tines.dot(d)).unit();
    let n = d.cross(s);
    let mm = M3([s, n, d]);
    let r = cfg.pick(0.52, 0.6);
    f.add(Cone(a - d * 0.6, b, r, r), 0.0);
    f.add(Cone(a + d * 0.2, a + d * 1.6, 0.85, 0.7), 0.1);
    for z in [0.0, 0.75, 1.5] {
        f.add(Ring(b - d * (1.9 - z), d.unit(), r + 0.1, 0.32), 0.05);
    }
    f.add(Ellipsoid(b + d * 0.2, v(1.2, 0.75, 0.95), mm), 0.25);
    let th = cfg.pick(0.48, 0.62);
    // centre tine: a leaf blade with a mid-rib
    f.add(Cone(b, b + d * 3.0, 0.6, 0.5), 0.15);
    f.add(blade(cfg, b + d * 2.4, mm, cfg.pick(1.35, 1.15), th * 1.15, 5.9), 0.08);
    for g in [-1.0, 1.0] {
        horn(
            cfg,
            f,
            &[b, b + s * g * 1.35 + d * 0.35, b + s * g * 2.35 + d * 1.6, b + s * g * 2.35 + d * 3.6, b + s * g * 2.3 + d * 5.0],
            0.62,
            0.24,
            0.12,
            2.5,
            6,
        );
        f.add(blade(cfg, b + s * g * 2.3 + d * 2.5, mm, cfg.pick(0.85, 0.62), th * 1.15, 4.0), 0.08);
        if cfg.fdm {
            // no room for a printable barb
            continue;
        }
        let m = b + s * g * 2.45 + d * 3.4;
        horn(cfg, f, &[m, m + s * g * 0.5 - d * 0.35, m + s * g * 0.95 - d * 1.05], 0.5, 0.26, 0.1, 1.4, 4); // barb
    }
}

/// Coin with a raised rim (resin), axis n.
fn coin(cfg: &Cfg, c: V3, n: V3) -> impl Prim {
    let (r, t) = (0.95, cfg.pick(0.46, 0.5));
    let face = t - cfg.pick(0.12, 0.0);
    let shape = move |p: V3| {
        let d = p - c;
        let a = d.dot(n);
        let q = (d.dot(d) - a * a).max(0.0).sqrt();
        (q - r).max(a.abs() - if q > r - 0.25 { t } else { face })
    };
    Func(shape, c - V3::splat(1.2), c + V3::splat(1.2))
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1144;
    let diam = 25.0;
    let (r_b, hh, r_top) = base_dims(diam);
    let fdm = cfg.fdm;
    let mut f =
        Field::new(v(-r_b - 0.4, -r_b - 0.4, hh - 0.7), v(r_b + 0.4, r_b + 0.4, hh + 37.0), cfg.vox(cfg.pick(0.124, 0.132)));
    let pp = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let up = v(0.0, 0.0, 1.0);
    let grit = Noise3::new(0.8, seed + 1);
    let stone = |p: V3| 0.22 * grit.at(p);
    // trunk, leaning forward: belly plates, then the shell behind
    let chest = pp(0.0, 0.6, 16.8);
    let mc = rot(14.0, 0.0, 0.0);
    let cc = Local { c: chest, r: mc, s: 1.0 };
    let bc = cc.p(v(0.0, -0.3, -3.0));
    f.add(
        Displace(Ellipsoid(bc, v(4.2, 3.5, 6.6), mc), local(bc, mc, |p| -0.36 * saw((-p[2] - 0.03 * p[0] * p[0]) / 1.65)), 0.4),
        0.0,
    );
    f.add(cc.ell(v(0.0, -0.4, 2.0), v(4.9, 3.2, 3.2), M3::ID), 0.8);
    for sx in [-1.0, 1.0] {
        // breast plates
        f.add(cc.ell(v(sx * 1.75, -2.5, 1.5), v(1.9, 1.2, 1.6), rot(0.0, sx * 18.0, 0.0)), 0.15);
    }
    for sx in [-1.0, 1.0] {
        // wing cases, striate, flared to a point
        let (ec, re) = (cc.p(v(sx * 2.05, 2.2, -2.2)), mc * rot(-5.0, sx * -5.0, 0.0));
        let amp = cfg.pick(0.17, 0.0);
        let striae = local(ec, re, move |V3([x, y, z])| {
            amp * ((2.0 * PI * (x + 0.02 * x * z.abs()) / 1.05).cos() - 0.25).clamp(0.0, 1.0) * (y - 0.4).clamp(0.0, 1.0)
        });
        f.add(Displace(Ellipsoid(ec, v(3.05, 3.0, 8.0), re), striae, 0.2), 0.05);
        horn(
            cfg,
            &mut f,
            &[cc.p(v(sx * 2.4, 3.0, -7.6)), cc.p(v(sx * 2.8, 4.0, -9.8)), cc.p(v(sx * 3.1, 5.2, -11.6))],
            1.35,
            0.3,
            0.5,
            1.0,
            6,
        );
        let rim = [v(sx * 5.0, 1.6, 1.6), v(sx * 5.25, 1.7, -2.0), v(sx * 4.9, 2.2, -5.6), v(sx * 3.5, 3.0, -8.8)]
            .into_iter()
            .map(|p| cc.p(p))
            .collect::<Vec<_>>();
        let q = spline(&rim, 6);
        f.add(Tube::new(&q, &vec![0.5; q.len()], false), 0.2);
    }
    // pronotum: a rimmed shield over the shoulders with two short horns
    f.add(cc.ell(v(0.0, 1.1, 4.2), v(6.1, 4.2, 3.0), M3::ID), 0.12);
    let q = linspace(-PI * 0.72, PI * 0.72, 40)
        .map(|a| cc.p(v(6.15 * a.sin(), 1.1 + 4.25 * a.cos() * 1.0, 3.2 + 0.5 * (2.0 * a).cos())))
        .collect::<Vec<_>>();
    f.add(Tube::new(&q, &vec![0.52; q.len()], false), 0.15);
    for sx in [-1.0, 1.0] {
        horn(
            cfg,
            &mut f,
            &[cc.p(v(sx * 4.5, 0.8, 5.4)), cc.p(v(sx * 6.0, 0.9, 7.0)), cc.p(v(sx * 6.5, 0.6, 8.9))],
            1.0,
            0.25,
            0.35,
            1.4,
            6,
        );
        for [y, z] in [[3.7, 5.5], [4.7, 4.4]] {
            f.add(cc.sphere(v(sx * 1.7, y, z), 0.55), 0.25);
        }
    }
    // legs: hip, high knee, hock, foot; the left one forward
    for (sx, hip, knee, hock, ball, yaw) in [
        (-1.0, pp(-2.6, 0.8, 9.6), pp(-6.4, -2.6, 10.4), pp(-6.2, 3.6, 5.2), pp(-6.6, 0.4, 1.0), -14.0),
        (1.0, pp(2.6, 0.6, 9.6), pp(6.0, -4.6, 10.0), pp(6.4, 0.4, 4.8), pp(6.2, -3.6, 1.0), 12.0),
    ] {
        f.add(Ellipsoid(hip, v(2.3, 2.5, 2.4), M3::ID), 0.6);
        limb(
            cfg,
            &mut f,
            &[hip, knee, hock, ball],
            &[[1.7, 2.0, 1.35, 0.4], [1.15, 1.45, 0.9, 0.35], [0.85, 1.0, 0.95, 0.5]],
            v(sx, 0.0, 0.4),
            0.5,
        );
        f.add(Sphere(knee, 1.3), 0.15);
        f.add(Sphere(hock, 0.98), 0.12);
        let o = (knee - (hip + hock) / 2.0).unit();
        horn(cfg, &mut f, &[knee + o * 0.4, knee + o * 1.8 + up * 0.35, knee + o * 2.6 + up * 1.2], 0.8, 0.25, 0.2, 1.4, 6);
        horn(cfg, &mut f, &[hock, hock + v(0.0, 1.4, 0.3), hock + v(0.0, 2.2, 0.9)], 0.62, 0.25, 0.15, 1.4, 6);
        for t in [0.3, 0.55, 0.78] {
            // tibial spurs
            let m = knee * (1.0 - t) + hock * t;
            f.add(Cone(m, m + v(sx * 1.6, 0.5, -0.5), 0.5, cfg.tip(0.24)), 0.12);
        }
        let ff = Local { c: ball, r: rot(0.0, 0.0, yaw), s: 1.0 };
        f.add(ff.ell(v(0.0, -0.2, -0.1), v(1.35, 1.5, 0.95), M3::ID), 0.35);
        for g in [-1.0, 1.0] {
            // two forward claws
            horn(
                cfg,
                &mut f,
                &[
                    ff.p(v(g * 0.6, -0.8, 0.0)),
                    ff.p(v(g * 1.15, -2.2, 0.55)),
                    ff.p(v(g * 1.35, -3.5, 0.15)),
                    ff.p(v(g * 1.25, -4.3, -0.75)),
                ],
                0.78,
                0.26,
                0.15,
                1.4,
                6,
            );
        }
        horn(cfg, &mut f, &[ff.p(v(0.0, 0.8, -0.1)), ff.p(v(0.0, 2.0, 0.1)), ff.p(v(0.0, 2.8, -0.7))], 0.7, 0.28, 0.2, 1.4, 6);
    }
    // trident, grounded at its right
    let (ta, tb) = (pp(-7.0, -8.2, 0.2), pp(-7.9, -5.3, 26.2));
    let td = (tb - ta).unit();
    let hr = cfg.pick(0.52, 0.6);
    let (g1, g2) = (ta + td * 20.2, ta + td * 13.6);
    if !fdm {
        // grip binding between the hands
        let q = linspace(0.0, 1.0, 90)
            .zip(linspace(0.0, 2.0 * PI * 6.0, 90))
            .map(|(t, a)| ta + td * (15.2 + 3.4 * t) + v(a.cos(), a.sin(), 0.0) * hr)
            .collect::<Vec<_>>();
        f.add(Tube::new(&q, &vec![0.18; q.len()], false), 0.05);
    }
    // arms: (shoulder, wrist, pole for the elbow, upper, fore)
    let (w_ul, w_ll) = (pp(7.5, -4.6, 21.8), pp(5.8, -6.4, 14.4));
    let arms = [
        (cc.p(v(-5.0, -0.8, 3.0)), g1 + v(0.55, 1.0, -0.15).unit() * 1.9, v(-1.0, 0.7, -0.35), 5.0, 4.8, 1.0),
        (cc.p(v(-3.9, -1.9, -0.6)), g2 + v(0.75, 1.0, 0.0).unit() * 1.8, v(-1.0, 0.5, -0.8), 4.0, 4.0, 0.88),
        (cc.p(v(5.0, -0.8, 3.0)), w_ul, v(0.8, 0.9, -1.0), 5.2, 5.2, 1.0),
        (cc.p(v(3.9, -1.9, -0.6)), w_ll, v(1.0, 0.6, -0.7), 4.3, 4.3, 0.88),
    ];
    for (sh, wr, pole, a, b, s) in arms.iter().copied() {
        let el = ik(sh, wr, a, b, pole);
        let sg = sh[0].signum();
        f.add(Ellipsoid(sh, v(1.9, 1.9, 1.9) * s, M3::ID), 0.45);
        limb(
            cfg,
            &mut f,
            &[sh, el, wr],
            &[[1.15 * s, 1.35 * s, 1.0 * s, 0.45], [0.95 * s, 1.3 * s, 0.85 * s, 0.4]],
            v(sg, 0.0, 0.6),
            0.35,
        );
        f.add(Sphere(el, 1.08 * s), 0.12);
        let o = (el - (sh + wr) / 2.0).unit();
        let reach = el + o * 2.4;
        let lim = if reach[0].hypot(reach[1]) > 11.9 { 0.8 } else { 1.0 };
        horn(cfg, &mut f, &[el, el + o * 1.3 * lim, el + o * 2.1 * lim + up * 0.5], 0.72, 0.25, 0.15, 1.4, 6);
        if s == 1.0 {
            // shoulder plate
            f.add(
                Displace(
                    Ellipsoid(sh + v(sg * 0.5, 0.0, 0.5), v(2.1, 2.2, 1.9), rot(0.0, sg * 30.0, 0.0)),
                    move |p: V3| -0.25 * saw((sh[2] - p[2]) / 1.3),
                    0.3,
                ),
                0.08,
            );
        }
    }
    grip(cfg, &mut f, g1, td, arms[0].1, hr);
    grip(cfg, &mut f, g2, td, arms[1].1, hr);
    claw(cfg, &mut f, w_ul, v(0.0, -0.1, 1.0), v(-0.45, -1.0, 0.0), 3.3);
    // purse on its cord, held in the lower left claw
    let pc = pp(5.8, -7.9, 9.4);
    let knot = pc + up * 2.5;
    grip(cfg, &mut f, pc + up * 3.9, v(1.0, 0.15, 0.0), w_ll, 0.45);
    f.add(Cone(pc + up * 3.9 - v(1.5, 0.2, 0.0), pc + up * 3.9 + v(1.5, 0.2, 0.0), 0.5, 0.5), 0.05);
    f.add(Cone(knot - up * 0.4, pc + up * 4.0, 0.62, 0.55), 0.1);
    let pleat = cfg.pick(0.16, 0.0);
    let fold = |p: V3| {
        let [x, y, z] = (p - pc).0;
        pleat * (9.0 * y.atan2(x)).cos() * ((z + 0.6) / 2.0).clamp(0.0, 1.0)
    };
    f.add(Displace(Ellipsoid(pc, v(1.95, 1.85, 1.9), M3::ID), fold, 0.2), 0.05);
    f.add(Cone(pc + up * 1.2, knot, 1.25, 0.72), 0.3);
    f.add(Ring(knot - up * 0.1, up.unit(), 0.72, 0.36), 0.05);
    f.add(Displace(Cone(knot, knot + up * 0.75, 0.6, 1.05), fold, 0.2), 0.1);
    for j in 0..5 {
        // coins pressing through the leather
        let a = -PI / 2.0 + (j as f64 - 2.0) * 0.62;
        f.add(Sphere(pc + v(1.55 * a.cos(), 1.5 * a.sin(), -0.7 + 0.5 * (j % 2) as f64), 0.62), 0.12);
    }
    // head, low under the shell's front edge
    let hc = pp(0.3, -5.2, 21.0);
    let mh = rot(10.0, 0.0, 10.0);
    let kk = Local { c: hc, r: mh, s: 1.0 };
    f.add(Cone(cc.p(v(0.0, -1.0, 3.6)), kk.p(v(0.0, 1.0, 0.0)), 2.7, 2.3), 0.4);
    f.add(kk.ell(v(0.0, 0.0, 0.0), v(2.9, 2.5, 2.05), M3::ID), 0.25);
    f.add(kk.ell(v(0.0, -1.7, -0.75), v(1.9, 1.3, 1.3), M3::ID), 0.3);
    f.add(kk.ell(v(0.0, -2.6, -0.3), v(1.25, 0.7, 0.6), M3::ID), 0.12); // clypeus
    for sx in [-1.0, 1.0] {
        let ec = kk.p(v(sx * 2.35, -1.1, 0.5));
        let en = (mh * v(sx, -0.75, 0.3)).unit();
        f.add(Sphere(ec, 1.2), 0.05);
        let u = en.cross(up).unit();
        let vv = u.cross(en);
        for (ring, m) in [(0.0_f64, 1), (0.48, 6), (0.95, 11)] {
            for j in 0..m {
                let a = 2.0 * PI * j as f64 / m as f64;
                let w = en * ring.cos() + (u * a.cos() + vv * a.sin()) * ring.sin();
                f.add(Sphere(ec + w * 1.05, 0.32), 0.03);
            }
        }
        // brow
        horn(
            cfg,
            &mut f,
            &[kk.p(v(sx * 0.7, -2.0, 1.1)), kk.p(v(sx * 2.0, -1.5, 1.85)), kk.p(v(sx * 3.4, 0.0, 1.8))],
            0.52,
            0.4,
            0.15,
            1.4,
            6,
        );
        // forked brow horn
        horn(
            cfg,
            &mut f,
            &[
                kk.p(v(sx * 0.15, -1.2, 1.5)),
                kk.p(v(sx * 0.35, -2.2, 3.0)),
                kk.p(v(sx * 1.15, -2.7, 4.2)),
                kk.p(v(sx * 1.55, -2.5, 5.3)),
            ],
            0.85,
            0.25,
            0.2,
            1.4,
            6,
        );
        // sickle mandibles, toothed inside
        let q = horn(
            cfg,
            &mut f,
            &[
                kk.p(v(sx * 1.35, -1.9, -1.2)),
                kk.p(v(sx * 2.45, -3.2, -1.9)),
                kk.p(v(sx * 2.2, -4.7, -2.7)),
                kk.p(v(sx * 0.75, -5.4, -3.3)),
            ],
            0.88,
            0.25,
            0.12,
            1.4,
            6,
        );
        let inn = mh * v(-sx, 0.1, -0.1);
        for i in [8, 12] {
            f.add(Cone(q[i], q[i] + inn * 1.25, 0.48, cfg.tip(0.2)), 0.06);
        }
        // palp
        horn(
            cfg,
            &mut f,
            &[kk.p(v(sx * 0.6, -2.0, -1.7)), kk.p(v(sx * 0.85, -2.9, -2.8)), kk.p(v(sx * 0.5, -3.0, -4.0))],
            0.45,
            0.36,
            0.1,
            1.0,
            6,
        );
        // antenna, swept back, clubbed
        let q = spline(
            &[
                kk.p(v(sx * 1.7, -1.7, 1.3)),
                kk.p(v(sx * 2.9, -2.0, 3.0)),
                kk.p(v(sx * 3.5, -0.6, 5.0)),
                kk.p(v(sx * 3.5, 1.4, 6.6)),
            ],
            6,
        );
        let ar = cfg.pick(0.36, 0.55);
        f.add(Tube::new(&q, &vec![ar; q.len()], false), 0.1);
        let e = (q[q.len() - 1] - q[q.len() - 2]).unit();
        for j in 0..3 {
            f.add(Sphere(q[q.len() - 1] + e * (0.1 + 0.62 * j as f64), 0.62 - 0.05 * j as f64), 0.05);
        }
    }
    // shell texture
    let (n1, n2) = (Noise3::new(1.1, seed + 3), Noise3::new(0.45, seed + 4));
    f.map(|p, d| if d.abs() < 0.4 { d + 0.05 * n1.at(p) + 0.035 * n2.at(p) } else { d });
    trident(cfg, &mut f, ta, tb, v(1.0, 0.1, 0.0));
    // ground: basalt columns, crusted lava, a cloven helmet, coins
    let column = |f: &mut Field, [x, y, r, ht, rot_, tilt]: [f64; 6]| {
        let (c, s) = (rot_.cos(), rot_.sin());
        let n = v(tilt * c, tilt * s, 1.0).unit();
        let top = pp(x, y, ht);
        let fn_ = |p: V3| {
            let (dx, dy) = (p[0] - x, p[1] - y);
            let d = (0..6).map(|k| rot_ + k as f64 * PI / 3.0).map(|a| dx * a.cos() + dy * a.sin()).fold(f64::MIN, f64::max) - r;
            let t = (p[0] - top[0]) * n[0] + (p[1] - top[1]) * n[1] + (p[2] - top[2]) * n[2];
            d.max(t) + stone(p) * 0.5
        };
        f.add(Func(fn_, pp(x - r * 1.3, y - r * 1.3, -0.6), pp(x + r * 1.3, y + r * 1.3, ht + 0.8)), 0.05);
    };
    for spec in [
        [-0.6, 9.0, 1.6, 5.4, 0.2, 0.2],
        [2.8, 8.6, 1.6, 3.6, 0.25, -0.15],
        [-3.9, 8.4, 1.55, 3.0, 0.2, 0.1],
        [1.2, 6.0, 1.5, 2.2, 0.2, 0.1],
        [5.7, 7.2, 1.4, 1.9, 0.3, 0.2],
        [-6.9, 7.0, 1.4, 1.6, 0.2, -0.1],
    ] {
        column(&mut f, spec);
    }
    for (x, y, r) in [(9.6, 3.0, 1.1), (-9.9, 3.2, 1.0), (-10.0, -2.6, 0.9), (1.2, 1.2, 1.0), (-3.0, -2.6, 0.8), (9.9, 0.4, 0.7)]
    {
        f.add(Displace(Ellipsoid(pp(x, y, 0.15), v(r * 1.2, r, r * 0.8), rot(8.0, 11.0, 53.0 * x)), &stone, 0.3), 0.2);
    }
    let lava = spline(&[pp(-2.6, 3.8, 0.3), pp(-1.2, 0.2, 0.3), pp(1.6, -2.4, 0.3), pp(1.4, -5.0, 0.3), pp(2.6, -7.6, 0.2)], 7);
    for (i, p) in lava.iter().copied().enumerate() {
        // raised crust, split by a channel with molten beads in it
        let w = 1.75 + 0.35 * (i as f64 * 1.9).sin();
        f.add(Displace(Ellipsoid(p - up * 0.2, v(w, w, 1.0), M3::ID), &stone, 0.3), 0.3);
    }
    let zig = lava
        .iter()
        .copied()
        .enumerate()
        .map(|(i, p)| p + v(0.3 * (-1.0_f64).powf(i as f64), 0.0, cfg.pick(0.9, 0.95)))
        .collect::<Vec<_>>();
    f.sub(Tube::new(&zig, &(0..zig.len()).map(|i| 0.38 + 0.1 * (i as f64 * 1.3).sin()).collect::<Vec<_>>(), false), 0.05);
    for i in (2..lava.len() - 1).step_by(5) {
        f.add(Sphere(zig[i] - up * 0.3, 0.5), 0.08);
    }
    let ss = Local { c: pp(-2.2, -8.4, 1.25), r: rot(-16.0, 20.0, 24.0), s: 1.0 }; // cloven helmet
    f.add(ss.ell(v(0.0, 0.0, 0.0), v(2.1, 2.3, 2.0), M3::ID), 0.1);
    f.add(
        Tube::new(
            &linspace(0.0, 2.0 * PI, 33).map(|a| ss.p(v(2.15 * a.cos(), 2.35 * a.sin(), -0.35))).collect::<Vec<_>>(),
            &vec![0.38; 33],
            false,
        ),
        0.05,
    );
    f.add(
        Tube::new(
            &linspace(0.1, PI - 0.1, 15).map(|a| ss.p(v(0.0, 2.25 * a.cos(), 2.05 * a.sin()))).collect::<Vec<_>>(),
            &vec![0.42; 15],
            false,
        ),
        0.08,
    );
    f.sub(ss.ell(v(0.0, -2.2, -0.75), v(0.95, 0.9, 0.5), M3::ID), 0.06);
    f.sub(ss.cone(v(0.5, -1.9, 2.0), v(1.9, 1.5, 1.4), 0.34, 0.34), 0.05);
    for [x, y, z, a] in [
        [6.4, -9.4, 0.55, 5.0],
        [8.2, -7.6, 0.5, -8.0],
        [5.2, -10.2, 0.75, 22.0],
        [8.9, -5.6, 0.5, 6.0],
        [7.0, -8.3, 0.95, -14.0],
        [4.6, -8.4, 0.5, 0.0],
    ] {
        let n = rot(a, a * 0.7, 0.0) * up;
        let c = pp(x, y, z);
        f.add(Cone(c - n * 0.02, c + n * 0.02, 0.3, 0.3), 0.0);
        f.add(coin(cfg, c, n), 0.03);
    }
    if fdm {
        // thicken every claw, spur and tine for a 0.4 mm nozzle
        f.map(|_, d| d - 0.15);
    }
    // trim to the base
    f.floor(hh - 0.6);
    f.map(|p, d| if p[2] < hh + 0.4 { d.max(p[0].hypot(p[1]) - (r_top - 0.2)) } else { d });
    f.within(r_b - 0.05);
    let head_top = kk.p(v(0.0, 0.0, 2.05))[2] - hh;
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    figure(largest(base.union(&f.to_solid()?)), &[("head_top", head_top)])
}

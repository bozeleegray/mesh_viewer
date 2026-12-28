//! Tyrannosaurus Rex (#1091), Huge in the SRD, on the 50 mm Large base like the other Huge figures: an old hunter
//! striding over the bones of an earlier meal, one foot coming down on the frill of a horned skull, head swung to its left
//! with the jaws open.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{frame, interp, linspace, rot, v, M3, UP, V3};
use crate::kits::arthro::{Station, Sweep};
use crate::kits::common::tube_chunks;
use crate::kits::dino::{fern, lattice, scale};
use crate::kits::monster::num::{one_piece, FieldExt};
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Field, Local, Op, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;

const GAPE: f64 = 31.0;
/// Returns (skin parts, hard parts added after the skin texture). L: x side, y up, z forward.
fn head(cfg: &Cfg, ll: &Local) -> (Vec<Op>, Vec<Op>) {
    let (mut mm, mut hh) = (Vec::new(), Vec::new());
    let lo = cfg.pick(0.25, 0.5);
    // upper skull; the palate is cut flat before the lower jaw goes on
    mm.push(add(ll.ell(v(0.0, 0.9, 0.2), v(3.35, 2.9, 3.0), M3::ID), 1.2));
    mm.push(add(ll.ell(v(0.0, 1.2, 4.2), v(2.45, 2.6, 4.6), M3::ID), 0.9));
    mm.push(add(ll.ell(v(0.0, 0.95, 8.4), v(2.05, 2.35, 3.8), M3::ID), 0.9));
    mm.push(add(ll.ell(v(0.0, 0.8, 10.3), v(1.85, 2.05, 2.0), M3::ID), 0.6));
    for sg in [-1.0, 1.0] {
        mm.push(add(ll.ell(v(sg * 2.1, 0.3, 1.8), v(1.35, 1.7, 2.3), M3::ID), 0.7)); // jaw muscle and cheekbone
        mm.push(add(ll.cone(v(sg * 1.55, 0.1, 3.4), v(sg * 1.25, 0.0, 10.6), 0.75, 0.7), 0.5));
        // lip
    }
    mm.push(sub(ll.cuboid(v(0.0, -3.55, 8.3), v(5.0, 3.0, 6.0), 0.3, M3::ID), 0.3));
    mm.push(sub(ll.ell(v(0.0, -0.5, 6.6), v(1.0, 0.8, 4.6), M3::ID), 0.3)); // vault of the palate
                                                                            // lower jaw, swung down about the hinge
    let jt = Local { c: ll.p(v(0.0, -1.0, 0.4)), r: ll.r * rot(GAPE, 0.0, 0.0), s: ll.s };
    for sg in [-1.0, 1.0] {
        let q = spline(&[v(sg * 2.35, 0.0, -0.4), v(sg * 2.1, -0.45, 3.0), v(sg * 1.6, -0.5, 6.4), v(sg * 0.75, -0.3, 9.3)], 5)
            .into_iter()
            .map(|p| jt.p(p))
            .collect::<Vec<_>>();
        mm.push(add(Tube::new(&q, &linspace(1.3, 0.85, q.len()).map(|tt| tt * ll.s).collect::<Vec<_>>(), true), 0.5));
    }
    mm.push(add(jt.ell(v(0.0, -1.05, 4.4), v(1.85, 1.15, 5.0), M3::ID), 0.6));
    mm.push(add(jt.ell(v(0.0, -0.7, 8.9), v(1.4, 1.25, 1.35), M3::ID), 0.5));
    mm.push(add(ll.ell(v(0.0, -1.7, -0.6), v(2.5, 2.2, 1.9), M3::ID), 0.9)); // throat
    for sg in [-1.0, 1.0] {
        // skin across the corner of the mouth
        mm.push(add(ll.ell(v(sg * 1.95, -1.15, 1.9), v(0.62, 1.35, 1.5), rot(GAPE / 2.0, 0.0, 0.0)), 0.5));
    }
    let q = spline(&[v(0.0, 0.0, 1.0), v(0.0, 0.25, 3.6), v(0.0, 0.35, 6.0), v(0.0, 0.75, 7.6)], 5)
        .into_iter()
        .map(|p| jt.p(p))
        .collect::<Vec<_>>();
    hh.push(add(Tube::new(&q, &linspace(1.0, 0.62, q.len()).map(|tt| tt * ll.s).collect::<Vec<_>>(), true), 0.2)); // tongue
                                                                                                                   // teeth:
                                                                                                                   // uneven,
                                                                                                                   // raked back
    let mut rng = Rng::new(5);
    let n = cfg.choose(9, 6);
    for sg in [-1.0, 1.0] {
        for (_, t) in linspace(0.0, 1.0, n).enumerate() {
            let z = 3.1 + 8.2 * t;
            let x = interp(z, &[3.0, 9.5, 11.3], &[1.75, 1.42, 0.72]);
            let ln = (1.0 + 0.95 * (PI * (0.25 + 0.8 * t).min(1.0)).sin()) * rng.uniform(0.78, 1.12);
            let b = v(sg * x, -0.35, z);
            hh.push(add(ll.cone(b, b + v(sg * 0.05, -ln, -0.25), cfg.pick(0.54, 0.62), lo), 0.06));
        }
        for t in linspace(0.0, 1.0, n - 1) {
            let z = 3.0 + 6.0 * t;
            let x = interp(z, &[3.0, 6.4, 9.0], &[1.95, 1.5, 0.75]);
            let ln = (0.85 + 0.45 * t) * rng.uniform(0.8, 1.15);
            let b = v(sg * x, 0.2, z);
            hh.push(add(jt.cone(b, b + v(0.0, ln, -0.15), cfg.pick(0.52, 0.6), lo), 0.06));
        }
    }
    // eyes, brows, nostrils, snout ridge
    for sg in [-1.0, 1.0] {
        let e = v(sg * 2.3, 1.85, 3.5);
        hh.push(sub(ll.ell(e + v(sg * 0.45, 0.0, 0.45), v(0.95, 0.72, 1.15), rot(0.0, sg * -30.0, 0.0)), 0.15));
        hh.push(add(ll.sphere(e + v(-sg * 0.05, 0.0, 0.15), 0.9), 0.03));
        hh.push(sub(ll.sphere(e + v(sg * 0.6, 0.0, 0.8), 0.26), 0.04));
        let q = spline(
            &[
                e + v(-sg * 0.45, 0.85, 1.7),
                e + v(sg * 0.15, 1.12, 0.4),
                e + v(sg * 0.2, 1.2, -0.7),
                e + v(sg * 0.05, 1.35, -1.7),
            ],
            5,
        )
        .into_iter()
        .map(|p| ll.p(p))
        .collect::<Vec<_>>();
        hh.push(add(
            Tube::new(
                &q,
                &linspace(0.0, 1.0, q.len()).map(|t| (0.55 + 0.05 * t) * ll.s + 0.22 * (PI * t).sin()).collect::<Vec<_>>(),
                true,
            ),
            0.25,
        ));
        // blunt brow horn
        hh.push(add(ll.cone(e + v(sg * 0.2, 1.0, -0.5), e + v(sg * 0.55, 1.9, -1.0), 0.75, cfg.pick(0.34, 0.52)), 0.35));
        hh.push(add(ll.ell(e + v(sg * 0.1, -0.78, 0.0), v(0.5, 0.26, 1.1), M3::ID), 0.18));
        hh.push(sub(ll.ell(v(sg * 1.5, 1.35, 11.2), v(0.55, 0.45, 0.65), rot(-25.0, 0.0, 0.0)), 0.12));
        hh.push(sub(ll.ell(v(sg * 2.35, 1.0, 6.1), v(0.6, 0.62, 1.2), M3::ID), 0.5));
        // hollow in front of the eye
    }
    for z in linspace(4.9, 10.6, 7) {
        let y = interp(z, &[4.9, 7.5, 10.6], &[3.5, 3.15, 2.65]);
        for sg in [-1.0, 1.0] {
            hh.push(add(ll.ell(v(sg * 0.5 + rng.uniform(-0.12, 0.12), y, z), v(0.55, 0.42, 0.52), M3::ID), 0.2));
        }
    }
    for k in 0..3 {
        // scars
        let z = 7.0 + 0.95 * k as f64;
        hh.push(sub(ll.cone(v(1.5, 2.6, z - 0.5), v(2.2, 0.6, z + 0.35), 0.2, 0.24), 0.08));
    }
    (mm, hh)
}

/// Hind leg and three-toed foot. drop: how far the toe tips lie below the ball of the foot.
fn leg(cfg: &Cfg, hip: V3, knee: V3, ankle: V3, ball: V3, yaw: f64, drop: f64) -> (Vec<Op>, Vec<Op>) {
    let (mut mm, mut hh) = (Vec::new(), Vec::new());

    let (_, _, w) = frame(knee - hip, UP);
    let (side, front) = (v(1.0, 0.0, 0.0), w.cross(v(1.0, 0.0, 0.0)).unit());
    let rr = M3([side, front, side.cross(front)]);
    mm.push(add(Ellipsoid(hip + (knee - hip) * 0.36, v(3.0, 4.9, 6.4), rr), 0.7));
    mm.push(add(Cone(hip + (knee - hip) * 0.5, knee, 3.2, 2.15), 0.8));
    mm.push(add(Sphere(knee + (knee - ankle).unit() * 0.1, 1.95), 0.5));
    let d = ankle - knee;
    mm.push(add(Cone(knee, ankle, 1.9, 1.15), 0.7));
    let back = v(0.0, 1.0, 0.25).unit();
    let (ca, cb, cw) = frame(d, UP);
    mm.push(add(Ellipsoid(knee + d * 0.34 + back * 0.95, v(1.95, 2.25, 3.3), M3([ca, cb, cw])), 0.8)); // calf
    mm.push(add(Sphere(ankle, 1.3), 0.4));
    mm.push(add(Cone(ankle, ball, 1.15, 1.25), 0.5));
    mm.push(add(Cone(ankle + back * 0.5, knee + d * 0.5 + back * 1.4, 0.5, 0.7), 0.5)); // tendon
    let tip = cfg.pick(0.3, 0.5);
    for [ang, ln] in [[-33.0, 3.5], [0.0, 4.4], [33.0, 3.5]] {
        let t = (ang + yaw).to_radians();
        let o = v(t.sin(), -t.cos(), 0.0);
        let pp = [0.0, 0.4, 0.72, 1.0]
            .into_iter()
            .map(|s| ball + o * ln * s - v(0.0, 0.0, drop * s * s + 0.15) + v(0.0, 0.0, 0.35 * (PI * s).sin()))
            .collect::<Vec<_>>();
        for (i, r) in [1.05, 0.98, 0.88].into_iter().enumerate() {
            mm.push(add(Cone(pp[i], pp[i + 1], r, r * 0.9), 0.3));
            mm.push(add(Sphere(pp[i + 1] - v(0.0, 0.0, 0.12), r * 1.02), 0.2));
        }
        let q = spline(&[pp[3] + v(0.0, 0.0, 0.25), pp[3] + o * 1.1 + v(0.0, 0.0, 0.3), pp[3] + o * 2.1 - v(0.0, 0.0, 0.5)], 5);
        hh.push(add(Tube::new(&q, &linspace(0.72, tip, q.len()).collect::<Vec<_>>(), true), 0.08));
    }
    let t = yaw.to_radians();
    let o = v(t.sin(), -t.cos(), 0.0);
    let s = v(-o[1], o[0], 0.0) * (if hip[0] > 0.0 { -1.0 } else { 1.0 });
    let b = ball - o * 0.7 + v(0.0, 0.0, 0.7);
    let q = spline(&[b, b - o * 0.9 + s * 0.9 - v(0.0, 0.0, 0.2), b - o * 1.5 + s * 1.5 - v(0.0, 0.0, 1.0)], 4);
    hh.push(add(Tube::new(&q, &linspace(0.75, tip.max(0.25), q.len()).collect::<Vec<_>>(), true), 0.2));
    (mm, hh)
}

/// Short arm, folded, with two hooked claws.
fn arm(cfg: &Cfg, sh: V3, sg: f64) -> (Vec<Op>, Vec<Op>) {
    let (mut mm, mut hh) = (Vec::new(), Vec::new());
    let sh = sh;
    let el = sh + v(sg * 0.9, 1.0, -2.6);
    let wr = el + v(sg * 0.1, -2.6, -0.3);
    mm.push(add(Ellipsoid(sh + v(0.0, 0.1, -0.4), v(1.3, 1.7, 1.9), M3::ID), 0.8));
    mm.push(add(Cone(sh, el, 1.15, 0.85), 0.5));
    mm.push(add(Cone(el, wr, 0.88, 0.66), 0.35));
    mm.push(add(Sphere(wr, 0.8), 0.3));
    let tip = cfg.pick(0.28, 0.5);
    for k in [-1.0, 1.0] {
        let f = wr + v(k * 0.62, -1.15, -0.25);
        mm.push(add(Cone(wr + v(k * 0.25, -0.2, 0.0), f, 0.55, 0.5), 0.15));
        let q = spline(&[f, f + v(k * 0.1, -0.75, -0.35), f + v(k * 0.1, -0.85, -1.35)], 5);
        hh.push(add(Tube::new(&q, &linspace(0.5, tip, q.len()).collect::<Vec<_>>(), true), 0.06));
    }
    (mm, hh)
}

/// Weathered skull of a horned grazer. L: x side, y up, z toward its beak; the frill lies behind it.
fn relic(cfg: &Cfg, ll: &Local) -> Vec<Op> {
    let mut ops = Vec::new();
    let ff = rot(66.0, 0.0, 0.0); // frill leans back on the ground
    let c = v(0.0, 1.6, -4.0);
    ops.push(add(ll.ell(c, v(5.6, 4.9, 0.95), ff), 0.0));
    for sg in [-1.0, 1.0] {
        ops.push(sub(ll.ell(c + ff * v(sg * 2.75, 0.7, 0.0), v(1.25, 1.6, 2.2), ff), 0.25));
    }
    for t in linspace(-8.0, 188.0, 11).map(f64::to_radians) {
        let p = c + ff * v(5.2 * t.cos(), 4.55 * t.sin(), 0.0);
        let q = c + ff * v(6.3 * t.cos(), 5.5 * t.sin(), 0.0);
        ops.push(add(ll.cone(p, q, 0.85, cfg.pick(0.42, 0.55)), 0.25));
    }
    ops.push(add(ll.ell(v(0.0, 0.9, 0.0), v(2.3, 2.1, 3.0), M3::ID), 0.7));
    ops.push(add(ll.ell(v(0.0, 0.2, 3.4), v(1.45, 1.6, 2.7), M3::ID), 0.6));
    let q = spline(&[v(0.0, 0.9, 4.4), v(0.0, 0.6, 5.9), v(0.0, -0.7, 6.7)], 5).into_iter().map(|p| ll.p(p)).collect::<Vec<_>>();
    ops.push(add(Tube::new(&q, &linspace(1.15, cfg.pick(0.35, 0.55), q.len()).collect::<Vec<_>>(), true), 0.35));
    ops.push(add(ll.cone(v(0.0, 1.4, 4.0), v(0.0, 2.9, 4.6), 0.85, cfg.pick(0.35, 0.55)), 0.3));
    for sg in [-1.0, 1.0] {
        ops.push(add(ll.cone(v(sg * 1.9, -0.4, 0.3), v(sg * 3.1, -1.1, -0.6), 0.9, 0.5), 0.4));
        ops.push(sub(ll.sphere(v(sg * 2.15, 0.9, 1.0), 0.95), 0.12)); // orbit
        ops.push(sub(ll.ell(v(sg * 1.35, 0.4, 3.9), v(0.6, 0.6, 1.0), M3::ID), 0.12));
        let mut ww = spline(&[v(sg * 1.3, 2.1, 0.2), v(sg * 1.8, 3.8, 0.9), v(sg * 2.2, 5.0, 2.4), v(sg * 2.1, 5.8, 4.2)], 6);
        let mut r = linspace(1.05, cfg.pick(0.3, 0.52), ww.len()).collect::<Vec<_>>();
        if sg > 0.0 {
            // snapped horn
            ww.truncate(8);
            r.truncate(8);
        }
        ops.push(add(Tube::new(&ww.iter().copied().map(|p| ll.p(p)).collect::<Vec<_>>(), &r, true), 0.25));
        if sg > 0.0 {
            let (e, d) = (ll.p(ww[ww.len() - 1]), (ll.r * (ww[ww.len() - 1] - ww[ww.len() - 2])).unit());
            let (a, b, c) = frame(d + v(0.25, 0.1, 0.0), UP);
            ops.push(sub(Cuboid(e + d, v(1.6, 1.6, 0.95), 0.05, M3([a, b, c])), 0.05));
        }
    }
    for [p, q] in
        [[v(0.4, 2.9, -0.5), v(-0.7, 2.5, -2.2)], [v(-0.7, 2.5, -2.2), v(0.3, 3.0, -3.6)], [v(0.2, 1.8, 2.0), v(0.9, 1.6, 3.4)]]
    {
        ops.push(sub(ll.cone(p, q, cfg.pick(0.2, 0.26), cfg.pick(0.2, 0.26)), 0.05));
        // cracks
    }
    ops
}

/// Scale mosaic, feature scales, folds and belly bands, set into the field near its surface.
fn skin(cfg: &Cfg, f: &mut Field, seed: u64, hh: f64, ll: &Local) {
    let mut rng = Rng::new(seed);
    let a = cfg.pick(0.82, 1.35);
    let (small, large) = (lattice(f, a, 0.38, &mut rng), lattice(f, 4.0, 0.45, &mut rng));
    let noise = Noise3::new(3.0, seed + 3);
    let before = Field { d: f.d.clone(), ..*f };
    f.ripple(0.9, |p| {
        let [(_, b)] = large.nearest::<1>(p);
        let mosaic = scale(&small, p, 0.15, 0.36 * a) - 0.08 + 0.24 * (1.0 - b * b).clamp(0.0, 1.0).powf(0.7);
        let n = noise.at(p);
        let (x, y, z) = (p[0], p[1], p[2] - hh);
        let below = y < 14.0 && y > -7.0 && z > 10.0 && x.abs() < 4.5;
        let belly = if below { ((-before.grad(p, before.h).unit()[2] - 0.55) / 0.25).clamp(0.0, 1.0) } else { 0.0 };
        let band = 0.24 * ((y * 2.6 + 0.3 * n).sin().abs().powf(0.5) - 0.7);
        let mut disp = mosaic * (1.0 - belly) + band * belly;
        let mut fold = 0.0;
        for (y0, lean, dep) in [(-5.6, 0.75, 0.26), (-3.9, 0.7, 0.24), (-2.2, 0.6, 0.18)] {
            let u: f64 = y - (y0 - lean * (z - 20.0) + 0.7 * n);
            fold += dep * (0.6 * (-((u + 0.75) / 0.5).powi(2)).exp() - (-(u / 0.28).powi(2)).exp());
        }
        let q = ll.r.inv(p - ll.c) / ll.s;
        let face = if (q - v(0.0, 0.0, 5.0)).len() < 9.0 { ((q[2] + 0.6) / 1.6).clamp(0.0, 1.0) } else { 0.0 };
        disp += fold * ((z - 18.5) / 3.0).clamp(0.0, 1.0) * (1.0 - face);
        let ring = (z * 4.4 + 2.0 * n).sin().clamp(0.0, 1.0).powi(3); // scutes and creases on the shins
        disp -= 0.13 * ring * ((8.5 - z) / 1.5).clamp(0.0, 1.0);
        -disp * (1.0 - 0.4 * face)
    });
}

/// Mane of coarse tapering bristles down the nape and back, lying toward the tail.
fn bristles(cfg: &Cfg, f: &Field, spine: &Sweep, rng: &mut Rng) -> Vec<Op> {
    let mut ops = Vec::new();
    let tip = cfg.pick(0.29, 0.5);
    let step = cfg.pick(1.0, 1.5);
    let end = spine.length() * 0.62;
    let (mut s, mut row) = (0.8, 0);
    while s < end {
        let Station { p, t, d, s: sd, r: _ } = spine.at(s);
        let k = 1.0 - 0.65 * s / end;
        for &j in if row % 2 == 1 { &[-34.0, -11.0, 11.0, 34.0][..] } else { &[-46.0, -23.0, 0.0, 23.0, 46.0] } {
            let j = (j * (0.55 + 0.45 * k) + rng.uniform(-4.0, 4.0)).to_radians();
            let o = (d * j.cos() + sd * j.sin()).unit();
            let Some(q) = f.surface_point(p, o, 9.0) else { continue };
            let ln = (1.5 + 1.5 * k) * rng.uniform(0.8, 1.15) * (1.0 - 0.25 * j.abs());
            let vv = (t + o * rng.uniform(0.42, 0.62) + sd * rng.uniform(-0.12, 0.12)).unit();
            let ww = spline(&[q - o * 0.35, q + vv * ln * 0.5 + o * 0.12, q + vv * ln - o * 0.12 * ln], 4);
            ops.push(add(Tube::new(&ww, &linspace(cfg.pick(0.54, 0.62), tip, ww.len()).collect::<Vec<_>>(), true), 0.08));
        }
        s += step;
        row += 1;
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1093;
    let diam = 50.0;
    let (_, hh, r_top) = base_dims(diam);
    let mut rng = Rng::new(seed);
    let vv = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.8), v(r_top, r_top, hh + 35.0), cfg.vox(cfg.pick(0.15, 0.16)));
    let (mut ops, mut hard) = (Vec::new(), Vec::new());
    let uu = |x: f64, y: f64, z: f64| vv(x, y, z + 1.6);
    // trunk, neck and tail
    ops.push(add(Ellipsoid(uu(0.0, 6.5, 16.6), v(3.7, 6.2, 4.7), rot(4.0, 0.0, 0.0)), 0.0));
    ops.push(add(Ellipsoid(uu(0.0, 0.2, 16.6), v(4.2, 6.0, 5.1), rot(-14.0, 0.0, 0.0)), 1.8));
    ops.push(add(Ellipsoid(uu(0.0, -3.2, 17.6), v(4.0, 4.0, 4.7), rot(-25.0, 0.0, 0.0)), 1.5));
    let neck = Sweep::new(
        &[uu(0.0, -1.5, 19.0), uu(0.0, -5.2, 21.0), uu(0.3, -7.6, 23.8), uu(0.8, -8.4, 26.4)],
        &[4.2, 3.7, 3.1, 2.8],
        &[v(0.0, 0.5, 1.0); 4],
    );
    for q in tube_chunks(&neck.p, &neck.r, 12, true) {
        ops.push(add(q, 1.0));
    }
    for sg in [-1.0, 1.0] {
        // neck muscles
        ops.push(add(Cone(uu(sg * 2.2 + 0.4, -7.2, 25.8), uu(sg * 2.6, -1.8, 19.4), 1.2, 1.7), 0.7));
    }
    let tail = Sweep::new(
        &[
            uu(0.0, 8.0, 17.0),
            uu(0.6, 13.0, 16.8),
            uu(4.4, 17.6, 16.0),
            uu(10.4, 18.6, 15.2),
            uu(15.8, 14.8, 15.4),
            uu(18.8, 9.0, 16.8),
            uu(18.6, 3.6, 18.6),
        ],
        &[4.3, 3.5, 2.7, 2.05, 1.5, 1.05, cfg.pick(0.45, 0.6)],
        &[v(0.0, 0.0, 1.0); 7],
    );
    for q in tube_chunks(&tail.p, &tail.r, 12, true) {
        ops.push(add(q, 0.8));
    }
    // limbs
    for (mm, hhh) in [
        leg(cfg, uu(3.7, 6.6, 16.0), vv(6.6, 0.6, 11.8), vv(6.8, 8.0, 6.4), vv(7.2, 5.0, 1.35), 14.0, 0.35),
        leg(cfg, uu(-3.7, 5.2, 16.0), vv(-6.8, -3.4, 14.0), vv(-7.0, 0.4, 9.0), vv(-7.2, -5.6, 6.0), -8.0, 0.5),
        arm(cfg, uu(3.2, -5.0, 15.6), 1.0),
        arm(cfg, uu(-3.2, -5.0, 15.6), -1.0),
    ] {
        ops.extend(mm);
        hard.extend(hhh);
    }
    let (u, vvv, w) = frame(v(0.62, -1.0, -0.2).unit(), UP);
    let rr = M3([u, vvv, w]) * rot(0.0, 0.0, -7.0);
    let ll = Local { c: uu(1.0, -8.6, 26.6), r: rr, s: 0.98 };
    let (mm, hhh) = head(cfg, &ll);
    ops.extend(mm);
    f.apply_ops(&ops);
    skin(cfg, &mut f, seed, hh, &ll);
    let spine = Sweep::new(
        &[
            ll.p(v(0.0, 0.6, -0.8)),
            uu(0.3, -5.6, 22.6),
            uu(0.0, -1.0, 18.6),
            uu(0.0, 6.5, 16.8),
            uu(0.6, 13.0, 16.8),
            uu(4.4, 17.6, 16.0),
            uu(10.4, 18.6, 15.2),
        ],
        &[3.0; 7],
        &[v(0.0, 0.8, 1.0), v(0.0, 0.6, 1.0), UP, UP, UP, UP, UP],
    );
    hard.extend(bristles(cfg, &f, &spine, &mut rng));
    hard.extend(hhh);
    // horned skull under the raised foot
    let (u, vvv, w) = frame(v(-0.42, -1.0, -0.1).unit(), UP);
    // its own field: the cuts must not reach the foot
    let mut bones = Field::new(v(-r_top, -r_top, hh - 0.8), v(r_top, r_top, hh + 35.0), f.h);
    bones.apply_ops(&relic(cfg, &Local { c: vv(-9.2, -11.6, 1.5), r: M3([u, vvv, w]), s: 1.0 }));
    // ribs of the same carcass
    for i in 0..5 {
        let c = |z: f64| vv(5.0 + 2.9 * i as f64, -14.6 + 1.5 * i as f64 + 0.12 * (i * i) as f64, z);
        let k = [0.8, 1.0, 1.05, 0.9, 0.62][i];
        let o = v(0.42, -0.9, 0.0).unit();
        let mut q = spline(&[c(-0.4), c(2.2 * k) + o * 1.1 * k, c(4.6 * k) + o * 0.5 * k, c(5.9 * k) - o * 1.5 * k], 6);
        if i == 3 {
            q.truncate(10); // bitten off
        }
        hard.push(add(
            Tube::new(&q, &linspace(cfg.pick(0.68, 0.8), cfg.pick(0.42, 0.56), q.len()).collect::<Vec<_>>(), true),
            0.15,
        ));
        hard.push(add(Ellipsoid(c(0.2), v(1.1, 1.0, 0.6), M3::ID), 0.4));
    }
    // ground
    for (cc, n, ln) in [([-15.6, 5.0], 7, 4.4), ([-10.8, 15.0], 7, 4.0), ([16.6, 1.6], 6, 3.6)] {
        hard.extend(fern(cfg, cc, hh, n, ln, rng.uniform(0.0, 1.0), &mut rng));
    }
    for (x, y, g) in [(-1.4, 17.6, 2.1), (1.4, 19.2, 1.3), (13.6, 11.4, 1.7), (-19.4, -3.2, 1.5)] {
        hard.push(add(
            Cuboid(
                vv(x, y, 0.3),
                v(g, 0.8 * g, 0.65 * g),
                0.3,
                rot(rng.uniform(-18.0, 18.0), rng.uniform(-18.0, 18.0), rng.uniform(0.0, 180.0)),
            ),
            0.15,
        ));
    }
    for _ in 0..30 {
        let (t, q) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(6.0, 21.5));
        let g = rng.uniform(0.45, 0.95);
        hard.push(add(
            Ellipsoid(vv(q * t.cos(), q * t.sin(), 0.25), v(g, 0.8 * g, 0.7 * g), rot(0.0, 0.0, rng.uniform(0.0, 180.0))),
            0.12,
        ));
    }
    f.apply_ops(&hard);
    f.merge(&bones);
    f.floor(hh - 0.6);
    f.within(r_top - 0.2);
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    let man = f.to_solid()?;
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    figure(one_piece(&base + &man)?, &[("top", ll.p(v(0.0, 3.8, 0.2))[2] - hh)])
}

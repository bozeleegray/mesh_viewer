//! Intellect Devourer, Tiny, 25 mm base: an aberration of the Underdark, a living brain that walks on four
//! clawed, beast-like legs. It hunts thinking creatures by the scent of their minds, eats the brain of a stunned
//! victim and takes its place inside the skull. Here it stalks over the cave floor and has just come to its last
//! host: the right forepaw is hooked over the broken rim of an empty skull, the left braced, the haunches bunched
//! to spring.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{rot, v, M3, UP, V3};
use crate::kits::monster::undead::skull_ops;
use crate::kits::common::largest;
use crate::kits::undead::{relief, spline, taper};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, rod, sub, Cone, Displace, Ellipsoid, Field, Func, Op, Prim, Sphere, Tube};
use crate::{figure, Built, Cfg, Manifold, Result};
use std::f64::consts::TAU;
use std::sync::Arc;

/// Box in which a field can be read as a part of another one.
fn inside(f: &Field) -> (V3, V3) {
    (f.lo + V3::splat(f.h), f.lo + v(f.n[0] as f64, f.n[1] as f64, f.n[2] as f64) * f.h - V3::splat(2.0 * f.h))
}

const SEED: u64 = 1140;

/// Cut winding sulci and the fissure into the brain field fc. The zero lines of a sum of plane waves of one
/// wavelength in random directions wander at an even spacing, as the folds of a brain do; the distance to the
/// nearest line comes from the gradient.
fn fold(cfg: &Cfg, fc: &mut Field, m: M3, c: V3) {
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let mut smooth = fc.clone();
    smooth.map(|_, d| d.min(4.0));
    smooth.blur(3.0);
    let mut rng = Rng::new(SEED + 7);
    let k: Vec<V3> = (0..26).map(|_| rng.normal3(0.0, 1.0).unit() * (TAU / 2.7)).collect();
    let waves: Vec<(V3, f64)> = k.into_iter().zip(rng.uniforms(0.0, TAU, 26)).collect();
    let step = [v(fc.h, 0.0, 0.0), v(0.0, fc.h, 0.0), v(0.0, 0.0, fc.h)];
    fc.map(|p, d| {
        if d.abs() >= 1.8 {
            return d;
        }
        // evaluate the pattern at the nearest surface point, so the grooves cut straight in and leave no thin flakes
        let n = V3(step.map(|e| (smooth.sample(p + e) - smooth.sample(p - e)) / (2.0 * e.len())));
        let n = n / n.len().max(0.2);
        let at = p - n * d;
        let (mut q, mut slope) = (0.0, V3::splat(0.0));
        for (k, phase) in &waves {
            let t = k.dot(at) + phase;
            q += t.cos();
            slope = slope - *k * t.sin();
        }
        // along the surface
        let slope = slope - n * slope.dot(n);
        let dist = q.abs() / slope.len().max(3.0);
        let t = (1.0 - dist / 0.72).clamp(0.0, 1.0);
        // rounded folds
        let groove = (1.0 - (1.0 - t * t).max(0.0).sqrt()) * fp(0.85, 0.75);
        let V3([u, _, w]) = m.inv(p - c);
        let fissure = (1.0 - u.abs() / 0.65).clamp(0.0, 1.0) * ((w + 1.5) / 2.0).clamp(0.0, 1.0);
        d * 0.85 + groove.max(fissure) - 0.25
    });
    fc.map(|_, d| d.min(4.0));
    fc.blur(0.7);
}

/// Leg from root over joint (elbow or knee) and wrist (or hock) to a clawed paw centred on `paw`; the toes
/// point along yaw (degrees, 0 = -Y) and tip down by pitch degrees.
fn leg(cfg: &Cfg, [root, joint, wrist, paw]: [V3; 4], yaw: f64, pitch: f64, r: [f64; 3], bulge: f64) -> Vec<Op> {
    let fp = |resin, fdm| cfg.pick(resin, fdm);

    let mut ops = vec![add(Cone(root, joint, r[0], r[1]), 0.6)];
    let (up, lo) = ((joint - root).unit(), (wrist - joint).unit());
    // points out of the bend, over the joint
    let bend = (up - lo).unit();
    // upper bellies, front and back
    for (a, s, rad) in [(0.42, 0.78, 0.62), (0.5, -0.72, 0.58)] {
        ops.push(add(
            Cone(
                root + (joint - root) * (a - 0.28) + bend * s * r[0],
                root + (joint - root) * (a + 0.32) + bend * s * 0.75 * r[1],
                r[0] * rad * bulge,
                r[1] * 0.55,
            ),
            0.12,
        ));
    }
    let side = up.cross(lo).unit();
    // flank strands, running from the upper leg over the joint into the lower
    for sg in [-1.0, 1.0] {
        let q = [
            root + (joint - root) * 0.1 + side * sg * r[0] * 0.3,
            root + (joint - root) * 0.5 + side * sg * r[0] * 0.62,
            joint + side * sg * r[1] * 0.82 - bend * 0.15,
            joint + (wrist - joint) * 0.6 + side * sg * r[2] * 0.72,
            wrist + side * sg * r[2] * 0.6,
        ];
        ops.push(add(taper(&spline(&q, 8), 0.62, 0.34), 0.1));
    }
    // creased skin over the joint
    for t in [0.0, 0.3, 0.6] {
        ops.push(sub(
            Tube::new(
                &[-0.9, 0.0, 0.9]
                    .map(|vs: f64| joint + (wrist - joint) * (0.1 + 0.16 * t) + bend * r[1] * 1.25 + side * vs * r[1]),
                &[0.2, 0.26, 0.2],
                false,
            ),
            0.08,
        ));
    }
    // the point of the joint
    ops.push(add(Sphere(joint + bend * 0.4, r[1] * 0.8), 0.12));
    ops.push(add(Cone(joint, wrist, r[1], r[2]), 0.3));
    // lower belly
    ops.push(add(
        Cone(joint + (wrist - joint) * 0.12 - bend * 0.5, joint + (wrist - joint) * 0.55 - bend * 0.35, r[1] * 0.85, r[2] * 0.75),
        0.12,
    ));
    // tendon
    ops.push(add(Cone(joint + (wrist - joint) * 0.35 + bend * r[2] * 0.75, wrist + bend * r[2] * 0.55, 0.42, 0.36), 0.08));
    ops.push(add(Cone(wrist, paw, r[2], fp(0.95, 1.0)), 0.3));
    let ps = rot(0.0, 0.0, yaw) * rot(pitch, 0.0, 0.0);
    ops.push(add(Ellipsoid(paw, v(1.45, 1.3, 0.85), ps), 0.35));
    let ns = cfg.choose(4, 3);
    for j in 0..ns {
        let t = (j as f64 - (ns as f64 - 1.0) / 2.0) / ((ns as f64 - 1.0) / 2.0);
        let ts = ps * rot(0.0, 0.0, t * 34.0);
        let base = paw + ps * v(t * 0.95, -0.45, 0.1);
        let ln = 1.0 - 0.18 * t.abs();
        // knuckle
        let k = base + ts * v(0.0, -1.0 * ln, 0.45);
        let e = base + ts * v(0.0, -1.85 * ln, -0.15);
        ops.push(add(Cone(base, k, 0.58, fp(0.56, 0.62)), 0.12));
        ops.push(add(Cone(k, e, fp(0.54, 0.62), fp(0.48, 0.58)), 0.1));
        let cl = [v(0.0, 0.1, 0.12), v(0.0, -0.7, 0.2), v(0.0, -1.3, -0.1), v(0.0, -1.6, -0.6)].map(|q| e + ts * q);
        ops.push(add(taper(&spline(&cl, 5), fp(0.44, 0.56), cfg.tip(0.2)), 0.06));
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let (r_b, h, r_top) = base_dims(DIAM);
    let hs = cfg.vox(fp(0.095, 0.1));
    let g = h + 0.15;
    let c = v(0.3, 1.4, h + 11.6);
    // front low, weight on its left side, looking to the skull
    let m = rot(9.0, -4.0, -8.0);
    let l = |x: f64, y: f64, z: f64| c + m * v(x, y, z);

    // brain
    let mut ops = Vec::new();
    for sx in [-1.0, 1.0] {
        // temporal lobe
        ops.extend([
            add(Ellipsoid(l(sx * 2.3, -0.2, 0.5), v(3.5, 6.5, 4.3), m), if sx < 0.0 { 0.0 } else { 0.3 }),
            add(Ellipsoid(l(sx * 3.3, -0.9, -1.6), v(2.7, 4.3, 2.4), m), 0.4),
        ]);
    }
    // keeps the fissure from splitting it
    ops.push(add(Ellipsoid(l(0.0, -0.2, 0.2), v(3.0, 6.1, 3.9), m), 0.45));
    let mut brain = Field::from_ops(&ops, hs, 0.7);
    fold(cfg, &mut brain, m, c);
    let (lo, hi) = inside(&brain);
    let mut f = Field::new(v(-r_b + 0.05, -r_b + 0.05, h - 0.7), v(r_b - 0.05, r_b - 0.05, h + 18.5), hs);
    let mut body = vec![add(Func(move |p| brain.sample(p), lo, hi), 0.0)];
    // cerebellum: two finely ridged lobes
    for sx in [-1.0, 1.0] {
        body.push(add(
            Displace(
                Ellipsoid(l(sx * 1.35, 5.2, -2.3), v(2.1, 2.0, 1.8), m),
                |p: V3| 0.15 * (6.0 * (p[2] - 0.3 * p[1])).sin(),
                0.2,
            ),
            0.15,
        ));
    }
    // pad of sinew the legs grow from
    body.push(add(Ellipsoid(l(0.0, -0.4, -3.3), v(3.7, 5.0, 1.5), m), 0.5));
    f.apply_ops(&body);

    // legs
    // the opened skull
    let sk = v(-3.9, -6.8, h + 3.3);
    let mut legs = leg(
        cfg,
        [l(3.0, -3.0, -3.2), v(6.2, -2.0, h + 5.0), v(5.1, -3.7, h + 2.2), v(fp(5.1, 4.9), -4.9, g + 0.75)],
        fp(20.0, 13.0),
        0.0,
        [1.75, 1.1, 0.82],
        1.0,
    );
    legs.extend(leg(
        cfg,
        [l(-3.0, -3.2, -3.0), v(-7.4, -2.6, h + 8.9), v(-6.2, -4.5, h + 8.1), v(-5.4, -5.6, h + 6.7)],
        -12.0,
        42.0,
        [1.7, 1.1, 0.82],
        1.0,
    ));
    legs.extend(leg(
        cfg,
        [l(3.1, 2.8, -3.2), v(6.9, 1.6, h + 6.4), v(6.2, 6.0, h + 3.2), v(6.3, 4.6, g + 0.75)],
        16.0,
        0.0,
        [2.25, 1.25, 0.82],
        1.1,
    ));
    legs.extend(leg(
        cfg,
        [l(-3.1, 2.8, -3.0), v(-6.7, 1.0, h + 6.0), v(-6.4, 5.4, h + 3.2), v(-6.4, 4.0, g + 0.75)],
        -14.0,
        0.0,
        [2.25, 1.25, 0.82],
        1.1,
    ));

    // the skull, its cranium sawn open and empty
    let rk = rot(-6.0, 5.0, -14.0);
    let mut sops = skull_ops(cfg, sk, rk, 1.2, 0.0, !cfg.fdm).0;
    // the teeth are left out: close the jaws with one solid row, scored between the upper and lower
    if cfg.fdm {
        let q = |x: f64, y: f64, z: f64| sk + rk * v(x, y, z) * 1.2;
        sops.push(add(Ellipsoid(q(0.0, -1.6, -2.1), v(1.15, 1.1, 0.75), rk), 0.2));
        for x in [-0.5, 0.0, 0.5] {
            let y = -2.62 + 0.4 * f64::abs(x);
            sops.push(sub(rod(q(x, y, -1.75), q(x, y, -2.45), 0.16), 0.05));
        }
    }
    let mut head = Field::new(v(-r_b + 0.05, -r_b + 0.05, h - 0.7), v(r_b - 0.05, r_b - 0.05, h + 7.0), hs);
    head.apply_ops(&sops);
    let (n_a, n_b) = (Arc::new(Noise3::new(1.6, SEED + 3)), Noise3::new(1.1, SEED + 4));
    // broken edge

    let cup = Ellipsoid(sk + rk * v(0.0, 0.45, 1.5), cfg.choose(v(1.6, 1.95, 1.75), v(1.4, 1.75, 1.65)), rk);
    head.map(|p, d| {
        let edge = sk[2] + 1.75 + 0.075 * (p[1] - sk[1]) + 0.35 * n_b.at(v(p[0], p[1], 0.0));
        d.max(p[2] - edge).max(-cup.at(p))
    });
    let (lo, hi) = inside(&head);
    f.add(Func(|p| head.sample(p), lo, hi), 0.05);
    f.apply_ops(&legs);

    // cave floor
    let mut gops = Vec::new();
    for (x, y, r, z) in [(-1.6, 9.4, 1.35, 4.2), (0.6, 9.9, 0.95, 2.2), (-3.4, 9.7, 0.8, 1.5)] {
        gops.push(add(
            Displace(
                Cone(v(x, y, h - 0.2), v(x + 0.2, y - 0.1, h + z), r, fp(0.4, 0.55)),
                relief(&n_a, 0.4, v(1.3, 1.3, 0.7)),
                0.45,
            ),
            0.25,
        ));
    }
    // the lifted cap of the cranium, lying like a bowl
    let (cc, rc) = (v(1.2, -8.2, h + 1.25), rot(14.0, -10.0, 0.0));
    let cap = [add(Ellipsoid(cc, v(2.15, 2.2, 1.65), rc), 0.0)];
    let mut cf = Field::new(cc - V3::splat(3.0), cc + V3::splat(3.0), hs);
    cf.apply_ops(&cap);
    let up = rc * UP;

    let hollow = Ellipsoid(cc + up * 0.65, cfg.choose(v(1.35, 1.4, 1.2), v(1.15, 1.2, 1.1)), rc);
    cf.map(|p, d| {
        let plane = (p - cc).dot(up) - 0.35 - 0.25 * n_b.at(v(p[0], p[1], 0.0));
        d.max(plane).max(-hollow.at(p))
    });
    let (lo, hi) = inside(&cf);
    gops.push(add(Func(move |p| cf.sample(p), lo, hi), 0.12));
    for (x, y, q) in [
        (9.6, -1.4, 0.7),
        (-10.0, -1.2, 0.8),
        (-9.2, 0.0, 0.5),
        (4.6, 9.2, 0.75),
        (3.6, 9.9, 0.5),
        (8.6, -5.8, 0.5),
        (0.4, 2.2, 0.6),
    ] {
        gops.push(add(
            Displace(
                Ellipsoid(v(x, y, h + 0.15), v(q, q * 0.8, q * 0.75), rot(0.0, 0.0, 50.0 * x)),
                relief(&n_a, 0.15, V3::splat(2.0)),
                0.2,
            ),
            0.12,
        ));
    }
    f.apply_ops(&gops);
    f.floor(h - 0.6);
    // nothing overhangs the bevel at floor level

    f.map(|p, d| if p[2] < h + 0.35 { d.max(p[0].hypot(p[1]) - (r_top - 0.2)) } else { d });
    let tp = f.surface_point(l(2.4, 0.0, 0.0), UP, 7.0).ok_or("no brain over its middle")?;
    let head_top = tp[2] - h;
    let base = textured_base(DIAM, Style::Rocky, SEED, cfg)?;
    figure(largest(Manifold::batch_union(&[base, f.to_solid()?])), &[("head_top", head_top)])
}

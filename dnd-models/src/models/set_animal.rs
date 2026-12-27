//! Set animal (sha), Medium, 25 mm base: the creature of Egyptian myth that stands for the god Set, a
//! black, canine-bodied beast with a long, downward-curving snout, tall erect ears with squared tops and
//! a stiff tail forked at the end. As it is usually shown, it sits at rest, here on a low temple plinth,
//! forelegs straight, head high on a slender neck.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{interp, linspace, rot, v, M3, UP, V3};
use crate::kits::monster::pelt::{fur_pass, Pelt};
use crate::kits::place::frame;
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, Op, smax, Cone, Cuboid, Ellipsoid, Field, Func, Prim, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::Arc;

const DIAM: f64 = 25.0;
const PX: f64 = 4.1; // plinth half sizes and centre
const PY: f64 = 6.8;
const PYC: f64 = 0.8;

fn limb(pts: &[V3], rs: &[f64], n: usize) -> impl Prim {
    let q = spline(pts, n);
    Tube::new(
        &q,
        &linspace(0.0, 1.0, q.len()).map(|a| interp(a, &linspace(0.0, 1.0, rs.len()).collect::<Vec<_>>(), rs)).collect::<Vec<_>>(),
        true,
    )
}

/// Ear standing on b: columns of M are across the ear, its open face, and up. A narrow stem widens to a squared top.
fn ear(cfg: &Cfg, b: V3, m: M3, t: f64) -> impl Prim {
    let cfg = *cfg;
    let ln: f64 = 5.0;
    let func_ = move |p: V3| {
        let V3([u, vv, w]) = m.inv(p - b);
        let q = (w / ln).clamp(0.0, 1.0);
        let half = 0.46 + 0.62 * q.powf(1.4) - 0.12 * ((q - 0.9) / 0.1).clamp(0.0, 1.0);
        let cup =
            0.34 * f64::clamp(1.0 - (u / (half + 1e-06)).powi(2), 0.0, 1.0) * f64::clamp((0.97 - q) / 0.1, 0.0, 1.0) * (q / 0.2).clamp(0.0, 1.0);
        let slab = (vv - t / 2.0 + cup * cfg.pick(1.0, 0.6)).max(-vv - t / 2.0 - cfg.pick(0.95, 0.8) * cup);
        smax(smax(u.abs() - half, slab, 0.22), (w - ln).max(-w - 0.6), 0.16) * 0.85
    };
    Func(func_, b - v(2.2, 2.2, 1.0), b + v(2.2, 2.2, ln + 0.7))
}

/// Raised signs on the plinth's framed panels: [(op, prim, k)].
fn signs(cfg: &Cfg, zc: f64) -> Vec<Op> {
    let r = cfg.pick(0.17, 0.27);
    // side: 0 for the front panel, -1 and 1 for the left and right
    let at = |[u, w]: [f64; 2], side: f64| {
        if side == 0.0 {
            v(u, PYC - PY + 0.05, zc + w)
        } else {
            v((PX - 0.05) * side, PYC - u * side, zc + w)
        }
    };
    let line = |pts: &[[f64; 2]], side: f64| {
        add(Tube::new(&pts.iter().map(|&q| at(q, side)).collect::<Vec<_>>(), &vec![r; pts.len()], false), 0.05)
    };
    let ankh = |u: f64, side: f64| {
        let ring = linspace(0.0, 2.0 * PI, 14).map(|q| [u + 0.24 * q.cos(), 0.42 + 0.34 * q.sin()]).collect::<Vec<_>>();
        vec![line(&ring, side), line(&[[u, 0.05], [u, -0.8]], side), line(&[[u - 0.42, -0.02], [u + 0.42, -0.02]], side)]
    };
    let was = |u: f64, side: f64| {
        vec![
            line(&[[u - 0.22, -0.85], [u, -0.55], [u, 0.6], [u - 0.45, 0.42]], side),
            line(&[[u, 0.6], [u + 0.18, 0.82]], side),
            line(&[[u, -0.55], [u + 0.22, -0.85]], side),
        ]
    };
    let water = |u: f64, side: f64| {
        let wave = |w: f64| (0..7).map(|j| [u - 0.9 + 0.3 * j as f64, w + if j % 2 != 0 { 0.16 } else { -0.16 }]).collect::<Vec<_>>();
        vec![line(&wave(-0.45), side), line(&wave(0.35), side)]
    };
    let eye = |u: f64, side: f64| {
        let rim = [[u - 0.95, 0.1], [u - 0.3, 0.45], [u + 0.4, 0.4], [u + 0.95, 0.05], [u + 0.2, -0.15], [u - 0.45, -0.1], [u - 0.95, 0.1]];
        vec![
            line(&rim, side),
            add(Sphere((at(rim[1], side) + at(rim[5], side)) * 0.5, r * 1.25), 0.05),
            line(&[[u - 0.1, -0.2], [u - 0.3, -0.8]], side),
            line(&[[u + 0.3, -0.2], [u + 0.75, -0.7], [u + 1.0, -0.5]], side),
        ]
    };
    let mut ops = was(-2.3, 0.0);
    ops.extend(eye(0.0, 0.0));
    ops.extend(ankh(2.3, 0.0));
    for sx in [-1.0, 1.0] {
        ops.extend(ankh(-4.9, sx));
        ops.extend(water(-2.7, sx));
        ops.extend(was(-0.4, sx));
        ops.extend(eye(1.9, sx));
        ops.extend(ankh(4.6, sx));
    }
    ops
}

fn plinth(cfg: &Cfg, f: &mut Field, h: f64, pt: f64, seed: u64) {
    let zt = pt - 1.15; // underside of the cornice
    let hz = (zt - h) / 2.0;
    f.add(Cuboid(v(0.0, PYC, h + hz - 0.3), v(PX, PY, hz + 0.3), 0.1, M3::ID), 0.0);
    let zc = h + hz + 0.05;
    let cornice = |p: V3| {
        let q = ((p[2] - zt) / cfg.pick(0.5, 0.3)).clamp(0.0, 1.0);
        let out = 0.62 * q.powf(2.2);
        let (ax, ay) = (p[0].abs() - PX, (p[1] - PYC).abs() - PY);
        let along = if ax > ay { p[1] - PYC } else { p[0] };
        let flute = 0.09 * ((2.0 * PI * along / 0.82).cos() + 0.2).clamp(-1.0, 1.0) * (1.0 - (q - 0.45).abs() / 0.5).clamp(0.0, 1.0);
        (smax(ax, ay, 0.08) - out + flute).max((p[2] - pt).max(zt - 0.2 - p[2])) * 0.8
    };
    f.add(
        Func(cornice, v(-PX - 0.8, PYC - PY - 0.8, zt - 0.2), v(PX + 0.8, PYC + PY + 0.8, pt)),
        0.0,
    );
    let r = cfg.pick(0.24, 0.42);
    let cs = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0)]
        .into_iter()
        .map(|(sx, sy)| v(PX * sx, PYC + PY * sy, zt))
        .collect::<Vec<_>>();
    f.add(Tube::new(&cs, &vec![r; 5], false), 0.05); // roll moulding

    // framed panels, then the signs standing in them
    let dz = hz - 0.22;
    f.sub(Cuboid(v(0.0, PYC - PY, zc - 0.08), v(PX - 0.45, 0.16, dz), 0.05, M3::ID), 0.04);
    for sx in [-1.0, 1.0] {
        f.sub(Cuboid(v(PX * sx, PYC, zc - 0.08), v(0.16, PY - 0.45, dz), 0.05, M3::ID), 0.04);
    }
    f.sub(Cuboid(v(0.0, PYC + PY, zc - 0.08), v(PX - 0.45, 0.16, dz), 0.05, M3::ID), 0.04);
    f.apply_ops(&signs(cfg, zc - 0.06));
    // chipped corner and edge
    let nz = Arc::new(Noise3::new(0.7, seed + 5));
    for (q, rad) in [
        ((PX + 0.5, PYC + PY + 0.4, pt + 0.1), 1.35),
        ((-PX - 0.7, PYC + 2.6, pt + 0.35), 0.95),
        ((PX + 0.7, PYC - 4.4, pt + 0.3), 0.7),
    ] {
        f.sub(
            Func(
                |p: V3| {
                    (p[0] - q.0).abs() * 0.7
                        + (p[1] - q.1).abs() * 0.6
                        + (p[2] - q.2).abs() * 0.75
                        - rad
                        + 0.16 * nz.at(p)
                },
                v(q.0 - 2.6, q.1 - 2.6, q.2 - 2.6),
                v(q.0 + 2.6, q.1 + 2.6, q.2 + 2.6),
            ),
            0.03,
        );
    }
}

/// A drift banked against the plinth's left and back, rippled across the wind.
fn sand(top: f64, r_top: f64, seed: u64) -> impl Prim {
    let nz = Arc::new(Noise3::new(3.0, seed + 8));
    let func_ = {
        let nz = nz.clone();
        move |p: V3| {
            let a = (p[1] - 1.0).atan2(p[0] - 0.5);
            let r = (p[0] * p[0] + p[1] * p[1]).sqrt();
            let side = (0.55 + 0.6 * (a - 0.75).cos()).clamp(0.0, 1.0);
            let dist = (p[0].abs() - PX).max((p[1] - PYC).abs() - PY).max(0.0);
            let h = side * (2.05 * (-(dist / 2.6).powf(1.6)).exp() + 0.55) + 0.18 * nz.at(v(p[0], p[1], p[2] * 0.0)) - 0.12;
            let h =
                h + 0.11 * (5.2 * (0.35 * p[0] + p[1] + 0.5 * nz.at(v(p[0], p[1], p[2] * 0.0 + 7.0)))).sin() * (h * 2.0).clamp(0.0, 1.0);
            let h = h * ((r_top - 0.3 - r) / 1.6).clamp(0.0, 1.0).powf(0.6);
            (p[2] - (top + 0.32 * (h * 3.0).clamp(0.0, 1.0) + h - 0.1)) * 0.75
        }
    };
    Func(func_, v(-r_top, -r_top, top - 0.5), v(r_top, r_top, top + 2.9))
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 6161;
    let dd = DIAM;
    let (_, h, r_top) = base_dims(dd);
    let pt = h + 4.0; // plinth top
    let p0 = |x: f64, y: f64, z: f64| v(x, y, pt + z);
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, pt + 20.5), cfg.vox(0.08));
    // ---- body
    let mut ops = vec![
        add(Ellipsoid(p0(0.0, 3.6, 2.2), v(2.0, 2.5, 2.15), M3::ID), 0.0),
        add(limb(&[p0(0.0, 4.4, 3.1), p0(0.0, 3.0, 5.2), p0(0.0, 1.2, 7.3), p0(0.0, -0.4, 8.8)], &[1.6, 1.45, 1.6, 1.4], 6), 0.8),
        add(limb(&[p0(0.0, 2.6, 3.4), p0(0.0, 0.8, 5.4)], &[1.35, 1.5], 6), 0.8),
        add(Ellipsoid(p0(0.0, -0.35, 6.9), v(1.75, 1.9, 2.45), rot(24.0, 0.0, 0.0)), 0.7),
        add(Ellipsoid(p0(0.0, -1.75, 7.3), v(0.85, 0.7, 1.4), rot(16.0, 0.0, 0.0)), 0.6),
        add(
            limb(&[p0(0.0, -0.3, 8.2), p0(0.0, -0.75, 10.2), p0(0.0, -1.35, 12.2), p0(0.1, -1.55, 13.3)], &[1.55, 1.12, 0.92, 0.9], 6),
            0.7,
        ),
    ]; // rump; back; tucked-up belly; rib cage; keel of the breast; neck
    for sx in [-1.0, 1.0] {
        let out = if sx < 0.0 { 0.5 } else { 0.0 }; // the right forepaw reaches forward onto the snake
        let (el, wr, pw) = (
            p0(sx * 1.55, -0.55, 4.7),
            p0(sx * 1.3, -1.6 - 0.6 * out, 1.55 + 0.4 * out),
            p0(sx * 1.3, -2.3 - 0.9 * out, 0.42 + 0.75 * out),
        );
        ops.push(add(Ellipsoid(p0(sx * 1.35, 0.0, 8.0), v(0.55, 1.05, 1.75), rot(-22.0, 0.0, 0.0)), 0.45)); // shoulder blade
        ops.push(add(limb(&[p0(sx * 1.5, -1.3, 7.0), p0(sx * 1.6, -0.9, 5.8), el], &[0.95, 0.85, 0.62], 6), 0.4)); // upper arm
        ops.push(add(Sphere(el + v(0.0, 0.28, 0.05), 0.46), 0.25)); // point of the elbow
        ops.push(add(limb(&[el, (el + wr) / 2.0 + v(0.0, -0.1, 0.35), wr], &[0.62, 0.6, 0.45], 6), 0.25)); // forearm
        ops.push(add(Sphere(wr + v(0.0, -0.1, 0.0), 0.52), 0.2)); // wrist
        ops.push(add(limb(&[wr, pw + v(0.0, 0.3, 0.2)], &[0.45, 0.45], 6), 0.15));
        ops.push(add(Ellipsoid(pw + v(0.0, -0.15, 0.05), v(0.72, 0.85, 0.46), M3::ID), 0.2));
        ops.push(add(Ellipsoid(p0(sx * 1.75, 2.9, 2.75), v(0.95, 2.35, 1.75), rot(-28.0, 0.0, 0.0)), 0.45)); // thigh
        ops.push(add(Sphere(p0(sx * 2.0, 1.1, 3.2), 0.72), 0.4)); // knee
        ops.push(add(limb(&[p0(sx * 2.05, 1.2, 3.0), p0(sx * 2.1, 2.9, 1.5), p0(sx * 2.05, 4.7, 0.95)], &[0.72, 0.62, 0.42], 6), 0.25)); // gaskin
        ops.push(add(Sphere(p0(sx * 2.05, 4.95, 0.85), 0.5), 0.2)); // hock
        ops.push(add(limb(&[p0(sx * 2.05, 4.8, 0.6), p0(sx * 2.15, 2.4, 0.46), p0(sx * 2.2, 0.9, 0.45)], &[0.46, 0.42, 0.48], 6), 0.15)); // metatarsus
        ops.push(add(Ellipsoid(p0(sx * 2.2, 0.45, 0.42), v(0.7, 0.95, 0.42), M3::ID), 0.2));
        for j in [-1.5, -0.5, 0.5, 1.5] {
            // toes
            ops.push(add(Ellipsoid(pw + v(j * 0.35, -0.85 + 0.09 * j.abs(), -0.1), v(0.21, 0.42, 0.27), M3::ID), 0.07));
            ops.push(add(Ellipsoid(p0(sx * 2.2 + j * 0.34, -0.45 + 0.09 * j.abs(), 0.28), v(0.21, 0.42, 0.27), M3::ID), 0.07));
        }
    }
    f.apply_ops(&ops);
    // ribs, breast bone, spine knobs
    for sx in [-1.0, 1.0] {
        for j in 0..5 {
            let z0 = 8.3 - 0.78 * j as f64;
            let mut pts = Vec::new();
            for q in linspace(0.0, 1.0, 9) {
                let o = p0(0.0, 0.5 - 1.2 * q + 0.32 * j as f64, z0 - 1.3 * q);
                let tp = f.surface_point(o, v(sx, 0.35 - 0.7 * q, -0.1), 3.0);
                if let Some(tp) = tp {
                    pts.push(tp + v(sx * 0.07, 0.0, 0.0));
                }
            }
            if pts.len() > 2 {
                f.sub(Tube::new(&pts, &vec![0.1; pts.len()], false), 0.3);
            }
        }
    }
    let spine = spline(&[p0(0.0, 4.9, 3.6), p0(0.0, 3.6, 5.6), p0(0.0, 1.9, 7.7), p0(0.0, 0.6, 9.2)], 7);
    for i in (1..spine.len() - 1).step_by(2) {
        let d = (spine[i + 1] - spine[i - 1]).cross(v(1.0, 0.0, 0.0)).unit();
        let d = if d[1] > 0.0 { d } else { -d };
        let tp = f.surface_point(spine[i] - d * 0.8, d, 4.0);
        if let Some(tp) = tp {
            f.add(Ellipsoid(tp - d * 0.12, v(0.26, 0.3, 0.3), M3::ID), 0.25);
        }
    }
    // ---- coat: short, lying back and down
    let side = vec![
        Pelt::locks(cfg, &[(p0(0.0, 3.8, 3.6), p0(0.0, 0.2, 8.2), 2.6)], v(0.0, 0.62, -0.78), 0.42, 1.35, 0.075, seed),
        Pelt::locks(
            cfg,
            &[-1.0, 1.0].into_iter().map(|sx| (p0(sx * 1.9, 3.0, 2.8), p0(sx * 1.9, 1.4, 3.0), 1.4)).collect::<Vec<_>>(),
            v(0.0, 0.75, -0.66),
            0.42,
            1.3,
            0.075,
            seed + 1,
        ),
        Pelt::locks(cfg, &[(p0(0.0, -1.6, 7.6), p0(0.0, -1.5, 6.0), 1.1)], v(0.0, 0.1, -1.0), 0.5, 1.5, 0.12, seed + 2),
    ];
    let legs = Pelt::locks(cfg, &[], v(0.0, 0.1, -1.0), 0.38, 1.1, 0.045, seed + 3);
    let quiet = [
        [-1.0, 1.0].into_iter().map(|sx| (p0(sx * 1.3, -2.6, 0.5), p0(sx * 1.3, -3.6, 0.3), 1.1)).collect::<Vec<_>>(),
        [-1.0, 1.0].into_iter().map(|sx| (p0(sx * 2.2, 0.9, 0.4), p0(sx * 2.2, -0.7, 0.3), 0.9)).collect::<Vec<_>>(),
    ]
    .concat();
    fur_pass(&mut f, &side, &legs, &quiet, 0.5);
    // ---- head, turned to its left
    let c = p0(0.15, -1.75, 14.0);
    let mm = rot(4.0, 0.0, 17.0);
    let l = |x: f64, y: f64, z: f64| c + mm * v(x, y, z);
    let sn = vec![l(0.0, -0.5, 0.15), l(0.0, -1.7, 0.1), l(0.0, -3.0, -0.35), l(0.0, -4.1, -1.2), l(0.0, -4.75, -2.3)];
    let mut h_ops = vec![add(Ellipsoid(c, v(1.08, 1.4, 1.05), mm), 0.45), add(limb(&sn, &[0.98, 0.78, 0.6, 0.5, 0.42], 6), 0.35)];
    for sx in [-1.0, 1.0] {
        h_ops.push(add(Ellipsoid(l(sx * 0.68, -0.15, -0.35), v(0.5, 0.85, 0.65), mm), 0.25)); // cheek
        h_ops.push(add(limb(&[l(sx * 0.3, -1.35, 0.72), l(sx * 0.75, -0.9, 0.72), l(sx * 1.02, -0.3, 0.5)], &[0.2, 0.26, 0.18], 6), 0.15));
        // brow
    }
    f.apply_ops(&h_ops);
    // hackle mane down the nape
    let mut rng = Rng::new(seed);
    let nape = spline(&[l(0.0, 0.75, 0.75), p0(0.05, -0.55, 13.2), p0(0.0, 0.25, 11.6), p0(0.0, 0.95, 10.0), p0(0.0, 1.6, 8.7)], 5);
    for i in 0..nape.len() - 1 {
        let t = (nape[(i + 1).min(nape.len() - 1)] - nape[i]).unit();
        for sx in [-1.0, 0.0, 1.0] {
            let q = nape[i] + v(sx * (0.42 + 0.1 * rng.unit()), -0.25 - 0.18 * sx.abs(), 0.0);
            let d = (t + v(sx * 0.22, 0.75 - 0.3 * sx.abs(), 0.1 * rng.uniform(-1.0, 1.0))).unit();
            let ln = 0.95 + 0.35 * rng.unit();
            f.add(
                limb(&[q, q + d * ln * 0.55, q + d * ln + t * 0.25], &[0.36, 0.32, if cfg.fdm { cfg.r_feature(0.16) } else { 0.2 }], 3),
                0.12,
            );
        }
    }
    let sq = spline(&sn, 6);
    for sx in [-1.0, 1.0] {
        // eyes, kohl, nostrils
        let e = l(sx * 0.86, -0.92, 0.36);
        f.sub(Ellipsoid(e + mm * v(sx * 0.14, 0.0, 0.0), v(0.24, 0.5, 0.3), mm * rot(8.0, 0.0, -sx * 20.0)), 0.1);
        f.add(Ellipsoid(e - mm * v(sx * 0.06, 0.0, 0.0), v(0.24, 0.34, 0.2), mm * rot(8.0, 0.0, -sx * 20.0)), 0.02);
        f.add(
            limb(
                &[e + mm * v(sx * 0.12, 0.35, -0.02), e + mm * v(sx * 0.3, 0.8, -0.12), e + mm * v(sx * 0.32, 1.15, 0.0)],
                &[0.12, 0.12, 0.08],
                3,
            ),
            0.06,
        );
        f.sub(Ellipsoid(l(sx * 0.3, -4.62, -1.85), v(0.14, 0.12, 0.2), mm), 0.05);
        // lip line, running with the curve of the snout
        let mut lip = Vec::new();
        for i in 2..22 {
            let (q0, q1) = (sq[i], sq[(i + 1).min(sq.len() - 1)]);
            let dn = mm.0[0].cross(q1 - sq[i - 1]).unit();
            let dn = if dn[2] < 0.0 { dn } else { -dn };
            let tp = f.surface_point(q0, (mm.0[0] * sx + dn * 0.45).unit(), 2.0);
            if let Some(tp) = tp {
                lip.push(tp);
            }
        }
        f.sub(Tube::new(&lip, &vec![0.085; lip.len()], true), 0.08);
        // ears
        let em = mm * rot(-3.0, sx * 9.0, 0.0) * rot(0.0, 0.0, sx * 32.0);
        f.add(ear(cfg, l(sx * 0.62, 0.25, 0.62), M3([em.0[0], -em.0[1], em.0[2]]), cfg.pick(0.86, 1.25)), 0.3);
    }
    // ---- broad collar: the surface raised in bead rows between two planes across the neck
    let ax = v(0.0, -0.42, 1.0).unit();
    let o = p0(0.0, -0.62, 9.6);
    f.map(|p, d| {
        if d.abs() >= 0.9 {
            return d;
        }
        let q = p - o;
        let w = q.dot(ax);
        let u1 = q[0];
        let u2 = q.dot(ax.cross(v(1.0, 0.0, 0.0)));
        let ang = u1.atan2(-u2);
        let rho = u1.hypot(u2);
        if rho >= 3.4 {
            return d;
        }
        let w = w - 0.55 * (rho - 1.35); // the rows lie on a cone, so the lower ones spread over the chest and shoulders
        let mut lift = 0.07 * ((1.3 - w.abs()) / 0.12).clamp(0.0, 1.0);
        for (j, (w0, n, hw)) in [(0.95, 22.0, 0.24), (0.32, 26.0, 0.3), (-0.42, 28.0, 0.34), (-1.12, 24.0, 0.3)].into_iter().enumerate() {
            let prof = (1.0 - ((w - w0) / hw).powi(2)).clamp(0.0, 1.0).sqrt();
            let bead = 0.62 + 0.38 * (ang * n / 2.0).cos().abs();
            lift = f64::max(lift, (0.15 + 0.02 * j as f64) * prof * bead);
        }
        d - lift
    });
    // ---- stiff tail with a fletched fork
    let tl = vec![p0(0.0, 5.6, 1.7), p0(0.0, 6.4, 3.2), p0(0.0, 6.75, 6.0), p0(0.0, 7.0, 9.4)];
    f.add(limb(&tl, &[0.72, 0.5, 0.42, 0.42], 6), 0.5);
    let te = tl[tl.len() - 1];
    for sx in [-1.0, 1.0] {
        f.add(
            limb(
                &[te + v(0.0, 0.0, -0.5), te + v(sx * 0.5, 0.05, 0.75), te + v(sx * 1.15, 0.12, 2.1)],
                &[0.42, 0.42, cfg.r_feature(0.34)],
                4,
            ),
            0.12,
        );
        for j in 0..4 {
            // barbs
            let b = te + v(sx * 0.2, 0.0, -1.9 + 0.55 * j as f64);
            f.add(
                limb(&[b, b + v(sx * 0.4, 0.05, 0.2), b + v(sx * 0.72, 0.1, 0.62)], &[0.34, cfg.r_feature(0.28), cfg.r_feature(0.2)], 3),
                0.1,
            );
        }
    }
    f.map(|p, d| d.max(pt - 0.35 - p[2]));
    // ---- plinth
    let mut pl = Field::new(v(-6.0, -7.2, h - 0.7), v(6.0, 9.0, pt + 0.4), f.h);
    plinth(cfg, &mut pl, h, pt, seed);
    // ---- snake under the right forepaw, hanging over the front edge
    let sp = spline(
        &[
            p0(1.2, -4.7, 0.35),
            p0(0.1, -4.0, 0.36),
            p0(-0.4, -3.1, 0.4),
            p0(-1.3, -2.9, 0.42),
            p0(-2.4, -3.2, 0.4),
            p0(-3.2, -4.2, 0.4),
            p0(-2.9, -5.6, 0.36),
            p0(-2.5, -6.5, 0.25),
            p0(-2.6, -6.95, -0.6),
            p0(-3.0, -6.95, -1.7),
            p0(-2.6, -6.85, -2.6),
        ],
        6,
    );
    let rs = linspace(0.0, 1.0, sp.len())
        .map(|a| interp(a, &[0.0, 0.12, 0.45, 0.8, 1.0], &[0.4, 0.45, 0.52, 0.46, cfg.r_feature(0.34)]))
        .collect::<Vec<_>>();
    f.add(Tube::new(&sp, &rs, true), 0.04);
    for i in (3..sp.len() - 2).step_by(2) {
        // belly-band rings
        let t = (sp[i + 1] - sp[i - 1]).unit();
        f.add(Ring(sp[i], t.unit(), rs[i] * 0.95, 0.09), 0.05);
    }
    let hd = sp[0];
    let dn = (hd - sp[2]).unit();
    let M3([uu, vv, ww]) = frame(dn, UP);
    let sm = M3([uu, vv, ww]);
    f.add(Ellipsoid(hd + dn * 0.45 + v(0.0, 0.0, 0.12), v(0.62, 0.36, 0.85), sm), 0.12);
    f.sub(Cone(hd + dn * 1.4 + v(0.0, 0.0, 0.1), hd + dn * 0.55 + v(0.0, 0.0, 0.1), 0.12, 0.05), 0.04);
    if cfg.fdm {
        // toes, snout tip, tail and snake to 1 mm and over
        f.map(|_, d| d - 0.11);
    }
    let m = f.to_solid()?.union(&pl.to_solid()?);
    // ---- sand and a snapped was-sceptre
    let mut g = Field::new(v(-r_top, -r_top, h - 0.6), v(r_top, r_top, h + 4.0), cfg.vox(0.09));
    g.add(sand(h, r_top, seed), 0.0);
    let r0 = cfg.r_haft(0.42);
    let (a0, a1) = (v(6.0, -6.0, h + 0.75), v(7.9, -1.0, h + 1.35));
    g.add(Tube::new(&[a0, a1], &[r0, r0], false), 0.08);
    let d = (a1 - a0).unit();
    let sd = d.cross(v(0.0, 0.0, 1.0)).unit();
    g.add(
        limb(&[a0 + d * 0.1, a0 - d * 0.35 - sd * 0.7, a0 + d * 0.15 - sd * 1.6 - v(0.0, 0.0, 0.15)], &[0.5, 0.52, cfg.r_feature(0.32)], 4),
        0.1,
    ); // the animal head of the sceptre
    g.add(limb(&[a0, a0 - d * 0.7 + sd * 0.25, a0 - d * 1.35 + sd * 0.35], &[0.36, cfg.r_feature(0.32), cfg.r_feature(0.28)], 3), 0.08);
    for j in 0..3 {
        g.add(Ring(a0 + d * (0.7 + 0.45 * j as f64), d.unit(), r0, 0.13), 0.03);
    }
    let b0 = v(-6.9, -5.0, h + 0.55);
    let bd = v(0.55, -0.9, 0.0).unit();
    g.add(Tube::new(&[b0, b0 + bd * 3.0], &[r0, r0], false), 0.08); // the broken-off butt, with its two-pronged foot
    for s_ in [-1.0, 1.0] {
        g.add(Cone(b0 + bd * 2.9, b0 + bd * 3.7 + bd.cross(v(0.0, 0.0, 1.0)) * s_ * 0.5, r0, cfg.r_feature(0.3)), 0.06);
    }
    for (x, y, r) in [(-8.8, 0.8, 0.8), (-7.4, 4.9, 0.6), (-9.0, 2.5, 0.45), (3.0, -9.3, 0.6)] {
        // chips from the plinth
        g.add(Cuboid(v(x, y, h + 0.45), v(r, r * 0.75, r * 0.6), 0.08, rot(18.0, 14.0, 40.0 * x)), 0.05);
    }
    g.map(|p, d| d.max(h - 0.5 - p[2]));
    g.map(|p, d| d.max((p[0] * p[0] + p[1] * p[1]).sqrt() - (r_top - 0.2)));
    let head_top = c[2] + 1.05 - h; // -> info
    let base = textured_base(dd, Style::Flagstone, seed, cfg)?;
    let solid = base.union(&g.to_solid()?).union(&m);
    Ok(Built { pieces: vec![("", solid)], info: vec![("head_top", head_top)] })
}

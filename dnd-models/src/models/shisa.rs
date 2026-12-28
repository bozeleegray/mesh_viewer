//! Shisa, Medium, 25 mm base: the guardian lion-dogs of Okinawan folklore, set in pairs on gateposts and
//! roofs to ward off evil: one with its mouth open to frighten evil away, one with its mouth closed to keep good
//! fortune in. A traditional Okinawan gateway of coral limestone: two block gateposts on either side of a path,
//! a low stone wall running off each side, and a shisa sitting on top of each post, the left one roaring
//! open-mouthed with a paw on a ball, the right one with its mouth shut and its tail curled, both with curly
//! manes and bushy brows.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, V3, linspace, rot, v};
use crate::kits::common::{arange, flat_ellipse, over};
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Sphere, Tube};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

fn basis_part(n: V3) -> [V3; 3] {
    let n = n.unit();
    let u = (if n[2].abs() < 0.9 { n.cross(v(0.0, 0.0, 1.0)) } else { n.cross(v(1.0, 0.0, 0.0)) }).unit();
    [u, n.cross(u), n]
}

/// A spiral curl: a low dome of radius r at p facing n, with a spiral groove cut into its face.
fn curl(cfg: &Cfg, f: &mut Field, p: V3, n: V3, r: f64, turn: f64) {
    let [u, vv, n] = basis_part(n);
    let h = cfg.pick(0.55, 0.7) * r;
    f.add(Ellipsoid(p, v(r, r, h), M3([u, vv, n])), cfg.pick(0.3, 0.6) * r);
    if cfg.fdm {
        // a spiral groove leaves ridges too thin for FDM: a dimpled curl instead
        f.sub(Sphere(p + n * (h + 0.12), 0.3), 0.06);
        return;
    }
    let g = 0.15;
    let tt = 1.45 * PI;
    let mut pts = Vec::new();
    for t in linspace(0.0, tt, 12) {
        let rr = r * (0.15 + 0.6 * t / tt);
        let z = h * (1.0 - (rr / r).powi(2)).max(0.0).sqrt() + 0.5 * g;
        let a = turn * t;
        pts.push(p + (u * a.cos() + vv * a.sin()) * rr + n * z);
    }
    f.sub(Tube::new(&pts, &vec![g; pts.len()], false), 0.04);
}

/// An incised line through pts (already set just inside the surface).
fn groove(cfg: &Cfg, f: &mut Field, pts: &[V3], g: Option<f64>) {
    let g = g.unwrap_or(cfg.pick(0.14, 0.2));
    f.sub(Tube::new(&pts, &vec![g; pts.len()], false), 0.04);
}

/// A seated shisa with its haunches at c (on the post top), scale s, facing -Y turned by yaw, head tilted
/// by tilt. Glazed-terracotta finish: smooth bodies with incised fur lines and spiral curls. Returns the head top.
fn shisa(cfg: &Cfg, f: &mut Field, c: V3, s: f64, open_mouth: bool, ball: bool, yaw: f64, tilt: f64) -> f64 {
    let rb = rot(0.0, 0.0, yaw);
    let pp = |vv: V3| c + rb * (vv * s);
    let diam = |vv: V3| rb * vv;
    f.add(Ellipsoid(pp(v(0.0, 0.6, 1.0)), v(1.5, 1.6, 1.2) * s, rb), 0.4 * s); // haunches
    f.add(Ellipsoid(pp(v(0.0, -0.3, 2.4)), v(1.3, 1.2, 1.6) * s, rb), 0.6 * s); // chest
    for sx in [-1.0, 1.0] {
        // front leg
        f.add(Tube::new(&[pp(v(sx * 0.75, -0.6, 2.0)), pp(v(sx * 0.8, -1.2, 0.4))], &[0.5 * s, 0.42 * s], false), 0.3 * s);
        f.add(Ellipsoid(pp(v(sx * 0.8, -1.45, 0.3)), v(0.5, 0.6, 0.32) * s, rb), 0.15 * s); // paw
        for j in [-1.0, 0.0, 1.0] {
            f.add(Sphere(pp(v(sx * 0.8 + j * 0.25, -1.95, 0.25)), (0.17 * s).max(cfg.r_feature(0.17))), 0.05 * s); // toes
        }
        f.add(Ellipsoid(pp(v(sx * 1.3, 0.4, 0.5)), v(0.5, 1.0, 0.45) * s, rb), 0.3 * s); // hind foot
    }
    if ball {
        let bc = pp(v(-0.85, -1.6, 0.75));
        f.add(Sphere(bc, 0.7 * s), 0.1 * s); // ball under the left paw
        for a in cfg.choose(&[0.0, 60.0, 120.0][..], &[]).iter().copied() {
            // incised bands on the ball
            let rrr = rot(a, 35.0, 0.0);
            let pts =
                linspace(0.0, 2.0 * PI, 17).map(|t| bc + rrr * v(t.cos(), t.sin(), 0.0) * (0.7 * s + 0.06)).collect::<Vec<_>>();
            groove(cfg, f, &pts, None);
        }
    }
    // incised fur lines: chevrons down the chest, sweeps on the haunches
    for z0 in cfg.choose(&[2.35, 1.85][..], &[2.3]).iter().copied() {
        let mut pts = Vec::new();
        for x in linspace(-0.42, 0.42, 7) {
            let z = z0 - 0.22 * (1.0 - x.abs() / 0.42);
            let q = 1.0 - (x / 1.3).powi(2) - ((z - 2.4) / 1.6).powi(2);
            pts.push(pp(v(x, -0.3 - 1.2 * q.max(0.0).sqrt() + 0.06 / s, z)));
        }
        groove(cfg, f, &pts, None);
    }
    for sx in [-1.0, 1.0] {
        for dz in cfg.choose(&[0.0, 0.45][..], &[]).iter().copied() {
            let mut pts = Vec::new();
            for y in linspace(-0.2, 1.4, 6) {
                let z = 1.5 + dz - 0.5 * (y + 0.2) / 1.6;
                let q = 1.0 - ((y - 0.6) / 1.6).powi(2) - ((z - 1.0) / 1.2).powi(2);
                pts.push(pp(v(sx * (1.5 * q.max(0.0).sqrt() + 0.06 / s), y, z)));
            }
            groove(cfg, f, &pts, None);
        }
        curl(cfg, f, pp(v(sx * 1.35, 0.75, 0.75)), diam(v(sx, 0.1, 0.25)), 0.5 * s, sx); // curl on the hip
        if !cfg.fdm {
            curl(cfg, f, pp(v(sx * 1.12, -0.95, 1.15)), diam(v(sx, -0.25, 0.1)), 0.36 * s, sx); // curl on the foreleg
        }
    }
    // curled flame tail up the back, ending in a fan of three curls
    let tl = spline(&[pp(v(0.0, 1.9, 1.2)), pp(v(0.2, 2.5, 2.4)), pp(v(0.0, 2.2, 3.6)), pp(v(-0.4, 1.6, 3.9))], 3);
    f.add(Tube::new(&tl, &vec![0.55 * s; tl.len()], false), 0.25 * s);
    for (k, [dx, dz]) in [[-0.45, 0.25], [0.0, 0.5], [0.45, 0.25]].into_iter().enumerate() {
        let cp = tl[tl.len() - 1] + diam(v(dx, 0.35, dz)) * s;
        curl(cfg, f, cp, diam(v(dx, 0.8, 0.5)), 0.45 * s, (-1.0_f64).powf(k as f64));
    }
    // head, tilted
    let hc = pp(v(0.0, -0.6, 4.3));
    let rh = rb * rot(0.0, tilt, 0.0);
    let hp = |vv: V3| hc + rh * (vv * s);
    f.add(Ellipsoid(hc, v(1.55, 1.4, 1.35) * s, rh), 0.4 * s);
    for sx in [-1.0, 1.0] {
        let e = hp(v(sx * 0.6, -1.2, 0.35));
        f.add(Sphere(e, 0.42 * s), 0.05 * s); // bulging eye
        f.sub(Sphere(hp(v(sx * 0.6, -1.58, 0.35)), (0.15 * s).max(0.17)), 0.03); // pupil
        // bushy brow
        f.add(
            Ellipsoid(
                hp(v(sx * 0.6, -1.15, 0.8)),
                v(0.62, cfg.pick(0.32, 0.42), cfg.pick(0.26, 0.4)) * s,
                rh * rot(0.0, -sx * 20.0, 0.0),
            ),
            cfg.pick(0.08, 0.2) * s,
        );
        for j in 0..(if !cfg.fdm { 3 } else { 0 }) {
            // incised brow hairs
            let x0 = sx * (0.3 + 0.25 * j as f64);
            groove(cfg, f, &[hp(v(x0, -1.5, 0.9)), hp(v(x0 + sx * 0.12, -1.42, 1.05))], None);
        }
        // ear
        f.add(
            Ellipsoid(hp(v(sx * 1.45, 0.2, 0.7)), v(cfg.pick(0.3, 0.45), 0.5, 0.45) * s, rh * rot(0.0, sx * 30.0, 0.0)),
            0.15 * s,
        );
    }
    f.add(Ellipsoid(hp(v(0.0, -1.4, -0.15)), v(0.75, 0.45, 0.5) * s, rh), 0.2 * s); // broad nose
    for sx in [-1.0, 1.0] {
        f.sub(Sphere(hp(v(sx * 0.3, -1.75, -0.2)), (0.15 * s).max(0.17)), 0.03); // nostrils
    }
    f.add(Ellipsoid(hp(v(0.0, -1.15, -0.8)), v(0.95, 0.55, 0.55) * s, rh), 0.2 * s); // muzzle
    if open_mouth {
        f.add(Ellipsoid(hp(v(0.0, -0.9, -1.45)), v(0.9, 0.6, 0.35) * s, rh), 0.2 * s); // dropped lower jaw
        let mc = hp(v(0.0, -1.45, -0.95));
        f.sub(Ellipsoid(mc, v(cfg.pick(1.0, 0.8), 0.85, cfg.pick(0.62, 0.55)) * s, rh), 0.06 * s); // roaring mouth, wide open
        for sx in [-1.0, 1.0] {
            for dz in [0.5, -0.5] {
                let a = hp(v(sx * 0.68, -1.15, -0.95 + dz));
                let b = hp(v(sx * 0.64, -1.2, -0.95 + dz - 0.4_f64.copysign(dz)));
                f.add(Cone(a, b, (0.17 * s).max(0.2), cfg.r_feature(0.16)), 0.03); // fangs
            }
        }
        f.add(Ellipsoid(hp(v(0.0, -0.85, -1.35)), v(0.5, 0.55, cfg.pick(0.2, 0.42)) * s, rh), 0.05); // tongue, low in the mouth
    } else {
        let mut line = Vec::new();
        for x in linspace(-0.85, 0.85, 11) {
            let z = -0.85 + 0.3 * x * x;
            let q = 1.0 - (x / 0.95).powi(2) - ((z + 0.8) / 0.55).powi(2);
            line.push(hp(v(x, -1.15 - 0.55 * q.max(0.0).sqrt() - 0.04, z)));
        }
        groove(cfg, f, &line, Some(cfg.pick(0.17, 0.22))); // broad shut mouth across the muzzle, corners turned up
        f.add(Ellipsoid(hp(v(0.0, -1.0, -1.35)), v(0.7, 0.45, 0.25) * s, rh), 0.2 * s); // firm chin
    }
    // mane of spiral curls round the face
    let rings =
        if !cfg.fdm { &[(1.5, 0.0, 11), (1.25, 0.95, 7), (1.25, -0.95, 7)][..] } else { &[(1.5, 0.0, 9), (1.25, 0.95, 5)] };
    for (ring, (rr, zz, n)) in rings.iter().copied().enumerate() {
        for j in 0..n {
            let a = (-105.0 + 210.0 * j as f64 / (n - 1) as f64 + 90.0).to_radians();
            let d = v(a.cos(), a.sin() * 0.75 + 0.35, zz * 0.5);
            if d[1] < -0.55 {
                continue;
            }
            let p = hp(v(d[0] * rr, d[1] * 1.15, zz));
            curl(cfg, f, p, rh * d.unit(), cfg.pick(0.52, 0.62) * s, if (j + ring) % 2 == 0 { 1.0 } else { -1.0 });
        }
    }
    (hc[2] + 1.5 * s).max(hp(v(0.0, 0.35, 1.4))[2])
}

/// A coral-limestone block body: a flat-faced box with cut joint lines and coarse coral pitting on its faces.
fn stone(
    cfg: &Cfg,
    f: &mut Field,
    c: V3,
    e: V3,
    faces: &[(usize, f64)],
    rng: &mut Rng,
    joints_z: &[f64],
    step: f64,
    ext: f64,
    pits: usize,
) {
    f.add(Cuboid(c, e, 0.22, M3::ID), 0.12);
    let g = cfg.pick(0.16, 0.22);
    for z in joints_z.iter().copied() {
        // bed joints all round
        for (ax, sg) in faces.iter().copied() {
            let mut o = c;
            o[ax] += sg * (e[ax] + 0.06);
            o[2] = z;
            let mut half = e + V3::splat(ext);
            half[ax] = g;
            half[2] = g;
            f.sub(Cuboid(o, half, g * 0.9, M3::ID), 0.04);
        }
    }
    let zs = [&[c[2] - e[2]], joints_z, &[c[2] + e[2]]].concat();
    for i in 0..zs.len() - 1 {
        // head joints, staggered course to course
        for (ax, sg) in faces.iter().copied() {
            let other = if ax < 2 { 1 - ax } else { 0 };
            let off = (if i % 2 == 1 { step } else { -step }) * e[other];
            let mut o = c;
            o[ax] += sg * (e[ax] + 0.06);
            o[other] += off;
            o[2] = 0.5 * (zs[i] + zs[i + 1]);
            let half = v(g, g, 0.5 * (zs[i + 1] - zs[i]) - 0.05);
            f.sub(Cuboid(o, half, g * 0.9, M3::ID), 0.04);
        }
    }
    for (ax, sg) in faces.iter().copied() {
        // coral pitting
        let other = if ax < 2 { 1 - ax } else { 0 };
        for _ in 0..pits {
            let r = rng.uniform(0.2, 0.36) * cfg.pick(1.0, 1.4);
            let mut o = c;
            o[ax] += sg * (e[ax] + 0.12);
            o[other] += rng.uniform(-0.8, 0.8) * e[other];
            o[2] += rng.uniform(-0.85, 0.85) * e[2];
            f.sub(Sphere(o, r), 0.05);
        }
    }
}

fn hibiscus(cfg: &Cfg, f: &mut Field, hc: V3) {
    let t = 0.34;
    let core = hc + v(0.0, 0.0, 1.25);
    f.add(Ellipsoid(core, v(1.7, 1.4, 1.45), M3::ID), 0.4); // the shrub, sitting down into the ground
    f.add(Ellipsoid(hc + v(0.0, 0.0, 0.05), v(2.0, 1.7, 0.45), M3::ID), 0.4); // leaf litter at its foot
    let nl = cfg.choose(24, 9);
    for j in 0..nl {
        // leaves, pointed, standing out from the bush down to the ground
        let az = j as f64 * 2.4 + 0.3;
        let el = -0.55 + 1.4 * (j as f64 + 0.5) / nl as f64;
        let d = v(az.cos() * el.cos(), az.sin() * el.cos(), el.sin()).unit();
        let p = core + d.zip(v(1.7, 1.4, 1.4), |a, b| a * b) * 0.95;
        let u = (d + v(0.0, 0.0, 0.15)).unit();
        let w = u.cross(v(0.0, 0.0, 1.0)).unit();
        let n = u.cross(w);
        if cfg.fdm {
            // a rounded leaf: thin plate edges fail the FDM wall check
            f.add(Ellipsoid(p + u * 0.45, v(0.85, 0.5, 0.48), M3([u, w, n])), 0.2);
        } else {
            f.add(flat_ellipse(p + u * 0.45, u, w, n, 0.8, 0.42, t), 0.1);
        }
        if !cfg.fdm {
            groove(cfg, f, &[p + u * 0.1 + n * (t + 0.05), p + u * 1.0 + n * (t + 0.05)], Some(0.12)); // midrib
        }
    }
    for j in 0..cfg.choose(4, 3) {
        // open five-petalled flowers
        let az = j as f64 * 1.6 - 0.4;
        let m = v(az.cos(), az.sin(), 0.6 + 0.3 * (j % 2) as f64).unit();
        let fc = core + m.zip(v(1.7, 1.4, 1.4), |a, b| a * b) * 1.0;
        let [u0, v0, _] = basis_part(m);
        for k in 0..5 {
            let b = k as f64 * 2.0 * PI / 5.0 + j as f64;
            let dk = u0 * b.cos() + v0 * b.sin();
            let w = (dk * 40.0_f64.to_radians().cos() + m * 40.0_f64.to_radians().sin()).unit();
            let vv = m.cross(dk).unit();
            if cfg.fdm {
                f.add(Ellipsoid(fc + w * 0.5, v(0.65, 0.5, 0.46), M3([w, vv, w.cross(vv)])), 0.15); // petal
            } else {
                f.add(flat_ellipse(fc + w * 0.5, w, vv, w.cross(vv), 0.6, 0.45, t), 0.06); // petal
            }
        }
        f.add(Sphere(fc, 0.35), 0.08);
        f.add(Cone(fc, fc + m * 1.2, cfg.r_feature(0.2), cfg.r_feature(0.17)), 0.04); // long stamen
        f.add(Sphere(fc + m * 1.25, cfg.r_feature(0.26)), 0.03);
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 5656;
    let (_, hh, r_top) = base_dims(25.0);
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, hh + 19.0), cfg.vox(0.085));
    let nz = Noise3::new(0.5, seed);
    let mut rng = Rng::new(seed);
    let gg = hh + 0.2;
    // coral-sand path, raked in lines along its length, with stepping stones
    let rake = |p: V3| 0.07 * (p[0] * 2.0 * PI / 0.85).sin() + 0.03 * nz.at(v(p[0] * 3.0, p[1] * 3.0, p[2] * 3.0));
    f.add(Displace(Cuboid(v(0.0, -2.0, gg - 0.2), v(2.6, 10.0, 0.6), 0.2, M3::ID), rake, 0.12), 0.2);
    for (x, y, a) in [(0.1, 0.9, 10.0), (-0.3, -4.0, -15.0), (0.35, -8.2, 25.0)] {
        f.add(Cuboid(v(x, y, gg + 0.45), v(1.25, 0.85, 0.35), 0.3, rot(0.0, 0.0, a)), 0.1); // stepping stone
    }
    let mut tops = Vec::new();
    for sx in [-1.0, 1.0] {
        let pc = vec![sx * 5.0, 1.0];
        // gatepost
        stone(
            cfg,
            &mut f,
            v(pc[0], pc[1], gg + 3.5),
            v(2.0, 2.0, 3.5),
            &[(1, -1.0), (0, -sx), (1, 1.0)],
            &mut rng,
            &[gg + 2.35, gg + 4.7],
            0.3,
            0.3,
            cfg.choose(9, 4),
        );
        f.add(Cuboid(v(pc[0], pc[1], gg + 7.3), v(2.3, 2.3, 0.4), 0.2, M3::ID), 0.2); // capstone
        // wall running off to the side, with a red-tiled cap
        let wx = sx * 9.7;
        stone(
            cfg,
            &mut f,
            v(wx, pc[1] + 0.3, gg + 2.2),
            v(2.8, 1.3, 2.2),
            &[(1, -1.0), (1, 1.0)],
            &mut rng,
            &[gg + 1.5, gg + 3.0],
            0.35,
            -0.45,
            cfg.choose(9, 0),
        );
        f.add(Cuboid(v(wx, pc[1] + 0.3, gg + 4.55), v(2.8, 1.5, 0.3), 0.15, M3::ID), 0.1); // mortar bed
        for xi in arange(sx * 7.3, sx * cfg.pick(12.6, 10.9), sx * cfg.pick(0.85, 0.95)).collect::<Vec<_>>() {
            // FDM: no tile that the rim would cut to a sliver
            let pts = linspace(-1.65, 1.65, 7)
                .map(|t| t * cfg.pick(1.0, 0.9))
                .map(|yy| v(xi, pc[1] + 0.3 + yy, gg + 4.75 + 0.4 * (1.0 - (yy / 1.6).powi(2))))
                .collect::<Vec<_>>();
            f.add(Tube::new(&pts, &vec![cfg.pick(0.3, 0.47); pts.len()], false), cfg.pick(0.06, 0.3)); // round tile
        }
        // ridge
        f.add(Tube::new(&[v(sx * 7.2, pc[1] + 0.3, gg + 5.2), v(sx * 12.6, pc[1] + 0.3, gg + 5.2)], &[0.42, 0.42], false), 0.1);
        tops.push(shisa(
            cfg,
            &mut f,
            v(pc[0], pc[1] + 0.2, gg + 7.7),
            1.05,
            sx < 0.0,
            sx < 0.0,
            if sx < 0.0 { 14.0 } else { -6.0 },
            if sx < 0.0 { 0.0 } else { 12.0 },
        ));
    }
    let head_top = tops.iter().copied().fold(f64::MIN, f64::max) - hh;
    hibiscus(cfg, &mut f, v(6.6, -6.4, gg));
    // clip to the base
    f.floor(hh - 0.6);
    f.within(r_top - 0.3);
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    let m = over(f.to_solid()?, 1.0);
    let base = textured_base(25.0, Style::Cobblestone, seed, cfg)?;
    figure(base.union(&m), &[("head_top", head_top)])
}

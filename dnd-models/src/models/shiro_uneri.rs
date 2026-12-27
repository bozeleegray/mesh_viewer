//! Shiro-uneri, Medium, 25 mm base: the white undulator of Japanese folklore (Toriyama Sekien), a tsukumogami born
//! from an old, worn-out mosquito net or dust rag, which becomes a dragon of tattered cloth that flies about and
//! wraps itself round people's faces with its damp, musty fabric. It rises out of a wooden cleaning bucket in a
//! kitchen corner, a ragged cloth dragon coiling up into the air, its body a long twisting strip of torn rag with frayed
//! edges and stitched patches, its head a knotted bunch of rag with button eyes and a gaping mouth, a broom and a
//! dustpan beside the bucket.
use crate::bases::{base_dims, Style};
use crate::geom::{interp, modulo, rot, v, M3, UP, V3};
use crate::kits::common::{arange, arclen, on_base};

use crate::kits::undead::{even, spline};
use crate::noise::Noise3;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 5959;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let (_, h, r_top) = base_dims(DIAM);
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, h + 19.0), cfg.vox(0.07));
    let g = h + 0.2;

    // wooden bucket with staves and hoops
    let bc = v(2.5, 3.5, g);
    let (br, bh) = (3.0, 4.2);
    let bucket = |p: V3| {
        let r = ((p[0] - bc[0]).powi(2) + (p[1] - bc[1]).powi(2)).sqrt();
        let rad = br + 0.12 * (p[2] - bc[2]);
        let outer = (r - rad).max((p[2] - (bc[2] + bh)).max(bc[2] - 0.5 - p[2]));
        let inner = (r - (rad - 1.0)).max(bc[2] + 0.8 - p[2]);
        outer.max(-inner)
    };

    f.add(Func(&bucket, v(bc[0] - 4.0, bc[1] - 4.0, g - 0.6), v(bc[0] + 4.0, bc[1] + 4.0, g + bh + 0.2)), 0.05);
    for z in [1.0, 3.2] {
        // hoops
        f.add(Ring(bc + v(0.0, 0.0, z), UP, br + 0.12 * z + 0.05, fp(0.25, 0.47)), 0.03);
    }
    let nst = cfg.choose(18, 10);
    // raised stave ridges
    for j in 0..nst {
        let a = j as f64 * 2.0 * PI / nst as f64;
        let dr = v(a.cos(), a.sin(), 0.0);
        f.add(
            even(
                &[bc + dr * (br - 0.05) + v(0.0, 0.0, -0.3), bc + dr * (br + 0.12 * bh - 0.05) + v(0.0, 0.0, bh - 0.05)],
                fp(0.24, 0.36),
            ),
            0.05,
        );
    }
    // water running down the side
    for (a, l) in [(-2.0_f64, 2.2), (-1.6, 1.4), (-2.4, 1.8)] {
        let dr = v(a.cos(), a.sin(), 0.0);
        let tops = bc + dr * (br + 0.12 * bh - 0.05) + v(0.0, 0.0, bh - 0.1);
        f.add(Tube::new(&[tops, tops - dr * 0.12 * l + v(0.0, 0.0, -l)], &[fp(0.28, 0.42), fp(0.3, 0.44)], false), 0.08);
        // drop
        f.add(Sphere(tops - dr * 0.12 * l + v(0.0, 0.0, -l - 0.05), fp(0.3, 0.46)), 0.06);
    }
    let pc = bc + v(-1.6, -3.6, 0.0);
    let nzp = Noise3::new(1.3, SEED + 4);
    // a damp puddle of spilt water spreading from the bucket's foot
    let puddle = |p: V3| {
        let r = (((p[0] - pc[0]) / 2.6).powi(2) + ((p[1] - pc[1]) / 1.7).powi(2)).sqrt()
            * (1.0 + 0.18 * nzp.at(v(p[0] * 0.9, p[1] * 0.9, 0.0 * p[0])));
        let top = g + 0.12 + 0.03 * (p[0] * 4.0 + p[1] * 3.0).sin();
        ((r - 1.0) * 1.5).max(p[2] - top).max(g - 0.6 - p[2])
    };

    f.add(Func(&puddle, v(pc[0] - 3.6, pc[1] - 2.6, g - 0.7), v(pc[0] + 3.6, pc[1] + 2.6, g + 0.3)), 0.15);
    for (o, r1) in [((0.8, 0.2), 0.5), ((-0.9, -0.3), 0.8)] {
        // ripples
        f.add(Ring(pc + v(o.0, o.1, 0.15), UP, r1, fp(0.1, 0.22)), 0.04);
    }

    // the long, twisting cloth body coiling up out of the bucket
    let path = spline(
        &[
            bc + UP,
            bc + v(0.6, -0.5, 6.0),
            bc + v(-2.8, -2.0, 8.5),
            bc + v(-5.5, 0.5, 10.5),
            bc + v(-4.5, 3.5, 12.5),
            bc + v(-1.5, 1.5, 14.0),
            bc + v(-1.8, -2.5, 14.4),
        ],
        6,
    );
    let (at, axis) = (arclen(&path), [0, 1, 2].map(|k| path.iter().map(|p| p[k]).collect::<Vec<_>>()));
    let ss: Vec<V3> = arange(0.0, at[at.len() - 1], 0.35).map(|s| V3([0, 1, 2].map(|k| interp(s, &at, &axis[k])))).collect();
    let ns = ss.len();
    for i in 0..ns {
        let p = ss[i];
        let d = (ss[(i + 1).min(ns - 1)] - ss[i.saturating_sub(1)]).unit();
        let across = d.cross(v(0.3, 0.2, 1.0)).unit();
        let tw = 2.2 * i as f64 / ns as f64 * PI;
        // width direction, twisting
        let w = (across * tw.cos() + d.cross(across) * tw.sin()).unit();
        let t = d.cross(w).unit();
        let width = 1.1 + 0.5 * (i as f64 / ns as f64 * PI).sin() + 0.15 * (i as f64 * 0.9).sin();
        let rots = M3([w, d, t]);
        // flattened ribbon of cloth
        f.add(Ellipsoid(p, v(width * fp(1.1, 0.95), 0.5, fp(0.42, 0.62)), rots), 0.12);
        // folds and creases across the cloth
        if i % 4 == 2 && 3 < i && i < (ns - 4) {
            f.add(
                even(&[p + t * 0.2 - w * width * 0.8, p + t * 0.3 + d * 0.15, p + t * 0.2 + w * width * 0.8], fp(0.17, 0.38)),
                0.1,
            );
        }
        if !cfg.fdm && i % 5 == 0 && 3 < i && i < (ns - 5) {
            // crease
            f.sub(even(&[p - d * 0.5 + t * 0.36 + w * 0.3 * width, p + d * 0.6 + t * 0.36 + w * 0.2 * width], 0.07), 0.02);
        }
        // frayed threads of varying length along both edges
        if i % 3 == 0 && 3 < i && i < (ns - 6) {
            for s in [-1.0, 1.0] {
                let e = p + w * s * width * 1.02;
                for th in 0..cfg.choose(3, 1) {
                    let l = 0.5 + 0.8 * (modulo(i as f64 * 7.0 + th as f64 * 5.0 + (s + 1.0) * 3.0, 5.0) / 4.0);
                    let o = d * (th as f64 - 1.0) * 0.28;
                    f.add(
                        even(
                            &spline(
                                &[
                                    e + o,
                                    e + o + w * s * 0.35 * l + v(0.0, 0.0, -0.2 * l),
                                    e + o * 1.3 + w * s * 0.55 * l + v(0.0, 0.0, -0.75 * l),
                                ],
                                2,
                            ),
                            fp(0.28, 0.5),
                        ),
                        0.04,
                    );
                }
            }
        }
        // stitched patches
        if i % 11 == 5 {
            f.add(Cuboid(p + t * 0.22, v(0.55, 0.5, fp(0.15, 0.25)), 0.05, rots), 0.03);
            for k in [-1.0, 1.0] {
                f.add(
                    even(&[p + t * 0.36 + w * k * 0.55 - d * 0.45, p + t * 0.36 + w * k * 0.55 + d * 0.45], fp(0.14, 0.2)),
                    0.01,
                );
            }
        }
    }
    let knot = ss[ns / 2];
    // a knot in the rag
    f.add(Sphere(knot, 0.95), 0.2);

    // head: a knotted bunch of rag with button eyes and a gaping mouth
    let hd_dir = (ss[ss.len() - 1] - ss[ss.len() - 4]).unit();
    let hc = ss[ss.len() - 1] + hd_dir * 0.6;
    let fwd = v(hd_dir[0], hd_dir[1], -0.2).unit();
    let up = fwd.cross(UP).cross(fwd).unit();
    let side = fwd.cross(up).unit();
    let rots = M3([side, fwd, up]);
    f.add(Ellipsoid(hc, v(1.3, 1.6, 1.1), rots), 0.3);
    // upper jaw flap
    f.add(Ellipsoid(hc + fwd * 1.3 + up * 0.25, v(0.95, 0.9, 0.5), rots), 0.2);
    // lower jaw flap
    f.add(Ellipsoid(hc + fwd * 1.2 - up * 0.65, v(0.85, 0.85, 0.35), rots), 0.2);
    // gaping mouth
    f.sub(Ellipsoid(hc + fwd * 1.6 - up * 0.2, v(0.6, 0.7, 0.25), rots), 0.05);
    for s in [-1.0, 1.0] {
        let e = hc + side * s * 0.75 + fwd * 0.6 + up * 0.6;
        // button eye
        f.add(Ellipsoid(e, v(0.42, fp(0.25, 0.4), 0.42), rots), 0.03);
        for k in [-1.0, 1.0] {
            // thread holes
            f.sub(Sphere(e + fwd * 0.22 + side * 0.12 * k, fp(0.08, 0.12)), 0.01);
        }
        let w0 = hc + side * s * 0.7 + fwd * 1.5;
        // whisker tails
        f.add(
            Tube::new(
                &spline(&[w0, w0 + side * s * 1.0 + fwd * 0.6, w0 + side * s * 1.8 + fwd * 0.4 - up * 0.6], 2),
                &[fp(0.35, 0.5), fp(0.32, 0.48), fp(0.3, 0.47), fp(0.28, 0.47), rf(0.25)],
                false,
            ),
            0.05,
        );
    }
    // fringe mane
    for j in 0..7 {
        let a = (-90.0 + 30.0 * j as f64).to_radians();
        let b = hc - fwd * 0.4 + side * 0.95 * a.sin() + up * 0.95 * a.cos() * 0.9;
        f.add(Cone(b, b - fwd * 1.2 + (side * a.sin() + up * a.cos()) * 0.5, fp(0.38, 0.5), rf(0.22)), 0.06);
    }
    let head_top = ss.iter().copied().map(|p| p[2]).fold(f64::MIN, f64::max) + 1.4 - h;

    // broom and dustpan
    let bb = v(-6.5, -4.0, g + 0.35);
    let bd = v(1.0, 0.3, 0.0).unit();
    // handle
    f.add(even(&[bb - bd * 3.0, bb + bd * 2.2], fp(0.3, 0.48)), 0.03);
    let bs = v(-bd[1], bd[0], 0.0);
    // binding cord
    f.add(Ring(bb + bd * 2.2, bd.unit(), 0.42, fp(0.18, 0.3)), 0.04);
    f.add(Ring(bb + bd * 2.55, bd.unit(), 0.5, fp(0.18, 0.3)), 0.04);
    // straw head: a fan of bound straw spreading to splayed, ragged tips
    for k in 0..9 {
        let o = (k as f64 - 4.0) / 4.0;
        let l = 2.4 + 0.3 * (k * 5 % 3) as f64;
        f.add(
            Tube::new(
                &[
                    bb + bd * 2.3 + bs * o * 0.3,
                    bb + bd * (2.3 + l * 0.5) + bs * o * 0.8,
                    bb + bd * (2.3 + l) + bs * o * 1.25 + v(0.0, 0.0, -0.08),
                ],
                &[fp(0.3, 0.47), fp(0.3, 0.47), fp(0.27, 0.46)],
                false,
            ),
            0.08,
        );
    }
    let dp = v(5.5, -5.5, g + 0.25);
    f.add(Cuboid(dp, v(1.5, 1.2, fp(0.3, 0.47)), 0.08, rot(0.0, 0.0, -25.0)), 0.03);
    f.add(Cuboid(dp + v(0.45, 0.95, 0.5), v(1.5, fp(0.3, 0.47), 0.6), 0.08, rot(0.0, 0.0, -25.0)), 0.03);
    figure(on_base(cfg, f, DIAM, Style::Flagstone, SEED)?, &[("head_top", head_top)])
}

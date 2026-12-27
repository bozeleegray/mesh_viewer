//! Nurarihyon, Medium, 25 mm base: the slippery old gentleman of Japanese folklore, sometimes called the supreme
//! commander of the yokai, a dignified old man with an enormous, elongated, gourd-shaped bald head, in the fine
//! kimono and haori of a wealthy merchant, who slips into homes in the busy evening hours and sits drinking the
//! owner's tea and smoking his pipe as if he owned the place. He sits cross-legged on a cushion on the tatami, a
//! long kiseru pipe in one hand and a teacup in the other, a tea tray at his side.
use crate::bases::{base_dims, Style};
use crate::geom::{rot, v, M3, UP, V3};
use crate::kits::common::on_base;
use crate::kits::undead::{even, spline, taper};
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Prim, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};

/// Rotation whose local z axis is along w, local x as close to hint as possible.
fn fr(w: V3, hint: V3) -> M3 {
    let w = w.unit();
    let u = hint - w * hint.dot(w);
    let u = u.unit();
    M3([u, w.cross(u), w])
}

/// Upright cylinder with flat ends.
fn cyl(c: V3, r: f64, z0: f64, z1: f64) -> impl Prim {
    Func(
        move |p: V3| (((p[0] - c[0]).powi(2) + (p[1] - c[1]).powi(2)).sqrt() - r).max((p[2] - z1).max(z0 - p[2])),
        v(c[0] - r - 0.1, c[1] - r - 0.1, z0 - 0.1),
        v(c[0] + r + 0.1, c[1] + r + 0.1, z1 + 0.1),
    )
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 3131;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let (_, h, r_top) = base_dims(DIAM);
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, h + 18.0), cfg.vox(0.075));
    let g = h + 0.2;

    // tatami slab with mat borders
    f.add(cyl(v(0.0, 0.0, 0.0), r_top - 1.2, g - 0.7, g + 0.5), 0.1);
    for x in [-3.5, 3.5] {
        f.sub(Cuboid(v(x, 0.0, g + 0.5), v(0.25, 11.0, if rf(0.12) == 0.12 { 0.12 } else { 0.2 }), 0.05, M3::ID), 0.03);
    }
    let t = g + 0.5;

    // zabuton cushion
    f.add(Cuboid(v(0.0, 1.0, t + 0.5), v(3.6, 3.4, 0.55), 0.45, M3::ID), 0.1);
    let s = t + 1.05;

    // crossed legs under the kimono skirt, tabi feet
    // lap / crossed legs
    f.add(Ellipsoid(v(0.0, -0.3, s + 1.0), v(3.6, 2.6, 1.3), M3::ID), 0.6);
    for sx in [-1.0, 1.0] {
        // knees
        f.add(Ellipsoid(v(sx * 1.6, -1.6, s + 0.6), v(1.6, 1.3, 0.75), rot(0.0, 0.0, sx * 30.0)), 0.4);
        // tabi foot
        f.add(Ellipsoid(v(-sx * 0.9, -2.0, s + 0.5), v(0.95, 0.5, 0.45), rot(0.0, 0.0, sx * 70.0)), 0.2);
    }
    // kimono folds over the lap
    for j in 0..5 {
        let x = -2.4 + 1.2 * j as f64;
        f.add(Tube::new(&[v(x, 0.5, s + 2.0), v(x * 1.15, -2.1, s + 1.0)], &[0.3, 0.32], false), 0.25);
    }

    // torso in kimono and haori
    let tc = v(0.0, 0.8, s + 4.3);
    f.add(Ellipsoid(tc, v(2.4, 1.8, 2.8), M3::ID), 0.8);
    // obi
    f.add(Ring(v(0.0, 0.8, s + 2.5), UP, 2.2, fp(0.45, 0.58)), 0.3);
    // crossed kimono collar and haori lapels
    for sx in [-1.0, 1.0] {
        f.add(even(&[tc + v(sx * 0.8, -1.2, 2.4), tc + v(-sx * 0.3, -1.85, 0.2), tc + v(-sx * 0.6, -1.9, -1.4)], 0.3), 0.15);
        f.add(even(&[tc + v(sx * 1.3, -1.0, 2.3), tc + v(sx * 1.0, -1.85, -0.2), tc + v(sx * 1.1, -1.85, -1.8)], 0.35), 0.15);
    }
    // haori tie cord
    f.add(
        Tube::new(&[tc + v(-0.9, -1.95, -0.4), tc + v(0.0, -2.15, -0.7), tc + v(0.9, -1.95, -0.4)], &[0.26, 0.3, 0.26], false),
        0.06,
    );
    f.add(Sphere(tc + v(0.0, -2.15, -0.75), 0.33), 0.05);
    // haori crest (mon) on the back: a raised roundel with a three-leaf device
    let mc = tc + v(0.0, 1.66, 1.0);
    f.add(Ellipsoid(mc, v(0.85, fp(0.22, 0.32), 0.85), M3::ID), 0.08);
    f.sub(Ring(mc + v(0.0, 0.2, 0.0), v(0.0, 1.0, 0.0), 0.62, fp(0.07, 0.1)), 0.02);
    for a in [90, 210, 330] {
        f.sub(
            Ellipsoid(
                mc + v(0.28 * (a as f64).to_radians().cos(), 0.25, 0.28 * (a as f64).to_radians().sin()),
                v(0.17, 0.12, 0.17),
                M3::ID,
            ),
            0.03,
        );
    }
    // a closed folding fan tucked in the obi
    let (fb, ft) = (v(0.9, -1.45, s + 2.2), v(1.5, -1.85, s + 4.3));
    let rfs = fr(ft - fb, v(1.0, 0.0, 0.0));
    f.add(Cuboid((fb + ft) / 2.0, v(0.42, fp(0.28, 0.46), (ft - fb).len() / 2.0), 0.1, rfs), 0.05);
    // flared head of the closed fan
    f.add(Cuboid(ft - (ft - fb).unit() * 0.25, v(0.5, fp(0.3, 0.48), 0.25), 0.1, rfs), 0.05);
    if !cfg.fdm {
        for xo in [-0.18, 0.18] {
            // ribs
            f.sub(Cuboid((fb + ft) / 2.0 + rfs * v(xo, -0.28, 0.0), v(0.03, 0.05, (ft - fb).len() / 2.0 - 0.1), 0.01, rfs), 0.01);
        }
    }
    // rivet
    f.add(Sphere(fb + (ft - fb).unit() * 0.25 + rfs * v(0.0, -0.26, 0.0), fp(0.18, 0.3)), 0.03);
    // arms in wide haori sleeves hanging in deep folds
    let mut hands = Vec::new();
    for sx in [-1.0, 1.0] {
        let sh = tc + v(sx * 2.2, 0.0, 1.8);
        let el = sh + v(sx * 0.9, -1.2, -2.4);
        let hd = el + v(-sx * 0.5, -1.9, if sx > 0.0 { 0.9 } else { 0.3 });
        let wr = hd + v(sx * 0.1, 0.5, -0.1);
        f.add(Tube::new(&[sh, el], &[0.95, 0.85], false), 0.4);
        // forearm in the sleeve
        f.add(Tube::new(&[el, wr], &[0.85, 0.72], false), 0.3);
        let fd = wr - el;
        let rs = M3([fd.cross(UP).unit(), fd.unit(), fd.cross(UP).unit().cross(fd.unit())]);
        let pc = (el + wr) / 2.0 + v(0.0, 0.15, -0.95);
        // hanging sleeve pouch
        f.add(Cuboid(pc, v(fp(0.5, 0.6), fd.len() / 2.0 + 0.35, 1.0), 0.4, rs), 0.35);
        // drape folds down the sleeve
        for ts in [-0.45, 0.35] {
            let q = pc + rs * v(sx * 0.45, ts * fd.len(), 0.0);
            f.add(Tube::new(&[q + v(0.0, 0.0, 0.85), q + v(0.0, 0.0, -0.9)], &[fp(0.18, 0.45), fp(0.22, 0.48)], false), 0.2);
        }
        // sleeve opening hem
        f.add(Ring(wr, fd.unit(), 0.72, fp(0.16, 0.3)), 0.08);
        hands.push(hd);
    }
    // left hand round the long kiseru pipe
    let hl = hands[1];
    let dp = v(2.0, -1.4, 2.5).unit();
    let (p0, p1) = (hl - dp * 0.9, hl + dp * 2.4);
    // stem
    f.add(even(&[p0, p1], fp(0.22, 0.46)), 0.05);
    // mouthpiece
    f.add(Sphere(p0 - dp * 0.1, fp(0.24, 0.46)), 0.05);
    // bowl
    f.add(Tube::new(&[p1, p1 + v(0.15, -0.2, 0.45)], &[0.42, 0.5], false), 0.05);
    // palm
    f.add(Ellipsoid(hl + v(0.15, 0.25, -0.05), v(0.45, 0.4, 0.5), M3::ID), 0.12);
    if cfg.fdm {
        // fist
        f.add(Sphere(hl, 0.55), 0.12);
    } else {
        // fingers wrapped round the stem
        for k in 0..3 {
            f.add(Ring(hl + dp * (0.42 * (k as f64 - 1.2)), dp.unit(), 0.4, 0.28), 0.04);
        }
        // thumb
        f.add(Tube::new(&[hl + v(0.2, 0.0, 0.25), hl + dp * 0.55 + v(0.0, 0.1, 0.25)], &[0.3, 0.29], false), 0.05);
    }
    let sm = p1 + v(0.15, -0.2, 0.75);
    let sq = spline(&[sm, sm + v(0.5, -0.2, 0.8), sm + v(-0.1, -0.3, 1.6), sm + v(0.4, -0.2, 2.3), sm + v(0.9, -0.1, 2.5)], 3);
    // a curl of smoke
    f.add(taper(&sq, 0.45, fp(0.3, 0.46)), 0.2);
    // right hand cradling a teacup
    let hr = hands[0];
    let (cb, ct) = (hr + v(0.2, -0.4, 0.3), hr + v(0.25, -0.45, 1.0));
    f.add(Cone(cb, ct, 0.42, 0.55), 0.05);
    if !cfg.fdm {
        // tea in the cup
        f.sub(
            Func(
                |p: V3| {
                    (((p[0] - ct[0]).powi(2) + (p[1] - ct[1]).powi(2)).sqrt() - 0.4)
                        .max((p[2] - ct[2] - 1.0).max(ct[2] - 0.15 - p[2]))
                },
                ct - V3::splat(0.6),
                ct + V3::splat(1.1),
            ),
            0.03,
        );
    }
    // palm under the cup
    f.add(Ellipsoid(cb + v(-0.1, 0.05, -0.2), v(0.55, 0.5, 0.3), M3::ID), 0.1);
    if !cfg.fdm {
        for phi in [-35.0_f64, 5.0, 45.0] {
            let dr = v(-phi.to_radians().cos(), phi.to_radians().sin(), 0.0);
            // fingers up the cup
            f.add(
                Tube::new(&[cb + dr * 0.45 + v(0.0, 0.0, -0.05), cb + dr * 0.55 + v(0.0, 0.0, 0.45)], &[0.29, 0.28], false),
                0.04,
            );
        }
        // thumb
        f.add(Tube::new(&[cb + v(0.45, -0.2, -0.05), cb + v(0.6, -0.25, 0.4)], &[0.3, 0.29], false), 0.04);
    }

    // the great gourd-shaped bald head
    let nb = tc + v(0.0, -0.6, 2.6);
    f.add(Tube::new(&[tc + v(0.0, -0.2, 2.0), nb + v(0.0, 0.0, 0.5)], &[0.9, 0.8], false), 0.4);
    let fc = nb + v(0.0, -0.4, 1.4);
    // face
    f.add(Ellipsoid(fc, v(1.55, 1.4, 1.55), M3::ID), 0.3);
    let dk = v(0.0, 0.9, 1.6).unit();
    let rk = fr(dk, v(1.0, 0.0, 0.0));
    // lower bulb of the gourd skull
    f.add(Ellipsoid(fc + dk * 1.9 + v(0.0, 0.25, 0.0), v(1.8, 1.8, 2.1), rk), 0.5);
    let up = fc + dk * 4.7;
    // upper bulb, past a slight waist
    f.add(Ellipsoid(up, v(1.55, 1.55, 1.75), rk), 0.9);
    if !cfg.fdm {
        // wrinkled brow
        for z in [0.7, 0.98] {
            f.add(even(&[fc + v(-1.0, -0.95, z), fc + v(0.0, -1.12, z + 0.1), fc + v(1.0, -0.95, z)], 0.2), 0.08);
        }
    } else {
        f.add(even(&[fc + v(-0.9, -1.0, 0.85), fc + v(0.0, -1.2, 0.95), fc + v(0.9, -1.0, 0.85)], 0.42), 0.15);
    }
    for sx in [-1.0, 1.0] {
        let e = fc + v(sx * 0.55, -1.27, 0.18);
        // heavy, half-closed lids
        f.add(Ellipsoid(e, v(0.4, 0.2, fp(0.15, 0.24)), rot(0.0, -sx * 10.0, 0.0)), 0.05);
        if !cfg.fdm {
            // sly slit of an eye
            f.sub(Ellipsoid(e + v(0.0, -0.12, -0.13), v(0.3, 0.1, 0.05), rot(0.0, -sx * 10.0, 0.0)), 0.02);
        }
        // long drooping eyebrows
        f.add(
            Tube::new(
                &[fc + v(sx * 0.2, -1.33, 0.48), fc + v(sx * 0.8, -1.2, 0.52), fc + v(sx * 1.45, -0.75, 0.05)],
                &[fp(0.18, 0.44), fp(0.18, 0.44), fp(0.13, 0.4)],
                false,
            ),
            0.08,
        );
        // long earlobes
        f.add(Ellipsoid(fc + v(sx * 1.5, -0.1, -0.25), v(fp(0.3, 0.46), 0.45, 0.9), M3::ID), 0.12);
        // droopy jowls
        f.add(Ellipsoid(fc + v(sx * 0.8, -0.95, -0.8), v(0.5, 0.4, 0.55), M3::ID), 0.2);
        // smiling cheeks
        f.add(Sphere(fc + v(sx * 0.72, -1.18, -0.42), 0.33), 0.15);
    }
    // long nose
    f.add(Cone(fc + v(0.0, -1.32, 0.25), fc + v(0.0, -1.95, -0.45), 0.33, rf(0.3)), 0.12);
    f.add(Sphere(fc + v(0.0, -1.92, -0.42), 0.34), 0.08);
    let sl = [fc + v(-0.62, -1.36, -0.88), fc + v(-0.15, -1.52, -0.92), fc + v(0.3, -1.5, -0.82), fc + v(0.7, -1.38, -0.5)];
    // upper lip
    f.add(Ellipsoid(fc + v(0.05, -1.3, -0.74), v(0.7, 0.3, 0.22), M3::ID), 0.12);
    // lower lip
    f.add(Ellipsoid(fc + v(0.05, -1.28, -1.08), v(0.6, 0.28, 0.2), M3::ID), 0.12);
    // a sly, lopsided smile, one corner hitched up
    f.sub(even(&spline(&sl, 3), fp(0.1, 0.14)), 0.03);
    // smile crease
    f.add(even(&[fc + v(0.62, -1.3, -0.1), fc + v(0.85, -1.25, -0.5), fc + v(0.78, -1.22, -0.85)], fp(0.13, 0.4)), 0.08);
    // thin wisps of beard from the chin
    for x in [-0.22, 0.22] {
        f.add(Cone(fc + v(x, -1.05, -1.45), fc + v(x * 1.4, -1.3, -2.7), fp(0.28, 0.48), rf(0.22)), 0.12);
    }
    let head_top = up[2] + 1.75 - h;

    // tea tray with a teapot, and an andon lamp
    let tr = v(5.4, -3.6, t);
    f.add(Cuboid(tr + v(0.0, 0.0, 0.35), v(2.0, 1.6, fp(0.35, 0.46)), 0.1, M3::ID), 0.05);
    // teapot
    f.add(Ellipsoid(tr + v(0.2, 0.2, 1.5), v(0.95, 0.95, 0.85), M3::ID), 0.1);
    // spout
    f.add(Cone(tr + v(-0.6, 0.0, 1.5), tr + v(-1.3, -0.3, 2.0), fp(0.3, 0.46), rf(0.25)), 0.05);
    // handle
    f.add(Ring(tr + v(1.05, 0.2, 1.6), v(0.0, 1.0, 0.0), 0.4, fp(0.15, 0.46)), 0.04);
    // lid knob
    f.add(Sphere(tr + v(0.2, 0.2, 2.45), 0.3), 0.04);
    // second cup
    f.add(Cone(tr + v(-1.0, 0.8, 0.7), tr + v(-1.0, 0.8, 1.35), 0.42, 0.55), 0.04);
    let ac = v(-6.0, 4.5, 0.0);
    for (dx, dy) in [(-0.9, -0.9), (0.9, -0.9), (-0.9, 0.9), (0.9, 0.9)] {
        // lamp frame posts
        f.add(Cuboid(v(ac[0] + dx, ac[1] + dy, t + 3.4), v(fp(0.25, 0.46), fp(0.25, 0.46), 3.4), 0.05, M3::ID), 0.03);
    }
    // paper box
    f.add(Cuboid(v(ac[0], ac[1], t + 4.6), v(0.95, 0.95, 1.8), 0.08, M3::ID), 0.05);
    if !cfg.fdm {
        // lattice (kumiko) over the paper panels: recessed panes
        for (ax, sg) in [(0, -1.0), (0, 1.0), (1, -1.0), (1, 1.0)] {
            let mut ns = V3::splat(0.0);
            ns[ax] = sg;
            let tdir = if ax == 0 { v(0.0, 1.0, 0.0) } else { v(1.0, 0.0, 0.0) };
            let pc = v(ac[0], ac[1], t + 4.6) + ns * 0.95;
            // lattice lines grooved into the paper
            let flat = ns.max(-ns) * 0.09;
            f.sub(Cuboid(pc, flat + tdir * 0.05 + v(0.0, 0.0, 1.7), 0.01, M3::ID), 0.01);
            for zz in [-0.9, 0.0, 0.9] {
                f.sub(Cuboid(pc + v(0.0, 0.0, zz), flat + tdir * 0.85 + v(0.0, 0.0, 0.05), 0.01, M3::ID), 0.01);
            }
        }
    }
    for z in [t + 2.7, t + 6.5] {
        f.add(Cuboid(v(ac[0], ac[1], z), v(1.15, 1.15, fp(0.25, 0.46)), 0.05, M3::ID), 0.03);
    }
    let hq = [
        v(ac[0] - 0.95, ac[1], t + 6.6),
        v(ac[0] - 0.75, ac[1], t + 7.6),
        v(ac[0] + 0.75, ac[1], t + 7.6),
        v(ac[0] + 0.95, ac[1], t + 6.6),
    ];
    // carrying handle
    f.add(even(&spline(&hq, 3), fp(0.18, 0.46)), 0.05);
    figure(on_base(cfg, f, DIAM, Style::Flagstone, SEED)?, &[("head_top", head_top)])
}

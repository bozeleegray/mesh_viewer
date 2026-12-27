//! Okiku, Medium, 25 mm base: the plate-counting ghost of the Bancho Sarayashiki ghost story, a servant girl thrown
//! down a well after being falsely blamed for losing one of her master's ten precious plates, who rises from the well
//! each night counting "one... two..." up to nine, then shrieks at the missing tenth. She rises from the well mouth
//! waist-up, pale and drooping, long wet hair hanging over her face, one hand holding a stack of plates, the other
//! lifting a single plate to count it, nine plates scattered and stacked on the well curb.
use crate::bases::{Style, base_dims};
use crate::geom::{M3, UP, V3, rot, v};
use crate::kits::common::on_base;
use crate::kits::undead::{even, spline};
use crate::rng::Rng;
use crate::sdf::{Cuboid, Ellipsoid, Field, Func, Prim, Ring, Sphere, Tube, smin};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::{PI, TAU};

/// A porcelain plate centred c with normal n: a disc with a rounded rim, a shallow well ringed by an engraved
/// line, and a foot ring under it, so stacked plates show a groove between them. crack: a crack across it and a chip out of the rim.
fn plate(cfg: &Cfg, f: &mut Field, c: V3, ns: V3, r: f64, crack: bool) {
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let ns = ns.unit();
    let t = fp(0.3, 0.5);
    f.add(
        Func(
            move |p: V3| {
                (((p[0] - c[0]) * ns[0] + (p[1] - c[1]) * ns[1] + (p[2] - c[2]) * ns[2]).abs() - t).max(
                    ((p[0] - c[0]).powi(2) + (p[1] - c[1]).powi(2) + (p[2] - c[2]).powi(2)
                        - ((p[0] - c[0]) * ns[0] + (p[1] - c[1]) * ns[1] + (p[2] - c[2]) * ns[2]).powi(2))
                    .max(0.0)
                    .sqrt()
                        - (r - 0.15),
                )
            },
            c - V3::splat(r) - V3::splat(0.4),
            c + V3::splat(r) + V3::splat(0.4),
        ),
        0.05,
    );
    // rounded rim
    f.add(Ring(c, ns, r - 0.15, t), 0.06);
    // line round the well of the plate
    f.sub(Ring(c + ns * t, ns, r * 0.62, fp(0.07, 0.1)), 0.02);
    if !cfg.fdm {
        // shallow well
        f.sub(
            Ellipsoid(
                c + ns * (t + 0.25),
                v(r * 0.6, r * 0.6, 0.3),
                M3([ns.cross(v(0.3, 0.7, 0.1)).unit(), ns.cross(ns.cross(v(0.3, 0.7, 0.1)).unit()), ns]),
            ),
            0.05,
        );
    }
    // foot ring
    f.add(Ring(c - ns * t, ns, r * 0.5, fp(0.3, 0.5)), 0.05);
    if crack {
        let u = ns.cross(v(0.3, 0.7, 0.1)).unit();
        let w = ns.cross(u);
        let g = fp(0.06, 0.1);
        f.sub(
            even(&[c + ns * 0.3 - u * r * 1.1, c + ns * 0.3 + w * 0.2 - u * 0.2, c + ns * 0.3 + u * r * 1.1 - w * 0.15], g),
            0.01,
        );
        if !cfg.fdm {
            // chip out of the rim
            f.sub(Sphere(c + ns * 0.15 + w * (r - 0.1), 0.35), 0.03);
        }
    }
}

/// A two-strand twisted rope from a to b.
fn rope(f: &mut Field, a: V3, b: V3, r: f64) {
    let ax = (b - a).unit();
    let u = ax.cross(if ax[2].abs() < 0.9 { v(0.3, 0.2, 1.0) } else { v(1.0, 0.0, 0.0) }).unit();
    let vs = ax.cross(u);
    let l = (b - a).len();
    let m = 4.max((l / 0.25) as usize);
    for s in [0.0_f64, PI] {
        let p = (0..(m + 1))
            .map(|i| {
                a + ax * l * i as f64 / m as f64
                    + (u * (s + i as f64 * l / m as f64 * 4.0).cos() + vs * (s + i as f64 * l / m as f64 * 4.0).sin()) * r * 0.45
            })
            .collect::<Vec<_>>();
        f.add(even(&p, r * 0.75), 0.03);
    }
    // core
    f.add(even(&[a, b], r), 0.02);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 11717;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let (_, h, r_top) = base_dims(DIAM);
    let mut rng = Rng::new(SEED);
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, h + 16.0), cfg.vox(0.068));
    let gs = h + 0.2;

    // round stone well curb: two courses of fitted, staggered blocks under a ring of capstones
    let wc = v(0.0, 1.5, 0.0);
    let (rw, tw) = (4.6, gs + 3.2);
    let g = fp(0.08, 0.12);
    // half-thickness of 1.1 mm or more on FDM
    let fm = |x: f64| cfg.fdm_min(x, 0.55);
    let curb = |p: V3| {
        let r = ((p[0] - wc[0]).powi(2) + (p[1] - wc[1]).powi(2)).sqrt();
        (r - rw).max(rw - 1.3 - r).max((p[2] - tw).max(gs - 0.5 - p[2]))
    };

    f.add(Func(&curb, v(wc[0] - rw - 0.2, wc[1] - rw - 0.2, gs - 0.6), v(wc[0] + rw + 0.2, wc[1] + rw + 0.2, tw + 0.1)), 0.05);
    // bed joint between the courses
    f.sub(Ring(v(wc[0], wc[1], gs + 1.6), UP, rw + 0.05, g * 1.6), 0.02);
    for (z0, z1, off) in [(gs - 0.5, gs + 1.6, 0.0), (gs + 1.6, tw, 0.5)] {
        // vertical joints, staggered course to course
        for j in 0..11 {
            let a = TAU * (j as f64 + off + 0.15 * rng.uniform(-1.0, 1.0)) / 11.0;
            let q = v(wc[0] + rw * a.cos(), wc[1] + rw * a.sin(), (z0 + z1) / 2.0);
            f.sub(Cuboid(q, v(0.25, g * 1.6, (z1 - z0) / 2.0), 0.0, rot(0.0, 0.0, a.to_degrees())), 0.02);
        }
    }
    // capstones, each a separate dressed block with a slight tilt
    for j in 0..14 {
        let a = TAU * j as f64 / 14.0;
        let q = v(wc[0] + (rw - 0.65) * a.cos(), wc[1] + (rw - 0.65) * a.sin(), tw + 0.05 + 0.05 * rng.uniform(-1.0, 1.0));
        f.add(Cuboid(q, v(0.72, 0.8, 0.38), 0.12, rot(rng.uniform(-2.0, 2.0), rng.uniform(-2.0, 2.0), a.to_degrees())), 0.02);
    }
    // dark water plug
    f.add(
        Func(
            |p: V3| {
                (((p[0] - wc[0]).powi(2) + (p[1] - wc[1]).powi(2)).sqrt() - (rw - 1.2))
                    .max((p[2] - (gs + 1.4)).max(gs - 0.5 - p[2]))
            },
            v(wc[0] - rw, wc[1] - rw, gs - 0.6),
            v(wc[0] + rw, wc[1] + rw, gs + 1.5),
        ),
        0.05,
    );

    // the well frame: two posts, a crossbeam, a pulley and a rope down the shaft behind her
    let yb = wc[1] + 1.6;
    for sx in [-1.0, 1.0] {
        f.add(Cuboid(v(sx * 5.1, yb, gs + 6.0), v(fm(0.38), fm(0.38), 6.0), 0.06, M3::ID), 0.05);
        // stone footing
        f.add(Cuboid(v(sx * 5.1, yb, gs + 0.2), v(0.6, 0.6, 0.3), 0.08, M3::ID), 0.05);
        // knee brace
        f.add(Cuboid(v(sx * 4.4, yb, gs + 11.4), v(0.75, fm(0.3), fm(0.3)), 0.04, rot(0.0, sx * 40.0, 0.0)), 0.03);
    }
    // crossbeam
    f.add(Cuboid(v(0.0, yb, gs + 12.2), v(5.8, fm(0.36), fm(0.36)), 0.06, M3::ID), 0.04);
    // pulley block
    f.add(Cuboid(v(0.0, yb, gs + 11.45), v(0.32, fm(0.18), 0.5), 0.05, rot(0.0, 0.0, 90.0)), 0.03);
    // pulley wheel
    f.add(Ring(v(0.0, yb, gs + 10.95), v(1.0, 0.0, 0.0), 0.45, rf(0.2)), 0.03);
    // hub
    f.add(even(&[v(-0.3, yb, gs + 10.95), v(0.3, yb, gs + 10.95)], 0.25), 0.03);
    let rr = rf(0.3);
    // down the shaft
    rope(&mut f, v(0.0, yb + 0.5, gs + 10.95), v(0.0, yb + 0.5, gs + 4.4), rr);
    // tied off to the post
    rope(&mut f, v(0.0, yb - 0.5, gs + 10.95), v(4.75, yb, gs + 6.8), rr);
    for z in [6.6, 7.0] {
        // lashing
        f.add(Ring(v(5.1, yb, gs + z), UP, 0.5, rr), 0.03);
    }
    // a bucket hanging in the shaft
    let bh = v(0.0, yb + 0.5, gs + 3.6);
    f.add(
        Func(
            |p: V3| {
                (((p[0] - bh[0]).powi(2) + (p[1] - bh[1]).powi(2)).sqrt() - (0.7 + 0.1 * (p[2] - bh[2])))
                    .max((p[2] - (bh[2] + 1.0)).max(bh[2] - 0.5 - p[2]))
            },
            bh - v(1.0, 1.0, 0.6),
            bh + v(1.0, 1.0, 1.1),
        ),
        0.05,
    );
    // bail handle
    f.add(Ring(bh + v(0.0, 0.0, 0.8), v(1.0, 0.0, 0.0), 0.7, rf(0.12)), 0.02);
    // the lid pushed aside, on the ground at the front right
    let lc = v(6.2, -3.8, gs + 0.4);
    f.add(Cuboid(lc, v(2.2, 2.1, fm(0.4)), 0.08, rot(0.0, 0.0, -20.0)), 0.03);
    for x in [-1.0, 0.0, 1.0] {
        // lid battens
        f.add(
            Cuboid(lc + v(x * (-0.35_f64).cos(), x * (-0.35_f64).sin(), 0.45), v(fm(0.3), 2.0, 0.3), 0.05, rot(0.0, 0.0, -20.0)),
            0.02,
        );
    }
    let bk = v(-6.0, -3.5, gs);
    // bucket
    f.add(
        Func(
            |p: V3| {
                (((p[0] - bk[0]).powi(2) + (p[1] - bk[1]).powi(2)).sqrt() - (1.1 + 0.12 * (p[2] - bk[2])))
                    .max((p[2] - (bk[2] + 2.0)).max(bk[2] - 0.4 - p[2]))
            },
            bk - v(1.5, 1.5, 0.5),
            bk + v(1.5, 1.5, 2.1),
        ),
        0.05,
    );
    for z in [0.5, 1.5] {
        // hoops
        f.add(Ring(bk + v(0.0, 0.0, z), UP, 1.2 + 0.12 * z, fp(0.18, 0.3)), 0.04);
    }

    // Okiku rising waist-up from the shaft: a slender body in a soaked kimono, hips, waist, bust and sloping
    // shoulders, the skirt clinging in long wet folds below a wide obi tied in a drum bow at the back
    let c = v(wc[0] - 0.3, wc[1] - 0.8, 0.0);
    let tc = v(c[0], c[1] - 0.2, gs + 7.2);
    let mut es = vec![
        Ellipsoid(v(c[0], c[1], gs + 3.0), v(1.45, 1.15, 2.2), M3::ID),
        Ellipsoid(v(c[0], c[1] - 0.1, gs + 5.1), v(1.2, 0.92, 1.1), M3::ID),
        Ellipsoid(v(c[0], c[1] - 0.3, gs + 6.5), v(1.35, 1.0, 1.0), rot(12.0, 0.0, 0.0)),
        Ellipsoid(v(c[0], c[1] - 0.45, gs + 7.6), v(1.65, 0.9, 0.62), rot(15.0, 0.0, 0.0)),
    ];
    for sx in [-1.0, 1.0] {
        // bust
        es.push(Ellipsoid(v(c[0] + sx * 0.5, c[1] - 1.0, gs + 6.45), v(0.45, 0.4, 0.42), M3::ID));
    }
    let body = |p: V3| {
        let d = es[1..].iter().fold(es[0].at(p), |d, e| smin(d, e.at(p), 0.45));
        let ang = (p[1] - c[1]).atan2(p[0] - c[0]);
        let skirt = ((gs + 4.7 - p[2]) / 0.8).clamp(0.0, 1.0);
        d - 0.11 * skirt * (7.0 * ang + 1.3 * (2.0 * ang).sin() + 0.6 * (p[2] - gs)).cos()
    };

    f.add(Func(&body, v(c[0] - 2.1, c[1] - 2.0, gs + 0.8), v(c[0] + 2.1, c[1] + 1.7, gs + 8.4)), 0.3);
    let band = |rx: f64, ry: f64, hz: f64| {
        move |p: V3| {
            let round = ((p[0] - c[0]) / rx).hypot((p[1] - c[1] + 0.1) / ry);
            ((round - 1.0) * ry).max((p[2] - (gs + 5.0)).abs() - hz)
        }
    };
    // obi
    f.add(Func(band(1.3, 1.02, 0.42), v(c[0] - 1.5, c[1] - 1.3, gs + 4.4), v(c[0] + 1.5, c[1] + 1.1, gs + 5.6)), 0.06);
    // obi cord
    f.add(Func(band(1.36, 1.08, rf(0.1)), v(c[0] - 1.6, c[1] - 1.4, gs + 4.7), v(c[0] + 1.6, c[1] + 1.2, gs + 5.3)), 0.03);
    // drum bow at the back
    f.add(Cuboid(v(c[0], c[1] + 1.1, gs + 4.95), v(0.85, 0.3, 0.6), 0.22, M3::ID), 0.12);
    // its hanging end
    f.add(Cuboid(v(c[0], c[1] + 1.3, gs + 4.2), v(0.6, fm(0.18), 0.45), 0.15, rot(-15.0, 0.0, 0.0)), 0.1);
    // crossed collar, wearer's left over right, with the under-collar showing
    for sx in [-1.0, 1.0] {
        f.add(
            even(
                &spline(
                    &[
                        v(c[0] + sx * 0.5, c[1] - 0.6, gs + 8.15),
                        v(c[0] + sx * 0.35, c[1] - 1.3, gs + 7.2),
                        v(c[0] - sx * 0.25, c[1] - 1.2, gs + 5.5),
                    ],
                    3,
                ),
                rf(0.2),
            ),
            0.06,
        );
        f.add(
            even(
                &spline(
                    &[
                        v(c[0] + sx * 0.42, c[1] - 0.6, gs + 8.2),
                        v(c[0] + sx * 0.22, c[1] - 1.32, gs + 7.35),
                        v(c[0] - sx * 0.05, c[1] - 1.25, gs + 6.5),
                    ],
                    3,
                ),
                rf(0.12),
            ),
            0.04,
        );
    }
    // arms in drooping, sodden sleeves: left forearm carries a stack of plates, right lifts one plate
    let sh_l = tc + v(1.4, -0.2, 0.75);
    let el_l = sh_l + v(0.7, -0.9, -1.8);
    let hd_l = el_l + v(-0.3, -1.2, 0.1);
    let sh_r = tc + v(-1.4, -0.2, 0.75);
    let el_r = sh_r + v(-0.7, -1.0, -0.6);
    let hd_r = el_r + v(0.3, -0.8, 1.4);
    for (sh, el, hd, sx) in [(sh_l, el_l, hd_l, 1.0), (sh_r, el_r, hd_r, -1.0)] {
        f.add(Tube::new(&[sh, el], &[0.6, 0.55], false), 0.25);
        f.add(Tube::new(&[el, hd], &[rf(0.32), rf(0.28)], false), 0.1);
        let sl = el + v(sx * 0.1, 0.25, -1.1);
        // long sleeve hanging heavy and wet
        f.add(Ellipsoid(sl, v(fm(0.42), 0.85, 1.45), M3::ID), 0.3);
        if !cfg.fdm {
            // drape creases
            for dy in [-0.35, 0.3] {
                f.sub(even(&[sl + v(sx * 0.4, dy, 0.9), sl + v(sx * 0.42, dy * 1.2, -1.0)], g), 0.02);
            }
        }
        // thin hand
        f.add(Ellipsoid(hd, v(fm(0.3), 0.4, fm(0.2)), rot(0.0, 0.0, 20.0 * sx)), 0.08);
    }
    // stack of plates on the left forearm and hand
    for j in 0..4 {
        plate(cfg, &mut f, hd_l + v(-0.1, -0.2, 0.6 + 0.72 * j as f64), UP, 1.05, false);
    }
    // the plate being counted
    plate(cfg, &mut f, hd_r + v(0.1, -0.45, 0.4), v(0.0, 1.0, 0.3), 1.1, false);
    // thumb and fingers curled over its rim
    for k in 0..4 {
        f.add(
            Tube::new(
                &[hd_r + v(-0.25 + 0.17 * k as f64, -0.15, 0.1), hd_r + v(-0.25 + 0.17 * k as f64, -0.55, 0.45)],
                &[rf(0.1), rf(0.09)],
                false,
            ),
            0.03,
        );
    }
    // bowed head: a pale face and chin glimpsed through a parting in a long fall of wet, clumped hair
    let hc = tc + v(0.0, -0.6, 2.3);
    f.add(Tube::new(&[tc + v(0.0, -0.2, 1.1), hc + v(0.0, 0.2, -0.6)], &[0.42, 0.38], false), 0.2);
    f.add(Ellipsoid(hc, v(0.9, 1.0, 1.12), rot(20.0, 0.0, 0.0)), 0.2);
    // chin
    f.add(Ellipsoid(hc + v(0.0, -0.72, -0.78), v(0.38, 0.3, 0.3), M3::ID), 0.12);
    // nose tip
    f.add(Ellipsoid(hc + v(0.0, -0.98, -0.35), v(0.11, 0.12, 0.16), M3::ID), 0.05);
    // parted lips
    f.sub(Ellipsoid(hc + v(0.0, -0.92, -0.58), v(0.2, 0.1, if !cfg.fdm { 0.05 } else { 0.08 }), M3::ID), 0.02);
    // wet hair plastered to the scalp
    f.add(Ellipsoid(hc + v(0.0, 0.12, 0.42), v(0.98, 0.98, 0.78), rot(20.0, 0.0, 0.0)), 0.12);
    for j in 0..34 {
        let a = (if j > 3 { rng.uniform(-162.0, 162.0) } else { [-172.0, 172.0, -150.0, 150.0][j] }).to_radians();
        let mut d = v(a.sin(), a.cos(), 0.0);
        let front = a.cos() < -0.3;
        let p = hc + d * 0.88 + v(0.0, 0.05, 0.25 + rng.uniform(0.0, 0.5));
        let l = if !front { rng.uniform(3.2, 5.6) } else { rng.uniform(2.6, 3.6) };
        // the locks over the face part to either side of the chin
        if front {
            d = (d + v(0.6 * (a.sin() + 1e-6).signum(), 0.0, 0.0)).unit();
        }
        let wob = rng.uniform(0.0, 6.0);
        let ctrl = [
            p,
            p + d * 0.45 + v(0.0, if front { -0.25 } else { 0.15 }, -0.8),
            p + d * (0.55 + 0.15 * wob.sin()) + v(0.12 * wob.sin(), if front { -0.35 } else { 0.3 }, -0.55 * l),
            p + d * (0.5 + 0.2 * (wob + 1.0).sin()) + v(0.15 * wob.cos(), if front { -0.45 } else { 0.4 }, -l),
        ];
        let qs = spline(&ctrl, 3);
        let r0 = rng.uniform(0.26, 0.38);
        f.add(
            Tube::new(
                &qs,
                &(0..qs.len()).map(|i| rf(0.2).max(r0 * (1.0 - 0.55 * i as f64 / (qs.len() as f64 - 1.0)))).collect::<Vec<_>>(),
                false,
            ),
            0.1,
        );
    }
    let head_top = hc[2] + 1.4 - h;

    // the plates on the curb: four laid on the capstones, one of them cracked
    for a in [-150.0_f64, -110.0, -60.0, 150.0] {
        let r = a.to_radians();
        let p = v(wc[0] + (rw - 0.65) * r.cos(), wc[1] + (rw - 0.65) * r.sin(), tw + 0.95);
        plate(cfg, &mut f, p, v(0.15 * r.cos(), 0.15 * r.sin(), 1.0), 0.95, a == -60.0);
    }
    figure(on_base(cfg, f, DIAM, Style::Flagstone, SEED)?, &[("head_top", head_top)])
}

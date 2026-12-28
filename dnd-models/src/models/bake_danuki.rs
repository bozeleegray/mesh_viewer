//! Bake-danuki, Medium, 25 mm base: the jolly shape-shifting raccoon dog of Japanese folklore, a trickster
//! who sets a leaf on its head to change its form and is pictured as a pot-bellied wanderer with a straw hat,
//! a sake flask and an unpaid bar ledger. It stands upright on a stepping-stone path, round belly out, a
//! leaf on its crown, the wide straw hat (kasa) hanging on its back by a cord, a gourd-bellied sake flask
//! (tokkuri) on a rope in its right hand and the bound ledger (kayoi-cho) tucked under its left arm, its
//! thick ringed tail curled down behind it to the ground.
use crate::bases::{base_dims, Style};
use crate::geom::{rot, v, M3, UP, V3};
use crate::kits::common::{flat_ellipse, on_base};

use crate::kits::undead::{even, spline};
use crate::noise::Noise3;
use crate::sdf::{rod, Cone, Cuboid, Displace, Ellipsoid, Field, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 2263;
    let rf = |r| cfg.r_feature(r);
    let (_, h, r_top) = base_dims(DIAM);
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, h + 18.0), cfg.vox(0.07));
    let nz = Noise3::new(0.45, SEED);
    let fine = Noise3::new(0.2, SEED + 1);
    // soft clumping; the combed strands come later
    let fur = |p: V3| 0.05 * nz.at(p) + 0.03 * fine.at(p);
    let cn = |p: V3| 0.15 * nz.at(p);
    // stepping stones
    for (x, y, a, b, r) in [(0.0, -0.4, 5.4, 4.4, 10.0), (-5.0, 7.2, 3.4, 2.8, -20.0)] {
        f.add(Displace(Ellipsoid(v(x, y, h + 0.2), v(a, b, 0.75), rot(0.0, 0.0, r)), &cn, 0.2), 0.4);
    }
    // stone top
    let g = h + 0.9;
    // feet and short legs
    for sx in [-1.0, 1.0] {
        let ft = v(sx * 1.7, -1.2, g + 0.45);
        f.add(Displace(Ellipsoid(ft, v(1.05, 1.5, 0.6), rot(0.0, 0.0, -sx * 12.0)), &fur, 0.25), 0.3);
        for o in [-0.45, 0.0, 0.45] {
            // toes
            f.add(Sphere(ft + v(o + sx * 0.15, -1.25, -0.1), 0.34), 0.1);
        }
        f.add(
            Displace(
                Tube::new(
                    &[ft + v(0.0, 0.3, 0.2), v(sx * 1.8, -0.4, g + 2.6), v(sx * 1.6, -0.1, g + 4.2)],
                    &[0.95, 1.0, 1.2],
                    false,
                ),
                &fur,
                0.25,
            ),
            0.6,
        );
    }
    // big round belly, chest, narrow shoulders
    let bc = v(0.0, -0.6, g + 6.0);
    f.add(Displace(Ellipsoid(bc, v(3.5, 3.4, 3.2), M3::ID), &fur, 0.2), 0.6);
    f.add(Displace(Ellipsoid(v(0.0, 0.2, g + 8.6), v(2.6, 2.2, 2.0), M3::ID), &fur, 0.25), 1.0);
    // navel rim
    f.add(Ring(bc + v(0.0, -3.25, 0.0), v(0.0, -1.0, 0.05).unit(), 0.32, 0.16), 0.05);
    f.sub(Sphere(bc + v(0.0, -3.4, 0.0), 0.26), 0.05);
    // head: round, cheek ruffs, mask, short muzzle, round ears
    let hc = v(0.0, -0.4, g + 11.6);
    f.add(Displace(Ellipsoid(hc, v(2.3, 2.1, 2.0), M3::ID), &fur, 0.2), 0.6);
    // neck
    f.add(Cone(v(0.0, 0.0, g + 9.6), hc + v(0.0, 0.2, -1.0), 1.5, 1.4), 0.6);
    for sx in [-1.0, 1.0] {
        // cheek ruff
        f.add(Displace(Ellipsoid(hc + v(sx * 1.75, -0.9, -0.8), v(1.0, 0.9, 0.9), M3::ID), &fur, 0.3), 0.5);
        // mask patch
        f.sub(Ellipsoid(hc + v(sx * 0.85, -1.95, 0.15), v(0.62, 0.35, 0.42), rot(0.0, sx * 20.0, 0.0)), 0.18);
        // eye
        f.add(Sphere(hc + v(sx * 0.82, -1.72, 0.18), 0.34), 0.06);
        // the mask patch's rim
        f.add(Ring(hc + v(sx * 0.88, -1.9, 0.15), v(sx * 0.35, -1.0, 0.1).unit(), 0.66, rf(0.17)), 0.08);
        // brow tuft
        f.add(Cone(hc + v(sx * 0.5, -1.75, 0.85), hc + v(sx * 1.1, -1.6, 1.25), rf(0.22), rf(0.16)), 0.08);
        // whisker pad
        f.add(Ellipsoid(hc + v(sx * 0.45, -2.6, -0.75), v(0.42, 0.42, 0.35), M3::ID), 0.15);
        let ea = hc + v(sx * 1.45, 0.2, 1.55);
        // round ear
        f.add(flat_ellipse(ea, v(1.0, 0.0, -sx * 0.4).unit() * sx, UP, v(0.0, 1.0, 0.0), 0.7, 0.62, 0.36), 0.2);
    }
    // muzzle
    f.add(Cone(hc + v(0.0, -1.3, -0.4), hc + v(0.0, -2.85, -0.65), 0.95, 0.62), 0.4);
    // nose pad
    f.add(Ellipsoid(hc + v(0.0, -2.98, -0.45), v(0.5, 0.36, 0.38), M3::ID), 0.12);
    if !cfg.fdm {
        for sx in [-1.0, 1.0] {
            // nostrils
            f.sub(Sphere(hc + v(sx * 0.18, -3.3, -0.5), 0.1), 0.02);
        }
    }
    // smile
    f.sub(rod(hc + v(-0.6, -2.4, -1.2), hc + v(0.6, -2.4, -1.2), 0.1), 0.05);
    // leaf on the crown
    let lc = hc + v(0.2, -0.2, 2.05);
    f.add(flat_ellipse(lc, v(1.0, 0.3, 0.0).unit(), v(-0.3, 1.0, 0.25).unit(), v(0.0, -0.25, 1.0).unit(), 0.75, 1.5, 0.35), 0.1);
    // stem
    f.add(Cone(lc + v(0.0, -1.4, -0.1), lc + v(0.0, -1.9, -0.35), 0.34, 0.32), 0.05);
    // midrib
    f.sub(rod(lc + v(-0.15, -1.2, 0.36), lc + v(0.15, 1.2, 0.5), 0.08), 0.03);
    let head_top = lc[2] + 0.3 - h;
    // straw hat hanging on the back by a cord over the shoulders
    let kc = v(0.0, 3.3, g + 7.4);
    let kn = v(0.0, 1.0, 0.25).unit();
    let (ku, kv) = (v(1.0, 0.0, 0.0), kn.cross(v(1.0, 0.0, 0.0)).unit());
    // brim
    f.add(flat_ellipse(kc, ku, kv, kn, 4.2, 4.2, 0.42), 0.2);
    // crown cone
    f.add(Cone(kc, kc + kn * 1.9, 2.4, 0.4), 0.3);
    for r in [1.4, 2.4, 3.4] {
        // plaited rings
        f.add(Ring(kc + kn * 0.42, kn.unit(), r, rf(0.14)), 0.04);
    }
    // the bound rim
    f.add(Ring(kc, kn.unit(), 4.15, rf(0.3)), 0.06);
    // radial straw bundles standing on the brim
    for j in 0..16 {
        let a = TAU * j as f64 / 16.0;
        let dv = ku * a.cos() + kv * a.sin();
        f.add(Cone(kc + kn * 0.25 + dv * 2.5, kc + kn * 0.25 + dv * 3.95, rf(0.17), rf(0.17)), 0.04);
    }
    for sx in [-1.0, 1.0] {
        // cord
        f.add(
            even(&spline(&[v(sx * 1.2, 1.6, g + 9.4), v(sx * 1.6, -0.6, g + 9.6), v(sx * 0.6, -1.8, g + 9.2)], 4), rf(0.32)),
            0.05,
        );
    }
    // arms
    for sx in [-1.0, 1.0] {
        let sh = v(sx * 2.4, 0.2, g + 9.0);
        let el = if sx < 0.0 { v(sx * 3.6, -0.2, g + 7.0) } else { v(sx * 3.4, 0.4, g + 7.0) };
        let wr = if sx < 0.0 { v(sx * 4.4, -1.4, g + 5.6) } else { v(sx * 2.6, -1.6, g + 6.6) };
        f.add(Displace(Tube::new(&[sh, el, wr], &[1.0, 0.8, 0.7], false), &fur, 0.2), 0.5);
        let pw = wr + (wr - el) * 0.3;
        // paw
        f.add(Sphere(pw, 0.75), 0.2);
        let fd = (wr - el).unit();
        let sd = fd.cross(UP).unit();
        // fingers curled under, each with a claw
        for os in [-0.42, -0.14, 0.14, 0.42] {
            let fq = pw + fd * 0.55 + sd * os - v(0.0, 0.0, 0.2);
            f.add(Sphere(fq, rf(0.26)), 0.08);
            f.add(Cone(fq + fd * 0.15, fq + fd * 0.35 - v(0.0, 0.0, 0.3), rf(0.15), rf(0.1)), 0.03);
        }
    }
    // tokkuri (sake flask) on a rope from the right paw
    let pr = v(-4.5, -1.6, g + 5.0);
    let fl = v(-4.9, -2.0, g + 1.8);
    // rope
    f.add(even(&[pr, pr + v(-0.1, -0.1, -0.8), fl + v(0.0, 0.0, 1.9)], rf(0.32)), 0.05);
    // gourd body
    f.add(Ellipsoid(fl, v(1.15, 1.15, 1.25), M3::ID), 0.1);
    // neck
    f.add(Cone(fl + v(0.0, 0.0, 0.9), fl + v(0.0, 0.0, 1.9), 0.6, 0.42), 0.25);
    // rope collar
    f.add(Ring(fl + v(0.0, 0.0, 1.75), UP, 0.42, 0.14), 0.05);
    // glaze band
    f.add(Ring(fl + v(0.0, 0.0, 0.3), UP, 1.12, rf(0.15)), 0.05);
    // cork stopper
    f.add(Cone(fl + v(0.0, 0.0, 1.85), fl + v(0.0, 0.0, 2.35), 0.42, 0.36), 0.05);
    // ledger tucked under the left arm against the flank
    let lb = v(3.2, -1.2, g + 6.3);
    f.add(Cuboid(lb, v(0.45, 1.5, 1.95), 0.12, rot(0.0, -14.0, 8.0)), 0.15);
    let rl = rot(0.0, -14.0, 8.0);
    // the title slip
    f.add(Cuboid(lb + rl * v(0.38, 0.3, 0.3), v(0.16, 0.42, 1.2), 0.04, rl), 0.04);
    if !cfg.fdm {
        // the page block's edge
        for j in 0..5 {
            f.sub(Cuboid(lb + rl * v(0.0, -1.52, -1.5 + 0.75 * j as f64), v(0.32, 0.06, 0.04), 0.0, rl), 0.01);
        }
    }
    // cord stitches along the spine
    for j in 0..4 {
        f.add(Ring(lb + rl * v(0.0, 1.5, -1.3 + 0.85 * j as f64), (rl * UP).unit(), 0.42, rf(0.14)), 0.03);
    }
    // ringed bushy tail curling down behind to the ground
    let q = spline(&[v(0.0, 2.6, g + 5.0), v(0.6, 4.8, g + 3.2), v(1.6, 5.8, g + 1.2), v(3.2, 5.0, g + 0.6)], 6);
    let ns = q.len();
    f.add(
        Displace(
            Tube::new(&q, &(0..ns).map(|i| 1.25 + 0.35 * (PI * i as f64 / (ns as f64 - 1.0)).sin()).collect::<Vec<_>>(), false),
            &fur,
            0.2,
        ),
        0.5,
    );
    for i in (2..(ns - 1)).step_by(3) {
        let d = (q[(i + 1).min(ns - 1)] - q[i - 1]).unit();
        // broad, low colour bands
        f.add(Ring(q[i], d.unit(), 0.95 + 0.35 * (PI * i as f64 / (ns as f64 - 1.0)).sin(), 0.5), 0.3);
    }

    // combed fur: strands running down the body, broken into clumps (not on the props or the stones)
    let n3 = Noise3::new(0.6, SEED + 3);
    let depth = cfg.pick(0.07, 0.09);
    let clear = [(kc, 4.6), (fl, 2.5), (lb, 2.6), (lc, 2.0)];
    f.ripple(0.3, |p| {
        if p[2] <= g + 0.35 || clear.iter().any(|&(c, r)| (p - c).len() <= r) {
            return 0.0;
        }
        let ph = (p[1] + 0.4).atan2(p[0]) * 2.6 / 0.42 + 0.9 * n3.at(p) + 0.25 * p[2];
        depth * ((ph - ph.floor() - 0.5).abs() * 2.0 - 0.5)
    });
    let nm = Noise3::new(0.3, SEED + 4);
    // moss tufts at the stones' edges
    for (x, y) in [(4.2, -3.6), (-4.6, 3.2), (-2.6, 9.4), (5.6, 1.6), (-6.6, -2.0)] {
        f.add(Displace(Ellipsoid(v(x, y, h + 0.35), v(0.9, 0.7, 0.45), M3::ID), |p: V3| 0.15 * nm.at(p), 0.15), 0.2);
    }
    figure(on_base(cfg, f, DIAM, Style::Earth, SEED)?, &[("head_top", head_top)])
}

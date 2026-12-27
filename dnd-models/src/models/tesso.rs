//! Tesso, Medium, 25 mm base: the iron rat of Japanese folklore, the vengeful spirit of the monk Raigo of Mii-dera,
//! who starved himself to death in rage and returned as a giant rat with teeth of iron and a body of stone, leading
//! eighty-four thousand rats to devour the sutras and Buddhist statues of the rival Enryaku-ji. It crouches on a heap
//! of torn sutra scrolls in a temple, gnawing a scroll held in its forepaws, a monk's rosary still about its neck,
//! while smaller rats swarm over the scrolls around it.
//!
//! Built directly as one signed-distance field in the 25 mm frame: a huge rat with a hunched, stony body, coarse
//! fur ridges, heavy haunches, a long scaly tail curling round the base, clawed forepaws gripping a scroll, a long
//! snout with whiskers, round ears, beady eyes and great iron incisors; a prayer-bead rosary on its neck; a heap of
//! unrolled sutra scrolls with wooden rollers; a toppled wooden sutra box; four smaller rats.
//!
//! Base (flagstone): a temple floor.
//!
//! Folklore creature (no SRD statistics).
//!
//! Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
use crate::bases::{base_dims, Style};
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::figure::{arange, on_base};
use crate::kits::undead::{even, spline};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;

/// Rotation whose local y axis is along d (local x horizontal).
fn frame(d: V3) -> M3 {
    let v_ = d.unit();
    let u = v_.cross(UP);
    let u = if u.len() > 1e-06 { u.unit() } else { v(1.0, 0.0, 0.0) };
    M3([u, v_, u.cross(v_)])
}

/// A small rat at p (ground level) facing yaw (deg), scale s: body, head with snout, ears, eyes, legs, tail.
fn rat(cfg: &Cfg, f: &mut Field, p: V3, yaw: f64, s: f64) {
    let fp = |a, b| cfg.pick(a, b);
    let a = yaw.to_radians();
    let d = v(a.sin(), -a.cos(), 0.0);
    let sd = v(a.cos(), a.sin(), 0.0);
    let b = p + v(0.0, 0.0, 0.8 * s);
    f.add(Ellipsoid(b, v(0.8 * s, 1.3 * s, 0.68 * s), rot(0.0, 0.0, yaw)), 0.2);
    // rump
    f.add(Ellipsoid(b - d * 0.7 * s + v(0.0, 0.0, -0.05 * s), v(0.85 * s, 0.8 * s, 0.68 * s), rot(0.0, 0.0, yaw)), 0.3);
    let h = b + d * 1.35 * s + v(0.0, 0.0, 0.3 * s);
    f.add(Ellipsoid(h, v(0.55 * s, 0.62 * s, 0.5 * s), rot(0.0, 0.0, yaw)), 0.25); // head

    // snout
    f.add(Cone(h + d * 0.3 * s, h + d * 1.15 * s + v(0.0, 0.0, -0.2 * s), fp(0.42, 0.5) * s, fp(0.18, 0.44) * s), 0.15);
    f.add(Sphere(h + d * 1.2 * s + v(0.0, 0.0, -0.2 * s), fp(0.17, 0.44) * s), 0.05); // nose
    for sx in [-1.0, 1.0] {
        let e = h + sd * sx * 0.48 * s + v(0.0, 0.0, 0.45 * s) - d * 0.15 * s;
        // ears
        f.add(Ellipsoid(e, v(fp(0.34, 0.45) * s, fp(0.19, 0.45) * s, fp(0.38, 0.45) * s), rot(0.0, sx * 25.0, yaw)), 0.08);
        f.add(Sphere(h + d * 0.5 * s + sd * sx * 0.38 * s + v(0.0, 0.0, 0.15 * s), fp(0.13, 0.2) * s), 0.03); // eyes

        // legs, planted on the ground
        for fb in [1.0, -1.0] {
            let lp = b + d * fb * 0.65 * s + sd * sx * 0.55 * s;
            f.add(
                Tube::new(
                    &[lp + v(0.0, 0.0, -0.1 * s), p + d * fb * 0.75 * s + sd * sx * 0.65 * s + v(0.0, 0.0, -0.1)],
                    &[fp(0.3, 0.52) * s, fp(0.28, 0.5) * s],
                    false,
                ),
                0.1,
            );
            // paws
            f.add(
                Ellipsoid(
                    p + d * (fb * 0.75 + 0.2) * s + sd * sx * 0.65 * s + v(0.0, 0.0, 0.0),
                    v(fp(0.3, 0.5) * s, 0.45 * s, fp(0.22, 0.45) * s),
                    rot(0.0, 0.0, yaw),
                ),
                0.08,
            );
        }
    }
    let tl = b - d * 1.3 * s + v(0.0, 0.0, -0.2 * s);
    let t = spline(
        &[tl, tl - d * 1.0 * s + sd * 0.5 * s + v(0.0, 0.0, -0.45 * s), p - d * 3.2 * s + sd * 1.4 * s + v(0.0, 0.0, 0.1)],
        3,
    );
    f.add(Tube::new(&t, &linspace(fp(0.32, 0.55), fp(0.28, 0.52), t.len()).collect::<Vec<_>>(), false), 0.08);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 2727;
    let (_, h, r_top) = base_dims(DIAM);
    let rf = |r| cfg.r_feature(r);
    let fp = |a, b| cfg.pick(a, b);
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, h + 15.0), cfg.vox(0.07));
    let nz = Noise3::new(0.8, SEED);
    let mut rng = Rng::new(SEED);
    let g = h + 0.2;
    // heap of unrolled sutra scrolls: wooden rollers, columns of written characters, curling torn edges
    let th = fp(0.4, 0.5);
    for (n, (x, y, yaw, l, z)) in
        [(0.5, 1.0, 15f64, 13.0, 0.0), (-1.5, -2.0, -30.0, 11.0, 0.5), (2.5, 3.5, 70.0, 10.0, 0.6), (-3.0, 3.0, 110.0, 9.0, 0.3)]
            .into_iter()
            .enumerate()
    {
        let c = v(x, y, g + z + 0.2);
        let rs = rot(rng.uniform(-4.0, 4.0), 0.0, yaw);
        let a = yaw.to_radians();
        let d = v(a.cos(), a.sin(), 0.0);
        let ax = v(-a.sin(), a.cos(), 0.0);
        f.add(Cuboid(c, v(l / 2.0, 1.4, th), 0.1, rs), 0.15); // paper strip
        let (sp, gw) = (fp(0.6, 1.1), fp(0.12, 0.25));
        // written columns
        for t in arange(-l / 2.0 + 1.0, l / 2.0 - 0.8, sp) {
            f.sub(Cuboid(c + d * t + v(0.0, 0.0, th), v(gw / 2.0, 1.05, 0.13), 0.02, rs), 0.02);
        }
        let torn = [0, 2].contains(&n) && !cfg.fdm;
        for e in [-1.0, 1.0] {
            if torn && e == 1.0 {
                // ragged torn end
                for q_ in [-0.95f64, 0.35] {
                    f.sub(Sphere(c + d * (l / 2.0 + 0.3 - 0.3 * q_.abs()) + ax * q_, 0.75), 0.25);
                }
                continue;
            }
            let q = c + d * e * l / 2.0 + v(0.0, 0.0, 0.35);
            // roller / rolled end
            f.add(Tube::new(&[q - ax * 1.7, q + ax * 1.7], &[0.55, 0.55], false), 0.08);
        }
        let ce = c + ax * 1.35 + v(0.0, 0.0, th * 0.6);
        // curling edge
        f.add(Tube::new(&[ce - d * l * 0.3, ce + d * l * 0.15], &[fp(0.3, 0.46), fp(0.34, 0.5)], false), 0.1);
    }
    f.add(Cuboid(v(-6.5, -4.5, g + 1.0), v(2.0, 1.4, 1.2), 0.15, rot(0.0, 25.0, 35.0)), 0.1); // toppled sutra box
    f.sub(Cuboid(v(-6.5, -4.5, g + fp(1.9, 2.2)), v(fp(1.1, 0.95), fp(0.5, 0.38), 1.2), 0.1, rot(0.0, 25.0, 35.0)), 0.05);
    // the great rat, reared up on its haunches
    let (p0, nn) = (v(0.5, 3.0, g + 2.6), v(0.5, -0.2, g + 8.0));
    let ts = spline(&[p0, v(0.5, 2.1, g + 4.6), v(0.5, 0.9, g + 6.6), nn], 3);
    let tr = linspace(3.0, 1.55, ts.len()).collect::<Vec<_>>();
    f.add(Displace(Tube::new(&ts, &tr, false), |p: V3| 0.12 * nz.at(p * 1.5), 0.15), 0.6); // stony body
    for sx in [-1.0, 1.0] {
        f.add(Ellipsoid(v(0.5 + sx * 2.1, 2.7, g + 2.1), v(1.5, 2.3, 1.9), M3::ID), 0.7); // haunches
        let hf = v(0.5 + sx * 2.4, 0.9, g + 0.35);
        f.add(Cuboid(hf, v(0.65, 1.5, fp(0.35, 0.48)), 0.3, rot(0.0, 0.0, -sx * 8.0)), 0.3); // hind feet
        for k in [-1.0, 0.0, 1.0] {
            let tp = hf + v(k * 0.4, -1.5, 0.0);
            // toe claws
            f.add(Cone(tp, tp + v(k * 0.15, -0.55, -0.2), fp(0.2, 0.32), rf(0.12)), 0.05);
        }
    }
    // layered, swept-back fur clumps over the back, shoulders and flanks
    let ax_ = (nn - p0).unit();
    let bk = ax_.cross(v(1.0, 0.0, 0.0)).unit();
    for (i, t) in linspace(0.1, 0.94, 9).enumerate() {
        let j = (t * (ts.len() as f64 - 1.0)) as usize;
        let (aa, r) = (ts[j], tr[j]);
        let turn = if i % 2 != 0 { 13.0 } else { 0.0 };
        for phi in linspace(-120.0 + turn, 120.0 + turn, 9) {
            let dr = bk * phi.to_radians().cos() + v(1.0, 0.0, 0.0) * phi.to_radians().sin();
            let pp = aa + dr * (r - 0.25) + rng.normal3(0.0, 0.12);
            let q = pp - ax_ * rng.uniform(1.2, 1.7) + dr * 0.45;
            f.add(Tube::new(&[pp, (pp + q) / 2.0 + dr * 0.1, q], &[fp(0.4, 0.55), fp(0.36, 0.52), fp(0.22, 0.45)], false), 0.22);
        }
    }
    // head raised, gnawing the scroll held up in its forepaws
    let hc = v(0.5, -1.6, g + 9.0);
    f.add(Ellipsoid(hc, v(1.6, 1.9, 1.5), M3::ID), 0.7);
    // fur swept back off the crown
    for phi in [-60f64, -20.0, 20.0, 60.0] {
        let dr = v(phi.to_radians().sin(), 0.6, 0.8).unit();
        let pp = hc + dr * 1.2;
        f.add(Tube::new(&[pp, pp + v(0.0, 1.3, -0.5) + dr * 0.3], &[fp(0.4, 0.52), fp(0.25, 0.45)], false), 0.12);
    }
    let sn = hc + v(0.0, -2.8, -1.1);
    f.add(Cone(hc + v(0.0, -0.6, -0.2), sn, 1.15, 0.45), 0.4); // long snout
    f.add(Sphere(sn + v(0.0, -0.2, 0.05), 0.38), 0.1); // nose
    for sx in [-1.0, 1.0] {
        // round ears
        f.add(Ellipsoid(hc + v(sx * 1.3, 0.4, 1.4), v(0.8, fp(0.38, 0.56), 0.85), rot(0.0, sx * 20.0, 0.0)), 0.15);
        if !cfg.fdm {
            f.sub(Ellipsoid(hc + v(sx * 1.3, 0.02, 1.45), v(0.5, 0.12, 0.55), rot(0.0, sx * 20.0, 0.0)), 0.05);
        }
        f.add(Sphere(hc + v(sx * 0.85, -1.2, 0.5), 0.32), 0.04); // beady eyes

        // brow
        f.add(Ellipsoid(hc + v(sx * 0.9, -1.15, 0.78), v(0.45, 0.3, fp(0.12, 0.22)), rot(0.0, -sx * 20.0, 0.0)), 0.05);
        // whiskers
        for k in (0..3).map(f64::from) {
            let d = v(sx * 1.0, -0.3, 0.25 - 0.25 * k).unit();
            let w0 = sn + v(sx * 0.35, 0.3, 0.1);
            f.add(Cone(w0, w0 + d * 1.6, fp(0.17, 0.46), rf(0.15)), 0.03);
        }
    }
    // great iron incisors, banded, jutting from the snout
    for sx in [-1.0, 1.0] {
        let tq = sn + v(sx * 0.27, 0.05, -1.0);
        let rt = rot(12.0, 0.0, 0.0);
        f.add(Cuboid(tq, v(fp(0.25, 0.33), fp(0.22, 0.3), 0.85), 0.07, rt), 0.05);
        // iron bands
        for zb in [0.35, -0.15] {
            f.add(
                Cuboid(tq + rt * v(0.0, 0.0, zb), v(fp(0.25, 0.33) + 0.09, fp(0.22, 0.3) + 0.09, fp(0.08, 0.12)), 0.03, rt),
                0.02,
            );
        }
    }
    f.add(Cuboid(sn + v(0.0, 0.25, -0.55), v(0.62, 0.35, 0.35), 0.2, M3::ID), 0.15); // gum line
    let sc = sn + v(0.0, 0.25, -2.1);
    f.add(Tube::new(&[sc + v(-1.8, 0.0, 0.0), sc + v(1.8, 0.0, 0.0)], &[0.65, 0.65], false), 0.1); // scroll it gnaws

    // torn sheets hanging from the gnawed scroll
    for (ox, l_, tilt) in [(1.3, 2.0, 15f64)] {
        let top = sc + v(ox, -0.35, 0.0);
        let bot = top + v(0.1 * ox, -tilt.to_radians().sin() * l_, -tilt.to_radians().cos() * l_);
        f.add(Cuboid((top + bot) / 2.0, v(0.55, l_ / 2.0, fp(0.3, 0.46)), 0.12, frame(bot - top)), 0.12);
    }
    for sx in [-1.0, 1.0] {
        let ss = v(0.5 + sx * 1.6, -0.4, g + 6.9);
        let ee = v(0.5 + sx * 2.1, -2.0, g + 5.5);
        let pw = sc + v(sx * 1.05, 0.15, 0.3);
        f.add(Tube::new(&[ss, ee, pw], &[0.9, 0.6, 0.48], false), 0.3);
        for k in (0..3).map(f64::from) {
            let d = v(sx * 0.25 * (k - 1.0) - sx * 0.2, -0.7, -1.0).unit();
            // claws
            f.add(Cone(pw, pw + d * 0.85, fp(0.2, 0.3), rf(0.15)), 0.04);
        }
    }
    // rosary of the monk it was, hanging at its throat
    let nk = v(0.5, -0.6, g + 7.0);
    for jb in 0..22 {
        let a = jb as f64 * 2.0 * PI / 22.0;
        let pb = nk + v(1.95 * a.cos(), 1.65 * a.sin(), 1.8 * a.sin());
        if cfg.fdm && jb % 2 != 0 {
            continue;
        }
        f.add(Sphere(pb, fp(0.36, 0.55)), 0.05);
    }
    // beads strung on a cord so nothing sits in a crevice
    if cfg.fdm {
        let rl = linspace(0.0, 2.0 * PI, 23).map(|a| nk + v(1.95 * a.cos(), 1.65 * a.sin(), 1.8 * a.sin())).collect::<Vec<_>>();
        f.add(even(&rl, 0.45), 0.1);
    }
    let gb = nk + v(0.0, -1.85, -1.95);
    f.add(Sphere(gb, 0.48), 0.05); // guru bead
    f.add(Tube::new(&[gb, gb + v(0.0, -0.1, -1.0)], &[fp(0.3, 0.42), fp(0.36, 0.48)], false), 0.04); // tassel

    // long scaly tail curling round the base, ringed
    let tb = v(0.5, 5.2, g + 1.4);
    let tt = spline(&[tb, v(3.6, 7.6, g + 0.85), v(8.0, 4.5, g + 0.3), v(9.4, -1.0, g + 0.3), v(7.5, -6.0, g + 0.25)], 4);
    let trt = linspace(0.85, fp(0.4, 0.5), tt.len()).collect::<Vec<_>>();
    f.add(Tube::new(&tt, &trt, false), 0.15);
    for i in 2..(tt.len() - 1) {
        f.sub(Ring(tt[i], (tt[i + 1] - tt[i - 1]).unit(), trt[i] + 0.02, fp(0.08, 0.1)), 0.02);
    }
    let head_top = hc[2] + 2.2 - h;
    // smaller rats swarming over the scrolls
    for (x, y, yaw, s) in [(-5.5, 1.0, 60.0, 1.0), (4.5, -5.5, -30.0, 0.95), (-2.0, -7.0, 60.0, 0.9), (-4.0, 6.5, 200.0, 0.95)] {
        rat(cfg, &mut f, v(x, y, g + 0.1), yaw, s * fp(1.0, 1.25));
    }
    Ok(Built { info: vec![("head_top", head_top)], ..on_base(cfg, f, DIAM, Style::Flagstone, SEED)?.into() })
}

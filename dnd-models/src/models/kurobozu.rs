//! Kurobozu, Medium, 25 mm base: the black monk of Japanese folklore, who creeps into houses at night to suck the
//! breath of sleepers and lick their faces. It leans in over a sleeper on a futon, one hand on the bedding, its robe
//! turning to smoke behind it. Base: tatami mats, a paper lantern (andon) and an upset teacup.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{interp, linspace, rot, v, M3, UP, V3};
use crate::kits::limbs::limb;
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::sdf::{smax, Cone, Cuboid, Displace, Ellipsoid, Field, Func, Prim, Ring, Sphere};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
const SEED: u64 = 3838;
/// Top of the mats above the base top.
const MATS: f64 = 0.55;

/// Robe draped round a bent axis: at each height the center and the radii (across, deep) come from the rows
/// (z, cx, cy, rx, ry), with folds that deepen toward the hem. z0: height of the floor.
fn robe(rows: &[[f64; 5]], z0: f64) -> impl Prim {
    let col = |i: usize| rows.iter().map(|r| r[i]).collect::<Vec<f64>>();
    let least = |f: &dyn Fn(&[f64; 5]) -> f64| rows.iter().map(f).fold(f64::INFINITY, f64::min);
    let (zr, cx, cy, rx, ry) = (col(0), col(1), col(2), col(3), col(4));
    let end = zr[zr.len() - 1];
    let lo = v(least(&|r| r[1] - r[3]) - 1.0, least(&|r| r[2] - r[4]) - 1.0, z0 + zr[0] - 0.3);
    let hi = v(1.0 - least(&|r| -r[1] - r[3]), 1.0 - least(&|r| -r[2] - r[4]), z0 + end + 0.3);
    let noise = Noise3::new(2.2, SEED);
    let at = move |p: V3| {
        let z = p[2] - z0;
        let (x, y) = (p[0] - interp(z, &zr, &cx), p[1] - interp(z, &zr, &cy));
        let (a, b) = (interp(z, &zr, &rx), interp(z, &zr, &ry));
        let th = (x / a).atan2(-y / b);
        let k0 = (x / a).hypot(y / b) + 1e-6;
        let k1 = (x / (a * a)).hypot(y / (b * b)) + 1e-6;
        let d = k0 * (k0 - 1.0) / k1;
        let low = ((end - 1.5 - z) / (end - 1.5)).clamp(0.0, 1.0);
        let tw = th + 0.12 * (3.0 * th + 0.35 * z).sin() + 0.12 * noise.at(v(p[0], p[1], p[2] * 0.4));
        let wave = |a: f64| 0.5 + 0.5 * a.cos();
        let fold = wave(12.0 * tw + 0.25 * z).powf(1.6) * 0.62 + 0.3 * wave(7.0 * tw - 0.2 * z + 1.0).powi(2) - 0.3;
        smax((d - fold * low.powf(0.7)) * 0.72, (zr[0] - z).max(z - end), 0.3)
    };
    Func(at, lo, hi)
}

/// The room: mats, futon and sleeper, lantern, teacup.
fn room(cfg: &Cfg) -> Field {
    let (_, h, r_top) = base_dims(DIAM);
    let pick = |a: f64, b: f64| cfg.pick(a, b);
    let w = |x: f64, y: f64, z: f64| v(x, y, h + MATS + z);
    let mut g = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, h + 8.5), cfg.vox(0.088));
    let border = pick(0.12, 0.1);
    let mats = |p: V3| {
        let (x, y) = (p[0], p[1]);
        let off = (y - 1.9).abs();
        let seam = off.min(if y > 1.9 { (x + 2.0).abs() } else { 99.0 });
        let grain = if seam > 1.15 { 0.05 * (TAU * x / 0.7).sin() } else { 0.0 };
        let edge = if off < 1.1 && off > 0.12 { border } else { 0.0 }; // raised cloth borders
        let top = h + MATS + grain + edge - 0.28 * (1.0 - seam / 0.16).clamp(0.0, 1.0);
        (p[2] - top).max(x.hypot(y) - (r_top - 0.35)) * 0.8
    };
    g.add(Func(mats, v(-r_top, -r_top, h - 0.7), v(r_top, r_top, h + MATS + 0.4)), 0.0);

    let (soft, crease) = (Noise3::new(2.0, SEED), Noise3::new(1.3, SEED + 1));
    let puff = |p: V3| 0.12 * soft.at(p);
    let quilt = |p: V3| {
        let a = 1.25 * p[0] + 0.9 * p[1] * (0.4 * p[0]).sin() + 2.0 * crease.at(p * 0.6);
        0.2 * a.sin() * (a * 0.5).sin().abs() + 0.1 * soft.at(p)
    };
    g.add(Displace(Cuboid(w(-0.5, -5.2, 0.5), v(6.9, 3.1, 0.65), 0.45, M3::ID), puff, 0.15), 0.05); // futon
    let body = [w(-2.6, -5.4, 1.3), w(-0.6, -5.4, 1.6), w(2.0, -5.4, 1.4), w(4.0, -5.1, 1.75), w(5.5, -5.2, 1.35)];
    g.add(Displace(limb(&body, &[1.35, 1.55, 1.35, 1.6, 1.1], 6), quilt, 0.35), 0.6);
    g.add(Displace(Cuboid(w(1.4, -5.2, 1.1), v(5.1, 3.4, 0.62), 0.5, M3::ID), quilt, 0.35), 0.9);
    let fold = [w(-3.6, -8.6, 1.5), w(-3.7, -7.0, 2.2), w(-3.6, -5.4, 2.75), w(-3.7, -3.8, 2.2), w(-3.6, -2.2, 1.5)];
    g.add(limb(&fold, &[0.62, 0.68, 0.7, 0.68, 0.62], 6), 0.3); // turned-down edge
    g.add(Displace(Ellipsoid(w(-6.3, -5.4, 1.75), v(1.7, 2.7, 0.95), M3::ID), puff, 0.15), 0.15); // pillow

    // the sleeper lies on their back, head toward -x, face up and turned a little to the viewer
    let hc = w(-6.1, -5.4, 3.25);
    let m = rot(16.0, 0.0, 0.0) * M3([v(0.0, -1.0, 0.0), v(-1.0, 0.0, 0.0), UP]); // across the face, to the crown, out of it
    let p = |x: f64, y: f64, z: f64| hc + m * v(x, y, z);
    let e = |c: [f64; 3], r: [f64; 3]| Ellipsoid(hc + m * V3(c), V3(r), m);
    g.add(e([0.0, 0.0, 0.0], [1.3, 1.6, 1.35]), 0.1);
    g.add(e([0.0, -0.95, 0.2], [0.9, 0.85, 0.9]), 0.35); // jaw
    g.add(e([0.0, -0.25, 1.4], [0.27, 0.45, 0.36]), 0.15); // nose
    g.sub(e([0.0, -1.05, 1.15], [0.36, 0.26, 0.35]), 0.06); // open mouth
    for sx in [-1.0, 1.0] {
        g.add(e([sx * 0.52, 0.12, 1.1], [0.4, 0.24, 0.24]), 0.08); // closed lid
        if !cfg.fdm {
            g.sub(limb(&[p(sx * 0.2, 0.02, 1.42), p(sx * 0.52, -0.1, 1.38), p(sx * 0.86, 0.04, 1.15)], &[0.11, 0.12, 0.1], 6), 0.03);
        }
        g.add(limb(&[p(sx * 0.2, 0.38, 1.32), p(sx * 0.6, 0.62, 1.2), p(sx * 0.95, 0.5, 0.95)], &[0.24, 0.24, 0.2], 6), 0.1); // worried brow
        g.add(e([sx * 1.3, -0.1, 0.1], [0.25, 0.42, 0.38]), 0.1); // ear
    }
    g.add(e([0.0, 0.75, -0.1], [1.42, 1.15, 1.4]), 0.12); // hair
    g.add(limb(&[p(0.0, 1.7, 0.3), p(0.0, 2.35, 0.5), p(0.0, 2.2, 1.15)], &[0.5, 0.42, 0.45], 6), 0.1); // topknot
    let sh = w(-3.7, -7.6, 1.9); // an arm flung out over the quilt
    g.add(limb(&[sh, sh + v(1.5, -0.5, 0.35), sh + v(3.0, 0.1, 0.45)], &[0.72, 0.6, 0.48], 6), 0.2);
    let hand = sh + v(3.4, 0.2, 0.45);
    g.add(Ellipsoid(hand, v(0.62, 0.55, 0.36), M3::ID), 0.12);
    for j in 0..4 {
        let q = hand + v(0.35, -0.42 + 0.29 * j as f64, 0.0);
        g.add(limb(&[q, q + v(0.5, 0.0, 0.12), q + v(0.85, 0.0, -0.15)], &[pick(0.27, 0.42), pick(0.25, 0.4), pick(0.24, 0.4)], 6), 0.04);
    }

    // andon lantern
    let y = rot(0.0, 0.0, 20.0);
    let l = |x: f64, yy: f64, z: f64| w(8.0, 1.6, 0.0) + y * v(x, yy, z);
    g.add(Cuboid(l(0.0, 0.0, 0.35), v(1.55, 1.55, 0.4), 0.12, y), 0.05);
    g.add(Cuboid(l(0.0, 0.0, 3.0), v(1.12, 1.12, 2.6), 0.1, y), 0.03); // paper shade
    let post = pick(0.32, 0.5);
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            g.add(Cuboid(l(sx * 1.2, sy * 1.2, 3.1), v(post, post, 3.0), 0.06, y), 0.03);
        }
    }
    for z in [1.5, 3.4, 5.4] {
        g.add(Cuboid(l(0.0, 0.0, z), v(1.36, 1.36, pick(0.24, 0.42)), 0.05, y), 0.03);
    }
    g.add(Cuboid(l(0.0, 0.0, 6.0), v(1.5, 1.5, 0.32), 0.1, y), 0.04);
    let handle = [l(-1.1, 0.0, 6.1), l(-0.8, 0.0, 7.2), l(0.8, 0.0, 7.2), l(1.1, 0.0, 6.1)];
    g.add(limb(&handle, &[pick(0.34, 0.5); 4], 6), 0.06);
    // teacup
    let (cup, ax) = (w(3.4, -10.0, 0.62), v(0.8, 0.45, 0.05).unit());
    g.add(Cone(cup - ax * 0.5, cup + ax * 0.45, 0.55, 0.75), 0.03);
    g.sub(Sphere(cup + ax * 1.3, 0.62), 0.05);
    g
}

/// The black monk, and the height of its crown above the base top.
fn monk(cfg: &Cfg) -> (Field, f64) {
    let (_, h, r_top) = base_dims(DIAM);
    let pick = |a: f64, b: f64| cfg.pick(a, b);
    let w = |x: f64, y: f64, z: f64| v(x, y, h + MATS + z);
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, h + 20.0), cfg.vox(0.088));
    let rows = [
        [0.0, -1.6, 4.6, 4.5, 3.9],
        [1.5, -1.6, 4.5, 3.9, 3.4],
        [5.0, -1.7, 4.0, 3.3, 2.9],
        [8.0, -2.0, 3.2, 3.2, 2.7],
        [10.5, -2.5, 1.9, 3.3, 2.6],
        [12.4, -3.0, 0.4, 3.0, 2.4],
    ];
    f.add(robe(&rows, h + MATS), 0.0);
    f.add(Ellipsoid(w(-3.0, 0.9, 11.6), v(3.5, 2.7, 2.5), rot(32.0, 0.0, 0.0)), 1.0); // bowed shoulders
    f.add(Ellipsoid(w(-3.4, -0.9, 12.0), v(2.3, 1.9, 1.9), M3::ID), 0.9);

    // smoke: the hem rolls away in wisps of (angle, length, curl, radius)
    for (a, l, c, r) in [
        (-28f64, 3.6, 1.0, 1.2),
        (14.0, 4.6, -1.0, 1.35),
        (50.0, 4.2, 1.1, 1.4),
        (88.0, 4.0, -1.0, 1.4),
        (124.0, 4.4, 1.0, 1.35),
        (160.0, 4.8, -1.1, 1.3),
        (196.0, 4.0, 1.0, 1.15),
    ] {
        let (sin, cos) = a.to_radians().sin_cos();
        let (d, s) = (v(cos, sin, 0.0), v(-sin, cos, 0.0) * c);
        let b = w(-1.6, 4.2, 1.0) + d * 3.0;
        let rad = [r * 1.3, r, r * 0.8, r * 0.62, r * 0.5, pick(0.42, 0.55)];
        let mut pts = [
            b,
            b + d * (l * 0.4) + s * 0.5 - UP * 0.3,
            b + d * (l * 0.72) + s * 1.5 + UP * 0.3,
            b + d * (l * 0.72) + s * 2.4 + UP * 1.4,
            b + d * (l * 0.42) + s * 2.5 + UP * 2.2,
            b + d * (l * 0.28) + s * 1.9 + UP * 1.7,
        ];
        for (p, r) in pts.iter_mut().zip(rad) {
            let (n, room) = (p[0].hypot(p[1]), r_top - 0.75 - r);
            if n > room {
                *p = v(p[0] * room / n, p[1] * room / n, p[2]);
            }
        }
        f.add(limb(&pts, &rad, 6), 0.5);
    }

    // head
    let hc = w(-4.6, -3.0, 13.2);
    let m = rot(24.0, 6.0, -10.0);
    let p = |x: f64, y: f64, z: f64| hc + m * v(x, y, z);
    let e = |c: [f64; 3], r: [f64; 3]| Ellipsoid(hc + m * V3(c), V3(r), m);
    f.add(limb(&[w(-3.5, -0.9, 12.4), p(0.0, 0.8, -0.4)], &[1.5, 1.3], 6), 0.5);
    f.add(e([0.0, 0.2, 0.7], [1.95, 2.2, 2.1]), 0.4); // shaven skull
    f.add(e([0.0, -0.9, -0.9], [1.5, 1.35, 1.35]), 0.7); // heavy jaw
    for sx in [-1.0, 1.0] {
        f.sub(e([sx * 0.82, -2.0, 0.55], [0.62, 0.5, 0.5]), 0.35); // hollows with nothing in them
        f.add(limb(&[p(sx * 0.2, -1.95, 1.0), p(sx * 0.95, -1.75, 1.25), p(sx * 1.65, -0.95, 0.95)], &[0.4, 0.45, 0.3], 6), 0.35); // brow
        f.add(e([sx * 1.85, 0.25, 0.1], [0.3, 0.6, 0.85]), 0.15); // ear
    }
    f.sub(e([0.0, -2.15, -1.05], [1.15, 0.85, 0.52]), 0.12); // wide mouth
    let lip = [pick(0.28, 0.42); 4];
    f.add(limb(&[p(-1.25, -1.75, -0.95), p(-0.6, -2.3, -0.5), p(0.6, -2.3, -0.5), p(1.25, -1.75, -0.95)], &lip, 6), 0.1);
    f.add(limb(&[p(-1.25, -1.75, -1.1), p(-0.6, -2.1, -1.65), p(0.6, -2.1, -1.65), p(1.25, -1.75, -1.1)], &lip, 6), 0.1);
    let tip = w(-5.4, -6.5, 4.35); // on the sleeper's cheek
    let r = pick(0.62, 0.72);
    let tongue = [p(0.0, -1.2, -1.1), p(0.0, -2.6, -1.3), p(0.3, -3.5, -2.4), w(-3.7, -6.9, 9.2), w(-4.9, -8.2, 7.6), w(-6.0, -7.8, 6.0), tip];
    f.add(limb(&tongue, &[r * 1.35, r * 1.3, r * 1.15, r * 1.05, r, r * 0.95, r], 6), 0.12);
    f.add(Ellipsoid(tip, v(0.95, 0.8, pick(0.5, 0.6)), rot(20.0, -10.0, 0.0)), 0.25);

    // arms: wide sleeves, long hands
    for (sx, el, wr, dir) in [
        (1.0, w(2.4, -1.6, 8.0), w(1.4, -4.6, 4.7), v(-0.1, -0.8, -0.35)),
        (-1.0, w(-7.0, -0.4, 7.6), w(-8.6, -2.6, 6.6), v(0.35, -0.85, -0.3)),
    ] {
        let s0 = w(-3.0 + sx * 2.7, 0.8, 11.6);
        f.add(limb(&[s0, (s0 + el) / 2.0 + v(sx * 0.3, 0.0, 0.2), el, wr], &[1.7, 1.55, 1.35, 1.05], 6), 0.7);
        let dw = (wr - el).unit();
        let hang = wr - dw * 0.5;
        f.add(limb(&[el + v(0.0, 0.3, -0.4), hang + v(0.0, 0.3, -1.6)], &[1.1, 0.75], 6), 0.6); // the sleeve's hanging bag
        f.add(limb(&[hang, hang + v(0.0, 0.2, -1.7)], &[1.0, 0.7], 6), 0.4);
        f.add(Ring(wr + dw * 0.1, dw, 0.95, pick(0.35, 0.5)), 0.2); // cuff
        let d = dir.unit();
        let side = d.cross(UP).unit();
        let h0 = wr + dw * 0.9;
        f.add(limb(&[wr, h0], &[0.62, 0.55], 6), 0.15);
        f.add(Ellipsoid(h0 + d * 0.4, v(0.85, 0.8, 0.5), M3::ID), 0.2);
        let r = pick(0.32, 0.5);
        for a in [-1.5, -0.5, 0.5, 1.5] {
            let t = (d + side * (a * 0.32)).unit();
            let q = h0 + d * 0.7 + side * (a * 0.38);
            let finger = [q, q + t * 1.2 + UP * 0.45, q + t * 2.2 - UP * 0.1, q + t * 2.6 - UP * 0.75];
            f.add(limb(&finger, &[r * 1.1, r, r * 0.95, cfg.r_feature(r * 0.9)], 6), 0.06);
        }
    }

    // kesa: a pleated band from the left shoulder across the back down to the right hip
    let kesa: Vec<V3> = linspace(0.0, 1.0, 15)
        .filter_map(|u| {
            let a = (-60.0 + 215.0 * u).to_radians();
            let d = v(a.cos(), a.sin(), 0.15 - 0.1 * u);
            f.surface_point(w(-2.6 - 0.2 * u, 2.4 + u, 11.2 - 5.2 * u), d, 7.0).map(|q| q - d.unit() * 0.05)
        })
        .collect();
    if kesa.len() > 3 {
        for (off, r) in [(-1.1, 0.5), (-0.35, 0.55), (0.4, 0.55), (1.15, 0.5)] {
            let pleat: Vec<V3> = kesa.iter().map(|&q| q + UP * off).collect();
            f.add(limb(&pleat, &vec![r; pleat.len()], 3), 0.12);
        }
    }
    // prayer beads, one every 0.98 mm of the string
    let string = [w(-6.4, -1.4, 10.4), w(-5.8, -3.0, 9.0), w(-4.6, -3.4, 8.2), w(-3.0, -3.2, 8.0), w(-1.6, -2.4, 8.6), w(-0.8, -1.2, 10.0)];
    f.add(limb(&string, &[0.4; 6], 8), 0.1);
    let (mut run, mut last) = (0.0, f64::NEG_INFINITY);
    for s in spline(&string, 8).windows(2) {
        run += (s[1] - s[0]).len();
        if run - last >= 0.98 {
            last = run;
            f.add(Sphere(s[1], pick(0.56, 0.62)), 0.04);
        }
    }
    (f, p(0.0, 0.2, 2.6)[2] - h)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, r_top) = base_dims(DIAM);
    let (monk, head_top) = monk(cfg);
    let mut m = bevel_base(DIAM, cfg);
    for mut f in [room(cfg), monk] {
        f.map(|p, d| {
            let d = d.max(h - 0.6 - p[2]).max(p[0].hypot(p[1]) - (r_top - 0.3));
            if d == 0.0 { 1e-4 } else { d }
        });
        m = m.union(&f.to_solid()?);
    }
    let whole = m.decompose().into_iter().max_by(|a, b| a.volume().total_cmp(&b.volume())); // without crumbs
    let mut built = Built::from(whole.unwrap_or_else(Manifold::empty));
    built.info.push(("head_top", head_top));
    Ok(built)
}

//! Shuten-doji, Medium, 25 mm base: the sake-drinking oni king of Mount Oe in Japanese legend, the most feared of the
//! oni, who with his band raided the capital until Minamoto no Raiko's band, disguised as mountain monks, plied him with
//! poisoned sake and beheaded him. He sits cross-legged on a bear-fur rug in his mountain fortress, a huge, red-faced
//! oni lord with long wild hair and five horns, wearing a rich robe open at the chest, lifting a huge sake dish in one
//! hand, a great iron kanabo club leaning beside him and a sake cask at his side.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, frame, linspace, rot, v};
use crate::kits::common::{arange, over};
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Func, Prim, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

/// Unit vector at azimuth az (degrees, 0 = -Y front, 90 = +X his left) and elevation el (degrees).
fn dir(az: f64, el: f64) -> V3 {
    let (a, e) = (az.to_radians(), el.to_radians());
    v(a.sin() * e.cos(), -a.cos() * e.cos(), e.sin())
}

/// Surface points hit from o along each direction (None if any ray misses), pulled inset back toward o.
fn ray_path(f: &mut Field, o: V3, dirs: &[V3], t_max: f64, inset: f64) -> Option<Vec<V3>> {
    let mut pts = Vec::new();
    for d in dirs.iter().copied() {
        let p = f.surface_point(o, d, t_max)?;
        pts.push(p - d.unit() * inset);
    }
    Some(pts)
}

/// Distance (approximate) to an octagonal prism from a (apothem r0) to b (apothem r1), with a bevelled top.
fn octagon(a: V3, b: V3, r0: f64, r1: f64) -> (impl Prim, (V3, V3, V3, f64)) {
    let (u, vv, w) = frame(b - a, UP);
    let ll = (b - a).len();
    let fn_ = move |p: V3| {
        let (px, py, pz) = (p[0] - a[0], p[1] - a[1], p[2] - a[2]);
        let s = px * w[0] + py * w[1] + pz * w[2];
        let qu = px * u[0] + py * u[1] + pz * u[2];
        let qv = px * vv[0] + py * vv[1] + pz * vv[2];
        let r = r0 + (r1 - r0) * (s / ll).clamp(0.0, 1.0);
        let mut d = f64::MIN;
        for k in 0..8 {
            let t = k as f64 * PI / 4.0;
            let dk = qu * t.cos() + qv * t.sin() - r;
            d = d.max(dk);
        }
        let d = d.max((-s).max(s - ll));
        d.max((d + s - ll) * 0.7071 + 0.18) // bevelled top
    };
    let rr = r0.max(r1) * 1.09;
    let lo = a.min(b) - V3::splat(rr);
    let hi = a.max(b) + V3::splat(rr);
    (Func(fn_, lo, hi), (u, vv, w, ll))
}

/// Square pyramid standing on c with apex along n (height h, tip blunted), base half-width b, a base edge along t.
fn pyramid(c: V3, n: V3, t: V3, b: f64, h: f64) -> impl Prim {
    let (n, t) = (n.unit(), t.unit());
    let s = n.cross(t);
    let k = 1.0 / (1.0 + (b / h).powi(2)).sqrt();
    let fn_ = move |p: V3| {
        let (px, py, pz) = (p[0] - c[0], p[1] - c[1], p[2] - c[2]);
        let qn = px * n[0] + py * n[1] + pz * n[2];
        let qt = (px * t[0] + py * t[1] + pz * t[2]).abs();
        let qs = (px * s[0] + py * s[1] + pz * s[2]).abs();
        let side = (qt.max(qs) - b * (1.0 - qn / h)) * k;
        side.max(-qn - 0.3).max(qn - 0.88 * h)
    };
    let e = b + h + 0.3;
    Func(fn_, c - V3::splat(e), c + V3::splat(e))
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 9595;
    let (_, hhh, r_top) = base_dims(25.0);
    let mut rng = Rng::new(seed);
    let mut f = Field::new(v(-r_top, -r_top, hhh - 0.7), v(r_top, r_top, hhh + 19.0), cfg.vox(0.072));
    let nz = Noise3::new(0.8, seed);
    let gg = hhh + 0.2;
    // bear-fur rug
    f.add(
        Displace(
            Ellipsoid(v(0.0, 0.5, hhh - 0.5), v(7.0, 6.0, 1.6), M3::ID),
            move |p: V3| 0.15 * nz.at(v(p[0] * 3.0, p[1] * 3.0, p[2] * 3.0)),
            0.2,
        ),
        0.2,
    );
    for [x, y] in [[-6.0, -3.5], [6.0, -3.5], [-5.5, 5.0], [5.5, 5.0]] {
        f.add(Ellipsoid(v(x * 0.95, y * 0.95, hhh - 0.05), v(1.3, 1.0, 0.6), M3::ID), 0.6); // paws
    }
    let tt = gg + 0.6;
    let tc = v(0.0, 0.6, tt + 5.2);
    let zs = tt + 2.8; // sash
    // crossed legs under the robe skirt, bare feet
    let lap = v(0.0, -0.3, tt + 1.3);
    f.add(Ellipsoid(lap, v(4.3, 3.0, 1.5), M3::ID), 0.6);
    for sx in [-1.0, 1.0] {
        f.add(Ellipsoid(v(sx * 2.3, -1.8, tt + 0.9), v(1.9, 1.5, 0.95), rot(0.0, 0.0, sx * 30.0)), 0.4); // knees
        let ft = v(-sx * 1.1, -2.5, tt + 0.6);
        f.add(Ellipsoid(ft, v(1.0, 0.6, 0.5), rot(0.0, 0.0, sx * 70.0)), 0.2); // bare feet
        for j in 0..3 {
            // toes
            f.add(
                Sphere(ft + rot(0.0, 0.0, sx * 70.0) * v(-sx * (0.78 + 0.05 * j as f64), -0.3 + 0.3 * j as f64, -0.05), 0.3),
                0.1,
            );
        }
    }
    // the muscular body: chest, pectorals, ridged abdomen
    f.add(Ellipsoid(tc + v(0.0, -0.05, 0.9), v(2.5, 1.65, 1.9), M3::ID), 0.6); // chest
    f.add(Ellipsoid(tc + v(0.0, -0.1, -1.0), v(2.2, 1.55, 1.9), M3::ID), 0.6); // belly
    for sx in [-1.0, 1.0] {
        f.add(Ellipsoid(tc + v(sx * 0.95, -1.05, 1.05), v(1.1, 0.55, 0.78), rot(0.0, 0.0, sx * 12.0)), 0.35); // pectorals
        for z in [-0.15, -0.85, -1.5] {
            f.add(Ellipsoid(tc + v(sx * 0.42, -1.15, z), v(0.4, 0.3, 0.3), M3::ID), 0.18); // abdominal ridges
        }
    }
    f.sub(Cone(tc + v(0.0, -1.75, 1.6), tc + v(0.0, -1.75, 0.4), 0.12, 0.12), 0.15); // sternum furrow
    // the robe: a full body with a V opening at the chest, lapels and a raised collar band
    let rc = tc + v(0.0, 0.15, -0.3);
    let ra = v(3.0, 2.2, 3.0);
    let robe_ell = move |p: V3| {
        let (qx, qy, qz) = ((p[0] - rc[0]) / ra[0], (p[1] - rc[1]) / ra[1], (p[2] - rc[2]) / ra[2]);
        let k = (qx * qx + qy * qy + qz * qz).sqrt();
        (k - 1.0) * 2.2
    };
    let vw = |z: f64| 0.45 + 0.36 * (z - (zs + 0.2)).max(0.0);
    let robe = |p: V3| {
        let cut = ((p[0].abs() - vw(p[2])) * 0.85).max(p[1] - (tc[1] - 0.25));
        robe_ell(p).max(-cut)
    };
    f.add(Func(robe, rc - ra - V3::splat(0.2), rc + ra + V3::splat(0.2)), 0.25);
    let robe_y = |x: f64, z: f64| {
        let q = 1.0 - (x / ra[0]).powi(2) - ((z - rc[2]) / ra[2]).powi(2);
        rc[1] - ra[1] * q.max(0.0).sqrt()
    };
    for sx in [-1.0, 1.0] {
        // lapels (the collar band) up both edges of the V and round behind the neck
        let mut qq = Vec::new();
        for z in linspace(zs + 0.5, rc[2] + 2.55, 7) {
            let x = sx * vw(z);
            qq.push(v(x, robe_y(x, z) + 0.15, z));
        }
        qq.push(v(sx * 1.6, rc[1] + 0.6, rc[2] + 2.95));
        qq.push(v(sx * 0.6, rc[1] + 1.5, rc[2] + 3.1));
        qq.push(v(0.0, rc[1] + 1.7, rc[2] + 3.15));
        let ss = spline(&qq, 3);
        f.add(Tube::new(&ss, &vec![0.34; ss.len()], false), 0.12);
    }
    // robe skirt over the lap: fold ridges fanning out from the sash over the knees, with grooves between them
    let lo_c = v(0.0, 0.2, tt + 1.6);
    for (j, az) in linspace(-72.0, 72.0, 7).enumerate() {
        let dirs = vec![dir(az * 0.7, 42.0), dir(az * 0.85, 28.0), dir(az, 12.0), dir(az, -5.0)];
        let pp = ray_path(&mut f, lo_c, &dirs, 7.0, 0.12);
        let Some(pp) = pp else { continue };
        let ss = spline(&pp, 3);
        if j % 2 == 0 {
            f.add(Tube::new(&ss, &vec![0.3; ss.len()], false), 0.15);
        } else {
            f.sub(Tube::new(&ss, &vec![0.24; ss.len()], false), 0.15);
        }
    }
    // sash, knotted at the front with two hanging ends
    f.add(
        Func(|p: V3| (robe_ell(p) - 0.28).max((p[2] - zs).abs() - 0.45), rc - ra - V3::splat(0.6), rc + ra + V3::splat(0.6)),
        0.2,
    );
    let kn = v(0.7, robe_y(0.7, zs) - 0.15, zs);
    f.add(Ellipsoid(kn, v(0.55, 0.4, 0.5), M3::ID), 0.1);
    for [dx, ll] in [[-0.25, 1.5], [0.35, 1.2]] {
        f.add(Cuboid(kn + v(dx, -0.15, -0.4 - ll / 2.0), v(0.32, 0.28, ll / 2.0), 0.14, rot(-10.0, 0.0, dx * 30.0)), 0.08);
    }
    // robe pattern: raised roundel crests (each a disc with a raised boss) scattered over the robe
    let cen = rc + v(0.0, 0.3, 0.2);
    for (i, el) in linspace(-34.0, 50.0, 5).enumerate() {
        for az in arange(-180.0, 180.0, 36.0).map(|a| a + if i % 2 == 1 { 18.0 } else { 0.0 }) {
            let d = dir(az, el);
            let Some(p) = f.surface_point(cen, d, 5.0) else { continue };
            if p[2] < zs + 0.7 {
                continue;
            }
            if p[0].abs() < vw(p[2]) + 0.6 && p[1] < tc[1] {
                continue; // inside the open V or on the lapels
            }
            let nrm = v((p[0] - rc[0]) / ra[0].powi(2), (p[1] - rc[1]) / ra[1].powi(2), (p[2] - rc[2]) / ra[2].powi(2)).unit();
            let (u, vv, w) = frame(nrm, UP);
            f.add(Ellipsoid(p, v(0.56, 0.56, 0.14), M3([u, vv, w])), 0.06); // crest disc
            f.add(Ellipsoid(p + nrm * 0.1, v(0.26, 0.26, 0.12), M3([u, vv, w])), 0.06); // its boss
        }
    }
    // arms in wide hanging sleeves: right raises the sake dish, left grips the kanabo
    let sh_r = tc + v(-2.7, 0.0, 1.9);
    let el_r = sh_r + v(-1.2, -1.6, -1.0);
    let hd_r = el_r + v(0.4, -1.0, 2.0);
    let sh_l = tc + v(2.7, 0.0, 1.9);
    let el_l = sh_l + v(1.2, -1.2, -1.6);
    let hd_l = el_l + v(0.6, -0.8, 0.6);
    for (sx, sh, el) in [(-1.0, sh_r, el_r), (1.0, sh_l, el_l)] {
        f.add(Sphere(sh + v(-sx * 0.3, -0.1, -0.1), 1.25), 0.5); // shoulder (deltoid) under the robe
        f.add(Tube::new(&[sh, el], &[1.25, 1.15], false), 0.4); // upper sleeve
        let sc = el + v(sx * 0.15, 0.5, -1.25);
        f.add(Ellipsoid(sc, v(1.05, 1.65, 2.05), rot(sx * 6.0, 0.0, 0.0)), 0.45); // the hanging sleeve
        // deep folds hanging down the sleeve: grooves over its outer and front faces
        for az in linspace(sx * 35.0, sx * 155.0, cfg.choose(4, 3)) {
            let pp =
                ray_path(&mut f, sc, &[55.0, 25.0, -5.0, -35.0].into_iter().map(|e| dir(az, e)).collect::<Vec<_>>(), 4.0, 0.0);
            if let Some(pp) = pp {
                let ss = spline(&pp, 3);
                f.sub(Tube::new(&ss, &vec![cfg.pick(0.3, 0.45); ss.len()], false), 0.15);
            }
        }
        // a few roundel crests on the sleeve
        for [az, e] in [[sx * 75.0, 10.0], [sx * 110.0, -25.0], [sx * 140.0, 20.0]] {
            if let Some(p) = f.surface_point(sc, dir(az, e), 4.0) {
                let (u, vv, w) = frame((p - sc).unit(), UP);
                f.add(Ellipsoid(p, v(0.5, 0.5, 0.14), M3([u, vv, w])), 0.06);
            }
        }
    }
    // bare forearms and fists
    for [el, hd] in [[el_r, hd_r], [el_l, hd_l]] {
        f.add(Tube::new(&[el + (hd - el) * 0.1, hd], &[0.9, 0.72], false), 0.3);
        f.add(Ellipsoid(el + (hd - el) * 0.4, v(0.85, 0.85, 0.85), M3::ID), 0.3); // forearm muscle
        f.add(Sphere(hd, 0.75), 0.15);
    }
    // sakazuki: a shallow bowl on a foot ring, brimming with sake, a drip over the rim
    let sd = hd_r + v(0.0, -0.5, 0.95); // centre of the bowl's bottom
    let (rr, hh) = (2.15, 0.95);
    let rss = (rr * rr + hh * hh) / (2.0 * hh);
    let cc = sd + v(0.0, 0.0, rss);
    let tw = cfg.pick(0.62, 0.7);
    let rim = sd[2] + hh;
    let bowl = |p: V3| {
        let ll = ((p[0] - cc[0]).powi(2) + (p[1] - cc[1]).powi(2) + (p[2] - cc[2]).powi(2)).sqrt();
        (ll - rss).max(rss - tw - ll).max(p[2] - rim)
    };
    let (lo, hi) = (sd - v(rr + 0.5, rr + 0.5, 0.6), sd + v(rr + 0.5, rr + 0.5, hh + 0.5));
    f.add(Func(bowl, lo, hi), 0.05);
    let rim_r = (rss * rss - (rss - hh).powi(2)).sqrt();
    f.add(Ring(v(sd[0], sd[1], rim), UP, rim_r - tw * 0.45, tw * 0.55), 0.06); // rolled lip
    let lz = rim - 0.1;
    // the sake
    f.add(
        Func(
            move |p: V3| {
                (((p[0] - cc[0]).powi(2) + (p[1] - cc[1]).powi(2) + (p[2] - cc[2]).powi(2)).sqrt() - (rss - tw * 0.5))
                    .max(p[2] - lz)
            },
            lo,
            hi,
        ),
        0.12,
    );
    if !cfg.fdm {
        for rq in [0.55, 1.15] {
            // rings of ripples spreading over the sake
            f.add(Ring(v(sd[0] + 0.2, sd[1] - 0.1, lz - 0.04), UP, rq, 0.1), 0.05);
        }
    }
    // foot ring (kodai)
    f.add(
        Func(
            move |p: V3| {
                ((((p[0] - sd[0]).powi(2) + (p[1] - sd[1]).powi(2)).sqrt() - 0.9).abs() - cfg.pick(0.2, 0.3))
                    .max((p[2] - (sd[2] - 0.05)).abs() - 0.3)
            },
            sd - v(1.5, 1.5, 0.5),
            sd + v(1.5, 1.5, 0.5),
        ),
        0.05,
    );
    let ph0 = (rim_r / rss).asin();
    let mut dr = Vec::new();
    for ph in linspace(ph0, 0.75 * ph0, 4) {
        // drip running down the front
        dr.push(cc + v(0.35 * ph.sin() * rss, -0.94 * ph.sin() * rss, -ph.cos() * rss) + v(0.35, -0.94, 0.0) * 0.05);
    }
    f.add(Tube::new(&dr, &vec![cfg.r_feature(0.3); 4], false), 0.08);
    f.add(Sphere(dr[dr.len() - 1] + v(0.0, 0.0, -0.15), cfg.pick(0.36, 0.45)), 0.08); // the drop
    for j in 0..3 {
        // fingers curled up round the foot ring
        let a = (-60.0 + 60.0 * j as f64).to_radians();
        let q = v(sd[0] + 1.05 * a.cos(), sd[1] + 1.05 * a.sin(), sd[2] - 0.1);
        f.add(Tube::new(&[hd_r + v(0.3 * a.cos(), 0.3 * a.sin(), 0.3), q], &[cfg.pick(0.36, 0.5), cfg.pick(0.33, 0.5)], false), 0.12);
    }
    f.add(Tube::new(&[hd_r + v(-0.3, -0.2, 0.2), sd + v(-1.0, -0.6, 0.0)], &[cfg.pick(0.36, 0.5), cfg.pick(0.33, 0.5)], false), 0.12); // thumb
    // octagonal kanabo with pyramidal iron studs, an iron collar and a round grip
    let kb0 = v(hd_l[0] + 0.6, hd_l[1] - 0.9, tt - 0.3);
    let ka = hd_l + v(0.05, -0.15, 0.95); // the head starts just above the fist
    let kb1 = hd_l + v(0.3, 0.6, 4.7);
    let gdir = (ka - kb0).unit();
    f.add(Tube::new(&[kb0, hd_l - gdir * 0.3, ka], &[0.5, 0.45, 0.48], false), 0.05); // round grip
    f.add(Sphere(kb0 + gdir * 0.2, 0.62), 0.05); // pommel
    for t in [0.2, 0.4, 0.6] {
        // cord wraps on the grip
        let q = kb0 + (hd_l - kb0) * t;
        f.add(Cone(q - gdir * 0.3, q + gdir * 0.3, 0.56, 0.56), 0.08);
    }
    let (oct_f, (ou, ov, ow, o_l)) = octagon(ka, kb1, 0.6, 0.95);
    f.add(oct_f, 0.04);
    f.add(octagon(ka - ow * 0.05, ka + ow * 0.4, 0.72, 0.75).0, 0.03); // iron collar
    let nrow = 6;
    for i in 0..cfg.choose(nrow, nrow - 1) {
        // FDM: no top row next to the bevel
        let s = 0.75 + (o_l - 1.35) * i as f64 / (nrow as f64 - 1.0);
        let r = 0.6 + 0.35 * s / o_l;
        for kf in 0..8 {
            if (kf + i) % 2 == 1 {
                continue;
            }
            let th = kf as f64 * PI / 4.0;
            let nk = ou * th.cos() + ov * th.sin();
            f.add(pyramid(ka + ow * s + nk * (r - 0.02), nk, ow, cfg.pick(0.27, 0.32), cfg.pick(0.36, 0.42)), 0.015);
        }
    }
    // the head: heavy brow, bulging eyes, tusks
    let hc = tc + v(0.0, -0.6, 4.0);
    f.add(Tube::new(&[tc + v(0.0, -0.2, 2.6), hc + v(0.0, 0.4, -1.0)], &[1.35, 1.2], false), 0.5); // bull neck
    for sx in [-1.0, 1.0] {
        // neck tendons
        f.add(Tube::new(&[hc + v(sx * 0.7, -0.6, -1.2), tc + v(sx * 0.4, -1.1, 2.3)], &[0.32, 0.3], false), 0.25);
    }
    f.add(Ellipsoid(hc, v(1.7, 1.6, 1.8), M3::ID), 0.4);
    f.add(Ellipsoid(hc + v(0.0, -1.3, 0.75), v(1.5, 0.5, 0.4), M3::ID), 0.2); // heavy brow
    f.sub(Cone(hc + v(0.0, -1.85, 1.15), hc + v(0.0, -1.7, 0.85), 0.1, 0.1), 0.08); // scowl furrow
    f.sub(Ellipsoid(hc + v(0.0, -1.45, -0.85), v(1.0, 0.4, 0.3), M3::ID), 0.05); // grin
    for sx in [-1.0, 1.0] {
        let e = hc + v(sx * 0.65, -1.45, 0.3);
        f.add(Sphere(e, 0.4), 0.04);
        f.sub(Sphere(e + v(0.0, -0.33, 0.0), 0.18), 0.02);
        f.add(Cone(hc + v(sx * 0.7, -1.3, -1.1), hc + v(sx * 0.8, -1.5, -0.2), 0.3, cfg.r_feature(0.15)), 0.03); // upward tusks
        f.add(Ellipsoid(hc + v(sx * 1.65, -0.1, 0.1), v(0.25, 0.5, 0.7), rot(0.0, 0.0, sx * 15.0)), 0.15); // ears
    }
    f.add(Cone(hc + v(0.0, -1.6, 0.3), hc + v(0.0, -2.1, -0.2), 0.45, 0.55), 0.15); // broad nose
    // hair: a cap from the hairline back, from which the horns grow and the mane falls
    f.add(Ellipsoid(hc + v(0.0, 0.3, 0.45), v(1.85, 1.68, 1.62), M3::ID), 0.2);
    let hcc = hc + v(0.0, 0.1, 0.2);
    for az in linspace(-55.0, 55.0, 9) {
        // strands swept back from the hairline over the crown
        let pp = ray_path(
            &mut f,
            hcc,
            &[dir(az, 36.0), dir(az * 0.8, 60.0), dir(az * 0.5, 82.0), dir(180.0 - az * 1.2, 62.0), dir(180.0 - az * 1.5, 35.0)],
            3.0,
            0.06,
        );
        if let Some(pp) = pp {
            let ss = spline(&pp, 3);
            f.add(Tube::new(&ss, &vec![0.22; ss.len()], false), 0.1);
        }
    }
    // five curved horns of different length, rising out of the hairline
    let mut tops = Vec::new();
    // azimuth, elevation of the root; length; curl direction; root radius
    let horns = [
        (0.0, 58.0, 2.5, v(0.0, 1.0, 0.1), 0.66),
        (-26.0, 46.0, 2.2, v(-1.0, 0.2, 0.25), 0.58),
        (29.0, 48.0, 1.8, v(1.0, 0.35, 0.1), 0.55),
        (-60.0, 28.0, 1.7, v(-0.5, -0.8, 0.2), 0.52),
        (57.0, 31.0, 1.5, v(0.55, -0.8, 0.35), 0.5),
    ];
    for (az, el, ll, cdir, r0) in horns.iter().copied() {
        let d = dir(az, el);
        let p = f.surface_point(hcc, d, 3.0).unwrap_or(hcc + d * 1.7);
        let o = (d + v(0.0, 0.0, 0.6)).unit();
        let c = cdir.unit();
        let qq = vec![p - d * 0.35, p + o * 0.35 * ll, p + o * 0.65 * ll + c * 0.3 * ll, p + o * 0.75 * ll + c * 0.75 * ll];
        let ss = spline(&qq, 4);
        let rs = (0..ss.len())
            .map(|i| r0 + (cfg.r_feature(0.14) - r0) * (i as f64 / (ss.len() as f64 - 1.0)).powf(1.5))
            .collect::<Vec<_>>();
        f.add(Tube::new(&ss, &rs, false), 0.12);
        if !cfg.fdm {
            for i in [2, 4] {
                // growth rings near the root
                f.add(Ring(ss[i], (ss[i + 1] - ss[i - 1]).unit(), rs[i] - 0.02, 0.07), 0.03);
            }
        }
        tops.push(ss.iter().copied().zip(rs.iter().copied()).map(|(q, r)| q[2] + r).fold(f64::MIN, f64::max));
    }
    // long wild mane: clumps falling from the hair cap over the back and shoulders
    for j in 0..24 {
        let az = 68.0 + 224.0 * j as f64 / 23.0 + rng.uniform(-5.0, 5.0);
        let el = rng.uniform(5.0, 30.0);
        let d = dir(az, el);
        let Some(p) = f.surface_point(hcc, d, 3.0) else { continue };
        let dh = v(d[0], d[1], 0.0).unit();
        let ll = rng.uniform(3.0, 4.6);
        let wig = [0; 3].map(|_| rng.normal3(0.0, 0.35));
        let qq = vec![
            p - d * 0.3,
            p + dh * 0.6 + v(0.0, 0.0, -0.25) + wig[0] * 0.4,
            p + dh * 1.3 + v(0.0, 0.3, -1.3) + wig[1],
            p + dh * (1.5 + rng.uniform(0.0, 0.6)) + v(0.0, 0.5, -ll) + wig[2],
        ];
        if qq.iter().any(|q| (q[0] - sd[0]).hypot(q[1] - sd[1]) < rr + 0.6 && q[2] > sd[2] - 1.2) {
            continue; // keep clear of the sake dish
        }
        let ss = spline(&qq, 3);
        let rs =
            (0..ss.len()).map(|i| 0.55 - (0.55 - cfg.r_feature(0.3)) * (i as f64 / (ss.len() as f64 - 1.0))).collect::<Vec<_>>();
        f.add(Tube::new(&ss, &rs, false), 0.2);
    }
    let head_top = tops.iter().copied().fold(f64::MIN, f64::max) - hhh;
    // sake cask with hoops and a ladle
    let ck = v(-6.0, 3.5, tt);
    f.add(
        Func(
            move |p: V3| {
                (((p[0] - ck[0]).powi(2) + (p[1] - ck[1]).powi(2)).sqrt()
                    - (1.7 + 0.15 * (((p[2] - ck[2]) / 3.6).clamp(0.0, 1.0) * PI).sin()))
                .max((p[2] - (ck[2] + 3.6)).max(ck[2] - 0.6 - p[2]))
            },
            ck - v(2.0, 2.0, 0.7),
            ck + v(2.0, 2.0, 3.7),
        ),
        0.05,
    );
    for z in [0.7, 2.9] {
        f.add(Ring(ck + v(0.0, 0.0, z), UP, 1.85, 0.3), 0.02);
    }
    f.add(Tube::new(&[ck + v(0.3, 0.0, 3.6), ck + v(1.6, -1.2, 5.0)], &[cfg.pick(0.3, 0.5); 2], false), 0.03); // ladle handle
    f.add(Cone(ck + v(0.0, 0.2, 3.5), ck + v(0.0, 0.2, 4.1), 0.55, 0.6), 0.03);
    // the defeated samurai's kabuto lying on the floor before him, a little askew
    let kc = v(-5.6, -6.4, gg + 1.0);
    let rk = rot(6.0, -10.0, -35.0);
    let kabuto = |p: V3| {
        // bowl
        let mut out =
            (((p[0] / 1.55).powi(2) + (p[1] / 1.6).powi(2) + (p[2] / 1.3).powi(2)).sqrt() * 1.4 - 1.4).max(-p[2] - 0.15);
        let rq = (p[0] * p[0] + p[1] * p[1]).sqrt();
        for [z0, r0] in [[-0.1, 1.65], [-0.55, 1.85], [-1.0, 2.05]] {
            // neck-guard lames, open at the face
            let lame = (rq - (r0 + 0.5 * (z0 - p[2]))).max((p[2] - (z0 - 0.2)).abs() - 0.3);
            let lame = lame.max(-p[1] - 0.4);
            out = out.min(lame);
        }
        out
    };
    f.add(Func(|p: V3| kabuto(rk.inv(p - kc)), kc - V3::splat(3.2), kc + V3::splat(3.2)), 0.05);
    for i in 0..12 {
        // standing ribs (suji) up the bowl
        let a = i as f64 * PI / 6.0;
        let pp = linspace(0.05, 1.25, 5)
            .map(|t| kc + rk * v(1.52 * a.cos() * t.cos(), 1.57 * a.sin() * t.cos(), 1.27 * t.sin()))
            .collect::<Vec<_>>();
        f.add(Tube::new(&pp, &vec![cfg.pick(0.13, 0.2); 5], false), 0.04);
    }
    f.add(Ring(kc + rk * v(0.0, 0.0, 1.25), (rk * v(0.0, 0.0, 1.0)).unit(), 0.3, cfg.pick(0.13, 0.2)), 0.04); // tehen ring
    f.add(Ellipsoid(kc + rk * v(0.0, -1.45, -0.05), v(1.2, 0.6, 0.3), rk * rot(-20.0, 0.0, 0.0)), 0.06); // visor
    for sx in [-1.0, 1.0] {
        // fukigaeshi turnbacks
        f.add(Ellipsoid(kc + rk * v(sx * 1.6, -1.0, -0.15), v(0.32, 0.6, 0.5), rk * rot(0.0, 0.0, sx * 40.0)), 0.1);
        // kuwagata
        f.add(
            Tube::new(
                &[kc + rk * v(sx * 0.3, -1.6, 0.25), kc + rk * v(sx * 0.9, -2.0, 1.0), kc + rk * v(sx * 1.2, -1.9, 1.8)],
                &[cfg.pick(0.3, 0.5), cfg.pick(0.27, 0.5), cfg.r_feature(0.24)],
                false,
            ),
            0.05,
        );
    }
    // grow for FDM, then clip to the base
    if cfg.fdm {
        f.map(|_, d| d - 0.2);
    }
    f.floor(hhh - 0.6);
    f.within(r_top - 0.3);
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    let m = over(f.to_solid()?, 1.0);
    let base = textured_base(25.0, Style::Rocky, seed, cfg)?;
    figure(base.union(&m), &[("head_top", head_top)])
}

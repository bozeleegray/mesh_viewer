//! Ittan-momen, Medium, 25 mm base: the flying strip of cotton of Japanese folklore (Kagoshima), a bolt of
//! white cloth about ten metres long that flutters through the night sky and wraps itself round the faces and
//! necks of people walking home late. It has coiled once round a wooden
//! field post and rears over the path, the wide cloth billowing, its face hanging down to look at the traveller
//! whose bucket and hat lie dropped below.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{interp, linspace, rot, v, M3, UP, V3};
use crate::kits::bands::{capped_cone, side_frames};
use crate::kits::common::arclen;
use crate::kits::limbs::limb;
use crate::kits::undead::{even, relief, spline};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{rod, Cone, Cuboid, Displace, Ellipsoid, Field, Func, Prim, Ring, Sphere};
use crate::{figure, Built, Cfg, Manifold, Result};
use std::f64::consts::TAU;
use std::sync::Arc;

/// One place along the cloth: point, side and normal vector, half width, length up to it, and how freely lengthwise folds
/// ripple the section there (0 where something holds the cloth).
#[derive(Clone, Copy)]
struct Place {
    at: V3,
    side: V3,
    normal: V3,
    w: f64,
    along: f64,
    free: f64,
}

/// Cloth of half thickness t swept through the places, everything interpolated along each segment; both edges carry a
/// rolled hem.
fn drape(line: Vec<Place>, t: f64) -> impl Prim {
    let m = V3::splat(line.iter().map(|q| q.w).fold(0.0, f64::max) + t + 0.9);
    let lo = line.iter().fold(line[0].at, |a, q| a.min(q.at)) - m;
    let hi = line.iter().fold(line[0].at, |a, q| a.max(q.at)) + m;
    let cloth = move |p: V3| {
        let mut d = f64::INFINITY;
        for pair in line.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let ba = b.at - a.at;
            let l = ba.len() + 1e-9;
            let raw = (p - a.at).dot(ba) / (l * l);
            let s = raw.clamp(0.0, 1.0);
            let mix = |x: f64, y: f64| x * (1.0 - s) + y * s;
            let (w, free, al) = (mix(a.w, b.w), mix(a.free, b.free), a.along + s * l);
            let q = p - a.at - ba * s;
            let u = q.dot(a.side.lerp(b.side, s));
            let folds = 0.34 * (1.9 * u + 0.5 * (0.55 * al).sin()).sin() + 0.12 * (4.1 * u + 0.8 * al).sin();
            let n = q.dot(a.normal.lerp(b.normal, s)) - free * folds;
            let hem = 0.13 * (1.0 - (u.abs() - (w - 0.15)).abs() / 0.3).clamp(0.0, 1.0);
            let flat = (u.abs() - (w - t)).max(0.0).hypot(n) - t - hem;
            d = d.min((flat + t).max(0.0).hypot((raw - s).abs() * l) - t);
        }
        d * 0.85
    };
    Func(cloth, lo, hi)
}

/// Tangents, sides and normals along q, the sides from one hint per point, square to the tangents.
fn frames(q: &[V3], hints: &[V3]) -> (Vec<V3>, Vec<V3>, Vec<V3>) {
    let n = q.len();
    let (mut along, mut side, mut normal) = (Vec::new(), Vec::<V3>::new(), Vec::new());
    for i in 0..n {
        let t = (q[(i + 1).min(n - 1)] - q[i.saturating_sub(1)]).unit();
        let mut s = (hints[i] - t * hints[i].dot(t)).unit();
        if side.last().is_some_and(|l| s.dot(*l) < 0.0) {
            s = -s;
        }
        along.push(t);
        side.push(s);
        normal.push(s.cross(t).unit());
    }
    (along, side, normal)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 5131;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let (_, h, r_top) = base_dims(DIAM);
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, h + 19.5), cfg.vox(0.07));
    let nz = Arc::new(Noise3::new(0.6, SEED));
    let mut rng = Rng::new(SEED);
    let g = h + 0.2;
    // cloth half-thickness
    let t = fp(0.4, 0.66);

    // field post, split at the top
    let pc = v(2.6, 3.4, 0.0);
    let post = relief(&nz, 0.06, V3::splat(1.0));
    f.add(Displace(Cone(v(pc[0], pc[1], g - 0.5), v(pc[0], pc[1], g + 9.4), 1.0, 0.85), post, 0.07), 0.2);
    // weathered cap
    f.add(Cone(v(pc[0], pc[1], g + 9.3), v(pc[0], pc[1], g + 9.9), 0.95, 0.5), 0.15);
    // weathered grain grooves
    for a in [20.0_f64, 140.0, 260.0] {
        let a = a.to_radians();
        let r = v(a.cos(), a.sin(), 0.0) * 0.98;
        f.sub(rod(v(pc[0] + r[0], pc[1] + r[1], g + 0.8), v(pc[0] + r[0] * 0.86, pc[1] + r[1] * 0.86, g + 8.8), 0.09), 0.03);
    }

    // the cloth: hem on the ground, one coil round the post, a wide billowing body, the head hanging over
    // the coil hugs the post
    let rw = 0.95 + t + 0.02;
    let mut ctrl = vec![
        (v(-8.6, 4.4, g + 0.35), 1.5, v(0.3, 1.0, 0.1)),
        (v(-6.2, 6.6, g + 0.5), 1.6, v(0.4, 1.0, 0.1)),
        (v(-3.2, 7.6, g + 0.65), 1.65, v(0.1, 1.0, 0.3)),
        (v(-0.2, 6.6, g + 1.4), 1.6, v(0.0, 0.6, 1.0)),
    ];
    // coil: 150 to 510 degrees, rising
    for k in 0..13 {
        let a = (150.0 + 30.0 * k as f64).to_radians();
        ctrl.push((v(pc[0] + rw * a.cos(), pc[1] + rw * a.sin(), g + 2.2 + 0.4 * k as f64), 1.55 + 0.02 * k as f64, UP));
    }
    ctrl.extend([
        (v(0.9, 2.9, g + 8.4), 1.9, v(0.6, -0.3, 1.0)),
        (v(-0.6, 3.4, g + 10.8), 2.3, v(1.0, -0.1, 0.45)),
        (v(-0.9, 2.8, g + 13.6), 2.6, v(1.0, 0.0, 0.1)),
        (v(-0.6, 0.9, g + 16.2), 2.75, v(1.0, 0.0, 0.0)),
        (v(-0.3, -1.9, g + 17.0), 2.8, v(1.0, 0.0, 0.0)),
        (v(-0.1, -4.4, g + 15.7), 2.8, v(1.0, 0.0, 0.0)),
        (v(0.0, -5.7, g + 13.2), 2.75, v(1.0, 0.0, 0.0)),
        (v(0.0, -5.9, g + 10.9), 2.5, v(1.0, 0.0, 0.0)),
    ]);
    let n_sub = 12;
    let line = spline(&ctrl.iter().map(|c| c.0).collect::<Vec<_>>(), n_sub);
    let n = line.len();
    let knots: Vec<f64> = (0..ctrl.len()).map(|i| i as f64).collect();
    let u: Vec<f64> = linspace(0.0, ctrl.len() as f64 - 1.0, n).collect();
    let along_ctrl = |x: f64, get: &dyn Fn(usize) -> f64| interp(x, &knots, &(0..ctrl.len()).map(get).collect::<Vec<_>>());
    let ws: Vec<f64> = u.iter().map(|&x| along_ctrl(x, &|i| ctrl[i].1)).collect();
    let hints: Vec<V3> = u.iter().map(|&x| V3([0, 1, 2].map(|k| along_ctrl(x, &|i| ctrl[i].2[k])))).collect();
    let (_, side, normal) = frames(&line, &hints);
    let al = arclen(&line);
    // off the post, the cloth ripples along its length
    let loose = al[17 * n_sub];
    let free: Vec<f64> = al.iter().map(|a| ((a - loose) / 3.0).clamp(0.0, 1.0)).collect();
    let line: Vec<V3> = (0..n).map(|i| line[i] + normal[i] * 0.4 * free[i] * (1.05 * (al[i] - loose)).sin()).collect();
    let (along, side, normal) = frames(&line, &side);
    let al = arclen(&line);
    let places: Vec<Place> =
        (0..n).map(|i| Place { at: line[i], side: side[i], normal: normal[i], w: ws[i], along: al[i], free: free[i] }).collect();
    for a0 in (0..(n - 1)).step_by(8) {
        let b0 = (a0 + 9).min(n);
        f.add(drape(places[a0..b0].to_vec(), t), 0.0);
    }

    // the free end tears into ragged strips that curl up toward the viewer
    let (e, te, se, ne) = (line[n - 1], along[n - 1], side[n - 1], normal[n - 1]);
    // the face of the free end, looking at the viewer
    let face = if ne[1] > 0.0 { -ne } else { ne };
    for (o, w, ln, cu) in [(-1.85, 0.62, 2.6, 0.9), (-0.65, 0.58, 3.6, 0.5), (0.6, 0.6, 3.0, 1.1), (1.85, 0.62, 3.4, 0.7)] {
        let fq = spline(
            &[
                e - te * 0.8 + se * o * 0.98,
                e + te * ln * 0.35 + se * o * 1.04 + face * 0.1,
                e + te * ln * 0.75 + se * o * 1.12 + face * 0.35 * cu,
                e + te * ln * 0.95 + se * o * 1.16 + face * 1.3 * cu,
            ],
            5,
        );
        let (fs, fnn) = side_frames(&fq, se);
        let fl = arclen(&fq);
        let width = |i: usize| interp(i as f64 / (fq.len() - 1) as f64, &[0.0, 0.5, 1.0], &[w, w * 0.95, fp(0.36, 0.52)]);
        let strip = (0..fq.len())
            .map(|i| Place { at: fq[i], side: fs[i], normal: fnn[i], w: width(i), along: fl[i], free: 0.0 })
            .collect();
        f.add(drape(strip, t), 0.08);
    }

    // the face: brow and cheeks pushing through the cloth, two long narrow eyes, a mouth-like crease
    let eyes = al[n - 1] - 3.7;
    let ie = (0..n).min_by(|&a, &b| (al[a] - eyes).abs().total_cmp(&(al[b] - eyes).abs())).unwrap_or(0);
    let (c, s_e, d_e) = (line[ie], side[ie], along[ie]);
    let f_e = if normal[ie].dot(face) > 0.0 { normal[ie] } else { -normal[ie] };
    // right-handed: turn the side round where needed
    let hand = if s_e.cross(d_e).dot(f_e) < 0.0 { -1.0 } else { 1.0 };
    let me = M3([s_e * hand, d_e, f_e]);

    f.add(Ellipsoid(c + f_e * 0.1, v(2.2, 2.2, t + 0.75), me), 0.7);
    for sx in [-1.0, 1.0] {
        let l = |x: f64, y: f64, z: f64| c + s_e * sx * x + d_e * y + f_e * z;
        let z0 = t + 0.55;
        // eye mound
        f.add(Ellipsoid(l(1.05, 0.1, z0 - 0.15), v(1.0, 0.62, 0.5), me * rot(0.0, 0.0, sx * 14.0 * hand)), 0.2);
        // heavy brow fold
        f.add(
            limb(
                &[l(0.2, 0.15, z0 + 0.1), l(1.0, -0.5, z0 + 0.3), l(2.0, -0.95, z0 - 0.35)],
                &[fp(0.32, 0.45), fp(0.42, 0.5), 0.34],
                6,
            ),
            0.15,
        );
        // narrow eye
        f.sub(
            limb(
                &[l(0.4, 0.22, z0 + 0.42), l(1.1, 0.02, z0 + 0.48), l(1.8, -0.32, z0 + 0.15)],
                &[fp(0.14, 0.18), 0.27, fp(0.13, 0.17)],
                6,
            ),
            0.05,
        );
        if !cfg.fdm {
            // pupil
            f.add(Sphere(l(0.95, 0.08, z0 + 0.12), 0.24), 0.02);
        }
        // bag under the eye
        f.add(
            limb(
                &[l(0.45, 0.6, z0 - 0.05), l(1.2, 0.5, z0 + 0.02), l(1.95, 0.1, z0 - 0.3)],
                &[fp(0.26, 0.4), fp(0.3, 0.42), 0.26],
                6,
            ),
            0.12,
        );
        // crease of a grin
        f.sub(
            limb(
                &[l(0.0, 1.55, z0 + 0.2), l(0.65, 1.5, z0 + 0.12), l(1.3, 1.15, z0 - 0.1)],
                &[fp(0.18, 0.2), fp(0.16, 0.18), 0.1],
                6,
            ),
            0.12,
        );
    }
    let head_top = line.iter().map(|q| q[2]).fold(f64::MIN, f64::max) + t - h;

    // frayed threads at the hem on the ground
    let (e0, t0, s0, w0) = (line[0], along[0], side[0], ws[0]);
    for k in 0..8 {
        let vs = -w0 + 0.25 + (2.0 * w0 - 0.5) * (k as f64 + rng.uniform(-0.3, 0.3)) / 7.0;
        let ln = rng.uniform(0.7, 1.4);
        let dr = (s0 * rng.uniform(-0.45, 0.45) - t0).unit();
        let p0 = e0 + s0 * vs + t0 * 0.2;
        f.add(
            limb(
                &[p0, p0 + dr * ln * 0.55, p0 + dr * ln + s0 * rng.uniform(-0.3, 0.3) - v(0.0, 0.0, 0.12)],
                &[fp(0.33, 0.5), rf(fp(0.31, 0.5)), rf(fp(0.3, 0.5))],
                4,
            ),
            0.05,
        );
    }

    // a toppled stave bucket, its water spilling across the path
    let bc = v(-5.0, -3.9, g + 1.22);
    // lying on its side, mouth to the front right
    let ax = v(1.0, -0.45, 0.075).unit();
    let e1 = ax.cross(UP).unit();
    let e2 = e1.cross(ax);
    let (r0, r1, hl) = (1.25, 1.45, 1.45);
    let wall = fp(0.72, 1.0);
    f.add(capped_cone(bc, ax, r0, r1, hl, 0.08), 0.1);
    if !cfg.fdm {
        // staves
        for kk in 0..16 {
            let th = TAU * kk as f64 / 16.0 + 0.1;
            let rd = e1 * th.cos() + e2 * th.sin();
            f.sub(rod(bc - ax * (hl - 0.12) + rd * (r0 + 0.01), bc + ax * (hl - 0.12) + rd * (r1 + 0.01), 0.085), 0.02);
        }
    }
    let kz = (r1 - r0) / (2.0 * hl);
    // iron hoops
    for hs in [-0.85, 0.9] {
        f.add(Ring(bc + ax * hs, ax.unit(), r0 + kz * (hs + hl) + 0.02, fp(0.14, 0.25)), 0.04);
    }
    let zin = 0.5 * (wall + 0.6);
    // hollow
    f.sub(capped_cone(bc + ax * zin, ax, r0 - wall + kz * wall, r1 - wall + kz * 0.6, hl - zin + 0.6, 0.05), 0.06);
    if !cfg.fdm {
        // bottom recessed in the chime
        f.sub(rod(bc - ax * (hl + 0.3), bc - ax * (hl - 0.1), r0 - 0.4), 0.05);
    }
    // water left inside, and its level
    let zw = g + 0.75;
    let inner = capped_cone(bc + ax * zin, ax, r0 - wall + kz * wall, r1 - wall + kz * 0.6, hl - zin + 0.6, 0.05);
    f.add(Func(|p: V3| inner.at(p).max(p[2] - zw), inner.bbox().0, inner.bbox().1), fp(0.05, 0.3));
    let lip = bc + ax * (hl - 0.1);
    let lip = v(lip[0], lip[1], zw - 0.12);
    let flow = [
        lip,
        lip + ax * 0.55 + v(0.0, 0.0, -0.3),
        lip + ax * 1.2 + e1 * 0.15 + v(0.0, 0.0, -0.5),
        lip + ax * 2.0 - e1 * 0.1 + v(0.0, 0.0, -0.6),
        lip + ax * 2.9 + e1 * 0.2 + v(0.0, 0.0, -0.62),
    ];
    for (q, wd) in flow.into_iter().zip([0.55, 0.75, 1.0, 1.3, 1.6]) {
        let hz = fp(0.26, 0.4);
        // spilled water
        f.add(Ellipsoid(q, v(wd, 0.75, hz), M3([e1, ax, UP])), 0.35);
    }
    let pud = lip + ax * 3.4 + e1 * 0.3;
    let pud = v(pud[0], pud[1], g - 0.1);
    // puddle
    f.add(Ellipsoid(pud, v(2.1, 1.5, 0.22), rot(0.0, 0.0, -20.0)), 0.4);
    // ripple rings round a drip
    for (rr, tz) in [(0.55, fp(0.08, 0.14)), (1.05, fp(0.08, 0.14))] {
        f.add(Ring(pud + v(0.4, -0.2, 0.12), UP, rr, tz), 0.05);
    }
    // splashed drops
    for dpos in [(-0.9, 0.9), (1.6, -0.8), (-1.6, -0.6)] {
        f.add(Sphere(pud + v(dpos.0, dpos.1, 0.05), fp(0.25, 0.4)), 0.08);
    }
    let mb = M3([e1, e2, ax]);
    // teoke handle: two tall staves standing proud of the rim, joined by a crossbar
    for sgn in [-1.0, 1.0] {
        f.add(Cuboid(bc + ax * (hl + 0.45) + e1 * sgn * (r1 - wall / 2.0), v(wall / 2.0, 0.42, 0.8), 0.12, mb), 0.06);
    }
    f.add(rod(bc + ax * (hl + 0.9) + e1 * (r1 - wall / 2.0), bc + ax * (hl + 0.9) - e1 * (r1 - wall / 2.0), fp(0.32, 0.5)), 0.06);

    // the victim's dropped straw hat (kasa), with its chin cord trailing
    // ground level under the hat
    let kc = v(5.1, -4.3, g - 0.05);
    let rks = rot(2.0, -1.5, 20.0);
    // height of the brim edge
    let bh = fp(0.32, 0.55);
    let (rk, hk) = (2.45, 1.15);
    let kasa = move |p: V3| {
        let q = rks.inv(p - kc);
        let (r, w) = (q[0].hypot(q[1]), q[2]);

        // conical crown
        let top = (w - bh - (hk - bh) * (1.0 - r / rk)) * rk / f64::hypot(hk - bh, rk);
        top.max((-0.6 - w).max(r - rk))
    };

    f.add(Func(kasa, kc - V3::splat(rk) - V3::splat(0.3), kc + V3::splat(rk) + V3::splat(0.3)), 0.12);
    let apex = kc + rks * v(0.0, 0.0, hk);
    // finial
    f.add(Sphere(apex, rf(0.32)), 0.1);
    let on_hat = |r: f64, a: f64| kc + rks * v(r * a.cos(), r * a.sin(), bh + (hk - bh) * (1.0 - r / rk));
    if !cfg.fdm {
        // radial straw lines
        for kk in 0..22 {
            let a = TAU * kk as f64 / 22.0;
            f.sub(rod(on_hat(0.45, a), on_hat(rk - 0.15, a), 0.09), 0.02);
        }
    }
    // concentric binding rings
    for rr in [0.9, 1.6, 2.15] {
        f.sub(Ring(kc + rks * v(0.0, 0.0, bh + (hk - bh) * (1.0 - rr / rk)), (rks * UP).unit(), rr, fp(0.09, 0.16)), 0.03);
    }
    for sgn in [-1.0_f64, 1.0] {
        let c0 = on_hat(rk - 0.1, (250.0 + sgn * 25.0).to_radians());
        // chin cord
        f.add(
            even(
                &spline(
                    &[c0, v(c0[0] - 0.4 + sgn * 0.3, c0[1] - 0.9, g - 0.05), v(c0[0] - 0.2 + sgn * 0.9, c0[1] - 1.9, g - 0.08)],
                    3,
                ),
                rf(0.22),
            ),
            0.05,
        );
    }

    // clip to the base
    f.floor(h - 0.6);
    f.within(r_top - 0.3);
    let mm = f.to_solid()?;
    let parts: Vec<_> = mm.decompose().into_iter().filter(|p| p.volume() > 1.0).collect();
    let mm = Manifold::batch_union(&parts);
    let base = textured_base(DIAM, Style::Earth, SEED, cfg)?;
    figure(base.union(&mm), &[("head_top", head_top)])
}

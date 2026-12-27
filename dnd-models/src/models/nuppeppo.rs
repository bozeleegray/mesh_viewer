//! Nuppeppo, Medium, 25 mm base: the wandering lump of flesh of Japanese folklore, a featureless-looking
//! blob of sagging, folded skin the size of a child that waddles through temple graveyards and deserted
//! streets at night and smells of rotting meat. It does no harm beyond the stink. Shown waddling past a
//! weathered gorinto (a five-part stone grave pagoda) in a temple graveyard, its stubby arms out, its little
//! face half lost in the rolls of flesh, and a cloud of stink lines and a pair of flies above its head.
use crate::bases::{base_dims, Style};
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::common::{arange, on_base};
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{rod, Cone, Cuboid, Displace, Ellipsoid, Field, Func, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 9127;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let (_, h, r_top) = base_dims(DIAM);
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, h + 17.0), cfg.vox(0.07));
    let nz = Noise3::new(0.9, SEED);
    let fine = Noise3::new(0.3, SEED + 1);
    // smooth skin
    let flesh = |p: V3| 0.07 * nz.at(p) + 0.025 * fine.at(p);
    let g = h + 0.25;
    // body axis (x, y); the gorinto stands behind to its left
    let bc = v(-0.8, -0.6, 0.0);
    let ps = |x: f64, y: f64, z: f64| v(bc[0] + x, bc[1] + y, g + z);

    // stubby legs, mid-waddle
    for (sx, fwd) in [(-1.0, -0.7), (1.0, 0.6)] {
        let an = ps(sx * 1.9, fwd, 0.9);
        f.add(Displace(Cone(ps(sx * 1.7, fwd * 0.5, 3.0), an, 1.25, 1.0), &flesh, 0.25), 0.6);
        // foot
        f.add(Displace(Ellipsoid(ps(sx * 1.95, fwd - 0.5, 0.55), v(1.05, 1.45, 0.6), M3::ID), &flesh, 0.2), 0.4);
        for (i, x) in [-0.55, -0.15, 0.25, 0.6].into_iter().enumerate() {
            // toes
            f.add(Sphere(ps(sx * 1.95 + x, fwd - 1.85 + 0.08 * (i as f64 - 1.5).abs(), 0.42), 0.34), 0.12);
        }
    }

    // pear-shaped body of soft flesh
    f.add(Displace(Ellipsoid(ps(0.0, 0.0, 5.4), v(4.2, 3.7, 4.4), M3::ID), &flesh, 0.25), 0.6);
    // sagging lower bulk
    f.add(Displace(Ellipsoid(ps(0.0, -0.4, 3.6), v(4.6, 3.9, 2.4), M3::ID), &flesh, 0.25), 1.2);
    // rounded crown
    f.add(Displace(Ellipsoid(ps(0.0, 0.3, 9.0), v(3.0, 2.8, 2.4), M3::ID), &flesh, 0.25), 1.2);
    // sagging rolls: folds heaviest at the front, sagging lower there, thinning round the sides and
    // fading out at the back, each with a crease tucked under it
    // the first surface met from c along d
    let out_point = |f: &Field, c: V3, d: V3| {
        let (d, step) = (d.unit(), f.h * 0.5);
        let at: Vec<f64> = arange(0.0, 9.0, step).map(|t| f.sample(c + d * t)).collect();
        let i = at.windows(2).position(|w| w[0] < 0.0 && w[1] >= 0.0)?;
        Some(c + d * ((i as f64 + at[i] / (at[i] - at[i + 1])) * step))
    };
    let crease_r = fp(0.36, 0.55);
    let rolls = [(3.1, 0.95, 0.0), (4.9, 0.85, 0.7), (6.6, 0.72, 1.3)];
    // FDM: the top roll left off, it pinched the mouth
    for (_, (z, thick, ph)) in (rolls[..if !cfg.fdm { 3 } else { 2 }].to_vec().iter().copied()).enumerate() {
        let (mut ring, mut crease) = (Vec::new(), Vec::new());
        // front half and round the sides (front is -Y)
        for a in linspace(-180.0, 0.0, 25) {
            let r = a.to_radians();
            // 1 at the front, 0 at the sides
            let fr = (-r).sin();
            let fade = 0.35 + 0.65 * fr;
            let zz = z - 0.7 * fr + 0.12 * (3.0 * r + ph).sin();
            let Some(q) = out_point(&f, ps(0.0, 0.0, zz), v(r.cos(), r.sin(), 0.0)) else { continue };

            let ns = v(q[0] - ps(0.0, 0.0, 0.0)[0], q[1] - ps(0.0, 0.0, 0.0)[1], 0.0).unit();
            ring.push((q + ns * 0.15 * fade, fade, r));
            // the crease only where the roll is heavy enough to overhang it (none on FDM)
            if fade > 0.75 && !cfg.fdm {
                crease.push(q + ns * 0.1 * fade + v(0.0, 0.0, -0.62 * thick * fade));
            }
        }
        for (q, fade, r) in ring.iter().copied() {
            f.add(
                Displace(
                    Ellipsoid(
                        q,
                        v(0.75, 0.85 * thick * fade + 0.15, 0.62 * thick * fade + 0.12),
                        rot(0.0, 0.0, r.to_degrees() - 90.0),
                    ),
                    &flesh,
                    0.1,
                ),
                0.35,
            );
        }
        for w in crease.windows(2) {
            f.sub(rod(w[0], w[1], crease_r), 0.12);
        }
    }
    // drooping belly fold
    f.add(Displace(Ellipsoid(ps(0.2, -3.6, 3.0), v(2.9, 1.0, 1.4), rot(-20.0, 0.0, 0.0)), &flesh, 0.25), 0.7);

    // the face, half lost in the folds: enlarged 1.35x, eyes and mouth set deeper
    let fc = ps(0.0, -3.1, 8.0);
    let s = 1.35;
    let fs = |vs: V3| fc + vs * s;
    // brow fold
    f.add(Displace(Ellipsoid(fs(v(0.0, 0.3, 0.85)), v(1.35, 0.5, 0.42) * s, rot(-15.0, 0.0, 0.0)), &flesh, 0.1), 0.6);
    for sx in [-1.0, 1.0] {
        let e = fs(v(sx * 0.85, -0.1, 0.15));
        // deep sunken socket
        f.sub(Ellipsoid(e, v(0.5, 0.6, 0.38) * s, M3::ID), 0.15);
        // small eye at the back of it
        f.add(Sphere(e + v(0.0, 0.45, 0.0) * s, 0.3 * s), 0.05);
        // bag under the eye
        f.add(Ellipsoid(fs(v(sx * 0.85, 0.0, -0.32)), v(0.5, 0.25, 0.2) * s, M3::ID), 0.25);
    }
    // snub nose
    f.add(Ellipsoid(fs(v(0.0, -0.55, -0.55)), v(0.42, 0.42, 0.35) * s, M3::ID), 0.2);
    if !cfg.fdm {
        for sx in [-1.0, 1.0] {
            // nostrils
            f.sub(Sphere(fs(v(sx * 0.18, -0.85, -0.7)), rf(0.16)), 0.03);
        }
    }
    let mp = [-0.95, -0.45, 0.0, 0.45, 0.95].map(|x: f64| fs(v(x, -0.32 - 0.05 * (1.0 - x.abs()), -1.45 - 0.25 * x.abs())));
    // deep downturned mouth
    f.sub(Tube::new(&mp, &[0.24, 0.3, 0.33, 0.3, 0.24].map(|r: f64| fp(r, r + 0.18)), false), 0.06);
    // lower lip
    f.add(
        Tube::new(
            &mp[1..4].to_vec().iter().copied().map(|p| p + v(0.0, -0.1, -fp(0.5, 0.65))).collect::<Vec<_>>(),
            &[0.28, 0.32, 0.28].map(|r: f64| fp(r, r + 0.18)),
            false,
        ),
        0.15,
    );
    // warts and moles dotted over the flesh
    let mut rng = Rng::new(SEED + 5);
    for _ in 0..9 {
        let a = (if rng.unit() < 0.7 { rng.uniform(-170.0, -10.0) } else { rng.uniform(10.0, 170.0) }).to_radians();
        let c = ps(0.0, 0.0, rng.uniform(4.0, 9.5));
        if let Some(q) = out_point(&f, c, v(a.cos(), a.sin(), rng.uniform(-0.2, 0.4))) {
            f.add(Sphere(q, rf(rng.uniform(0.28, 0.42))), 0.1);
        }
    }

    // stubby arms out for balance, mitten hands
    for (sx, lift) in [(-1.0, 0.6), (1.0, -0.4)] {
        let sh = ps(sx * 3.4, -0.4, 6.4);
        let hd = ps(sx * 6.0, -1.6, 5.6 + lift);
        f.add(
            Displace(
                Tube::new(
                    &spline(&[sh, (sh + hd) / 2.0 + v(0.0, 0.0, 0.6), hd], 3),
                    &[1.4, 1.25, 1.08, 0.95, 0.85, 0.77, 0.72],
                    false,
                ),
                &flesh,
                0.1,
            ),
            0.6,
        );
        let ua = sh + (hd - sh) * 0.32;
        // sagging underarm
        f.add(Displace(Ellipsoid(ua + v(0.0, 0.0, -0.55), v(1.25, 0.85, 0.7), rot(0.0, 0.0, -sx * 20.0)), &flesh, 0.1), 0.5);
        // folds where the arm meets the shoulder
        for (_, dz) in [0.55, -0.15].into_iter().enumerate() {
            let fp = sh + v(sx * 0.55, -0.35, dz);
            f.add(Ellipsoid(fp, v(0.35, 1.05, 0.5), rot(0.0, sx * 25.0, -sx * 15.0)), 0.25);
        }
        f.add(Displace(Ellipsoid(hd + v(sx * 0.45, -0.2, 0.0), v(0.85, 0.7, 0.75), M3::ID), &flesh, 0.15), 0.3);
        for a in [-35.0_f64, -10.0, 15.0] {
            let r = a.to_radians();
            let d = v(sx * r.cos(), -0.35, r.sin());
            f.add(
                Cone(hd + v(sx * 0.6, -0.2, 0.0) + d * 0.5, hd + v(sx * 0.6, -0.2, 0.0) + d * 1.05, fp(0.33, 0.52), fp(0.3, 0.5)),
                0.12,
            );
        }
        // thumb
        f.add(Cone(hd + v(sx * 0.2, -0.6, 0.35), hd + v(sx * 0.25, -1.2, 0.65), fp(0.33, 0.52), fp(0.3, 0.5)), 0.12);
    }

    // stink lines: flat wavy ribbons rising off the crown, thinning and narrowing as they fade
    let tk = fp(0.32, 0.52);
    let mut tops = Vec::new();
    for (j, (sx, hs)) in [(-1.4, 3.4), (0.3, 4.0), (1.7, 3.1)].into_iter().enumerate() {
        let base = ps(sx, 0.6, 10.6);
        let pts = linspace(0.0, 1.0, 40)
            .map(|t: f64| base + v(0.45 * (t * 9.4 + j as f64 * 1.3).sin(), 0.12 * (t * 7.0 + j as f64).cos(), t * hs))
            .collect::<Vec<_>>();
        for (i, (a, b)) in (pts[..pts.len() - 1].to_vec().iter().copied().zip(pts[1..].to_vec().iter().copied())).enumerate() {
            let t = i as f64 / (pts.len() as f64 - 2.0);
            let tg = (b - a).unit();
            let wd = tg.cross(v(0.0, 1.0, 0.0)).unit();
            let ms = M3([wd, tg.cross(wd), tg]);
            f.add(
                Ellipsoid((a + b) / 2.0, v((0.5 * (1.0 - 0.6 * t)).max(fp(0.32, 0.52)), tk, (b - a).len() * 0.75 + tk), ms),
                0.06,
            );
        }
        tops.push(pts[pts.len() - 1][2]);
    }
    let head_top = [&[g + 11.3][..], &tops].concat().iter().copied().fold(f64::MIN, f64::max) - h;

    // weathered gorinto (five-part grave pagoda) on a footing stone
    let gc = v(5.4, 5.6, g);
    let weather = |p: V3| 0.08 * nz.at(p * 2.0);
    // footing
    f.add(Displace(Cuboid(gc + v(0.0, 0.0, 0.5), v(2.6, 2.6, 0.6), 0.2, M3::ID), &weather, 0.1), 0.2);
    // earth: cube
    f.add(Displace(Cuboid(gc + v(0.0, 0.0, 2.2), v(1.75, 1.75, 1.2), 0.15, M3::ID), &weather, 0.1), 0.1);
    // water: sphere
    f.add(Displace(Sphere(gc + v(0.0, 0.0, 4.55), 1.55), &weather, 0.1), 0.2);
    // fire: a curved, swept-up pyramid roof: a square section shrinking along a concave curve over a
    // straight fascia, its eaves lifting toward the corners
    let (zb, zt, a0, a1) = (gc[2] + 5.95, gc[2] + 7.25, 2.05, 0.8);
    let fas = fp(0.45, 0.85);
    let roof = |p: V3| {
        let (ax, ay) = ((p[0] - gc[0]).abs(), (p[1] - gc[1]).abs());
        let m = ax.max(ay);
        let c = ((ax.min(ay) / a0 - 0.35) / 0.65).clamp(0.0, 1.0);
        let lift = fp(0.55, 0.35) * c * c;
        let zr = p[2] - lift;
        let t = ((zr - zb - fas) / (zt - zb - fas)).clamp(0.0, 1.0);
        let a = a1 + (a0 - a1) * (1.0 - t).powi(2);
        let slope = 2.0 * (a0 - a1) / (zt - zb - fas);
        ((m - a) / (1.0 + slope * slope * (1.0 - t).powi(2)).sqrt()).max(zb - zr).max(zr - zt)
    };

    f.add(Func(&roof, gc + v(-a0 - 0.2, -a0 - 0.2, 5.7), gc + v(a0 + 0.2, a0 + 0.2, 8.0)), 0.15);
    let moon = Func(
        |p: V3| {
            (((p[0] - gc[0]).powi(2) + (p[1] - gc[1]).powi(2) + (p[2] - (gc[2] + 7.25)).powi(2)).sqrt() - 1.05)
                .max(gc[2] + 7.3 - p[2])
        },
        gc + v(-1.3, -1.3, 7.0),
        gc + v(1.3, 1.3, 8.6),
    );
    // wind: half moon
    f.add(&moon, 0.12);
    // void: jewel
    f.add(Sphere(gc + v(0.0, 0.0, 8.75), 0.68), 0.2);
    // jewel point
    f.add(Cone(gc + v(0.0, 0.0, 9.0), gc + v(0.0, 0.0, 9.85), 0.45, 0.12), 0.15);
    // carved character slots on the front faces
    for (k, txt_z) in [2.2, 4.55].into_iter().enumerate() {
        f.sub(Cuboid(gc + v(0.0, if k == 0 { -1.75 } else { -1.5 }, txt_z), v(0.32, 0.18, 0.55), 0.05, M3::ID), 0.04);
    }
    // moss on the footing
    f.add(Displace(Ellipsoid(gc + v(-1.8, -2.2, 1.15), v(1.0, 0.6, 0.35), M3::ID), &weather, 0.1), 0.3);
    let lich = |p: V3| 0.12 * nz.at(p * 4.0);
    let lt = fp(0.22, 0.4);
    for (q, nrm, a) in [
        (v(-1.75, -0.6, 2.6), v(-1.0, 0.0, 0.0), 0.7),
        (v(0.6, -1.75, 1.5), v(0.0, -1.0, 0.0), 0.6),
        (v(1.75, 0.8, 2.0), v(1.0, 0.0, 0.0), 0.55),
        (v(-0.9, -1.2, 4.2), v(-0.6, -0.8, 0.0), 0.5),
        (v(1.6, -1.6, 6.05), v(0.7, -0.7, 0.2), 0.5),
    ] {
        let nrm = nrm.unit();
        let u = (nrm.cross(UP) + V3::splat(1e-6)).unit();
        // lichen
        f.add(Displace(Ellipsoid(gc + q, v(a, a * 0.8, lt), M3([u, nrm.cross(u), nrm])), &lich, 0.15), 0.08);
    }
    for (q, r) in [
        (v(1.75, -1.75, 3.35), 0.45),
        (v(-1.75, 1.75, 1.2), 0.4),
        (v(2.6, -2.6, 1.05), 0.5),
        (v(-2.6, -2.6, 0.2), 0.45),
        (v(-1.75, -1.75, 1.05), 0.35),
    ] {
        // chipped edges and corners
        f.sub(Sphere(gc + q, r), 0.05);
    }
    figure(on_base(cfg, f, DIAM, Style::Cobblestone, SEED)?, &[("head_top", head_top)])
}

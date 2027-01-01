//! Shojo, Medium, 25 mm base: the red-haired sea sprites of Japanese folklore and Noh theatre, ape-like beings with
//! bright red faces and long flowing red hair who live in the sea and love sake above all; an honest man's bottomless
//! sake jar is their gift. A shojo dances on a wave-washed rock beside a great sake jar, red hair streaming down its
//! back, a ladle raised to its laughing lips, its other hand fanning, the waves curling round the rock.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{modulo, v, M3, UP, V3};
use crate::kits::garb::Dress;
use crate::kits::undead::{even, relief, spline, taper};
use crate::noise::Noise3;
use crate::sdf::{smax, Cone, Displace, Ellipsoid, Field, Func, Prim, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Manifold, Result};
use std::f64::consts::TAU;
use std::sync::Arc;

/// The red-and-gold karaori pattern of a garment: roundels and lozenges raised off its surface along the normal, for the
/// part of it between lo and hi, laid out round the vertical axis through `axis`.
fn karaori<'a>(cfg: &Cfg, cloth: &'a impl Prim, axis: V3, lo: V3, hi: V3) -> impl Prim + 'a {
    const PITCH: f64 = 0.9;
    let (line, rise) = (cfg.pick(0.1, 0.2), cfg.pick(0.12, 0.15));
    let pattern = move |p: V3| {
        let a = (p[0] - axis[0]).atan2(axis[1] - p[1]) * 1.4;
        let row = (p[2] / PITCH).round_ties_even();
        let odd = modulo(row, 2.0);
        let across = a - odd * PITCH * 0.5;
        let (du, dv) = (across - (across / PITCH).round_ties_even() * PITCH, p[2] - row * PITCH);
        let m = if odd == 0.0 { (du.hypot(dv) - 0.26).abs() - line } else { du.abs() + dv.abs() - 0.26 };
        let q = (-m / 0.1).clamp(0.0, 1.0);
        cloth.at(p) - rise * q * q * (3.0 - 2.0 * q)
    };
    Func(pattern, lo, hi)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 10909;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let (_, h, r_top) = base_dims(DIAM);
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, h + 16.0), cfg.vox(0.085));
    let nz = Arc::new(Noise3::new(0.8, SEED));
    let gs = h + 0.2;

    // the sea: a low swell over the plate, out of which the crests rise
    let sea = move |p: V3| {
        let r = (p[0] * p[0] + p[1] * p[1]).sqrt();
        // thins out into the rim
        let top = h + 0.35 + 0.18 * (3.0 * p[1].atan2(p[0]) + 1.7 * r).sin() - 0.75 * ((r - (r_top - 2.8)) / 1.8).clamp(0.0, 1.0);
        (p[2] - top).max(h - 0.65 - p[2]).max(r - (r_top - 0.9))
    };

    f.add(Func(sea, v(-r_top, -r_top, h - 0.7), v(r_top, r_top, h + 0.6)), 0.0);

    // wave-washed rock
    let rock = Displace(Ellipsoid(v(0.0, 0.5, gs), v(6.5, 5.5, 2.2), M3::ID), relief(&nz, 0.3, V3::splat(1.2)), 0.35);
    f.add(&rock, 0.3);
    let z_rock = |x: f64, y: f64| {
        let q = 1.0 - (x / 6.5).powi(2) - ((y - 0.5) / 5.5).powi(2);
        gs + 2.2 * q.max(0.0).sqrt()
    };

    // Hokusai-style curling crests closing on the rock from both sides and from behind: each is a sheet that
    // rises from the sea on its back, rolls forward over a deep hollow and curls down, its lip breaking into
    // claw-like fingers of foam; the crest lines run across the line of sight, so the curls read in profile
    let prof = [
        ((1.0, 0.0), 0.4),
        ((0.8, 0.45), 0.33),
        ((0.55, 0.95), 0.27),
        ((0.25, 1.35), 0.22),
        ((-0.15, 1.55), 0.19),
        ((-0.55, 1.47), 0.17),
        ((-0.88, 1.27), 0.16),
        ((-1.02, 1.02), 0.16),
    ];
    let rmin = fp(0.58, 0.65);
    // smooth the profile and its taper
    let pp = spline(&prof.iter().copied().map(|(a, r)| v(a.0, a.1, r)).collect::<Vec<_>>(), 3);
    // ((start, end), radius at each): the crest, and the root that joins it to the sea
    let mut segs: Vec<(V3, V3, f64, f64)> =
        pp.windows(2).map(|w| (v(w[0][0], w[0][1], 0.0), v(w[1][0], w[1][1], 0.0), w[0][2], w[1][2])).collect();
    segs.push((v(1.0, 0.0, 0.0), v(0.15, 0.0, 0.0), 0.25, 0.25));
    for ((x, y), (tx, ty), l, gmax, ns) in [
        ((-8.1, -0.6), (1.0, 0.05), 2.6, 2.5, 1.0), // its right: rolling in toward the rock
        ((8.3, -1.2), (-1.0, 0.1), 2.4, 2.3, -1.0), // its left, past the sake jar
        ((-0.6, 8.4), (0.0, -1.0), 2.8, 2.5, -1.0), // behind, under the spreading mane
        ((-6.0, 6.6), (0.7, -0.7), 1.6, 1.9, 1.0),  // smaller crests between
        ((6.3, 5.8), (-0.7, -0.7), 1.5, 1.8, 1.0),
    ] {
        let (cw, tv): (V3, V3) = (v(x, y, 0.0), v(tx, ty, 0.0).unit());
        let ev = v(-tv[1], tv[0], 0.0);
        // a short length of crest, highest in the middle, its broken ends showing the curl end-on
        let size = move |w: f64| gmax * (0.78 + 0.22 * (1.0 - (w / l).powi(2)).clamp(0.0, 1.0));
        let z0 = h + 0.25;
        let to_xyz = |w: f64, u: f64, z: f64| cw + tv * (u * size(w)) + ev * w + UP * (z0 + z * size(w));
        let segs = segs.clone();
        let crest = move |p: V3| {
            let q = v(p[0], p[1], 0.0) - cw;
            let (u, w) = (q.dot(tv), q.dot(ev));
            let g = size(w);
            let at = v(-u / g, (p[2] - z0) / g, 0.0);
            let mut d = f64::INFINITY;
            for &(a, b, ra, rb) in &segs {
                let ab = b - a;
                let t = ((at - a).dot(ab) / ab.dot(ab)).clamp(0.0, 1.0);
                let streaks = 0.05 * (5.5 * w + 3.0 * at[1]).sin();
                d = d.min(g * (at - a - ab * t).len() - ((ra + (rb - ra) * t) * g).max(rmin) - streaks);
            }
            smax(d, w.abs() - l, 0.2)
        };
        let reach = V3(tv.0.map(f64::abs)) * (gmax * 1.6) + V3(ev.0.map(f64::abs)) * l;
        let (lo, hi) = (cw - reach - v(0.6, 0.6, 0.0), cw + reach + v(0.6, 0.6, 0.0));
        f.add(Func(crest, lo + UP * (h - 0.7), hi + UP * (h + 0.5 + 1.9 * gmax)), 0.25);
        // claw-like foam fingers hanging from the lip (u is negated: the crest travels along +tdir)
        let nfing = (2.0 * (l - 0.55) / fp(0.95, 1.2)) as usize + 1;
        for i in 0..nfing {
            // clear of the broken ends
            let w = -(l - 0.55) + 2.0 * (l - 0.55) * (i as f64 + 0.5) / nfing as f64;

            let jit = 0.08 * (7.0 * i as f64 + x).sin();
            let finger = [
                to_xyz(w, 1.02, 1.02),
                to_xyz(w + jit, 1.12, 0.82),
                to_xyz(w + 2.0 * jit, 1.06, 0.67),
                to_xyz(w + 2.0 * jit, 0.9, 0.64),
            ];
            f.add(Tube::new(&finger, &[fp(0.4, 0.5), fp(0.39, 0.5), fp(0.38, 0.48), fp(0.37, 0.45)], false), 0.2);
            // shorter claws between, from higher on the lip
            if i % 2 != 0 && gmax > 2.0 && (w + 0.47).abs() < (l - 0.55) && !cfg.fdm {
                let claw = [to_xyz(w + 0.47, 0.9, 1.3), to_xyz(w + 0.47, 1.08, 1.15), to_xyz(w + 0.47, 1.13, 0.96)];
                f.add(Tube::new(&claw, &[0.38, 0.37, 0.36], false), 0.2);
            }
        }
        // beads of spray flung off the crest
        for i in [-0.4, 0.0, 0.4] {
            f.add(Sphere(to_xyz(ns * l * i, 0.45, 1.72), fp(0.32, 0.5)), 0.1);
        }
    }
    let ts = gs + 2.0;
    let c = v(-0.8, 0.0, 0.0);

    // the shojo dancing: bare, shaggy ape-like legs with long gripping feet
    let nf = Noise3::new(0.22, SEED + 7);
    // coarse fur, streaked along the limb
    let fur = |p: V3| fp(0.12, 0.08) * nf.at(v(p[0] * 1.0, p[1] * 1.0, p[2] * 0.35));
    for (sx, dy, lift) in [(-1.0, -0.5, 0.0), (1.0, 0.6, 1.0)] {
        let ft = v(c[0] + sx * 0.9, c[1] + dy, ts + lift);
        let kn = v(c[0] + sx * 1.25, c[1] + dy - 0.7, ts + 2.2 + lift * 0.5);
        let hp = v(c[0] + sx * 0.6, c[1] + 0.2, ts + 4.2);
        f.add(Displace(Tube::new(&[hp, kn, ft + v(0.0, 0.0, 0.3)], &[0.6, 0.47, 0.4], false), &fur, 0.15), 0.2);
        f.add(Ellipsoid(ft + v(0.0, -0.5, 0.15), v(0.5, 1.0, 0.3), M3::ID), 0.08);
        // splayed great toe
        f.add(Ellipsoid(ft + v(sx * -0.35, -0.9, 0.12), v(0.22, 0.4, 0.2), M3::ID), 0.05);
    }
    let dr = Dress {
        c: v(c[0], c[1], ts + 3.4),
        rx: 1.4,
        ry: 1.2,
        z_top: ts + 6.8,
        z_bot: ts + 3.4,
        flare: 0.25,
        folds: (0.2, 9.0),
        hem_amp: 0.2,
        bead: 0.3,
        back_bulge: 0.0,
    };
    // short kimono
    f.add(&dr, 0.2);
    let (dlo, dhi) = dr.bbox();
    f.add(karaori(cfg, &dr, c, v(dlo[0], dlo[1], ts + 3.85), dhi - v(0.0, 0.0, 0.5)), 0.0);
    let tc = v(c[0], c[1], ts + 7.3);
    let torso = Ellipsoid(tc, v(1.3, 1.0, 1.4), M3::ID);
    f.add(&torso, 0.5);
    f.add(karaori(cfg, &torso, c, tc - v(1.5, 1.2, 1.2), tc + v(1.5, 1.2, 0.6)), 0.0);
    // obi
    f.add(Ring(v(c[0], c[1], ts + 6.6), UP, 1.3, 0.35), 0.2);
    for sx in [-1.0, 1.0] {
        // collar
        f.add(even(&[tc + v(sx * 0.6, -0.8, 1.0), tc + v(-sx * 0.2, -1.0, -0.4)], 0.22), 0.08);
    }
    // long ape arms in wide sleeves: the right lifts a ladle to the corner of the mouth, the left fans high
    let hc = tc + v(0.0, -0.3, 2.4);
    let sh_r = tc + v(-1.3, 0.0, 0.8);
    let el_r = sh_r + v(-1.5, -0.7, -0.9);
    let hd_r = hc + v(-1.65, -0.75, -0.95);
    let sh_l = tc + v(1.3, 0.0, 0.8);
    let el_l = sh_l + v(1.7, -0.3, -0.3);
    let hd_l = el_l + v(0.7, -0.4, 2.0);
    for (sh, el, hd, sx) in [(sh_r, el_r, hd_r, -1.0), (sh_l, el_l, hd_l, 1.0)] {
        f.add(Tube::new(&[sh, el], &[0.6, 0.55], false), 0.2);
        let (sa, sb) = (el + v(0.0, 0.1, -0.1), el + v(sx * 0.1, 0.45, -1.7));
        // wide sleeve hanging from the elbow
        f.add(Cone(sa, sb, 0.6, 0.85), 0.25);
        // gold sleeve hem band
        f.add(Ring(sb + (sb - sa).unit() * 0.05, (sb - sa).unit(), 0.78, 0.14), 0.05);
        let sc = (sa + sb) * 0.5 + v(sx * 0.72, 0.0, 0.0);
        // a gold roundel on the sleeve
        f.add(Ring(sc, v(1.0, 0.0, 0.0), 0.3, 0.1), 0.03);
        // long, shaggy forearm
        f.add(Displace(Tube::new(&[el, hd], &[cfg.pick(0.38, 0.52), cfg.pick(0.32, 0.5)], false), &fur, 0.15), 0.1);
        // big hand
        f.add(Ellipsoid(hd, v(0.42, 0.4, 0.5), M3::ID), 0.08);
    }
    let cup = hc + v(-0.85, -1.2, -0.6);
    let hdir = (hd_r - cup).unit();
    // long ladle handle through the fist
    f.add(even(&[cup + hdir * 0.3, hd_r, hd_r + hdir * 1.4], fp(0.3, 0.5)), 0.03);
    // ladle bowl at the mouth corner
    f.add(Sphere(cup, 0.45), 0.03);
    // tipped toward the lips
    f.sub(Sphere(cup + v(0.25, -0.12, 0.3), 0.34), 0.02);
    let fan = hd_l + v(0.1, -0.2, 0.3);
    // open fan
    f.add(
        Func(
            |p: V3| {
                ((p[1] - fan[1]).abs() - 0.36)
                    .max(((p[0] - fan[0]).powi(2) + (p[2] - fan[2]).powi(2)).sqrt() - 1.6)
                    .max((-(p[2] - fan[2])).max((p[0] - fan[0]).atan2(p[2] - fan[2]).abs() - 0.85))
            },
            fan - v(1.8, 0.5, 0.2),
            fan + v(1.8, 0.5, 1.8),
        ),
        0.03,
    );
    // head: round face with an ape's heavy brow and muzzle, a broad open smile, rosy cheeks
    f.add(even(&[tc + v(0.0, 0.0, 1.2), hc + v(0.0, 0.2, -0.8)], 0.45), 0.2);
    f.add(Ellipsoid(hc, v(1.05, 1.0, 1.15), M3::ID), 0.2);
    // heavy brow ridge
    f.add(even(&[hc + v(-0.6, -0.72, 0.5), hc + v(0.0, -0.88, 0.54), hc + v(0.6, -0.72, 0.5)], 0.28), 0.12);
    // muzzle
    f.add(Ellipsoid(hc + v(0.0, -0.8, -0.35), v(0.62, 0.38, 0.42), M3::ID), 0.15);
    for sx in [-1.0, 1.0] {
        // laughing eyes under the brow
        f.sub(
            even(&[hc + v(sx * 0.2, -0.95, 0.1), hc + v(sx * 0.37, -1.0, 0.17), hc + v(sx * 0.54, -0.93, 0.1)], rf(0.09)),
            0.01,
        );
        // rosy cheeks
        f.add(Sphere(hc + v(sx * 0.58, -0.78, -0.15), 0.28), 0.1);
    }
    // flat nose
    f.add(Sphere(hc + v(0.0, -1.08, -0.05), 0.2), 0.05);
    // broad smile
    f.sub(
        even(
            &[
                hc + v(-0.46, -1.02, -0.22),
                hc + v(-0.25, -1.14, -0.44),
                hc + v(0.0, -1.18, -0.52),
                hc + v(0.25, -1.14, -0.44),
                hc + v(0.46, -1.02, -0.22),
            ],
            rf(0.11),
        ),
        0.03,
    );
    // furred rim round the face
    for i in 0..18 {
        let a = TAU * i as f64 / 18.0;
        let p = hc + v(0.98 * a.sin(), -0.45, 1.05 * a.cos());
        let dvec = v(a.sin(), -0.35, a.cos() - 0.2).unit();
        f.add(Cone(p, p + dvec * 0.5, 0.34, fp(0.27, 0.4)), 0.08);
    }
    // flowing, wind-swept mane: locks of three merged strands lift off the head, billow back and spread over the rock
    f.add(Ellipsoid(hc + v(0.0, 0.25, 0.4), v(1.15, 1.0, 0.85), M3::ID), 0.15);
    // the mane parts into three great wind-swept tresses that stream back and out to its right and pool on the rock
    let mut j = 0;
    for bc in [-118.0_f64, -62.0, -8.0] {
        let ec = v(bc.to_radians().sin(), bc.to_radians().cos(), 0.0);
        for m in 0..3 {
            let a = (-115.0 + 230.0 * j as f64 / 8.0).to_radians();
            let d = v(a.sin(), a.cos(), 0.0);
            let p0 = hc + d * 0.85 + v(0.0, 0.15, 0.35);
            let b = (bc + (m as f64 - 1.0) * 15.0).to_radians();
            let eb = v(b.sin(), b.cos(), 0.0);
            let re = 3.9 + 0.7 * (2.3 * j as f64).sin();
            let (ex, ey) = (c[0] + re * eb[0], c[1] + 0.8 + re * eb[1]);
            let end = v(ex, ey, z_rock(ex, ey) - 0.3);
            let p1 = p0 + d * 0.4 + v(0.0, 0.5, -0.3);
            // flung out on the wind
            let p2 = hc + ec * 1.8 + eb * 0.3 + v(-0.4, 0.9, -1.4 - 0.3 * m as f64);
            let mut p3 = v(c[0] + 0.6 * re * ec[0] + 0.25 * eb[0], c[1] + 0.8 + 0.6 * re * ec[1] + 0.25 * eb[1], 0.0);
            p3[2] = z_rock(p3[0], p3[1]) + 1.5 + 0.3 * (2.1 * j as f64).cos();
            let sd = eb.cross(UP).unit();
            let mut tip = end + eb * 0.8 + sd * 0.6 * (if j % 2 != 0 { 1.0 } else { -1.0 });
            tip[2] = z_rock(tip[0], tip[1]) - 0.15;
            let qs = spline(&[p0, p1, p2, p3, end, tip], 4);
            let side = (end - p0).cross(UP).unit();
            // a broad, flattened tress
            for (o, rr) in [(-0.55, 0.3), (-0.18, 0.32), (0.18, 0.32), (0.55, 0.3)] {
                let qo = qs
                    .iter()
                    .copied()
                    .enumerate()
                    .map(|(k, q)| q + side * o * (0.5 + 0.9 * k as f64 / qs.len() as f64))
                    .collect::<Vec<_>>();
                f.add(taper(&qo, rr, fp(0.3, 0.45)), 0.12);
            }
            // bed the tress into the rock (no trapped voids)
            let qb = qs[qs.len() / 2..].to_vec().iter().copied().map(|q| q - v(0.0, 0.0, 0.3)).collect::<Vec<_>>();
            f.add(even(&qb, fp(0.35, 0.6)), 0.1);
            j += 1;
        }
    }
    let head_top = hc[2] + 1.3 - h;

    // the big glazed sake jar
    let jc = v(3.6, 2.6, ts - 0.3);
    f.add(Ellipsoid(jc + v(0.0, 0.0, 2.0), v(1.9, 1.9, 2.2), M3::ID), 0.1);
    // neck
    f.add(
        Func(
            |p: V3| {
                (((p[0] - jc[0]).powi(2) + (p[1] - jc[1]).powi(2)).sqrt() - 0.9)
                    .max((p[2] - (jc[2] + 4.8)).max(jc[2] + 3.6 - p[2]))
            },
            jc + v(-1.0, -1.0, 3.5),
            jc + v(1.0, 1.0, 4.9),
        ),
        0.2,
    );
    // rope tie
    f.add(Ring(jc + v(0.0, 0.0, 4.2), UP, 0.95, 0.22), 0.05);
    // lid
    f.add(Ellipsoid(jc + v(0.0, 0.0, 4.95), v(1.1, 1.1, 0.35), M3::ID), 0.05);

    // clip to the base
    if cfg.fdm {
        f.map(|_, d| d - 0.2);
    }
    f.floor(h - 0.6);
    f.within(r_top - 0.3);
    let m = f.to_solid()?;
    let parts: Vec<_> = m.decompose().into_iter().filter(|p| p.volume() > 1.0).collect();
    let m = Manifold::batch_union(&parts);
    let base = textured_base(DIAM, Style::Rocky, SEED, cfg)?;
    figure(base.union(&m), &[("head_top", head_top)])
}

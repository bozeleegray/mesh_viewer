//! Bakezori, Small, 25 mm base: the haunted straw sandal of Japanese folklore, one of the tsukumogami. A
//! zori thrown away carelessly comes to life after many years, grows a single eye, a mouth and thin arms and
//! legs, and runs about the house at night singing that it has three eyes and two teeth. Here it stands on end
//! on its two thin legs on the boards of a veranda, its woven sole as its body, one big eye between the
//! straps of its thong, its mouth open in song with its tongue out, one arm waving and the other on its hip.
//! A worn-out geta lies on the boards beside it.
use crate::bases::{base_dims, Style};
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::common::{flat_ellipse, on_base};
use crate::kits::undead::{even, spline};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{rod, Cone, Cuboid, Displace, Ellipsoid, Field, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 3307;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let (_, h, r_top) = base_dims(DIAM);
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, h + 18.0), cfg.vox(0.07));
    let nz = Noise3::new(0.4, SEED);
    let g = h + 0.2;
    // sole half width, half length, half thickness
    let (a1, b, ts) = (3.0, 6.0, fp(0.8, 1.05));
    let sc = v(0.0, 0.0, g + 4.0 + b);
    // leaning back a touch, head cocked
    let rb = rot(-6.0, 0.0, 4.0);
    let (us, v1, ns) = (rb * v(1.0, 0.0, 0.0), rb * UP, rb * v(0.0, -1.0, 0.0));
    // sole coordinates: across, along (up), out of the face
    let ss = |u: f64, vs: f64, w: f64| sc + us * u + v1 * vs + ns * w;
    let straw = |p: V3| 0.05 * nz.at(p);

    // the woven sole, standing on end
    f.add(Displace(flat_ellipse(sc, us, v1, ns, a1, b, ts), &straw, 0.06), 0.1);
    let gr = fp(0.14, 0.6);
    // FDM: shallow, wide grooves (a wide tube set mostly above the face)
    let go = fp(0.02, 0.42);
    // herringbone plait: chevron grooves on the face and the back
    for j in -9..10 {
        let vs = j as f64 * fp(0.6, 1.3);
        let w = a1 * (1.0 - (vs / b).powi(2)).max(0.0).sqrt() - fp(0.5, 0.95);
        if w <= 0.2 || vs.abs() > (b - 0.4) {
            continue;
        }
        for side in [1.0, -1.0] {
            for sgn in [-1.0, 1.0] {
                f.sub(rod(ss(sgn * w, vs, side * (ts + go)), ss(0.0, vs + 0.45, side * (ts + go)), gr), 0.03);
            }
        }
        // the spine where the plaits meet
        if j % 2 == 0 {
            for side in [1.0, -1.0] {
                f.sub(rod(ss(0.0, vs - 0.2, side * (ts + go)), ss(0.0, vs + 0.65, side * (ts + go)), gr), 0.03);
            }
        }
    }
    // worn, frayed patch at the heel: a hollow scuffed into the face and loose straws sticking out
    f.sub(Ellipsoid(ss(0.3, -b + 1.6, ts + 0.25), v(1.6, 0.35, 1.1), M3([us, ns, v1])), 0.25);
    let mut rngf = Rng::new(SEED + 4);
    for t in linspace(235.0_f64.to_radians(), 305.0_f64.to_radians(), 7) {
        let p0 = ss(a1 * t.cos() * 0.92, b * t.sin() * 0.92, rngf.uniform(-0.3, 0.3));
        let out = (us * t.cos() * b + v1 * t.sin() * a1).unit();
        f.add(Cone(p0, p0 + out * rngf.uniform(0.7, 1.1) + ns * rngf.uniform(-0.3, 0.3), rf(0.17), rf(0.12)), 0.05);
    }
    let rim = linspace(0.0, TAU, 49).map(|t| ss(a1 * t.cos(), b * t.sin(), 0.0)).collect::<Vec<_>>();
    // plaited rim (FDM: as thick as the sole)
    f.add(even(&rim, fp(0.48, 1.12)), 0.1);
    for (i, p) in (rim[..rim.len() - 1].to_vec().iter().copied()).enumerate() {
        if i % 2 == 0 && !cfg.fdm {
            // twists of the plait
            f.add(Sphere(p + ns * 0.2 * (if i % 4 == 0 { 1.0 } else { -1.0 }), 0.38), 0.06);
        }
    }

    // thong post near the top and two cloth straps in a V
    let post = ss(0.0, 4.1, ts + 0.45);
    f.add(Sphere(post, 0.6), 0.1);
    // twisted-cloth straps: two strands wound round each other
    for sx in [-1.0, 1.0] {
        let a = ss(sx * (a1 - 0.15), 0.0, ts + 0.1);
        let qs = spline(&[post, ss(sx * 1.85, 2.9, ts + 0.8), a], 8);
        let sr = fp(0.3, 0.42);
        // FDM: one round strap; the twisted strands leave creases under the 1.0 mm minimum
        if cfg.fdm {
            f.add(even(&qs, 0.5), 0.1);
            continue;
        }
        for ph in [0.0, PI] {
            let mut pts = Vec::new();
            for (i, q) in qs.iter().copied().enumerate() {
                let t = i as f64 / (qs.len() as f64 - 1.0);
                let tg = (qs[(i + 1).min(qs.len() - 1)] - qs[i.saturating_sub(1)]).unit();
                let e1 = tg.cross(ns).unit();
                let e2 = tg.cross(e1);
                let ang = ph + t * 7.0 * PI;
                pts.push(q + (e1 * ang.cos() + e2 * ang.sin()) * 0.2);
            }
            f.add(even(&pts, sr), 0.08);
        }
    }
    for (q, r) in [
        (post + ns * 0.35 + v1 * 0.15, 0.45),
        (post + ns * 0.3 - us * 0.4 - v1 * 0.25, 0.35),
        (post + ns * 0.3 + us * 0.4 - v1 * 0.25, 0.35),
    ] {
        // the knot at the post
        f.add(Sphere(q, r), 0.1);
    }
    // its loose ends
    for sx in [-1.0, 1.0] {
        f.add(
            Cone(post + ns * 0.3 + us * sx * 0.3 + v1 * 0.3, post + ns * 0.55 + us * sx * 0.9 + v1 * 1.0, rf(0.28), rf(0.22)),
            0.06,
        );
    }

    // one big eye between the straps
    let ec = ss(0.0, 1.25, ts);
    // socket in the straw
    f.sub(Ellipsoid(ec, v(1.75, 1.0, 1.45), rb), 0.15);
    // the big eye, a third of the sole's width, bulging
    f.add(Sphere(ec + ns * 0.1, 1.42), 0.05);
    // iris
    f.add(Sphere(ec + ns * 1.05 + v1 * -0.12 + us * 0.2, 0.72), 0.04);
    // pupil (FDM: a shallower dimple)
    f.sub(Sphere(ec + ns * fp(1.62, 1.8) + v1 * -0.14 + us * 0.23, 0.36), 0.03);
    // upper lid
    f.add(Ellipsoid(ec + v1 * 1.15 + ns * 0.55, v(1.75, fp(0.42, 0.52), 0.5), rb), 0.1);

    // the singing mouth with two teeth and a tongue
    let mc = ss(0.0, -2.2, ts + 0.1);
    f.sub(Ellipsoid(mc, v(1.6, fp(0.9, 0.7), 1.0), rb), 0.15);
    for sx in [-1.0, 1.0] {
        // two big square front teeth, hanging from the upper lip
        f.add(Cuboid(mc + us * sx * 0.5 + v1 * 0.78 - ns * 0.05, v(0.42, fp(0.32, 0.46), 0.55), 0.08, rb), 0.04);
    }
    // root of the tongue: without it the tongue only grazes the back of the mouth and prints as a loose part
    f.add(rod(mc - ns * 0.3 - v1 * 0.4, mc - ns * 0.9 - v1 * 0.4, 0.3), 0.0);
    let t1 = spline(&[mc - ns * 0.3 - v1 * 0.4, mc + ns * 0.6 - v1 * 0.85, mc + ns * 1.1 - v1 * 1.6 + us * 0.2], 3);
    for i in 0..(t1.len() - 1) {
        let d = (t1[i + 1] - t1[i]).unit();
        f.add(
            flat_ellipse(
                (t1[i] + t1[i + 1]) / 2.0,
                us,
                d,
                us.cross(d).unit(),
                0.62 - 0.05 * i as f64,
                (t1[i + 1] - t1[i]).len() * 0.7 + 0.2,
                fp(0.3, 0.5),
            ),
            0.1,
        );
    }
    let head_top = rim.iter().copied().map(|r| r[2]).fold(f64::MIN, f64::max) + 0.5 - h;

    // thin, wiry, hairy legs in a dance: the left heel up on its toes, the right foot flat
    for (sx, kn, an, toe_dir, heel_up) in [
        (-1.0, v(-2.3, -1.2, g + 2.6), v(-2.0, -0.9, g + 1.55), -15.0, true),
        (1.0, v(2.1, -0.5, g + 2.6), v(2.2, 0.1, g + 1.1), 20.0, false),
    ] {
        let hip = ss(sx * 1.4, -b + 0.4, 0.0);
        let qs = spline(&[hip, kn, an], 3);
        f.add(Tube::new(&qs, &[0.48, 0.45, 0.42, 0.45, 0.42, 0.4, 0.4].map(|r| r + fp(0.0, 0.1)), false), 0.15);
        // knobbly knee
        f.add(Sphere(kn, 0.55), 0.1);
        let sd = (an - kn).unit();
        // wiry hairs bristling off the shin, swept down (resin)
        for i in 0..(if !cfg.fdm { 5 } else { 0 }) {
            let q = kn + (an - kn) * (0.2 + 0.15 * i as f64);
            let a = i as f64 * 2.4 + sx;
            let d = (v(a.cos(), a.sin(), 0.0) + sd * 0.6).unit();
            f.add(Cone(q + d * 0.3, q + d * 0.8, rf(0.16), rf(0.12)), 0.04);
        }
        // on tiptoe: the foot pitched steeply down, the toes on the boards
        let c0 = if heel_up {
            let fc = v(an[0], an[1] - 0.45, g + 1.0);
            f.add(Ellipsoid(fc, v(0.6, 0.9, 0.42), rot(48.0, 0.0, 0.0)), 0.25);
            let mut c0 = fc + v(0.0, -0.67, -0.74) * 0.85;
            c0[2] = g + 0.35;
            c0
        } else {
            // foot
            f.add(Ellipsoid(v(an[0], an[1] - 0.35, g + 0.45), v(0.65, 0.9, 0.42), M3::ID), 0.25);
            let c0 = v(an[0], an[1] - 0.5, g + 0.35);
            c0
        };
        for a in [-30.0_f64, 0.0, 30.0] {
            let r = (a + toe_dir).to_radians();
            let d = v(r.sin(), -r.cos(), 0.0);
            f.add(Cone(c0 + d * 0.3, c0 + d * 1.25, fp(0.3, 0.48), fp(0.27, 0.45)), 0.08);
        }
    }

    // thin arms: the right one waving high, the left one on its hip
    let sh = ss(-a1 + 0.1, 0.4, 0.0);
    let el = sh + v(-1.9, -0.6, 1.2);
    let hd = el + v(-0.2, -0.4, 2.3);
    f.add(
        Tube::new(&spline(&[sh, el, hd], 3), &[0.42, 0.4, 0.38, 0.38, 0.36, 0.35, 0.35].map(|r| r + fp(0.0, 0.12)), false),
        0.12,
    );
    f.add(Sphere(el, 0.45), 0.08);
    for a in [-30.0_f64, 0.0, 30.0] {
        let r = a.to_radians();
        f.add(Cone(hd, hd + v(r.sin() * 0.95, -0.1, r.cos() * 0.95), fp(0.3, 0.5), fp(0.27, 0.45)), 0.08);
    }
    let head_top = (head_top + h).max(hd[2] + 1.2) - h;
    let sh = ss(a1 - 0.1, -0.6, 0.0);
    let el = sh + v(1.8, -0.3, -1.3);
    let hd = ss(a1 + 0.3, -2.6, 0.2);
    f.add(
        Tube::new(&spline(&[sh, el, hd], 3), &[0.42, 0.4, 0.38, 0.38, 0.36, 0.35, 0.35].map(|r| r + fp(0.0, 0.12)), false),
        0.12,
    );
    f.add(Sphere(el, 0.45), 0.08);
    // fist on its hip
    f.add(Ellipsoid(hd, v(0.5, 0.45, 0.55), M3::ID), 0.12);

    // a worn-out geta on the boards
    let gc = v(5.6, 4.6, g);
    let rg = rot(0.0, 0.0, 40.0);
    // FDM: the geta stands taller, so the slot under its board is not a sliver
    let gz = fp(0.0, 0.45);
    f.add(Displace(Cuboid(gc + v(0.0, 0.0, 1.0 + gz), v(1.3, 2.8, fp(0.32, 0.5)), 0.15, rg), &straw, 0.06), 0.1);
    for ty in [-0.95, 1.5] {
        f.add(Cuboid(gc + rg * v(0.0, ty, 0.4 + gz / 2.0), v(1.2, fp(0.35, 0.5), 0.42 + gz / 2.0), 0.08, rg), 0.05);
    }
    if !cfg.fdm {
        // crack
        f.sub(Cuboid(gc + rg * v(0.3, 0.4, 1.35), v(0.06, 1.6, 0.25), 0.0, rg * rot(0.0, 0.0, 12.0)), 0.03);
    }
    if !cfg.fdm {
        // hollow worn by the foot
        f.sub(Ellipsoid(gc + rg * v(0.0, 0.2, 1.42), v(0.85, 2.0, 0.16), rg), 0.2);
    }
    // FDM: the front hole only. Thong holes, clear of the teeth and the edges
    for (hx, hy) in if !cfg.fdm { vec![(0.0, -1.95), (-0.6, 0.05), (0.6, 0.05)] } else { vec![(0.0, -1.95)] } {
        let hq = gc + rg * v(hx, hy, 1.0 + gz);
        f.sub(rod(hq - v(0.0, 0.0, 0.9), hq + v(0.0, 0.0, 0.7), fp(0.3, 0.4)), 0.03);
    }
    // broken thong
    f.add(
        even(
            &spline(&[gc + rg * v(0.0, -1.8, 1.4 + gz), gc + rg * v(0.7, -1.0, 1.75 + gz), gc + rg * v(1.0, 0.3, 1.4 + gz)], 3),
            rf(0.26),
        ),
        0.05,
    );
    figure(on_base(cfg, f, DIAM, Style::Flagstone, SEED)?, &[("head_top", head_top)])
}

//! Kiyohime, Large, 50 mm base: the serpent-demon of the Dojoji legend. Spurned by the monk Anchin, the girl Kiyohime
//! pursued him, swam a river and turned into a great serpent; Anchin hid under the temple bell of Dojo-ji, and she
//! coiled round the bell and burned him alive inside it with her fury. A great bronze temple bell lies on the temple
//! flagstones, its hanging dragon-loop on top; the serpent's coils wrap round it three times, and from the top rises
//! her upper body with a hannya face: horns, a wide fanged mouth, wild hair and a kimono torn into scales.
use crate::bases::{base_dims, Style};
use crate::geom::{linspace, modulo, rot, v, M3, UP, V3};
use crate::kits::common::on_base;
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Displace, Ellipsoid, Field, Func, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;

const DIAM: f64 = 50.0;
const SEED: u64 = 7007;

/// A flat, flickering tongue of flame from root along out: a sheet that swells above its root, sways side to side and tapers to a point.
fn flame(cfg: &Cfg, f: &mut Field, root: V3, out: V3, length: f64, r0: f64, rng: &mut Rng) {
    let a = out.unit();
    let side = (a.cross(v(0.0, 1.0, 0.0)) + v(1e-6, 0.0, 0.0)).unit();
    let ph = rng.uniform(0.0, 6.0);
    let pts = [
        &[root][..],
        &[0.25f64, 0.5, 0.75, 1.0]
            .into_iter()
            .map(|t| root + a * length * t + side * (ph + 3.5 * t).sin() * 0.32 * length * t)
            .collect::<Vec<_>>()[..],
    ]
    .concat();
    let q = spline(&pts, 3);
    let n = q.len();
    let th = cfg.pick(0.32, 0.47);
    for i in 0..(n - 1) {
        let t = i as f64 / (n as f64 - 2.0);
        let tg = (q[i + 1] - q[i]).unit();
        let mut pw = (v(0.0, 1.0, 0.0).cross(tg) + v(0.0, 1e-6, 0.0)).unit();
        if pw.dot(tg).abs() > 0.9 {
            pw = v(1.0, 0.0, 0.0).cross(tg).unit();
        }
        let nn = tg.cross(pw);
        let w = th.max(r0 * 1.5 * (1.0 - t).powf(0.8) * (0.8 + 0.2 * (PI * (t * 1.8).min(1.0)).sin()));
        let seg = (q[i + 1] - q[i]).len();
        f.add(Ellipsoid((q[i] + q[i + 1]) / 2.0, v(w, th, seg * 0.75 + th), M3([pw, nn, tg])), if i == 0 { 0.3 } else { 0.12 });
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, r_top) = base_dims(DIAM);
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, h + 34.0), cfg.vox(0.125));
    let nz = Noise3::new(0.7, SEED);
    let mut rng = Rng::new(SEED);
    let g = h + 0.3;
    // the bronze bell
    let bc = [0.0, 2.0];
    let bh: f64 = 17.0; // bell height
    let bell_r = |z: f64| {
        let t = ((z - g) / bh).clamp(0.0, 1.0);
        8.2 - 2.2 * t.powf(0.6) - 0.6 * (-((t - 0.04) / 0.04).powi(2)).exp() * 0.0 // slight flare at the lip
    };
    let bell = Func(
        |p: V3| (((p[0] - bc[0]).powi(2) + (p[1] - bc[1]).powi(2)).sqrt() - bell_r(p[2])).max((g - p[2]).max(p[2] - (g + bh))),
        v(bc[0] - 9.0, bc[1] - 9.0, g - 0.5),
        v(bc[0] + 9.0, bc[1] + 9.0, g + bh + 0.5),
    );
    f.add(bell, 0.2);
    let top = v(bc[0], bc[1], g + bh);
    f.add(Ellipsoid(top, v(6.0, 6.0, 3.0), M3::ID), 0.8); // rounded crown
    f.add(Ring(top + v(0.0, 0.0, 3.4), v(1.0, 0.0, 0.0), 1.6, 0.6), 0.3); // dragon-head hanging loop
    for sx in [-1.0, 1.0] {
        f.add(Ellipsoid(top + v(sx * 1.4, 0.0, 2.6), v(1.0, 0.8, 0.9), M3::ID), 0.3); // its two dragon heads
    }
    for z in [g + 1.2, g + 6.0, g + 12.0] {
        f.add(Ring(v(bc[0], bc[1], z), UP, bell_r(z) + 0.1, 0.4), 0.15); // raised bands
    }
    for k in 0..4 {
        // boss panels between the upper bands
        let a0 = k as f64 * PI / 2.0 + PI / 4.0;
        for i in 0..3 {
            for j in 0..3 {
                let z = g + 12.8 + 1.0 * j as f64;
                let a = a0 + (i as f64 - 1.0) * 0.16;
                let rr = bell_r(z);
                f.add(Sphere(v(bc[0] + rr * a.cos(), bc[1] + rr * a.sin(), z), 0.42), 0.08);
            }
        }
    }
    for a in [-130f64, -50.0].map(f64::to_radians) {
        // striking pads (lotus)
        let rr = bell_r(g + 4.0);
        let p = v(bc[0] + rr * a.cos(), bc[1] + rr * a.sin(), g + 4.0);
        f.add(Ring(p, v(a.cos(), a.sin(), 0.0).unit(), 1.0, 0.3), 0.1);
    }
    // the serpent body: two loose turns round the bell, gaps between them so its bands and bosses show
    let (nt, z0, zr) = (2.0, g + 1.6, 10.6);
    let hz = |t: f64| z0 + t * zr;
    let hr = |t: f64| bell_r(hz(t)) + 1.75;
    let mut pts = Vec::new();
    for t in linspace(0.0, 1.0, 56) {
        let aa = -PI / 2.0 + t * nt * 2.0 * PI;
        pts.push(v(bc[0] + hr(t) * aa.cos(), bc[1] + hr(t) * aa.sin(), hz(t)));
    }
    let tail = [
        v(bc[0] - 5.0, bc[1] - 15.5, g + 0.5),
        v(bc[0] - 3.4, bc[1] - 13.0, g + 0.8),
        v(bc[0] - 1.2, bc[1] - 11.2, g + 1.2),
        pts[0] + v(0.0, -0.5, -0.2),
    ];
    let mut tl = spline(&tail, 5);
    tl.pop();
    let body = [&tl[..], &pts[..]].concat();
    let nb = body.len();
    let ntl = tl.len();
    let rad = (0..nb).map(|i| cfg.pick(0.32, 0.5).max(1.8 * (i as f64 / (ntl as f64 + 6.0)).powf(0.8).min(1.0))).collect::<Vec<_>>(); // tapering to a fine tail
    let rt = 1.8;
    let scales = |p: V3| {
        // overlapping scale rows on the coils, transverse belly plates on the inner underside
        let th = (p[1] - bc[1]).atan2(p[0] - bc[0]);
        let rho = ((p[0] - bc[0]).powi(2) + (p[1] - bc[1]).powi(2)).sqrt();
        let (mut best_t, mut best_dz) = (f64::NAN, f64::INFINITY);
        for k in 0..3 {
            let t = (th + PI / 2.0 + 2.0 * PI * k as f64) / (nt * 2.0 * PI);
            let dz = (p[2] - (z0 + t * zr)).abs();
            if dz < best_dz {
                (best_t, best_dz) = (t, dz);
            }
        }
        let t = best_t.clamp(0.0, 1.0);
        let zc = z0 + t * zr;
        let rc = bell_r(zc) + 1.75;
        let phi = (p[2] - zc).atan2(rho - rc);
        let s = t * 95.0;
        let vv = phi * rt / 0.85;
        let u = s / 0.95 + 0.5 * modulo(vv.floor(), 2.0);
        let (fu, fv) = (u - u.floor(), vv - vv.floor());
        let scale_h = 0.2 * fu.powf(0.8) * (1.0 - (2.0 * fv - 1.0).powi(2)).sqrt();
        let belly = ((-(phi + 0.6).cos() - 0.35) * 3.0).clamp(0.0, 1.0); // inner, lower side
        let fs = s / 0.75 - (s / 0.75).floor();
        let plate_h = 0.2 * fs.powf(0.6);
        let on = (rho - rc).abs() < 2.6 && (p[2] - zc).abs() < 2.6 && best_t > -0.02 && best_t < 1.02;
        if on { -(scale_h * (1.0 - belly) + plate_h * belly) } else { 0.0 }
    };
    f.add(Displace(Tube::new(&body, &rad, false), scales, 0.22), 0.3);
    // flames of her fury rising off the coils and the hot bell
    for j in 0..10 {
        let t = 0.06 + 0.095 * j as f64;
        let i = ntl + (t * (pts.len() as f64 - 1.0)) as usize;
        let p = body[i];
        let out = v(p[0] - bc[0], p[1] - bc[1], 0.0).unit();
        if t > 0.5 {
            // the upper coil: tall tongues straight up
            flame(
                cfg,
                &mut f,
                p + v(0.0, 0.0, rad[i] * 0.7) + out * 0.3,
                v(0.0, 0.0, 1.0) + out * 0.35,
                rng.uniform(3.4, 4.6),
                1.05,
                &mut rng,
            );
            flame(
                cfg,
                &mut f,
                p + v(0.0, 0.0, rad[i] * 0.7) - out * 0.4,
                v(0.0, 0.0, 1.0) - out * 0.2,
                rng.uniform(2.0, 2.8),
                0.75,
                &mut rng,
            ); // a lesser tongue beside it
        } else {
            // the lower coil: tongues leaning out, clear of the coil above
            flame(
                cfg,
                &mut f,
                p + out * rad[i] * 0.8 + v(0.0, 0.0, 0.5),
                out * 1.0 + v(0.0, 0.0, 0.75),
                rng.uniform(2.2, 3.0),
                0.9,
                &mut rng,
            );
        }
    }
    for j in 0..6 {
        // flames licking off the bell's shoulder between the coils
        let aa = j as f64 * 2.0 * PI / 6.0 + 0.5;
        let z = g + 13.5;
        let rr_ = bell_r(z);
        let p = v(bc[0] + rr_ * aa.cos(), bc[1] + rr_ * aa.sin(), z);
        flame(cfg, &mut f, p, v(aa.cos() * 0.5, aa.sin() * 0.5, 1.0), rng.uniform(3.0, 3.8), 0.95, &mut rng);
    }
    // the woman rising from the crown: torn kimono with folds, tatters turning to scales at the waist
    let wb = top + v(0.0, -1.0, 1.4);
    let tg_end = (pts[pts.len() - 1] - pts[pts.len() - 2]).unit();
    let rise = spline(&[pts[pts.len() - 1], pts[pts.len() - 1] + tg_end * 2.5 + v(0.0, 0.0, 1.6), wb + v(0.0, -1.0, -0.6), wb], 4);
    let rr_0 = (0..rise.len()).map(|i| 1.8 + 0.25 * i as f64 / (rise.len() as f64 - 1.0)).collect::<Vec<_>>();
    f.add(Tube::new(&rise, &rr_0, false), 0.6); // the serpent body climbing over the crown to her waist
    for i in 1..(rise.len() - 2) {
        // its scale rows as overlapping rings
        for hh in [0.0, 0.5] {
            let q0 = rise[i] + (rise[i + 1] - rise[i]) * hh;
            f.add(Ring(q0, (rise[i + 1] - rise[i]).unit(), rr_0[i] - 0.05, cfg.pick(0.14, 0.22)), 0.05);
        }
    }
    let ch = wb + v(0.0, -0.8, 4.2);
    f.add(Ellipsoid(ch, v(2.4, 1.8, 2.4), M3::ID), 0.8); // torso in the torn kimono
    f.add(Cone(wb + v(0.0, -0.2, 0.3), ch + v(0.0, 0.0, -1.2), 2.1, 2.2), 0.6);
    let onbod = |x: f64, z: f64, lift: f64| {
        let q = 1.0 - (x / 2.4).powi(2) - (z / 2.4).powi(2);
        ch + v(x, -1.8 * q.max(0.0).sqrt() - lift, z)
    };
    for sx in [-1.0, 1.0] {
        f.add(Tube::new(&[onbod(sx * 1.0, 1.8, 0.1), onbod(sx * 0.5, 0.5, 0.15), onbod(-sx * 0.15, -1.4, 0.1)], &[0.36; 3], false), 0.12); // crossed collar
        for (x0, x1) in [(1.6, 1.1), (2.05, 1.75)] {
            // kimono folds
            f.add(
                Tube::new(
                    &[onbod(sx * x0, 1.4, -0.1), onbod(sx * (x0 + x1) / 2.0, 0.0, -0.1), onbod(sx * x1, -1.8, -0.15)],
                    &[cfg.pick(0.22, 0.34); 3],
                    false,
                ),
                0.25,
            );
        }
    }
    for j in 0..9 {
        // tatters at the waist, turning to scales as they hang over the serpent
        let aa = (-160.0 + 40.0 * j as f64).to_radians();
        let d = v(aa.cos(), aa.sin() * 0.8, 0.0);
        let r0 = wb + v(0.0, 0.0, 1.4) + d * 2.0;
        let tip = r0 + d * 0.9 + v(0.0, 0.0, -rng.uniform(1.4, 2.2));
        let u = (tip - r0).unit();
        let w = u.cross(d).unit();
        f.add(Ellipsoid((r0 + tip) / 2.0, v((tip - r0).len() * 0.55, 0.5, cfg.pick(0.3, 0.46)), M3([u, w, u.cross(w)])), 0.2); // ragged strip
        f.add(Ellipsoid(tip + d * 0.1, v(0.45, 0.4, cfg.pick(0.3, 0.46)), M3([u, w, u.cross(w)])), 0.1); // scale at its tip
    }
    for sx in [-1.0, 1.0] {
        let sh = ch + v(sx * 2.2, 0.0, 1.2);
        let el = sh + v(sx * 2.0, -1.4, -2.2);
        let hd = top + v(sx * 4.6, -3.0, 0.4);
        f.add(Tube::new(&[sh, el, hd], &[0.85, 0.7, 0.55], false), 0.35);
        f.add(
            Displace(
                Ellipsoid(el + v(sx * 0.2, 0.4, -1.4), v(1.0, 1.4, 1.9), M3::ID),
                |p: V3| 0.1 * nz.at(v(p[0] * 2.0, p[1] * 2.0, p[2] * 2.0)),
                0.12,
            ),
            0.35,
        ); // torn sleeve
        f.add(Ellipsoid(hd, v(0.6, 0.65, 0.4), M3::ID), 0.12);
        for j in 0..4 {
            // clawed fingers gripping the crown
            let d = v(-sx * 0.2 + 0.25 * (j as f64 - 1.5), -0.6, -0.8).unit();
            f.add(
                Tube::new(
                    &[hd + d * 0.4, hd + d * 1.1, hd + d * 1.5 + v(0.0, 0.2, -0.3)],
                    &[cfg.pick(0.26, 0.46), cfg.pick(0.24, 0.44), cfg.r_feature(0.22)],
                    false,
                ),
                0.05,
            );
        }
    }
    // the hannya head, enlarged: golden staring eyes, a gaping jaw, horns curving back
    let hc = ch + v(0.0, -1.2, 4.7);
    let sh_ = 1.35;
    let hp = |vv: V3| hc + vv * sh_;
    f.add(Cone(ch + v(0.0, -0.2, 1.8), hp(v(0.0, 0.3, -1.3)), 0.95, 0.95), 0.4);
    f.add(Ellipsoid(hc, v(1.85, 1.85, 2.1) * sh_, M3::ID), 0.3);
    f.add(Ellipsoid(hp(v(0.0, -0.6, -1.75)), v(1.75, 1.45, 1.1) * sh_, M3::ID), 0.5); // wide, heavy jaw
    let fy = -1.85;
    f.add(Ellipsoid(hp(v(0.0, fy + 0.45, 0.85)), v(1.6, 0.45, 0.42) * sh_, rot(-10.0, 0.0, 0.0)), 0.25); // knotted brow
    let mut horn = Vec::new();
    for sx in [-1.0, 1.0] {
        f.add(Ellipsoid(hp(v(sx * 0.45, fy + 0.3, 1.05)), v(0.5, 0.3, 0.32) * sh_, rot(0.0, sx * 30.0, 0.0)), 0.12); // brow knot
        let e = hp(v(sx * 0.72, fy + 0.25, 0.25));
        f.add(Sphere(e, 0.5 * sh_), 0.05); // bulging golden eye
        f.add(Ring(e + v(0.0, -0.38 * sh_, 0.0), v(0.0, 1.0, 0.0), 0.3 * sh_, cfg.pick(0.12, 0.2)), 0.03); // iris ring
        f.sub(Sphere(e + v(0.0, -0.6 * sh_, 0.0), 0.18 * sh_), 0.02); // pupil
        f.add(
            Ellipsoid(e + v(sx * 0.2, 0.05, 0.55).zip(v(1.0, 1.0, sh_), |a, b| a * b), v(0.62, 0.22, 0.2) * sh_, rot(0.0, -sx * 30.0, 0.0)),
            0.06,
        ); // slanted lid
        f.add(Ellipsoid(hp(v(sx * 1.05, fy + 0.6, -0.55)), v(0.5, 0.35, 0.4) * sh_, M3::ID), 0.2); // sharp cheekbone
        horn = spline(&[hp(v(sx * 0.9, 0.2, 1.6)), hp(v(sx * 1.5, 0.9, 2.6)), hp(v(sx * 1.6, 2.1, 3.1)), hp(v(sx * 1.2, 3.0, 2.6))], 4);
        let nh = horn.len();
        f.add(
            Tube::new(
                &horn,
                &(0..nh).map(|i| (0.55 * (1.0 - 0.8 * i as f64 / (nh as f64 - 1.0))).max(cfg.r_feature(0.24)) * sh_).collect::<Vec<_>>(),
                false,
            ),
            0.15,
        ); // horn sweeping back
        for k in 0..3 {
            f.add(
                Ring(
                    horn[2 + 2 * k],
                    (horn[3 + 2 * k] - horn[1 + 2 * k]).unit(),
                    0.42 * sh_ * (1.0 - 0.18 * k as f64),
                    cfg.pick(0.1, 0.18),
                ),
                0.03,
            ); // horn rings
        }
    }
    f.add(Cone(hp(v(0.0, fy + 0.15, 0.3)), hp(v(0.0, fy - 0.15, -0.35)), 0.3 * sh_, 0.4 * sh_), 0.15); // nose
    let mc = hp(v(0.0, fy + 0.2, -1.4));
    f.sub(Ellipsoid(mc, v(1.35, 0.95, 0.8) * sh_, M3::ID), 0.1); // gaping mouth
    f.sub(Ellipsoid(mc + v(0.0, 0.6, -0.1) * sh_, v(0.9, 0.7, 0.6) * sh_, M3::ID), 0.1); // deep throat
    for sx in [-1.0, 1.0] {
        for dz in [0.6f64, -0.6] {
            f.add(
                Cone(
                    mc + v(sx * 0.95, 0.25, dz) * sh_,
                    mc + v(sx * 0.88, 0.15, dz - 0.75f64.copysign(dz)) * sh_,
                    0.3 * sh_,
                    cfg.r_feature(0.2),
                ),
                0.03,
            ); // fangs
        }
    }
    for j in 0..14 {
        // wild hair streaming back
        let aa = (-120.0 + 240.0 * j as f64 / 13.0 + 90.0).to_radians();
        let d = v(aa.cos(), aa.sin(), 0.0);
        if d[1] < -0.5 {
            continue;
        }
        let p0 = hp(v(d[0] * 1.4, d[1] * 1.4, 1.0));
        let p1 = p0 + v(d[0] * 1.6, d[1] * 1.2 + 1.0, -0.4);
        let p2 = p1 + v(d[0] * 1.2, 1.2, rng.uniform(-1.8, -0.4));
        f.add(
            Tube::new(
                &spline(&[p0, p1, p2], 3),
                &[0.55f64, 0.5, 0.46, 0.42, 0.38, 0.35, 0.3].into_iter().map(|rr| rr.max(cfg.pick(0.3, 0.52))).collect::<Vec<_>>(),
                false,
            ),
            0.15,
        );
    }
    let head_top = (hc[2] + 3.4 * sh_).max(horn.iter().map(|&q| q[2]).fold(f64::NEG_INFINITY, f64::max) + 0.6) - h;
    Ok(Built { info: vec![("head_top", head_top)], ..on_base(cfg, f, DIAM, Style::Flagstone, SEED)?.into() })
}

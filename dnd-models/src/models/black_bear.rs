//! Black Bear, Medium, 25 mm base: a black bear clambering up onto a mossy tree stump, the right forepaw
//! hooked over the stump's rim, head lifted and nose raised, sniffing the air.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, V3, interp, rot, v};
use crate::kits::bones;
use crate::kits::common::gradient;
use crate::kits::fur::{LockFur, catmull, frame_at, fur_pass, limb_regions, spline_regions};
use crate::kits::monster::imp::Cyl;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Displace, Ellipsoid, Field, Func, Prim, Sphere, add};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const SCALE: f64 = 0.56;
const CTRL: [V3; 9] = [
    v(-1.0, -15.4, 16.0),
    v(-0.8, -13.9, 15.1),
    v(-0.5, -11.8, 14.0),
    v(-0.2, -8.8, 12.3),
    v(0.0, -4.2, 11.5),
    v(0.0, 0.8, 11.2),
    v(0.0, 5.6, 11.6),
    v(0.0, 9.4, 11.4),
    v(0.0, 11.8, 9.9),
];
const OY: f64 = 2.2;
const STUMP_C: [f64; 2] = [-6.4, -12.6];
const STUMP_R: f64 = 3.3;
const STUMP_TOP: f64 = 7.8;

/// (half width, half height) along the body: a long, narrow muzzle running straight into the skull
/// (no stop), a slimmer neck and barrel than the Brown Bear's, a rounded rump.
fn profile(u: f64) -> (f64, f64) {
    const K: [[f64; 3]; 11] = [
        [0.0, 1.7, 1.45],
        [0.05, 1.95, 1.65],
        [0.1, 2.4, 2.0],
        [0.15, 3.1, 2.7],
        [0.21, 3.25, 3.0],
        [0.3, 3.5, 3.8],
        [0.45, 4.2, 4.4],
        [0.65, 4.3, 4.3],
        [0.82, 4.2, 4.1],
        [0.95, 3.2, 3.0],
        [1.0, 1.6, 1.5],
    ];
    let col = |i: usize| K.map(|k| k[i]);
    (interp(u, &col(0), &col(1)), interp(u, &col(0), &col(2)))
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    // thin parts may be thinner here: they come out at the printer minimum after the scale-down
    let cfg = &cfg.before_scaling(SCALE);
    let seed = 71;
    let diam = 25.0;
    let (_, h25, r_top25) = base_dims(diam);
    let hhh = 0.0; // ground plane at model scale
    let r_lim = r_top25 / SCALE - 0.5; // footprint limit at model scale, about the base centre
    let h = cfg.vox(cfg.pick(0.17, 0.18));
    let (pts, u) = catmull(&CTRL.iter().copied().map(|V3([x, y, z])| v(x, y, hhh + z)).collect::<Vec<_>>(), 300);
    let tang = gradient(&pts);
    let nn = pts.len() - 1;
    let mut ops = Vec::new();
    for i in (0..pts.len()).step_by(2) {
        let (w, hh) = profile(u[i]);
        let rm = frame_at(tang[i]);
        ops.push(add(Ellipsoid(pts[i], v(w, tang[i].len() * 1.8 + 0.4, hh), rm), 0.8));
    }
    ops.push(add(Ellipsoid(pts[pts.len() - 1] + v(0.0, 1.1, 0.3), v(0.9, 0.8, 0.8), M3::ID), 0.4)); // stub tail
    ops.push(add(Ellipsoid(v(0.0, -6.8, hhh + 8.2), v(2.8, 3.6, 2.2), M3::ID), 1.2)); // deep brisket
    ops.push(add(Ellipsoid(v(0.0, 2.6, hhh + 8.0), v(3.2, 5.0, 2.0), M3::ID), 1.3)); // belly, full and low
    ops.push(add(Ellipsoid(v(0.0, 7.0, hhh + 13.2), v(3.0, 3.0, 1.5), M3::ID), 1.3)); // rump as high as the withers
    // head: a straight profile from the nose up over the forehead, a modest crown, full cheeks and
    // a ruff of longer hair behind the jaw
    let ih = (0.13 * nn as f64) as usize;
    let rhh = frame_at(tang[ih]);
    let (hx, hy, hz) = (rhh.0[0], rhh.0[1], rhh.0[2]);
    ops.push(add(Ellipsoid(pts[ih] + hz * 1.0 + hy * 1.0, v(2.7, 2.1, 1.4), rhh), 0.9)); // crown: broad, low
    for sx in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(pts[ih] + hx * sx * 1.9 - hz * 0.5 + hy * 0.8, v(1.45, 1.8, 1.5), rhh), 0.8)); // full cheek
        // ruff
        ops.push(add(Ellipsoid(pts[(0.22 * nn as f64) as usize] + hx * sx * 2.4 - hz * 1.0, v(1.4, 1.6, 2.0), rhh), 0.9));
    }
    let im = (0.04 * nn as f64) as usize;
    ops.push(add(Ellipsoid(pts[im] + hz * 0.3, v(1.4, 2.4, 1.0), rhh), 0.6)); // straight muzzle bridge, blunter
    // legs: longer and slimmer than the Brown Bear's; the right forepaw reaches up onto the stump
    let mut paws = Vec::new();
    let mut legsegs = Vec::new();
    for (y, front) in [(-6.4, true), (8.2, false)] {
        for sx in [-1.0, 1.0] {
            let sh = v(sx * 3.1, y, hhh + (if front { 9.8 } else { 10.4 }));
            let raised = front && sx == -1.0;
            if front {
                let el;
                let pw;
                if raised {
                    el = v(-4.6, y - 1.4, hhh + 6.8);
                    pw = v(STUMP_C[0] + 0.6, STUMP_C[1] + 1.7, hhh + STUMP_TOP + 1.05);
                } else {
                    el = v(sx * 3.7, y + 0.6, hhh + 5.4); // elbow tucked back
                    pw = v(sx * 3.8, y - 1.2, hhh + 1.3);
                }
                let r0 = 2.55;
                ops.push(add(Ellipsoid(sh + v(sx * 0.25, 0.0, 0.0), v(2.7, 2.9, 3.1), M3::ID), 1.2));
                ops.push(add(Sphere(el + v(sx * 0.2, 0.7, 0.2), r0 * 0.7), 0.5)); // point of the elbow
                ops.push(add(Cone(sh, el, r0, r0 * 0.8), 1.1));
                ops.push(add(Cone(el, pw, r0 * 0.8, r0 * 0.62), 0.6));
                let fm = el + (pw - el) * 0.3 + v(sx * 0.25, -0.2, 0.0);
                ops.push(add(Ellipsoid(fm, v(1.6, 1.6, 1.9), M3::ID), 0.6)); // forearm muscle
                let rp = if raised { rot(-12.0, 0.0, 8.0) } else { M3::ID };
                ops.push(add(Ellipsoid(pw + v(0.0, -1.0, -0.25), v(1.9, 2.3, 1.05), rp), 0.5)); // paw
                legsegs.push((sh, el, r0));
                legsegs.push((el, pw, r0 * 0.75));
                paws.push((pw, front, raised));
            } else {
                let kn = v(sx * 3.8, y - 1.3, hhh + 5.9);
                let heel = v(sx * 3.85, y + 1.5, hhh + 1.9);
                let pw = v(sx * 3.9, y - 0.9, hhh + 1.2);
                ops.push(add(Ellipsoid(sh + v(sx * 0.25, 0.6, 0.0), v(2.8, 3.6, 3.4), M3::ID), 1.2)); // haunch
                ops.push(add(Cone(sh, kn, 3.0, 2.2), 1.0));
                ops.push(add(Cone(kn, heel, 2.1, 1.4), 0.7));
                ops.push(add(Sphere(heel + v(0.0, 0.3, -0.1), 1.25), 0.4)); // heel
                ops.push(add(Ellipsoid(v(sx * 3.85, y + 0.6, hhh + 0.9), v(1.8, 3.0, 0.95), M3::ID), 0.5)); // plantigrade sole
                ops.push(add(Ellipsoid(pw + v(0.0, -1.0, -0.3), v(1.9, 1.5, 0.95), M3::ID), 0.4)); // toes
                legsegs.push((sh, kn, 3.0));
                legsegs.push((kn, heel, 1.9));
                paws.push((pw, front, raised));
            }
        }
    }
    let mut f = Field::from_ops(&ops, h, 2.4);
    // coat: short, glossy, close; a little fuller over the ruff and the backs of the legs
    // muzzle: velvet skull neck ruff back and flanks: short, glossy rump
    let mut regions = spline_regions(
        cfg,
        &pts,
        &u,
        profile,
        &[
            (0.0, 0.11, 0.4, 0.6, 0.05),
            (0.11, 0.2, 0.55, 0.9, 0.07),
            (0.2, 0.34, 0.95, 2.0, 0.17),
            (0.34, 0.72, 0.8, 1.7, 0.11),
            (0.72, 1.0, 0.8, 1.5, 0.11),
        ],
        seed,
        3,
        0.5,
    );
    regions.extend(limb_regions(cfg, &legsegs, seed + 50, 0.8, 1.6, 0.12));
    let soles: Vec<_> = paws.iter().map(|&(pw, ..)| (pw + v(0.0, 0.0, 1.4), pw + v(0.0, -1.4, -0.2), 1.4)).collect();
    regions.extend(limb_regions(cfg, &soles, seed + 70, 0.35, 0.5, 0.04));
    let body_fur = LockFur::new(cfg, Vec::new(), v(0.0, 0.9, -0.45), 0.8, 1.6, 0.11, seed + 90);
    let nose = pts[0] - hy * 0.25 + hz * 0.45;
    let quiet = vec![(pts[0], pts[im], 1.1)];
    fur_pass(&mut f, &regions, &body_fur, &quiet, 1.0);
    // claws: short, strongly hooked; on the stump paw they curl down over the rim
    for (pw, front, raised) in paws.iter().copied() {
        for k in 0..5 {
            let a = (-34.0 + 17.0 * k as f64).to_radians();
            let b;
            let c1;
            let c2;
            if raised {
                b = pw + v(a.sin() * 1.3, -2.55, -0.35);
                c1 = b + v(a.sin() * 0.4, -0.75, 0.05);
                c2 = c1 + v(a.sin() * 0.2, -0.35, -0.85);
            } else {
                let d = v(a.sin(), -a.cos(), 0.0);
                b = pw + v(a.sin() * 1.25, -2.4, -0.45);
                let ll = if front { 1.2 } else { 0.95 };
                c1 = b + d * ll * 0.6 + v(0.0, 0.0, 0.2);
                c2 = b + d * ll + v(0.0, 0.0, -0.5);
            }
            f.add(Cone(b, c1, cfg.r_haft(0.42), cfg.r_haft(0.34)), 0.1);
            f.add(Cone(c1, c2, cfg.r_haft(0.34), cfg.r_feature(0.14)), 0.04);
        }
    }
    // head details: small eyes, big upright ears, a tipped-up nose pad, closed mouth
    let (w, _) = profile(u[ih]);
    for sx in [-1.0, 1.0] {
        let e = pts[ih] + hx * sx * (w - 0.45) + hz * 1.05 - hy * 0.6;
        f.sub(Sphere(e, 0.5), 0.15);
        f.add(Sphere(e + hy * 0.12, 0.38), 0.05); // eye
        f.add(Ellipsoid(e + hz * 0.45, v(0.8, 0.5, 0.28), rhh), 0.3); // light brow (no heavy ridge)
        let ea = pts[(0.19 * nn as f64) as usize] + hx * sx * 2.35 + hz * 3.25;
        let re = rhh * rot(-8.0, sx * 16.0, 0.0);
        f.add(Ellipsoid(ea - hz * 0.6, v(1.0, 0.95, 0.8), re), 0.4); // ear base, furred into the crown
        f.add(Ellipsoid(ea, v(1.3, cfg.pick(0.75, 0.95), 1.6), re), 0.3); // tall, upright, round-tipped ear
        f.sub(Ellipsoid(ea - hy * 0.68 + hz * 0.2, v(0.75, 0.3, 1.05), re), 0.1); // ear cup, open to the front
    }
    f.add(Ellipsoid(nose + hz * 0.05 + hy * 0.15, v(1.0, 0.7, 0.75), rhh * rot(25.0, 0.0, 0.0)), 0.35); // nose pad, tipped up
    for sx in [-1.0, 1.0] {
        f.sub(Ellipsoid(nose - hy * 0.55 + hx * sx * 0.42 + hz * 0.05, v(0.24, 0.16, 0.17), rhh), 0.05); // nostril
    }
    // closed mouth: a lip line from under the nose back to the corner, a little chin
    let mo0 = pts[(0.01 * nn as f64) as usize] - hz * 0.75;
    for sx in [-1.0, 1.0] {
        let mo1 = pts[(0.09 * nn as f64) as usize] + hx * sx * 1.55 - hz * 0.85;
        f.sub(Cone(mo0 + hx * sx * 0.5, mo1, 0.2, 0.2), 0.06); // a cut: no feature clamp
    }
    f.add(Ellipsoid(pts[(0.05 * nn as f64) as usize] - hz * 1.05 + hy * 0.2, v(0.85, 1.4, 0.45), rhh), 0.4); // chin
    f.floor(hhh - 0.6);
    let top = f.surface_point(v(0.0, 6.0, hhh + 15.0), v(0.0, 0.0, 1.0), 8.0).ok_or("no surface at the head")?;
    // forest floor: the stump, honeycomb, bramble, fern, mushrooms, pebbles
    let mut gops = Vec::new();
    let mut rng = Rng::new(seed);
    let tt = hhh + 0.1;
    let sc = v(STUMP_C[0], STUMP_C[1], hhh + STUMP_TOP / 2.0 - 0.4);
    let bark = Noise3::new(0.8, seed + 5);
    gops.push(add(
        Displace(
            Cyl::new(sc, v(0.0, 0.0, 1.0), STUMP_R, STUMP_TOP / 2.0 + 0.4, 0.35),
            move |p: V3| 0.16 * bark.at(v(p[0] * 2.2, p[1] * 2.2, p[2] * 0.35)),
            0.18,
        ),
        0.0,
    ));
    for k in 0..5 {
        // splayed roots running into the ground
        let a = (30.0 + 72.0 * k as f64 + rng.uniform(-12.0, 12.0)).to_radians();
        let d = v(a.cos(), a.sin(), 0.0);
        let r0 = sc + d * (STUMP_R - 0.4) + v(0.0, 0.0, 0.3);
        let r2 = v(sc[0], sc[1], hhh) + d * (STUMP_R + 2.6) + v(0.0, 0.0, 0.1);
        gops.extend(bones::bezier_tube(r0, r0 + d * 1.3 - v(0.0, 0.0, 1.3), r2, 1.0, cfg.r_haft(0.45), 6, 0.5));
    }
    let mut gf_ops_cut = Vec::new();
    let top_c = v(STUMP_C[0], STUMP_C[1], hhh + STUMP_TOP);
    // fresh claw scores down the stump's front, below the gripping paw
    for k in 0..3 {
        let x0 = STUMP_C[0] + 0.5 + (k as f64 - 1.0) * 1.0;
        let y0 = STUMP_C[1] - (STUMP_R.powi(2) - (x0 - STUMP_C[0]).powi(2)).max(0.0).sqrt() - 0.05;
        gf_ops_cut.push(Cone(v(x0, y0, hhh + STUMP_TOP - 0.6), v(x0 + 0.15, y0 + 0.1, hhh + 2.6), 0.3, 0.3));
    }
    // honeycomb slab, broken, lying tilted against the stump's foot: hexagonal cells pitted into its face
    let hc = v(-1.6, -17.0, tt + 0.8);
    let rc = rot(-25.0, 0.0, 18.0);
    gops.push(add(Ellipsoid(hc, v(2.6, 0.95, 1.9), rc), 0.0));
    let mut comb_cut = Vec::new();
    let nrm = rc * v(0.0, -1.0, 0.0);
    let pitch = cfg.pick(0.95, 1.2);
    for i in -2..3 {
        for j in -1..2 {
            let q = v(i as f64 * pitch + (if j % 2 != 0 { pitch / 2.0 } else { 0.0 }), 0.0, j as f64 * pitch * 0.86);
            if (q[0] / 2.3).powi(2) + (q[2] / 1.6).powi(2) > 1.0 {
                continue;
            }
            let p = hc + rc * q + nrm * 0.85;
            comb_cut.push(Cone(p + nrm * 0.4, p - nrm * cfg.pick(0.2, 0.12), cfg.pick(0.3, 0.28), cfg.pick(0.3, 0.28)));
        }
    }
    // bramble sprig with a few berries (drupelet clusters)
    let b0 = v(7.6, -10.0, tt);
    let bm = v(6.0, -12.6, tt + 1.4);
    let b1 = v(4.2, -14.2, tt + 0.6);
    gops.extend(bones::bezier_tube(b0, bm, b1, cfg.r_haft(0.32), cfg.r_haft(0.3), 8, 0.05));
    for [t, sx] in [[0.35_f64, 1.0], [0.6, -1.0], [0.85, 1.0]] {
        let c = b0 * (1.0 - t).powi(2) + bm * (2.0 * (1.0 - t) * t) + b1 * (t * t);
        let lc = c + v(sx * 0.9, -0.3, 0.1);
        let ft = cfg.pick(0.72, 1.1) / SCALE;
        gops.push(add(Ellipsoid(lc, v(1.0, 0.55, ft / 2.0), rot(0.0, 10.0, 30.0 * sx)), 0.08)); // leaf
    }
    for bc in [b1 + v(0.2, -0.6, 0.0), b0 + v(-0.6, -1.0, 0.2), v(5.0, -11.6, tt + 0.4)] {
        gops.push(add(Sphere(bc, 0.6), 0.1));
        for k in 0..6 {
            let a = 2.0 * PI * k as f64 / 6.0;
            gops.push(add(Sphere(bc + v(0.45 * a.cos(), 0.45 * a.sin(), 0.2), 0.32), 0.06));
        }
    }
    // fern arching from the back of the base
    for [fx, fy, fa, fl] in [[7.5_f64, 10.5_f64, 140.0_f64, 5.0_f64], [-8.5, 9.0, 60.0, 4.6]] {
        let base_p = v(fx, fy, hhh + 0.1);
        let dirn = v(fa.to_radians().cos(), fa.to_radians().sin(), 0.0);
        let mid = base_p + dirn * fl * 0.5 + v(0.0, 0.0, 1.8);
        let tip = base_p + dirn * fl + v(0.0, 0.0, 0.6);
        gops.extend(bones::bezier_tube(base_p, mid, tip, cfg.r_haft(0.4), cfg.r_feature(0.26), 10, 0.05));
        let side = dirn.cross(v(0.0, 0.0, 1.0));
        let ft = cfg.pick(0.72, 1.1) / SCALE;
        for j in 1..8 {
            let t = j as f64 / 8.5;
            let c = base_p * (1.0 - t).powi(2) + mid * (2.0 * (1.0 - t) * t) + tip * (t * t);
            let ln = 1.9 * (1.0 - t) + 0.5;
            for s in [-1.0, 1.0] {
                let lc2 = c + side * s * ln * 0.55;
                let a = (side[1] * s + dirn[1] * 0.5).atan2(side[0] * s + dirn[0] * 0.5).to_degrees();
                gops.push(add(Ellipsoid(lc2, v(ln * 0.5, 0.42, ft / 2.0), rot(0.0, 0.0, a)), 0.05));
            }
        }
    }
    // mushrooms at the stump's root
    for [mx, my, mh, mr] in [[-10.6, -10.6, 1.7, 0.95], [-9.6, -9.4, 1.1, 0.7], [-3.0, -12.0, 1.3, 0.75]] {
        let p0 = v(mx, my, hhh);
        gops.push(add(Cone(p0, p0 + v(0.0, 0.0, mh), cfg.r_haft(0.38), cfg.r_haft(0.34)), 0.1));
        gops.push(add(Ellipsoid(p0 + v(0.0, 0.0, mh + 0.15), v(mr, mr, mr * 0.55), M3::ID), 0.15));
    }
    for (x, y, r) in [(9.0, 2.0, 0.8), (-9.4, 1.0, 0.7), (2.0, 15.6, 0.6), (9.6, -4.2, 0.6)] {
        gops.push(add(Ellipsoid(v(x, y, hhh), v(r, r * 0.85, r * 0.6), rot(0.0, 0.0, x * 13.0)), 0.2));
    }
    let mut gf = Field::from_ops(&gops, cfg.vox(cfg.pick(0.15, 0.16)), 0.6);
    for r in [0.9, 1.75] {
        gf.sub(ring(top_c, r, 0.24), 0.03); // growth rings on the cut top
    }
    gf.sub(Cone(top_c + v(0.2, 0.3, 0.2), top_c + v(2.0, -1.1, 0.25), 0.26, 0.26), 0.05); // radial check
    for cut in gf_ops_cut {
        gf.sub(cut, 0.04);
    }
    for c in comb_cut {
        gf.sub(c, 0.02);
    }
    gf.floor(hhh - 0.6);
    // keep everything inside the base top at final scale
    for fl in [&mut f, &mut gf] {
        fl.map(|p, d| d.max((p[0].powi(2) + (p[1] + OY).powi(2)).sqrt() - r_lim));
    }
    let fig = gf.to_solid()?.union(&f.to_solid()?).translate(0.0, OY, 0.0).scale(SCALE, SCALE, SCALE).translate(0.0, 0.0, h25);
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    figure(base.union(&fig), &[("top", (top[2] - hhh) * SCALE)])
}

/// Torus round the vertical axis through c (ring radius r, tube radius t): a growth-ring groove.
fn ring(c: V3, r: f64, t: f64) -> impl Prim {
    let fn_ = move |p: V3| {
        let q = ((p[0] - c[0]).powi(2) + (p[1] - c[1]).powi(2)).sqrt() - r;
        (q * q + (p[2] - c[2]).powi(2)).sqrt() - t
    };
    let m = v(r + t, r + t, t);
    Func(fn_, c - m, c + m)
}

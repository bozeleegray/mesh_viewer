//! Dorotabo, Medium, 25 mm base: the muddy-field man of Japanese folklore (Toriyama Sekien), the ghost of an old
//! farmer whose carefully tended rice fields were sold off by his idle son; at night a one-eyed, three-fingered figure of
//! dripping mud rises from the paddy, wailing "Give me back my field!" It rises waist-deep from the mud of a flooded
//! paddy, its body sagging and dripping, its single eye glaring, its three-fingered hands reaching out, rice stalks
//! and a broken scarecrow around it.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, interp, linspace, v};
use crate::kits::common::over;
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Displace, Ellipsoid, Field, Func, Prim, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

/// Radius of a thin strand: 0.34 mm (FDM adds its 0.2 mm growth on top).
fn tr(r: f64) -> f64 {
    r.max(0.34)
}

/// Wet-mud surface: broad sagging swells plus vertically stretched run streaks (smooth, so it reads glossy).
fn flow<'a>(nz_lo: &'a Noise3, nz_st: &'a Noise3, a_lo: f64, a_st: f64) -> impl Fn(V3) -> f64 + Copy + Send + Sync + 'a {
    move |p: V3| a_lo * nz_lo.at(v(p[0] * 0.7, p[1] * 0.7, p[2] * 0.7)) + a_st * nz_st.at(v(p[0] * 3.2, p[1] * 3.2, p[2] * 0.55))
}

/// Rotationally symmetric mud slab: flat top, sloping side, rounded shoulder (smooth max, k).
fn slab(c: [f64; 2], z_bot: f64, z_top: f64, r_top: f64, r_bot: f64, k: f64) -> impl Prim {
    let s = (r_bot - r_top) / (z_top - z_bot);
    let cs = 1.0 / (1.0 + s * s).sqrt();
    let fn_ = move |p: V3| {
        let r = ((p[0] - c[0]).powi(2) + (p[1] - c[1]).powi(2)).sqrt();
        let a = (r - (r_bot - s * (p[2] - z_bot))) * cs;
        let b = p[2] - z_top;
        let h = (0.5 + 0.5 * (a - b) / k).clamp(0.0, 1.0);
        a * h + b * (1.0 - h) + k * h * (1.0 - h)
    };
    Func(fn_, v(c[0] - r_bot - 0.2, c[1] - r_bot - 0.2, z_bot - 0.3), v(c[0] + r_bot + 0.2, c[1] + r_bot + 0.2, z_top + 0.4))
}

/// Solid frustum along axis u from o (heights h0..h1, radii r0..r1), optional straw ridges and ragged hem.
fn frustum<'a>(
    cfg: &'a Cfg,
    o: V3,
    u: V3,
    ex: V3,
    ey: V3,
    h0: f64,
    h1: f64,
    r0: f64,
    r1: f64,
    yscale: f64,
    ridge: f64,
    n_ridge: f64,
    hem: impl Fn(f64) -> f64 + Send + Sync + 'a,
) -> impl Prim + 'a {
    let s = (r0 - r1) / (h1 - h0);
    let cs = 1.0 / (1.0 + s * s).sqrt();
    let rrr = r0.max(r1) + 0.4;
    let fn_ = move |p: V3| {
        let (dx, dy, dz) = (p[0] - o[0], p[1] - o[1], p[2] - o[2]);
        let h = dx * u[0] + dy * u[1] + dz * u[2];
        let lx = dx * ex[0] + dy * ex[1] + dz * ex[2];
        let ly = (dx * ey[0] + dy * ey[1] + dz * ey[2]) * yscale;
        let rr = (lx * lx + ly * ly).sqrt();
        let th = ly.atan2(lx);
        let mut rad = r0 - s * (h - h0);
        if n_ridge != 0.0 {
            rad = rad - ridge * (0.5 * n_ridge * th).sin().abs();
        }
        let a = (rr - rad) * cs / yscale;
        let lo = h0 + hem(th);
        let b = lo - h; // the hem: blunt, rounded edge (smooth max) so the straw does not end in a knife edge
        let kk = cfg.pick(0.35, 0.6);
        let w = (0.5 + 0.5 * (a - b) / kk).clamp(0.0, 1.0);
        (a * w + b * (1.0 - w) + kk * w * (1.0 - w)).max(h - h1)
    };
    let pts = [h0 - 0.6, h1]
        .into_iter()
        .flat_map(|hh| {
            [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)].map(|(sx, sy)| o + u * hh + ex * sx * rrr + ey * sy * rrr)
        })
        .collect::<Vec<_>>();
    let (lo, hi) = (pts.iter().fold(pts[0], |a, &b| a.zip(b, f64::min)), pts.iter().fold(pts[0], |a, &b| a.zip(b, f64::max)));
    Func(fn_, lo - V3::splat(0.2), hi + V3::splat(0.2))
}

/// Conical straw hat: a shell of thickness t, brim radius Rk, apex height hgt above o along u.
fn kasa<'a>(cfg: &'a Cfg, o: V3, u: V3, ex: V3, ey: V3, rk: f64, hgt: f64, t: f64) -> impl Prim + 'a {
    let s = hgt / rk;
    let cs = 1.0 / (1.0 + s * s).sqrt();
    let fn_ = move |p: V3| {
        let (dx, dy, dz) = (p[0] - o[0], p[1] - o[1], p[2] - o[2]);
        let h = dx * u[0] + dy * u[1] + dz * u[2];
        let lx = dx * ex[0] + dy * ex[1] + dz * ex[2];
        let ly = dx * ey[0] + dy * ey[1] + dz * ey[2];
        let rr = (lx * lx + ly * ly).sqrt();
        let mid = hgt * (1.0 - rr / rk) - 0.5 * t / cs;
        let shell = ((h - mid).abs() * cs - 0.5 * t).max(rr - rk);
        let hr = hgt * (rk - (rk - 0.35)) / rk - 0.5 * t / cs; // rolled rim at the brim edge
        let rim = ((rr - (rk - 0.35)).powi(2) + (h - hr).powi(2)).sqrt() - cfg.pick(0.55, 0.7);
        shell.min(rim)
    };
    let pts = [-t - 0.3, hgt + 0.3]
        .into_iter()
        .flat_map(|hh| {
            [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)].map(|(sx, sy)| o + u * hh + ex * sx * rk + ey * sy * rk)
        })
        .collect::<Vec<_>>();
    let (lo, hi) = (pts.iter().fold(pts[0], |a, &b| a.zip(b, f64::min)), pts.iter().fold(pts[0], |a, &b| a.zip(b, f64::max)));
    Func(fn_, lo - V3::splat(0.2), hi + V3::splat(0.2))
}

/// A rice hill: narrow, upright leaf blades bending over at the tips, and taller stalks whose ripe heads
/// droop over with grain.
fn rice_clump(f: &mut Field, b: V3, rng: &mut Rng, n_stalk: usize, n_leaf: usize) {
    let a0 = rng.uniform(0.0, 2.0 * PI);
    for j in 0..n_leaf {
        // leaf blades: two strands side by side, merging at the tip
        let a = a0 + j as f64 * 2.0 * PI / n_leaf as f64 + rng.uniform(-0.3, 0.3);
        let d = v(a.cos(), a.sin(), 0.0);
        let sd = v(-d[1], d[0], 0.0);
        let ll = rng.uniform(0.85, 1.15);
        let pp = spline(
            &[
                b,
                b + d * 0.3 * ll + v(0.0, 0.0, 1.2 * ll),
                b + d * 0.75 * ll + v(0.0, 0.0, 2.3 * ll),
                b + d * 1.3 * ll + v(0.0, 0.0, 3.0 * ll),
                b + d * 1.75 * ll + v(0.0, 0.0, 3.1 * ll),
            ],
            3,
        );
        let n = pp.len();
        let rs = (0..n).map(|i| tr(0.36 - 0.1 * i as f64 / (n as f64 - 1.0))).collect::<Vec<_>>();
        let w = (0..n).map(|i| 0.18 * (PI * (0.2 + i as f64 / (n as f64 - 1.0)).min(1.0)).sin()).collect::<Vec<_>>();
        f.add(Tube::new(&pp, &rs, false), 0.04);
        f.add(
            Tube::new(&pp.iter().copied().zip(w.iter().copied()).map(|(p, wi)| p + sd * wi).collect::<Vec<_>>(), &rs, false),
            0.06,
        );
    }
    for j in 0..n_stalk {
        // stalks with drooping panicles
        let a = a0 + (j as f64 + 0.5) * 2.0 * PI / n_stalk as f64 + rng.uniform(-0.4, 0.4);
        let d = v(a.cos(), a.sin(), 0.0);
        let sd = v(-d[1], d[0], 0.0);
        let hgt = rng.uniform(3.8, 4.5);
        let top = b + d * 0.5 + v(0.0, 0.0, hgt);
        let ss = spline(&[b + d * 0.05, b + d * 0.15 + v(0.0, 0.0, hgt * 0.5), top], 3);
        f.add(Tube::new(&ss, &vec![tr(0.36); ss.len()], false), 0.04);
        let qq = spline(
            &[top, top + d * 0.55 + v(0.0, 0.0, 0.3), top + d * 1.05 + v(0.0, 0.0, -0.15), top + d * 1.3 + v(0.0, 0.0, -1.0)],
            3,
        );
        f.add(Tube::new(&qq, &vec![tr(0.3); qq.len()], false), 0.03);
        for (i, p) in qq[1..].iter().copied().enumerate() {
            // grains alternate along the drooping head
            let side = if i % 2 == 1 { 1.0 } else { -1.0 };
            f.add(Ellipsoid(p + sd * side * 0.25 + v(0.0, 0.0, -0.08), v(0.33, 0.33, 0.42), M3::ID), 0.04);
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 9191;
    let (_, hh, r_top) = base_dims(25.0);
    let mut rng = Rng::new(seed);
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, hh + 16.0), cfg.vox(cfg.pick(0.082, 0.09)));
    let nz = Noise3::new(0.8, seed);
    let (nlo, nst) = (Noise3::new(1.0, seed + 1), Noise3::new(1.0, seed + 2));
    let gg = hh + 0.2;
    let mm = gg + 0.6;
    // mud slab with a rounded, sloping edge; smooth wet sheen, ripples and bubbles
    f.add(
        Displace(
            slab([0.0, 0.0], hh - 0.6, mm, r_top - 1.3, r_top - 0.45, 0.45),
            |p: V3| 0.08 * nlo.at(v(p[0] * 0.5, p[1] * 0.5, p[2])) + 0.025 * nst.at(v(p[0] * 2.5, p[1] * 2.5, p[2])),
            0.12,
        ),
        0.05,
    );
    // earth dyke: a low, rounded bank curving round the back, sloping down into the mud at both ends
    let angs = linspace(30.0, 150.0, 9).map(f64::to_radians).collect::<Vec<_>>();
    let rad_d = 8.7;
    let dp = angs.iter().copied().map(|a| v(rad_d * a.cos(), rad_d * a.sin(), mm - 0.2)).collect::<Vec<_>>();
    let dr = vec![0.5, 1.3, 1.7, 1.8, 1.9, 1.8, 1.7, 1.3, 0.5];
    let dyke = Tube::new(&dp, &dr, false);
    let (lo, hi) = dyke.bbox();
    f.add(
        Displace(
            Func(move |p: V3| dyke.at(v(p[0], p[1], mm - 0.2 + (p[2] - (mm - 0.2)) * 1.3)) / 1.3, lo, hi),
            |p: V3| 0.12 * nz.at(v(p[0] * 2.0, p[1] * 2.0, p[2] * 2.0)),
            0.15,
        ),
        0.5,
    );
    let c = [0.0, 0.5];
    for [r, w] in [[4.0, 0.28], [5.3, 0.24], [6.6, 0.2]] {
        f.add(Ring(v(c[0], c[1], mm - 0.08), UP, r, w), 0.15); // soft ripples
    }
    for _ in 0..9 {
        // mud bubbles: blisters and a few burst pits
        let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(3.4, 7.5));
        let p = v(c[0] + r * a.cos(), c[1] + r * a.sin(), mm - 0.15);
        if p[1] > 5.5 {
            continue;
        }
        if rng.unit() < 0.65 {
            f.add(Sphere(p, rng.uniform(0.35, 0.5)), 0.12);
        } else {
            f.sub(Sphere(p + v(0.0, 0.0, 0.2), 0.3), 0.08);
        }
    }
    // rice hills
    for [x, y] in [[-7.0, -3.0], [-6.8, 2.3], [6.8, -2.5], [6.6, 1.9], [-3.4, -7.6], [3.6, -7.4]] {
        rice_clump(&mut f, v(x, y, mm - 0.25), &mut rng, 3, 4);
    }
    // the broken scarecrow on the dyke: leaning pole, straw mino cape, painted cloth face, kasa hat
    let sa = 122.0_f64.to_radians();
    let sc = v(rad_d * sa.cos(), rad_d * sa.sin() - 0.3, mm + 0.6);
    let u = v(0.13, -0.04, 1.0).unit();
    let ex = v(0.0, -1.0, 0.0).cross(u).unit(); // along the crossbar (x); ey toward its back
    let mut ey = u.cross(ex).unit();
    if ey[1] < 0.0 {
        ey = -ey;
    }
    let pp = |h: f64, x: f64, y: f64| sc + u * h + ex * x + ey * y;
    f.add(Tube::new(&[pp(-0.8, 0.0, 0.0), pp(11.5, 0.0, 0.0)], &[cfg.pick(0.42, 0.55), cfg.pick(0.36, 0.5)], false), 0.04); // pole
    // heaped earth at its foot
    f.add(
        Displace(
            Ellipsoid(pp(-0.1, 0.0, 0.0), v(1.0, 0.9, 0.5), M3::ID),
            |p: V3| 0.1 * nz.at(v(p[0] * 2.0, p[1] * 2.0, p[2] * 2.0)),
            0.12,
        ),
        0.3,
    );
    f.add(Tube::new(&[pp(6.6, -3.0, 0.0), pp(6.6, 3.0, 0.1)], &[cfg.pick(0.36, 0.5); 2], false), 0.04); // crossbar (arms)
    for sx in [-1.0, 1.0] {
        // straw tufts at the arm ends
        for j in 0..4 {
            let a = (-60.0 + 40.0 * j as f64).to_radians();
            let q0 = pp(6.6, sx * 2.7, 0.0);
            f.add(
                Cone(q0, q0 + ex * sx * (0.6 + 0.15 * j as f64) + u * (-0.6 * a.cos() - 0.4) + ey * 0.5 * a.sin(), 0.36, tr(0.3)),
                0.05,
            );
        }
    }
    let hem = |th: f64| 0.35 * (5.0 * th).sin() + 0.12 * (8.0 * th + 1.3).sin();
    f.add(frustum(cfg, sc, u, ex, ey, 2.4, 5.6, 2.7, 1.5, 1.35, 0.12, 26.0, hem), 0.1); // lower mino tier
    // shoulder tier
    f.add(
        frustum(cfg, sc, u, ex, ey, 4.6, 7.0, cfg.pick(2.75, 3.0), 0.9, 1.25, 0.1, 22.0, |th: f64| {
            0.25 * (4.0 * th + 0.5).sin() + 0.1 * (7.0 * th).sin()
        }),
        0.08,
    );
    for j in 0..11 {
        // loose straws hanging from the hem
        let th = -PI + j as f64 * 2.0 * PI / 11.0 + rng.uniform(-0.15, 0.15);
        let rr = 2.7 - 0.375 * (0.4 + hem(th));
        let q0 = sc + u * (2.4 + hem(th) + 0.4) + (ex * th.cos() + ey * th.sin() / 1.35) * (rr - 0.25);
        f.add(Cone(q0, q0 - u * rng.uniform(0.45, 0.7) + (ex * th.cos() + ey * th.sin()) * 0.15, 0.36, tr(0.3)), 0.05);
    }
    let hc = pp(8.75, 0.0, 0.0);
    f.add(Ellipsoid(hc, v(1.15, 1.0, 1.2), M3::ID), 0.15); // cloth head
    f.add(Tube::new(&[pp(7.1, -0.9, 0.0), pp(7.25, 0.0, -0.9), pp(7.1, 0.9, 0.0)], &vec![0.32; 3], false), 0.1); // neck tie
    let fy = -ey; // face toward the front (-y)
    for sx in [-1.0, 1.0] {
        // painted eyes (raised discs) and brows
        f.add(Ellipsoid(hc + fy * 0.9 + ex * sx * 0.45 + u * 0.05, v(0.34, 0.26, 0.27), M3([ex, fy, u])), 0.03);
        f.add(
            Tube::new(
                &[hc + fy * 0.82 + ex * sx * 0.18 + u * 0.5, hc + fy * 0.74 + ex * sx * 0.78 + u * 0.4],
                &[0.15, 0.15],
                false,
            ),
            0.02,
        );
    }
    f.add(Sphere(hc + fy * 1.02 - u * 0.3, 0.2), 0.03); // nose
    // painted grin
    f.add(
        Tube::new(
            &[hc + fy * 0.84 + ex * -0.45 - u * 0.5, hc + fy * 0.95 - u * 0.66, hc + fy * 0.84 + ex * 0.45 - u * 0.5],
            &vec![0.14; 3],
            false,
        ),
        0.02,
    );
    f.add(kasa(cfg, pp(10.55, 0.0, 0.0), u, ex, ey, 2.3, 1.5, cfg.pick(0.95, 1.2)), 0.08); // kasa hat
    f.add(Sphere(pp(11.9, 0.0, 0.0), 0.32), 0.05);
    // the dorotabo rising from a spreading mud mound
    let body_fx = flow(&nlo, &nst, 0.22, 0.1);
    f.add(Displace(Ellipsoid(v(c[0], c[1], mm), v(3.6, 3.2, 1.3), M3::ID), body_fx, 0.3), 0.7); // mound
    let sp = spline(&[v(c[0], c[1], mm + 0.5), v(c[0], c[1] - 0.3, mm + 3.5), v(c[0], c[1] - 0.8, mm + 6.5)], 3);
    let rad = vec![2.4, 2.2, 2.0, 1.9, 1.8, 1.7, 1.6];
    f.add(Displace(Tube::new(&sp, &rad, false), body_fx, 0.3), 0.6); // sagging torso
    let surf = |z: f64, ang: f64, off: f64| {
        let zs = sp.iter().copied().map(|p| p[2]).collect::<Vec<_>>();
        let t = z.clamp(zs[0], zs[zs.len() - 1]);
        let (cx, cy) = (
            interp(t, &zs, &sp.iter().copied().map(|p| p[0]).collect::<Vec<_>>()),
            interp(t, &zs, &sp.iter().copied().map(|p| p[1]).collect::<Vec<_>>()),
        );
        let r = interp(t, &zs, &rad) + off;
        let a = ang.to_radians();
        v(cx + r * a.sin(), cy - r * a.cos(), z)
    };
    // sagging folds: drooping rolls of mud slumping round the body, lowest between their ends
    for [z0, a0, a1, sag] in [
        [mm + 5.3, -75.0, 75.0, 0.7],
        [mm + 3.9, -95.0, 60.0, 0.8],
        [mm + 2.5, -60.0, 100.0, 0.7],
        [mm + 4.6, 110.0, 240.0, 0.6],
        [mm + 2.9, 140.0, 270.0, 0.6],
    ] {
        let mut pts = Vec::new();
        for a in linspace(a0, a1, 9) {
            let tt = (a - a0) / (a1 - a0) * 2.0 - 1.0;
            pts.push(surf(z0 - sag * (1.0 - tt * tt), a, -0.05));
        }
        f.add(Tube::new(&spline(&pts, 2), &vec![0.36; spline(&pts, 2).len()], false), 0.4);
    }
    // drips: teardrops that thin out of the folds and swell at the bottom, blended into the body
    for V3([a, z0, ll]) in [
        v(-55.0, 5.0, 2.6),
        v(-12.0, 3.6, 2.2),
        v(25.0, 4.8, 3.0),
        v(68.0, 2.3, 1.6),
        v(150.0, 4.4, 2.6),
        v(-150.0, 3.0, 1.8),
        v(200.0, 4.2, 2.0),
    ] {
        let p0 = surf(mm + z0, a, -0.2);
        let p1 = surf(mm + z0 - ll * 0.55, a, 0.05);
        let p2 = surf(mm + z0 - ll, a, 0.15);
        f.add(Cone(p0, p1, 0.55, 0.36), 0.35);
        f.add(Cone(p1, p2, 0.36, 0.5), 0.25);
    }
    // long arms reaching forward with three long fingers
    let sh0 = sp[sp.len() - 1];
    let arm_fx = flow(&nlo, &nst, 0.12, 0.05);
    for sx in [-1.0, 1.0] {
        let sh = sh0 + v(sx * 1.8, 0.0, -0.4);
        let el = sh + v(sx * 1.0, -2.0, -0.2);
        let hd = el + v(-sx * 0.2, -2.2, 0.4);
        f.add(Displace(Tube::new(&[sh, el, hd], &[0.9, 0.7, 0.6], false), arm_fx, 0.18), 0.35);
        f.add(Sphere(hd, 0.6), 0.15);
        for k in 0..3 {
            let a = (-25.0 + 25.0 * k as f64).to_radians();
            let d = v(sx * a.sin() * 0.8 + 0.1 * sx, -1.0, -0.2).unit();
            let ff = spline(&[hd, hd + d * 0.9, hd + d * 1.5 + v(0.0, 0.0, -0.5)], 2);
            f.add(Tube::new(&ff, &[0.34, 0.32, 0.3, 0.3, tr(0.25)].map(|r: f64| cfg.pick(r, r.max(0.5))), false), 0.05);
        }
        for (q, ll) in [(el + v(0.0, 0.0, -0.55), 0.9), (hd + v(0.0, 0.3, -0.5), 0.7)] {
            // mud sagging off the arm
            f.add(Cone(q + v(0.0, 0.0, 0.2), q - v(0.0, 0.0, ll * 0.5), 0.42, tr(0.34)), 0.3);
            f.add(Sphere(q - v(0.0, 0.0, ll), 0.42), 0.2);
        }
    }
    // lumpy head with one large eye under a heavy brow and a sagging, wailing mouth
    let hc = sh0 + v(0.0, -0.5, 2.0);
    f.add(Displace(Ellipsoid(hc, v(1.6, 1.5, 1.7), M3::ID), flow(&nlo, &nst, 0.14, 0.05), 0.2), 0.5);
    let e = hc + v(0.0, -1.3, 0.35);
    f.add(Ellipsoid(e + v(0.0, 0.3, 1.0), v(0.95, 0.4, 0.28), M3::ID), 0.3); // brow
    f.add(Sphere(e + v(0.0, 0.05, 0.0), 0.84), 0.05); // single large bulging eye
    f.sub(Sphere(e + v(0.0, -0.82, 0.03), 0.32), 0.04); // pupil
    let mo = hc + v(0.0, -1.2, -0.85);
    f.sub(Ellipsoid(mo, v(0.55, 0.5, 0.55), M3::ID), 0.06); // sagging wailing mouth
    f.add(Cone(mo + v(-0.35, -0.3, -0.35), mo + v(-0.4, -0.38, -1.2), 0.3, 0.4), 0.15); // mud dripping from the mouth
    let head_top = (hc[2] + 1.8).max(pp(12.2, 0.0, 0.0)[2]) - hh;
    if cfg.fdm {
        f.map(|_, d| d - 0.2);
    }
    // clip to the base
    f.floor(hh - 0.6);
    f.within(r_top - 0.3);
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    let m = over(f.to_solid()?, 1.0);
    let base = textured_base(25.0, Style::Earth, seed, cfg)?;
    figure(base.union(&m), &[("head_top", head_top)])
}

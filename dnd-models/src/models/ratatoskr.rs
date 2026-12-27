//! Ratatoskr, Small, 25 mm base: the squirrel of Norse mythology that runs up and down the world tree Yggdrasil, carrying messages between the eagle at its top and the dragon Níðhöggr beneath its roots. It dashes head-first down a stretch of the great trunk, bushy tail raised, with a small horn on its snout as in a 17th-century Icelandic manuscript drawing.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{interp, linspace, v, M3, UP, V3};
use crate::kits::common::{arclen, flat_ellipse, gradient, nearest};
use crate::kits::limbs::FlatCone;
use crate::kits::undead::{even, spline};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Ellipsoid, Field, Func, Op, Prim, Sphere, Tube};
use crate::{figure, Built, Cfg, Manifold, Result};
use std::f64::consts::{PI, TAU};

const SEED: u64 = 2099;
const AXIS_Y: f64 = 2.5; // the trunk stands a little behind the center

/// Trunk radius at height z above the base top.
fn trunk_r(z: f64) -> f64 {
    interp(z, &[0.0, 2.0, 5.0, 20.0], &[7.0, 6.3, 5.9, 5.6])
}

/// The trunk: furrowed bark, buttress roots, a splintered break at the top.
fn trunk_ops(cfg: &Cfg, h: f64) -> Vec<Op> {
    let (n_a, n_b) = (Noise3::new(2.2, SEED + 1), Noise3::new(0.8, SEED + 2));
    let V3([q, amp, comb]) = cfg.choose(v(0.6, 1.3, 2.6), v(0.35, 0.9, 1.3));
    let body = move |p: V3| {
        let (dx, dy) = (p[0], p[1] - AXIS_Y);
        let (rho, th, z) = (dx.hypot(dy), dx.atan2(-dy), p[2] - h);
        let furrow = (th * 6.5 + 1.5 * n_a.at(v(p[0], p[1], p[2] * 0.45)) + 0.08 * z).sin().abs();
        let d =
            rho - trunk_r(z) + 0.55 * (1.0 - furrow / 0.55).clamp(0.0, 1.0) - 0.18 + 0.16 * n_b.at(v(p[0], p[1], p[2] * 0.35));
        // the break: a ragged, sloping surface of torn grain, not a saw cut
        // (FDM: broader, lower teeth, as the fine ones come out thinner than 1 mm)
        let ragged = 17.4
            + 0.9 * (th + 2.0).sin()
            + amp * n_b.at(v(p[0] * q, p[1] * q, 0.0 * p[2]))
            + 0.7 * (dx * comb + n_a.at(v(p[0], p[1], 0.0 * p[2]))).sin().abs();
        d.max((h - 1.0 - p[2]).max((z - ragged) * 0.6))
    };

    let mut ops = vec![add(Func(body, v(-7.8, AXIS_Y - 7.8, h - 1.0), v(7.8, AXIS_Y + 7.8, h + 19.8)), 0.0)];
    // buttress roots
    for (th, reach) in [(58.0_f64, 10.6), (128.0, 9.2), (182.0, 8.6), (-66.0, 10.4), (-132.0, 9.2)] {
        let a = th.to_radians();
        let u = v(a.sin(), -a.cos(), 0.0);
        let o = v(0.0, AXIS_Y, h);
        let p = spline(&[o + u * 4.6 + UP * 5.2, o + u * 6.6 + UP * 2.0, o + u * 8.4 + UP * 0.5, o + u * reach - UP * 0.7], 6);
        ops.push(add(Tube::new(&p, &linspace(1.7, 0.6, p.len()).collect::<Vec<_>>(), true), 1.0));
    }
    // the broken top: a torn-out heart and long splinters left standing round it
    let top = v(0.0, AXIS_Y, h + 17.6);
    ops.push(sub(Cone(top - UP * 2.2 + v(0.6, 0.4, 0.0), top + UP * 2.4, 0.3, 2.6), 0.3));
    for (th, rho, z, w) in [
        (24.0, 4.7, 19.3, 1.2),
        (78.0, 4.4, 20.2, 1.35),
        (125.0, 4.6, 18.6, 1.0),
        (172.0, 4.2, 20.7, 1.5),
        (205.0, 4.6, 19.0, 1.0),
        (262.0, 4.5, 20.4, 1.3),
        (318.0, 4.6, 19.2, 1.15),
    ] {
        ops.push(add(Cone(cyl(h, th, rho - 0.2, 15.5), cyl(h, th + 4.0, rho + 0.2, z), w, cfg.r_feature(0.4)), 0.35));
    }
    ops
}

/// World point from the angle round the trunk (degrees, 0 = front), distance from its axis and height.
fn cyl(h: f64, th: f64, rho: f64, z: f64) -> V3 {
    let a = th.to_radians();
    v(rho * a.sin(), AXIS_Y - rho * a.cos(), h + z)
}

/// The bushy tail: a smooth flattened sweep along Q (broad across the trunk, `thick` times as deep), scored
/// with twelve shallow lengthwise grooves (strands of fur), its two edges finely rippled.
fn plume(cfg: &Cfg, line: &[V3], widths: &[f64]) -> impl Prim {
    let s = arclen(line);
    let end = s[s.len() - 1];
    let si: Vec<f64> = linspace(0.0, end, 500).collect();
    let axis = |k: usize| line.iter().map(|q| q[k]).collect::<Vec<_>>();
    let (xs, ys, zs) = (axis(0), axis(1), axis(2));
    let p: Vec<V3> = si.iter().map(|&x| v(interp(x, &s, &xs), interp(x, &s, &ys), interp(x, &s, &zs))).collect();
    let knots: Vec<f64> = linspace(0.0, 1.0, widths.len()).collect();
    let w: Vec<f64> = si.iter().map(|x| interp(x / end, &knots, widths)).collect();
    // across the plume, through it, along it
    let axes: Vec<M3> = gradient(&p)
        .into_iter()
        .map(|t| {
            let t = t.unit();
            let a = v(1.0, 0.25, 0.0).perp(t);
            M3([a, t.cross(a), t])
        })
        .collect();
    let m = V3::splat(w.iter().copied().fold(0.0, f64::max) + 0.6);
    let (lo, hi) = p.iter().fold((p[0], p[0]), |(lo, hi), q| (lo.min(*q), hi.max(*q)));
    let least = cfg.r_haft(0.5);
    let fur = move |q: V3| {
        let i = nearest(&p, q).0;
        let V3([a, b, t]) = axes[i].inv(q - p[i]);
        let h = (w[i] * 0.6).max(least);
        let edge = a.abs() / (a.hypot(b) + 1e-9);
        let side = if a > 0.0 { 1.3 } else { -1.3 };
        let wi = w[i].max(h) + 0.15 * (si[i] * TAU / 1.1 + side).sin() * edge.powi(4);
        // blunt, printable edges
        let k = ((a / wi).abs().powf(3.2) + (b / h).powi(2) + (t / h).powi(2)).sqrt();
        let phi = (b / h).atan2(a / wi);
        let groove = 0.12 * (1.0 - (6.0 * phi + 0.35 * (si[i] * 0.9).sin()).sin().abs() / 0.55).clamp(0.0, 1.0);
        (k - 1.0) * h + groove
    };
    Func(fur, lo - m, hi + m)
}

/// Ratatoskr, head down on the front of the trunk.
fn squirrel(cfg: &Cfg, f: &mut Field, h: f64) {
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let c = |th: f64, rho: f64, z: f64| cyl(h, th, rho, z);

    // body: seamless sweep hugging the bark, slim at chest and waist, round at the hips
    let p = spline(&[c(-7.0, 7.5, 9.0), c(-3.0, 6.8, 10.6), c(3.0, 6.9, 12.2), c(9.0, 7.3, 13.8), c(12.0, 6.8, 15.3)], 10);
    let s = arclen(&p);
    let r = s
        .iter()
        .map(|x| interp(x / s[s.len() - 1], &[0.0, 0.3, 0.55, 0.78, 1.0], &[1.2, 1.35, 1.25, 1.6, 1.15]))
        .collect::<Vec<_>>();
    f.add(Tube::new(&p, &r, true), 0.0);

    // head: round, with a short snout; nose down and a little out from the bark
    let hc = c(-10.0, 8.0, 8.1);
    let rad = v(hc[0], hc[1] - AXIS_Y, 0.0).unit();
    let fwd = (rad * 0.62 - UP * 0.78).unit();
    let hz = (rad * 0.78 + UP * 0.62).unit();
    let hy = -fwd;
    let hx = hy.cross(hz).unit();
    let rs = M3([hx, hy, hz]);
    let k = 1.12;
    let l = |x: f64, y: f64, z: f64| hc + rs * v(x, y, z) * k;
    let e = |c: V3, r: V3| Ellipsoid(hc + rs * c * k, r * k, rs);
    f.add(e(v(0.0, 0.05, 0.1), v(1.85, 1.7, 1.75)), 0.45);
    // snout
    f.add(Cone(l(0.0, -0.9, -0.3), l(0.0, -2.3, -0.35), 1.15 * k, 0.7 * k), 0.3);
    for sx in [-1.0, 1.0] {
        // cheeks
        f.add(e(v(sx * 0.75, -0.5, -0.55), v(0.85, 0.9, 0.7)), 0.3);
    }

    // legs and feet, gripping the bark
    let mut feet = Vec::new();
    for sx in [-1.0, 1.0] {
        // short forelegs, small hands
        let (sh, el) = (c(-4.0 + sx * 7.0, 6.8, 10.4), c(-6.0 + sx * 19.0, 6.9, 10.0));
        let ft = c(-8.0 + sx * 22.0, 6.1, 8.5 + 0.4 * sx);
        f.add(Tube::new(&[sh, el, ft], &[0.65, 0.5, 0.42], true), 0.25);
        feet.push((ft, -8.0 + sx * 22.0, -1.0, sx, 0.95));
        // rounded haunch, knee drawn down beside it, long hind foot turned back up the trunk
        let (hip, knee) = (c(10.0 + sx * 13.0, 7.0, 14.0), c(9.0 + sx * 34.0, 7.0, 12.2));
        let (heel, ft) = (c(11.0 + sx * 40.0, 6.5, 13.8), c(12.0 + sx * 40.0, 6.1, 16.3 + 0.3 * sx));
        let h_r = M3([(p[p.len() - 1] - p[0]).cross(rad).unit(), rad, (p[p.len() - 1] - p[0]).unit()]);
        // haunch
        f.add(Ellipsoid(c(10.0 + sx * 17.0, 7.0, 13.7), v(1.1, 1.35, 1.85), h_r), 0.45);
        f.add(Tube::new(&[hip, knee, heel], &[0.95, 0.75, 0.55], true), 0.15);
        // long foot
        f.add(Tube::new(&[heel, ft], &[0.58, 0.5], true), 0.15);
        feet.push((ft, 12.0 + sx * 40.0, 1.0, sx, 1.1));
    }
    for (ft, th, up, sx, ln) in feet.iter().copied() {
        let a = th.to_radians();
        let side = v(a.cos(), a.sin(), 0.0);
        let out = v(a.sin(), -a.cos(), 0.0);
        f.add(Sphere(ft, 0.5), 0.15);
        for j in [-1.0, 0.0, 1.0] {
            let d = (UP * up + side * (j * 0.65 + sx * 0.25)).unit();
            let q = ft + d * ln - out * 0.1;
            f.add(Cone(ft + d * 0.2 + out * 0.1, q, 0.34, rf(0.25)), 0.06);
            // claw
            f.add(Cone(q, q + d * 0.35 - out * 0.35, rf(0.25), rf(0.18)), 0.03);
        }
    }

    // short fur on the body: fine strands running along it

    let nf = Noise3::new(0.55, SEED + 5);
    // leave the bark as it is

    f.ripple(0.4, |p| {
        let bark = ((p[0].hypot(p[1] - AXIS_Y) - 6.3) / 0.4).clamp(0.0, 1.0);
        0.09 * nf.at(v(p[0] * 1.5, p[1] * 1.5, p[2] * 0.45)) * bark
    });

    // face
    for sx in [-1.0, 1.0] {
        let e = l(sx * 1.25, -0.7, 0.42);
        let ring = l(sx * 1.45, -0.77, 0.48);
        f.sub(Sphere(ring, 0.72), 0.08);
        // big round eye
        f.add(Sphere(e, 0.64), 0.03);
        // pupil
        f.sub(Sphere(e + (ring - e).unit() * 0.68, 0.19), 0.03);
        // upright pointed ears, each with a tuft
        let d = (hx * sx * 0.65 + hy * 0.6 + hz * 0.48).unit();
        let b = l(sx * 1.0, 0.35, 1.2);
        let t = b + d * 1.45;
        // broad face to the front
        let side = d.cross(v(0.0, -1.0, 0.35)).unit();
        f.add(FlatCone::new(b - d * 0.35, t, 1.2, rf(0.3), fp(0.9, 1.1), side).rounded(0.3), 0.12);
        let front = side.cross(d).unit() * (if side.cross(d)[1] < 0.0 { 1.0 } else { -1.0 });
        // hollow of the ear
        f.sub(Cone(b + d * 0.3 + front * 0.6, b + d * 1.05 + front * 0.6, 0.34, 0.14), 0.05);
        // tuft
        f.add(Cone(t - d * 0.2, t + (d + hy * 0.3).unit() * 0.75, rf(0.36), rf(0.2)), 0.05);
        // nostrils
        f.sub(Sphere(l(sx * 0.26, -2.9, -0.2), 0.14), 0.03);
    }
    // nose
    f.add(e(v(0.0, -2.75, -0.25), v(0.36, 0.3, 0.3)), 0.1);
    // mouth
    f.sub(Cone(l(-0.5, -2.35, -0.75), l(0.5, -2.35, -0.75), 0.13, 0.13), 0.04);
    // the little horn, forward and up
    let a = l(0.0, -1.95, 0.25);
    f.add(Cone(a, a + rs * (v(0.0, -0.5, 0.87).unit() * 1.45), 0.45, rf(0.12)), 0.08);

    // bushy tail: up from the rump, out in an S and back to rest on the broken top
    let qs = spline(
        &[
            c(12.0, 6.8, 14.9),
            c(20.0, 8.6, 15.7),
            c(31.0, 9.4, 17.9),
            c(38.0, 8.8, 20.9),
            c(42.0, 8.0, 23.0),
            c(44.0, 6.4, 23.1),
            c(44.0, 5.1, 21.2),
            c(43.0, 4.8, 18.6),
        ],
        10,
    );
    f.add(plume(cfg, &qs, &[1.0, 1.7, 2.4, 2.8, 2.7, 2.3, 1.7, 0.9]), 0.2);
}

/// The eagle's feather and fallen leaves.
fn litter(cfg: &Cfg, f: &mut Field, h: f64) {
    let rf = |r| cfg.r_feature(r);
    let (a, b) = (v(-6.8, -5.2, h + 0.45), v(-0.6, -8.4, h + 0.45));
    let d = (b - a).unit();
    let side = UP.cross(d);
    let mid = (a + b) / 2.0 + side * 0.25;
    let (q0, q1) = (a + d * 1.3, b);
    f.add(FlatCone::new(q0, mid, 0.5, 1.25, 0.7, side).rounded(0.25), 0.05);
    f.add(FlatCone::new(mid, q1, 1.25, rf(0.25), 0.7, side).rounded(0.25), 0.05);
    // notches in the vane
    for (u, sg) in [(0.32, 1.0), (0.6, -1.0), (0.72, 1.0)] {
        let p = a + (b - a) * u + side * sg * 1.35;
        f.sub(Cone(p + UP * 0.2, p - side * sg * 0.95 - d * 0.6, 0.36, 0.08), 0.03);
    }
    f.add(even(&spline(&[a, mid + UP * 0.35, b - d * 0.5 + UP * 0.2], 8), rf(0.33)), 0.04);
    let mut rng = Rng::new(SEED + 8);
    for (x, y) in [(5.2, -7.8), (8.2, -4.6), (-9.3, 1.0), (3.0, -9.4), (-8.0, 6.0)] {
        let t = rng.uniform(0.0, PI);
        let u = v(t.cos(), t.sin(), 0.0);
        let c = v(x, y, h + 0.3);
        f.add(flat_ellipse(c, u, UP.cross(u), UP, 1.35, 0.8, 0.34), 0.1);
        f.add(Cone(c - u * 1.8 + UP * 0.1, c + u * 1.1 + UP * 0.3, rf(0.16), rf(0.12)), 0.05);
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let (_, h, r_top) = base_dims(DIAM);
    let hs = cfg.vox(fp(0.1, 0.105));
    let mut f = Field::new(v(-r_top, -r_top, h - 0.8), v(r_top, r_top, h + 26.0), hs);
    f.apply_ops(&trunk_ops(cfg, h));

    // top of the splintered trunk
    let head_top = f.near_surface(1e9).into_iter().map(|p| if f.sample(p) < 0.0 { p[2] } else { h }).fold(h, f64::max) - h;
    squirrel(cfg, &mut f, h);
    litter(cfg, &mut f, h);
    f.floor(h - 0.6);
    f.within(r_top - 0.15);
    let base = textured_base(DIAM, Style::Earth, SEED, cfg)?;
    figure(Manifold::batch_union(&[base, f.to_solid()?]), &[("head_top", head_top)])
}

//! Fomorian, Huge, on the 50 mm Large base like the other Huge figures (#1129): a misshapen giant of the Underdark
//! lumbering forward with a stone-headed greatclub raised and its evil eye fixed on its next victim.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, Pair, UP, V3, interp, linspace, rot, v};
use crate::kits::loft;
use crate::kits::monster::undead::ik;
use crate::kits::undead::spline;
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Func, Local, Prim, Ring, Sphere, Tube, add};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const GROW: f64 = 0.12;
/// Finger or toe from b along d, bending toward n by `curl` radians at each joint, with a broad nail on top.
fn digit(f: &mut Field, b: V3, d: V3, n: V3, ln: f64, r: f64, curl: V3, k: f64) {
    let (mut p, mut a) = (b, 0.0);
    let mut pts = vec![p];
    for (c, l) in curl.0.into_iter().zip([0.45, 0.32, 0.23].into_iter()) {
        a += c;
        p = p + (d * a.cos() + n * a.sin()) * ln * l;
        pts.push(p);
    }
    let rs = vec![r * 1.05, r * 0.96, r * 0.9, r * 0.84];
    for i in 0..3 {
        f.add(Cone(pts[i], pts[i + 1], rs[i], rs[i + 1]), k);
        f.add(Sphere(pts[i] - n * r * 0.12, rs[i] * 1.13), k); // knuckle
    }
    let (e, o) = (d * a.cos() + n * a.sin(), d * -a.sin() + n * a.cos());
    f.add(Ellipsoid(pts[3] - o * r * 0.42 + e * r * 0.55, v(r * 0.72, r * 0.5, r * 1.05), M3([o.cross(e), o, e])), 0.04);
}

/// Warts at random directions round the given centres; keep(p, normal) filters them.
fn wart_field(f: &mut Field, rng: &mut Rng, centres: &[(V3, f64)], count: usize, r0: f64, r1: f64, keep: impl Fn(V3) -> bool) {
    let mut pp = Vec::new();
    for _ in 0..count {
        let (c, rad) = centres[rng.integers(0, (centres.len()) as i64) as usize];
        let d = rng.normal3(0.0, 1.0).unit();
        if let Some(p) = f.surface_point(c, d, rad) {
            if keep(p) {
                pp.push((p, d, rng.uniform(r0, r1)));
            }
        }
    }
    for (p, d, r) in pp.iter().copied() {
        f.add(Sphere(p - d * r * 0.4, r), 0.3);
    }
}

/// Dripstone: a column narrowing in uneven steps, with vertical flutes.
fn stalagmite(x: f64, y: f64, h: f64, r: f64, hh: f64, nz: &Noise3, lean: [f64; 2], top: f64) -> impl Prim + '_ {
    let (a, b) = (v(x, y, hh - 0.4), v(x + lean[0], y + lean[1], hh + h));
    let fn_ = move |p: V3| {
        let t = ((p[2] - a[2]) / (b[2] - a[2])).clamp(0.0, 1.0);
        let (dx, dy) = (p[0] - a[0] - (b[0] - a[0]) * t, p[1] - a[1] - (b[1] - a[1]) * t);
        let th = dy.atan2(dx);
        let rad = top + (r - top) * (1.0 - t).powf(1.35);
        let step = 0.16 * (t * h * 1.7 + 1.2 * (th + x).sin()).sin() + 0.1 * (7.0 * th + 2.0 * t + y).sin();
        let rad = rad * (1.0 + step * (rad - 0.6).clamp(0.0, 1.0) * 0.8)
            + 0.12 * nz.at(v(p[0] * 0.9, p[1] * 0.9, p[2] * 0.35)) * (rad - 0.7).clamp(0.0, 1.0);
        let side = ((dx * dx + dy * dy).sqrt() - rad) * 0.8;
        if p[2] > b[2] { (dx * dx + dy * dy + (p[2] - b[2]).powi(2)).sqrt() - top } else { side }
    };
    let m = r * 1.45 + 0.4;
    Func(fn_, a.min(b) - v(m, m, 0.3), a.max(b) + v(m, m, top + 0.3))
}

/// Ragged hide kilt: a solid, flaring skirt with deep folds and a torn hem.
fn skirt(c: V3, rx: f64, ry: f64, z1: f64, hem: f64, seed: u64) -> impl Prim {
    let ph = Rng::new(seed).uniforms(0.0, 6.28, 6);
    let fn_ = move |p: V3| {
        let (dx, dy) = (p[0] - c[0], p[1] - c[1]);
        let th = (dy / ry).atan2(dx / rx);
        let t = ((z1 - p[2]) / (z1 - hem)).clamp(0.0, 1.3);
        let fold = (9.0 * th + 1.1 * (2.0 * th + ph[0]).sin()).sin() + 0.5 * (17.0 * th + ph[1]).sin();
        let q = 1.0 + 0.2 * t + 0.045 * fold * (t * 1.6).min(1.0);
        let rr = ((dx / rx).powi(2) + (dy / ry).powi(2)).sqrt();
        let side = (rr - q) * rx.min(ry) * 0.85;
        let tear = hem + 1.0 * (5.0 * th + ph[2]).sin() + 0.8 * (6.5 * th + ph[3]).sin().abs() - 0.4;
        let under = tear + 1.8 * (1.0 - rr).clamp(0.0, 1.0) - p[2]; // hollowed a little from below
        side.max(under * 0.75).max(p[2] - z1)
    };
    let e = 1.35;
    Func(fn_, v(c[0] - rx * e, c[1] - ry * e, hem - 2.6), v(c[0] + rx * e, c[1] + ry * e, z1))
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1129;
    let diam = 50.0;
    let (r_b, hhh, r_top) = base_dims(diam);
    let mut f = Field::new(v(-r_b - 0.4, -r_b - 0.4, hhh - 0.7), v(r_b + 0.4, r_b + 0.4, hhh + 58.0), cfg.vox(0.18));
    let pp = |x: f64, y: f64, z: f64| v(x, y, hhh + z);
    let mut rng = Rng::new(seed);
    let nz = Noise3::new(1.0, seed);
    let stone =
        |p: V3| 0.3 * nz.at(v(p[0] * 0.45, p[1] * 0.45, p[2] * 0.45)) + 0.1 * nz.at(v(p[0] * 1.4, p[1] * 1.4, p[2] * 1.4));
    // trunk
    let (pelvis, belly, chest) = (pp(0.2, 3.2, 16.4), pp(0.4, 0.2, 20.6), pp(-0.6, 1.6, 28.4));
    let mc = rot(26.0, 7.0, 6.0);
    let cc = Local { c: chest, r: mc, s: 1.0 };
    let mut ops = Vec::new();
    ops.push(add(Ellipsoid(pelvis, v(6.6, 5.2, 4.6), M3::ID), 0.0));
    ops.push(add(Ellipsoid(belly, v(7.6, 6.9, 6.0), rot(-8.0, 4.0, 0.0)), 1.6));
    ops.push(add(cc.ell(v(0.0, 0.0, 0.0), v(8.8, 6.2, 6.6), M3::ID), 2.0));
    ops.push(add(cc.ell(v(-3.4, 4.2, 4.0), v(6.2, 4.8, 4.8), M3::ID), 1.8)); // hump
    ops.push(add(cc.ell(v(-5.0, 6.6, 6.0), v(2.6, 2.3, 2.3), M3::ID), 1.0));
    for [sx, q] in [[-1.0, 1.12], [1.0, 0.9]] {
        // sagging pectorals
        ops.push(add(cc.ell(v(sx * 3.5, -4.5, 0.0), v(3.7 * q, 2.0 * q, 2.7 * q), rot(12.0, sx * 12.0, 0.0)), 0.5));
        ops.push(add(cc.ell(v(sx * 4.0, -6.1, -1.3), v(0.55, 0.4, 0.5), M3::ID), 0.2));
    }
    // legs: the right long and thick, the left thinner, with four toes
    let feet = Pair([(pp(-9.2, 4.6, 2.6), v(-0.5, -1.0, 0.0), 1.12), (pp(8.6, -3.4, 2.6), v(0.12, -1.0, 0.0), 0.95)]);
    let knees = Pair([pp(-10.2, -1.2, 11.4), pp(8.8, -6.0, 10.6)]);
    for sx in [-1.0, 1.0] {
        let (an, _, q) = feet[sx];
        let (hip, kn) = (pelvis + v(sx * 4.3, -0.6, -1.0), knees[sx]);
        let u = (kn - hip).unit();
        ops.push(add(loft::muscle(hip - u, kn + u * 0.4, 4.1 * q, 3.9 * q, 0.5), 0.9));
        ops.push(add(Cone(hip, kn, 3.7 * q, 2.6 * q), 0.8));
        ops.push(add(Sphere(kn - v(0.0, 0.5, 0.0), 2.55 * q), 0.4));
        ops.push(add(Ellipsoid(kn + v(0.0, -2.3 * q, 0.1), v(1.5 * q, 0.9, 1.6 * q), M3::ID), 0.4)); // kneecap
        ops.push(add(Cone(kn, an, 2.3 * q, 1.75 * q), 0.4));
        ops.push(add(loft::muscle(kn + v(0.0, 0.9, -0.4), an + v(0.0, 0.8, 1.6), 2.4 * q, 2.6 * q, 0.5), 0.5));
        ops.push(add(Cone(an + v(0.0, 1.2, 2.5), an + v(0.0, 1.6, -1.0), 0.75, 0.9), 0.5)); // Achilles tendon
    }
    // arms: the right huge, the left thin and long
    let (sh_r, sh_l) = (cc.p(v(-9.4, -0.6, 3.0)), cc.p(v(8.6, -0.8, 2.6)));
    let (wr_r, wr_l) = (pp(-16.4, -11.4, 27.2), pp(15.6, -13.2, 24.2));
    let el_r = ik(sh_r, wr_r, 10.4, 9.8, v(-0.6, 0.0, -1.0));
    let el_l = ik(sh_l, wr_l, 10.6, 11.0, v(0.9, 0.5, -0.9));
    for (sh, el, wr, q) in [(sh_r, el_r, wr_r, 1.32), (sh_l, el_l, wr_l, 0.76)] {
        let (u, vv) = ((el - sh).unit(), (wr - el).unit());
        let fr = (vv - u * vv.dot(u)).unit();
        ops.push(add(Ellipsoid(sh, v(3.5 * q, 3.4 * q, 3.5 * q), M3::ID), 1.2));
        ops.push(add(loft::muscle(sh - u * 2.0 * q, sh + u * 5.2 * q, 3.3 * q, 3.2 * q, 0.5), 0.6)); // deltoid
        ops.push(add(Cone(sh, el, 2.6 * q, 1.9 * q), 0.6));
        ops.push(add(loft::muscle(sh + u * 2.2 + fr * 1.1 * q, el - u * 0.5 + fr * 0.8 * q, 2.0 * q, 1.9 * q, 0.5), 0.3));
        ops.push(add(loft::muscle(sh + u * 2.2 - fr * 1.2 * q, el - u * 0.3 - fr * 0.7 * q, 2.1 * q, 1.9 * q, 0.5), 0.3));
        ops.push(add(Sphere(el - fr * 0.5 * q, 2.0 * q), 0.35));
        ops.push(add(Cone(el, wr, 2.0 * q, 1.45 * q), 0.45));
        ops.push(add(loft::muscle(el - vv * 0.4, el + vv * 6.8, 2.6 * q, 2.45 * q, 0.5), 0.45));
        ops.push(add(loft::muscle(el - vv * 0.8 - fr * 0.9 * q, el + vv * 6.0 - fr * 0.6 * q, 1.5 * q, 1.5 * q, 0.5), 0.25));
    }
    // neck
    let hc = pp(3.2, -9.6, 33.6);
    ops.push(add(Cone(cc.p(v(0.4, -0.2, 4.6)), hc + v(-0.4, 2.0, -0.6), 5.0, 3.7), 1.4));
    for sx in [-1.0, 1.0] {
        ops.push(add(Cone(cc.p(v(sx * 2.6, -4.6, 4.2)), hc + v(sx * 2.6, 1.2, -1.4), 0.8, 0.9), 0.6)); // neck cords
    }
    f.apply_ops(&ops);
    // ribs on the wasted left side and the knobs of the spine, laid on the skin
    for i in 0..4 {
        let q = linspace(0.0, 1.0, 9)
            .filter_map(|t| {
                f.surface_point(
                    cc.p(v(0.0, 0.0, -0.6 - 1.45 * i as f64 - 0.9 * t)),
                    mc * v((t * 1.25 - 0.35).cos(), -(t * 1.25 - 0.35).sin(), 0.0).unit(),
                    12.0,
                )
            })
            .collect::<Vec<_>>();
        f.add(Tube::new(&q, &linspace(0.1, PI - 0.1, 9).map(|tt| 0.25 + 0.4 * tt.sin()).collect::<Vec<_>>(), false), 0.45);
    }
    for i in 0..9 {
        if let Some(q) = f.surface_point(cc.p(v(-1.6 + 0.2 * i as f64, 0.0, 5.6 - 1.55 * i as f64)), mc * v(0.0, 1.0, 0.1), 14.0)
        {
            if q[2] > hhh + 19.0 {
                f.add(Ellipsoid(q, v(0.95, 0.8, 0.7), mc), 0.5);
            }
        }
    }
    // belly: creases of the paunch, and the navel
    for [dz, w] in [[-1.6_f64, 1.0], [1.9, 0.85]] {
        let mut pts = Vec::new();
        for a in linspace(-62.0, 62.0, 17) {
            let d = v(a.to_radians().sin(), -a.to_radians().cos(), 0.0);
            if let Some(p) = f.surface_point(belly + v(0.0, 0.0, dz + 0.9 * (a * 1.4).to_radians().cos() * -dz.signum()), d, 12.0)
            {
                pts.push(p + d * 0.05);
            }
        }
        f.sub(
            Tube::new(
                &pts,
                &linspace(0.05, PI - 0.05, pts.len()).map(|tt| 0.12 + 0.36 * w * tt.sin()).collect::<Vec<_>>(),
                false,
            ),
            0.35,
        );
    }
    let nv = f.surface_point(belly + v(0.2, 0.0, -0.1), v(0.02, -1.0, 0.0), 12.0).ok_or("no skin where nv belongs")?;
    f.add(Ring(nv, v(0.0, -1.0, 0.1).unit(), 0.8, 0.35), 0.3);
    f.sub(Sphere(nv + v(0.0, -0.1, 0.0), 0.55), 0.15);
    // feet
    for sx in [-1.0, 1.0] {
        let (an, toe, q) = feet[sx];
        let d = toe.unit();
        let w = UP.cross(d);
        let w = if (w[0] * sx) < 0.0 { w } else { -w }; // inner side
        let g = an - UP * (an[2] - hhh - 1.3);
        let mm = M3([d.cross(UP), d, UP]);
        f.add(Ellipsoid(g - d * 0.9 + UP * 0.4, v(2.1 * q, 2.1 * q, 1.7), M3::ID), 0.7);
        f.add(Ellipsoid(g + d * 2.1 + UP * 0.2, v(2.8 * q, 3.6 * q, 1.45), mm), 0.8);
        let n = if sx < 0.0 { 5 } else { 4 };
        for i in 0..n {
            let t = 1.0 - 2.0 * i as f64 / (n as f64 - 1.0); // +1 is the big toe
            let e = (d + w * (if sx < 0.0 { 0.22 * t } else { 0.35 })).unit();
            let r = (0.95 + (if i == 0 { 0.38 } else { 0.0 }) - 0.07 * i as f64) * q;
            digit(
                &mut f,
                g + d * (4.6 - 0.45 * i as f64) * q + w * 2.2 * t * q - UP * 0.1,
                e,
                -UP,
                (2.7 - 0.2 * i as f64) * q,
                r,
                v(-0.15, 0.3, 0.25),
                0.12,
            );
        }
        for t in [-0.5, 0.0, 0.5] {
            // tendons
            f.add(Cone(g + d * 0.6 + w * t * 1.4 + UP * 1.55, g + d * 4.0 + w * t * 3.4 + UP * 0.85, 0.35, 0.42), 0.35);
        }
    }
    // kilt, belt, trophies
    let waist = hhh + 17.6;
    let kc = v(0.2, 1.7, 0.0);
    f.add(
        Displace(skirt(kc, 7.0, 6.4, waist, hhh + 9.4, seed), |p: V3| 0.09 * nz.at(v(p[0] * 1.6, p[1] * 1.6, p[2] * 0.6)), 0.1),
        0.12,
    );
    let belt = linspace(0.0, 2.0 * PI, 73)
        .map(|a| kc + v(7.25 * a.cos(), 6.6 * a.sin(), waist + 0.1 - 0.9 * (-a.sin()).max(0.0)))
        .collect::<Vec<_>>();
    let r_strand = cfg.pick(0.62, 0.68);
    for s in [0.0, PI] {
        // two-strand rope
        let mut pts = Vec::new();
        for i in 0..belt.len() * 3 - 2 {
            let u = i as f64 / 3.0;
            let j = (u as usize).min(belt.len() - 2);
            let p = belt[j] + (belt[j + 1] - belt[j]) * (u - j as f64);
            let o = (p - v(kc[0], kc[1], p[2])).unit();
            let a = 2.0 * PI * 22.0 * u / (belt.len() as f64 - 1.0) + s;
            pts.push(p + (o * a.cos() + UP * a.sin()) * 0.5);
        }
        f.add(Tube::new(&pts, &vec![r_strand; pts.len()], false), 0.08);
    }
    let knot = kc + v(-3.4, -6.5, waist - 0.9);
    f.add(Ellipsoid(knot, v(1.35, 1.1, 1.15), M3::ID), 0.15);
    f.add(loft::cord(&[knot, knot + v(-0.5, -0.9, -1.8), knot + v(-0.3, -0.7, -4.4)], &[0.6, 0.55, 0.6]), 0.1);
    f.add(loft::cord(&[knot, knot + v(0.8, -0.9, -1.6), knot + v(1.3, -0.8, -3.4)], &[0.6, 0.55, 0.6]), 0.1);
    // skull trophy
    let ss = Local { c: kc + v(1.7, -8.1, waist - 3.6), r: rot(14.0, 8.0, 8.0), s: 1.0 };
    f.add(ss.cone(v(0.0, 1.0, 3.6), v(0.0, 0.2, 1.4), 0.55, 0.55), 0.1);
    f.add(ss.ell(v(0.0, 0.0, 0.3), v(1.75, 1.9, 1.7), M3::ID), 0.05);
    f.add(ss.ell(v(0.0, -0.9, -1.35), v(1.1, 1.0, 1.0), M3::ID), 0.35);
    for sx in [-1.0, 1.0] {
        f.add(ss.ell(v(sx * 1.15, -1.05, -0.7), v(0.5, 0.55, 0.4), M3::ID), 0.15);
        f.sub(ss.sphere(v(sx * 0.72, -1.95, -0.15), 0.52), 0.1);
    }
    f.sub(ss.ell(v(0.0, -2.0, -0.95), v(0.25, 0.5, 0.36), M3::ID), 0.06);
    for x in [-0.36, 0.0, 0.36] {
        f.sub(ss.cuboid(v(x, -1.95, -1.95), v(0.07, 0.35, 0.4), 0.0, M3::ID), 0.03);
    }
    // pouch at the left hip
    let b = kc + v(7.4, -3.2, waist - 2.8);
    f.add(
        Displace(
            Ellipsoid(b, v(1.7, 1.7, 2.1), M3::ID),
            |p: V3| 0.1 * (7.0 * (p[1] - b[1]).atan2(p[0] - b[0])).sin() * (p[2] - b[2] + 1.0).clamp(0.0, 1.0),
            0.12,
        ),
        0.1,
    );
    f.add(Ring(b + v(0.0, 0.0, 1.75), UP, 0.85, 0.42), 0.08);
    f.add(Ellipsoid(b + v(0.0, 0.0, 2.4), v(1.2, 1.2, 0.7), M3::ID), 0.12);
    // greatclub, raised and tipped back
    let ca = v(-0.13, 0.62, 0.78).unit();
    let grip = wr_r + v(0.3, -1.5, 1.2);
    let (c0, c1) = (grip - ca * 5.0, grip + ca * 25.5);
    let e1 = ca.cross(UP).unit();
    let e2 = ca.cross(e1);
    let trunk = |p: V3| {
        let q = vec![p[0] - c0[0], p[1] - c0[1], p[2] - c0[2]];
        let ll = (c1 - c0).len();
        let t = (0..3).map(|i| q[i] * ca[i]).sum::<f64>();
        let [u, vv] = [e1, e2].map(|e| (0..3).map(|i| q[i] * e[i]).sum::<f64>());
        let s = (t / ll).clamp(0.0, 1.0);
        let u = u - 0.5 * (s * 7.0).sin() * (s - 0.3).clamp(0.0, 1.0);
        let (th, rr) = (vv.atan2(u), (u * u + vv * vv).sqrt());
        let rough = ((s - 0.32) * 8.0).clamp(0.0, 1.0);
        let rad = 1.25
            + 1.75 * ((s - 0.25) / 0.75).clamp(0.0, 1.0).powf(1.3)
            + rough * 0.2 * (4.0 * th + 0.25 * t + 0.8 * nz.at(v(p[0] * 0.4, p[1] * 0.4, p[2] * 0.4))).sin().abs()
            + 0.45 * (-((t - 0.5) / 0.9).powi(2)).exp();
        ((rr - rad) * 0.85).max((-t - 0.2).max(t - ll))
    };
    f.add(Func(trunk, c0.min(c1) - V3::splat(3.6), c0.max(c1) + V3::splat(3.6)), 0.05);
    for (t, a, r) in [(12.5_f64, 0.6_f64, 1.0_f64), (16.5, 3.4, 1.15), (15.0, 5.2, 0.85)] {
        // knots and stubs
        let o = e1 * a.cos() + e2 * a.sin();
        let p = c0 + ca * t;
        f.add(Cone(p, p + o * (2.3 + r * 0.7) + ca * 0.5, r * 1.1, r * 0.7), 0.5);
    }
    let bl = c0 + ca * 28.0; // boulder in the split end
    let mb = M3([e1, e2, ca]);
    f.add(Displace(Ellipsoid(bl, v(4.5, 4.0, 4.7), mb * rot(10.0, 14.0, 20.0)), |p: V3| 1.3 * stone(p), 0.6), 0.15);
    for _ in 0..7 {
        // facets
        let o = (rng.normal3(0.0, 1.0) + ca * 0.5).unit();
        f.sub(
            Cuboid(
                bl + o * 6.7,
                v(3.2, 3.2, 2.7),
                0.2,
                M3([o.cross(v(0.3, 0.5, 0.8)).unit(), o.cross(o.cross(v(0.3, 0.5, 0.8)).unit()), o]),
            ),
            0.2,
        );
    }
    for i in 0..3 {
        // prongs of the split trunk that hold it
        let a = 0.5 + 2.0 * PI * i as f64 / 3.0;
        let o = e1 * a.cos() + e2 * a.sin();
        f.add(
            loft::cord(
                &[bl - ca * 5.2 + o * 1.8, bl - ca * 2.6 + o * 4.0, bl + ca * 0.2 + o * 4.6, bl + ca * 2.6 + o * 3.9],
                &[1.3, 1.1, 0.95, 0.65],
            ),
            0.15,
        );
    }
    for [s, tl] in [[-0.6, 0.3], [0.9, -0.28], [0.2, 0.05]] {
        // lashing, pulled tight round the stone and the prongs
        let q = linspace(0.0, 2.0 * PI, 49)
            .filter_map(|a| f.surface_point(bl + ca * s, (e1 * a.cos() + e2 * a.sin() + ca * tl * a.cos()).unit(), 8.0))
            .collect::<Vec<_>>();
        let n = q.len() - 1;
        let q = (0..=n).map(|i| (q[(i + n - 1) % n] + q[i % n] * 2.0 + q[(i + 1) % n]) / 4.0).collect::<Vec<_>>();
        f.add(Tube::new(&q, &vec![cfg.pick(0.55, 0.62); 49], false), 0.08);
    }
    for i in 0..4 {
        f.add(Ring(bl - ca * (5.0 + 0.95 * i as f64), ca.unit(), 2.95 - 0.08 * i as f64, 0.55), 0.06);
    }
    // the fist
    let o = (wr_r - grip - ca * (wr_r - grip).dot(ca)).unit(); // from the haft toward the wrist
    let mut w = ca.cross(o);
    if w[0] < 0.0 {
        w = -w;
    }
    let pc = grip + o * 2.0;
    f.add(Ellipsoid(pc, v(3.1, 1.75, 2.4), M3([ca, o, ca.cross(o)])), 0.6);
    f.add(Cone(wr_r, pc, 1.95, 1.9), 0.6);
    for i in 0..4 {
        // fingers wrap round the outside of the haft and back to the palm: straight phalanges, big knuckles
        let ax = grip + ca * (2.75 - 1.8 * i as f64);
        let rrr = [2.1, 2.3, 2.25, 2.05][i];
        let q = [v(0.35_f64, 1.15_f64, 0.0_f64), v(1.45, 1.32, 0.12), v(2.85, 1.12, 0.0), v(4.1, 0.95, -0.1)]
            .into_iter()
            .map(|V3([a, m, z])| ax + (o * a.cos() - w * a.sin()) * rrr * m + ca * z)
            .collect::<Vec<_>>();
        let rs = [1.02, 0.98, 0.9, 0.82];
        for j in 0..3 {
            f.add(Cone(q[j], q[j + 1], rs[j] * 0.95, rs[j + 1] * 0.9), if j > 0 { 0.06 } else { 0.2 });
            f.add(Sphere(q[j + 1], rs[j + 1] * 1.1), 0.12);
        }
        let (t, u) = ((q[3] - q[2]).unit(), (q[3] - ax).unit());
        f.add(Ellipsoid(q[3] + u * 0.5 + t * 0.35, v(0.62, 0.4, 0.85), M3([u.cross(t), u, t])), 0.04); // nail
    }
    let pts =
        linspace(0.2, 2.6, 10).map(|a| grip + ca * (3.1 + 0.3 * a.sin()) + (o * a.cos() + w * a.sin()) * 2.1).collect::<Vec<_>>();
    f.add(Tube::new(&pts, &linspace(1.15, 0.92, 10).collect::<Vec<_>>(), false), 0.1);
    // the left hand: long bony fingers, reaching
    let vv = (wr_l - el_l).unit();
    let d = (vv * 0.35 + v(0.1, -1.0, 0.25)).unit();
    let n = (v(-0.35, -0.1, -1.0) - d * v(-0.35, -0.1, -1.0).dot(d)).unit();
    let w = d.cross(n);
    let w = if w[0] < 0.0 { w } else { -w }; // thumb side
    let mut mm = M3([w, n, d]);
    mm.0[0] = mm.0[0] * mm.0[0].dot(mm.0[1].cross(mm.0[2])).signum();
    f.add(Ellipsoid(wr_l + d * 1.8, v(2.35, 1.15, 2.6), mm), 0.7);
    for i in 0..4 {
        let t = 1.0 - 2.0 * i as f64 / 3.0;
        let b = wr_l + d * (3.6 - 0.4 * t * t) + w * 1.9 * t;
        f.add(Cone(wr_l + d * 0.4 + w * 0.6 * t - n * 0.6, b - n * 0.35, 0.36, 0.45), 0.3);
        let e = (d + w * 0.3 * t - n * 0.12).unit();
        let nn = (n - e * n.dot(e)).unit();
        digit(
            &mut f,
            b,
            e,
            nn,
            [5.9, 6.4, 6.0, 4.9][i],
            0.76,
            vec![v(0.0, 0.42, 0.42), v(-0.12, 0.36, 0.45), v(0.12, 0.5, 0.4), v(0.0, 0.6, 0.45)][i],
            0.12,
        );
    }
    let e = (w * 0.95 + d * 0.6 + n * 0.45).unit();
    let nn = (d - e * d.dot(e)).unit();
    f.add(Ellipsoid(wr_l + d * 1.2 + w * 1.4 + n * 0.4, v(1.0, 0.95, 1.5), mm), 0.4);
    digit(&mut f, wr_l + d * 1.3 + w * 1.9 + n * 0.4, e, nn, 4.4, 0.86, v(0.0, 0.3, 0.3), 0.12);
    // head
    let mh = rot(4.0, -11.0, 6.0);
    let kk = Local { c: hc, r: mh, s: 1.22 };
    let mut h = Vec::new();
    h.push(add(kk.ell(v(0.0, 0.6, 1.3), v(3.6, 3.9, 3.4), M3::ID), 0.0));
    h.push(add(kk.ell(v(1.7, -0.9, 2.3), v(2.8, 2.9, 2.8), M3::ID), 0.9)); // swollen half of the skull
    h.push(add(kk.ell(v(-0.2, -1.6, -1.6), v(3.0, 2.5, 2.4), M3::ID), 0.9)); // face
    h.push(add(kk.ell(v(-0.3, -2.5, -3.7), v(2.7, 2.2, 1.55), rot(0.0, -9.0, 0.0)), 0.7)); // heavy jaw
    h.push(add(kk.ell(v(-0.6, -4.1, -4.1), v(1.5, 0.95, 1.0), M3::ID), 0.5)); // chin
    h.push(add(kk.ell(v(-2.6, -1.7, -0.9), v(1.2, 1.3, 1.0), M3::ID), 0.5)); // cheekbones
    h.push(add(kk.ell(v(2.6, -1.9, -1.4), v(1.3, 1.3, 1.0), M3::ID), 0.5));
    h.push(add(kk.ell(v(-0.3, -0.4, -4.6), v(2.5, 2.4, 1.5), M3::ID), 0.8)); // wattle
    f.apply_ops(&h);
    // mouth: a gash dragged down to its right
    let lip = vec![v(-2.55, -3.05, -3.55), v(-1.6, -4.25, -2.95), v(-0.3, -4.75, -2.6), v(1.0, -4.35, -2.5), v(2.0, -3.4, -2.35)];
    let low = vec![v(-2.55, -3.05, -3.6), v(-1.7, -4.4, -3.95), v(-0.4, -4.95, -3.8), v(0.95, -4.55, -3.4), v(2.0, -3.4, -2.4)];
    let mid = lip.iter().copied().zip(low.iter().copied()).map(|(a, b)| (a + b) / 2.0 + v(0.0, 0.35, 0.0)).collect::<Vec<_>>();
    let q = spline(&mid.iter().copied().map(|p| kk.p(p)).collect::<Vec<_>>(), 6);
    f.sub(
        Tube::new(
            &q,
            &linspace(0.0, 1.0, q.len())
                .map(|tt| 1.22 * interp(tt, &[0.0, 0.25, 0.6, 1.0], &[0.25, 0.66, 0.6, 0.2]))
                .collect::<Vec<_>>(),
            false,
        ),
        0.12,
    );
    for (ll, r) in [(lip, 0.42), (low, 0.52)] {
        let q = spline(&ll.iter().copied().map(|p| kk.p(p)).collect::<Vec<_>>(), 6);
        f.add(
            Tube::new(
                &q,
                &linspace(0.0, 1.0, q.len())
                    .map(|tt| 1.22 * interp(tt, &[0.0, 0.3, 0.7, 1.0], &[0.32, r, r, 0.3]))
                    .collect::<Vec<_>>(),
                false,
            ),
            0.2,
        );
    }
    let tip = cfg.pick(0.33, 0.42);
    for [x, y, z, ll, r] in [
        [-1.55, -4.2, -3.85, 1.55, 0.5],
        [-0.55, -4.65, -3.75, 0.9, 0.46],
        [0.55, -4.5, -3.5, 1.25, 0.46],
        [1.3, -4.05, -3.2, 0.8, 0.42],
    ] {
        f.add(kk.cone(v(x, y, z), v(x + 0.12, y - 0.2, z + ll), r, tip), 0.05); // lower teeth
    }
    for [x, y, z, ll, r] in [[-0.95, -4.15, -2.75, 0.8, 0.42], [0.1, -4.35, -2.55, 0.7, 0.42]] {
        f.add(kk.cone(v(x, y, z), v(x - 0.05, y - 0.05, z - ll), r, tip), 0.05);
    }
    // nose: broken, lumpy
    f.add(
        Tube::new(
            &spline(&[kk.p(v(0.1, -3.3, 1.2)), kk.p(v(-0.35, -4.4, 0.2)), kk.p(v(-0.2, -5.3, -0.9))], 6),
            &linspace(0.75, 1.3, 13).collect::<Vec<_>>(),
            false,
        ),
        0.4,
    );
    f.add(kk.sphere(v(-0.15, -5.35, -1.1), 1.02), 0.3);
    f.add(kk.sphere(v(-0.55, -5.2, -0.1), 0.45), 0.2);
    for [sx, r] in [[-1.0, 0.82], [1.0, 0.7]] {
        f.add(kk.ell(v(-0.15 + sx * 0.95, -4.6, -1.35), v(r, 0.8, 0.65), M3::ID), 0.2);
        f.sub(kk.ell(v(-0.15 + sx * 0.62, -5.0, -1.95), v(0.33, 0.42, 0.4), M3::ID), 0.1);
    }
    // the evil eye
    let (ec, er) = (v(1.95, -3.15, 1.15), 1.62);
    let out = v(0.12, -1.0, -0.02).unit();
    f.sub(kk.sphere(ec + out * 0.35, er + 0.18), 0.25);
    f.add(kk.sphere(ec, er), 0.02);
    let (ew, ell) = (kk.p(ec), mh * out);
    f.add(Ring(ew + ell * er * 1.22 * 0.86, ell.unit(), er * 1.22 * 0.5, cfg.pick(0.24, 0.3)), 0.06); // iris
    if cfg.fdm {
        f.sub(kk.ell(ec + out * er, v(0.34, 0.5, 0.66), M3::ID), 0.05);
    } else {
        f.sub(kk.ell(ec + out * er, v(0.22, 0.5, 0.68), M3::ID), 0.04);
    }
    for top in [1.0, -1.0] {
        // thick lids, wide open
        let q = linspace(0.0, PI, 15)
            .map(|a| kk.p(ec + v(1.72 * a.cos(), -0.72 * a.sin() - 0.35, top * (if top > 0.0 { 1.5 } else { 1.42 }) * a.sin())))
            .collect::<Vec<_>>();
        f.add(Tube::new(&q, &vec![if top > 0.0 { cfg.pick(0.5, 0.55) } else { cfg.pick(0.44, 0.5) }; 15], false), 0.12);
        let q = linspace(0.35, PI - 0.35, 13)
            .map(|a| kk.p(ec + v(2.3 * a.cos(), -0.35 * a.sin() + 0.15, top * 2.2 * a.sin())))
            .collect::<Vec<_>>();
        f.add(Tube::new(&q, &vec![0.4; 13], false), 0.4); // fold round the socket
    }
    // the squint
    f.sub(kk.ell(v(-1.75, -3.35, 0.75), v(0.95, 0.7, 0.5), rot(0.0, 12.0, 0.0)), 0.2);
    f.add(kk.sphere(v(-1.7, -2.95, 0.72), 0.62), 0.05);
    f.add(
        Tube::new(
            &spline(&[kk.p(v(-0.75, -3.6, 1.05)), kk.p(v(-1.7, -3.85, 1.2)), kk.p(v(-2.75, -2.9, 0.85))], 6),
            &vec![0.4; 13],
            false,
        ),
        0.12,
    );
    f.add(
        Tube::new(
            &spline(&[kk.p(v(-0.8, -3.6, 0.45)), kk.p(v(-1.7, -3.7, 0.2)), kk.p(v(-2.6, -2.95, 0.4))], 6),
            &vec![0.4; 13],
            false,
        ),
        0.15,
    );
    // brow
    f.add(
        Tube::new(
            &spline(&[kk.p(v(-0.2, -3.6, 1.5)), kk.p(v(-1.6, -3.75, 2.0)), kk.p(v(-3.1, -2.2, 1.9))], 6),
            &linspace(0.75, 0.9, 13).collect::<Vec<_>>(),
            false,
        ),
        0.6,
    );
    f.add(
        Tube::new(
            &spline(&[kk.p(v(0.4, -3.6, 2.9)), kk.p(v(1.9, -3.7, 3.75)), kk.p(v(3.6, -2.2, 3.2))], 6),
            &linspace(0.55, 0.65, 13).collect::<Vec<_>>(),
            false,
        ),
        0.7,
    );
    for i in 0..3 {
        // forehead furrows
        let q = linspace(-0.55, 0.7, 11)
            .filter_map(|x| {
                f.surface_point(
                    kk.p(v(0.0, 0.0, 1.0)),
                    mh * v(x, -1.0, 0.95 + 0.27 * i as f64 + 0.1 * (3.0 * x).sin()).unit(),
                    9.0,
                )
            })
            .collect::<Vec<_>>();
        f.sub(Tube::new(&q, &linspace(0.1, PI - 0.1, 11).map(|tt| 0.1 + 0.24 * tt.sin()).collect::<Vec<_>>(), false), 0.2);
    }
    // cheek folds
    for [sx, _] in [[-1.0, -1.5], [1.0, 1.2]] {
        let q = linspace(0.36, 0.72, 8)
            .map(|tt| tt * sx)
            .zip(linspace(-1.1, -3.7 + (if sx > 0.0 { 0.5 } else { 0.0 }), 8))
            .filter_map(|(x, z0)| f.surface_point(kk.p(v(0.0, 0.5, z0)), mh * v(x, -1.0, 0.0).unit(), 9.0))
            .collect::<Vec<_>>();
        f.sub(Tube::new(&q, &linspace(0.1, PI - 0.1, 8).map(|tt| 0.1 + 0.26 * tt.sin()).collect::<Vec<_>>(), false), 0.25);
    }
    // ears: a big torn one on its right, a shrivelled one on its left
    for (sx, ll, wd) in [(-1.0, 5.0, 1.75), (1.0, 1.7, 1.15)] {
        let err = mh * rot(0.0, -sx * 24.0, sx * -24.0);
        let a = kk.p(v(sx * 3.3, 0.7, 0.1));
        let ax = err * v(sx, 0.0, 0.0);
        let me = M3([ax, err * v(0.0, 1.0, 0.0), err * UP]);
        f.add(Ellipsoid(a + ax * ll * 0.42, v(ll * 0.72, 0.8, wd), me), 0.3);
        if sx < 0.0 {
            f.add(Cone(a + ax * ll * 0.5, a + ax * ll * 1.25 - UP * 0.7, 1.05, 0.5), 0.5);
            f.sub(Sphere(a + ax * ll * 0.72 + err * UP * 1.75, 0.85), 0.15); // torn notch
            // ring
            f.add(
                Ring(
                    a + ax * ll * 0.66 - err * UP * 1.6,
                    (err * v(0.4, 0.2, 0.0) + V3::splat(0.001)).unit(),
                    0.95,
                    cfg.pick(0.36, 0.42),
                ),
                0.05,
            );
        }
        f.sub(Ellipsoid(a + ax * ll * 0.45 - me.0[1] * 0.95, v(ll * 0.5, 0.62, wd * 0.6), me), 0.15);
        f.add(Ellipsoid(a + ax * 0.5 - me.0[1] * 0.6, v(0.6, 0.5, 0.7), me), 0.15);
    }
    // growths on the brow
    for [x, y, z, r] in
        [[-2.5, -0.9, 3.6, 0.95], [-1.5, -1.8, 3.9, 0.6], [-3.2, -0.1, 2.7, 0.65], [3.9, 0.2, 3.3, 0.8], [3.5, -1.4, 4.2, 0.5]]
    {
        f.add(kk.sphere(v(x, y, z), r), 0.3);
    }
    let head_top = kk.p(v(1.6, -0.6, 5.2))[2] - hhh;
    // warts and boils
    let centres = vec![
        (belly, 11.0),
        (cc.p(v(0.0, 0.0, 0.0)), 12.0),
        (cc.p(v(-3.4, 4.2, 4.0)), 9.0),
        (cc.p(v(-3.4, 4.2, 4.0)), 9.0),
        (sh_r, 7.0),
        (el_r, 5.0),
        (sh_l, 6.0),
        (knees[-1.0], 6.0),
        (knees[1.0], 6.0),
        (kk.p(v(0.0, 0.0, -1.0)), 8.0),
    ];
    let eye = kk.p(ec);
    let clear = vec![(eye, 4.2), (kk.p(v(-0.3, -4.6, -2.6)), 4.0), (grip, 5.0), (nv, 1.8), (ss.c, 4.0)];
    wart_field(&mut f, &mut rng, &centres, 95, 0.4, 0.85, |p: V3| {
        p[2] > hhh + 6.0
            && (!(((hhh + 8.0) < p[2] && p[2] < hhh + 18.5) && p[0].abs() < 9.5))
            && clear.iter().all(|&(c, r)| (p - c).len() > r)
            && (p - c0).dot(e1).abs() + (p - c0).dot(e2).abs() > 4.5
    });
    // stitched scar across the chest
    let pts = linspace(-6.0, 1.6, 15)
        .map(|x| f.surface_point(cc.p(v(x, 0.0, 2.6 - 0.28 * x)), mc * v(0.0, -1.0, 0.0), 11.0))
        .collect::<Vec<_>>();
    let pts = pts.into_iter().flatten().collect::<Vec<_>>();
    f.sub(Tube::new(&pts, &vec![cfg.pick(0.26, 0.34); pts.len()], false), 0.12);
    for i in (1..pts.len() - 1).step_by(2) {
        let t = (pts[i + 1] - pts[i - 1]).unit();
        let s = t.cross(mc * v(0.0, -1.0, 0.0)).unit();
        f.add(Cone(pts[i] - s * 0.95, pts[i] + s * 0.95, cfg.pick(0.3, 0.38), cfg.pick(0.3, 0.38)), 0.05);
    }
    // lank hair from the back of the skull
    for i in 0..15 {
        let a = (-105.0 + 15.0 * i as f64).to_radians();
        let d = v(a.sin(), 0.35 + a.cos(), 0.55 + 0.25 * (5.0 * i as f64).sin()).unit();
        let Some(p) = f.surface_point(kk.p(v(0.3, 0.6, 1.3)), mh * d, 8.0) else { continue };
        let nr = mh * d;
        let g = (nr * 0.6 - UP * 0.5).unit();
        f.add(
            loft::lock(
                cfg,
                p - nr * 0.4,
                g,
                rng.uniform(4.6, 6.6),
                0.8,
                nr.cross(UP),
                (nr * 0.15 - UP + rng.normal3(0.0, 0.1)).unit(),
                0.5,
                rng.uniform(-0.1, 0.1),
            ),
            0.12,
        );
    }
    // hide: grain on the bare skin
    f.ripple(0.4, |p: V3| 0.055 * nz.at(v(p[0] * 1.2, p[1] * 1.2, p[2] * 1.2)));
    // cave floor: stalagmites
    for (x, y, hh, r, ln) in [
        (16.8, 9.4, 17.5, 3.4, [0.8, -0.4]),
        (12.6, 14.6, 11.0, 2.7, [-0.3, 0.5]),
        (19.8, 4.2, 7.0, 2.0, [0.3, -0.2]),
        (17.0, 14.0, 6.0, 1.8, [0.3, 0.3]),
        (-17.6, 11.0, 7.6, 2.3, [-0.4, 0.2]),
        (-14.6, 14.6, 4.6, 1.8, [0.0, 0.0]),
    ] {
        f.add(stalagmite(x, y, hh, r, hhh, &nz, ln, 0.55), 0.5);
    }
    for (x, y, q) in [
        (-3.6, 16.8, 2.1),
        (-0.6, 18.8, 1.4),
        (6.4, 18.8, 1.5),
        (-20.6, 4.2, 1.5),
        (20.4, -2.6, 1.3),
        (17.8, -9.2, 1.0),
        (-19.6, -8.4, 1.2),
        (0.4, -20.4, 1.1),
    ] {
        f.add(Displace(Ellipsoid(pp(x, y, 0.2), v(q * 1.25, q, q * 0.85), rot(9.0, 12.0, 57.0 * x)), stone, 0.4), 0.25);
    }
    // cave mushrooms
    for (x, y, q) in [
        (-12.4_f64, 17.0_f64, 1.5_f64),
        (-9.6, 18.6, 1.1),
        (-10.2, 15.6, 0.9),
        (15.6, -15.0, 1.4),
        (17.8, -13.0, 1.0),
        (13.6, -17.4, 0.85),
    ] {
        let t = pp(x, y, 2.2 * q + 0.5);
        f.add(Cone(pp(x, y, -0.2), t, 0.5 * q.powf(0.5) + 0.1, 0.42 * q.powf(0.5) + 0.05), 0.2);
        f.add(Ellipsoid(t, v(1.35 * q, 1.35 * q, 0.95 * q), rot(8.0, -6.0, 0.0)), 0.1);
    }
    // pickaxe
    let (a, b) = (pp(-16.6, -13.4, 0.9), pp(-5.0, -16.6, 1.0));
    let d = (b - a).unit();
    let s = d.cross(UP).unit();
    let r = cfg.pick(0.55, 0.62);
    f.add(Cone(a, b, r, r * 1.1), 0.12);
    f.add(Cuboid(b, v(0.95, 0.9, 0.85), 0.2, M3([d, s, UP])), 0.05);
    for g in [-1.0, 1.0] {
        f.add(
            Tube::new(
                &spline(&[b, b + s * g * 2.6 - d * 0.15, b + s * g * 5.0 - d * 1.3], 6),
                &linspace(0.8, cfg.pick(0.36, 0.45), 13).collect::<Vec<_>>(),
                false,
            ),
            0.08,
        );
    }
    // lantern on its side
    let lc = pp(2.8, -17.6, 1.55);
    let ax = v(0.9, 0.3, 0.0).unit();
    let s = UP.cross(ax);
    f.add(Cone(lc - ax * 1.4, lc + ax * 1.4, 0.95, 0.95), 0.0);
    for g in [-1.0, 1.0] {
        f.add(Ring(lc + ax * 1.75 * g, ax.unit(), 0.95, 0.55), 0.1);
        f.add(Ellipsoid(lc + ax * 1.75 * g, v(1.3, 1.3, 0.5), M3([s, UP, ax])), 0.1);
    }
    for i in 0..6 {
        let t = 2.0 * PI * i as f64 / 6.0 + 0.3;
        let q = (s * t.cos() + UP * t.sin()) * 1.35;
        f.add(Cone(lc - ax * 1.8 + q, lc + ax * 1.8 + q, cfg.pick(0.33, 0.4), cfg.pick(0.33, 0.4)), 0.04);
    }
    f.add(Cone(lc + ax * 1.8, lc + ax * 3.0, 0.8, 0.5), 0.1);
    f.add(Ring(lc + ax * 3.7 - UP * 0.4, UP.unit(), 0.95, cfg.pick(0.38, 0.45)), 0.1);
    // burst sack and gems
    let sk = pp(-16.6, -7.0, 1.0);
    f.add(
        Displace(
            Ellipsoid(sk, v(2.7, 2.1, 1.7), rot(0.0, 0.0, 30.0)),
            |p: V3| 0.35 * nz.at(v(p[0] * 0.6, p[1] * 0.6, p[2] * 0.6)),
            0.36,
        ),
        0.2,
    );
    f.add(Ring(sk + v(-2.0, -1.3, 0.1), v(-0.85, -0.5, 0.1).unit(), 1.0, 0.45), 0.2);
    for (i, V3([x, y, q])) in [
        v(-19.8, -9.4, 0.95),
        v(-18.2, -10.9, 0.8),
        v(-16.4, -10.6, 0.85),
        v(-21.0, -7.6, 0.7),
        v(-14.4, -10.6, 0.7),
        v(-19.6, -11.6, 0.7),
    ]
    .into_iter()
    .enumerate()
    {
        let mm = rot(25.0 * i as f64, 17.0 + 30.0 * i as f64, 40.0 * i as f64);
        let c = pp(x, y, 0.75 * q);
        let gem = move |p: V3| {
            let ll = mm.inv(p - c);
            ((ll[0].abs() + ll[1].abs() + ll[2].abs() - 1.45 * q) / 1.732).max(ll[2].abs() - 0.75 * q)
        };
        f.add(Func(gem, c - V3::splat(1.5 * q), c + V3::splat(1.5 * q)), 0.05);
    }
    if cfg.fdm {
        f.map(|_, d| d - GROW);
    }
    // trim to the base
    f.floor(hhh - 0.6);
    f.map(|p, d| if p[2] < hhh + 0.4 { d.max(p[0].hypot(p[1]) - (r_top - 0.2)) } else { d });
    f.within(r_b - 0.05);
    f.fill_voids();
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    figure(largest(base.union(&f.to_solid()?)), &[("head_top", head_top)])
}

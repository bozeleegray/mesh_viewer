//! Jinni of the Brass Jar, Large, 50 mm base: the jinni of Arabian folklore that a fisherman hauls up in his net, sealed in
//! a brass jar, in the One Thousand and One Nights; here a sea-jinni, loosed with the water he was sunk in.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{M3, UP, V3, basis, interp, linspace, modulo, rot, v};
use crate::kits::common::{arange, grounded};
use crate::kits::pose;
use crate::kits::pose::{Pose, Sides};
use crate::kits::sculpt::{Facets, averaged, in_frame};
use crate::kits::undead::spline;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{Cone, Displace, Ellipsoid, Field, Func, Prim, Ring, Sphere, Tube, add, smax};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

/// Overlapping fish scales, width w, rows running down -v: height 0..1, highest at each scale's free edge.
fn scales(u: f64, vv: f64, w: f64) -> f64 {
    let mut best = 0.0_f64;
    let rh = w * 0.62;
    let row = (vv / rh).floor();
    for dr in [0.0, 1.0] {
        // this row, then the row above, whose free edges overlap this one
        let r = row + dr;
        let x = u / w + 0.5 * modulo(r, 2.0);
        let x = (x - x.floor() - 0.5) * w;
        let y = vv - (r + 0.5) * rh;
        let rad = (x * x + (y - 0.12 * w).powi(2)).sqrt() / (0.62 * w);
        let hgt =
            (if rad < 1.0 { 0.45 + 0.55 * rad.clamp(0.0, 1.0).powi(2) } else { 0.0 }) * ((1.0 - rad) / 0.14).clamp(0.0, 1.0);
        best = best.max(hgt);
    }
    best
}

/// Webbed fin: a flat fan at c in the plane of `ray` (angle 0) and `spread` (90 degrees); n rays stand proud of
/// the web and out of its rim. lf: length at the fraction 0..1 of the angle.
fn fin(
    cfg: &Cfg,
    c: V3,
    spread: V3,
    ray: V3,
    lf: impl Fn(f64) -> f64 + Send + Sync + 'static,
    a0: f64,
    a1: f64,
    n: f64,
    t: f64,
    notch: f64,
    inner: f64,
) -> impl Prim + 'static {
    let cfg = *cfg;
    let x = ray.unit();
    let y = (spread - x * spread.dot(x)).unit();
    let mm = M3([x, y, x.cross(y)]);
    let (a0, a1) = (a0.to_radians(), a1.to_radians());
    let (t, notch) = (t * cfg.pick(1.0, 1.15), notch * cfg.pick(1.0, 0.55));
    let ray_h = cfg.pick(0.26, 0.28);
    let fp_edge = cfg.pick(0.5, 0.65);
    let lm = linspace(0.0, 1.0, 30).map(&lf).fold(f64::MIN, f64::max) + 0.8;
    let fn_ = move |p: V3| {
        let (r, a) = ((p[0] * p[0] + p[1] * p[1]).sqrt() + 1e-06, p[1].atan2(p[0]));
        let q = ((a - a0) / (a1 - a0)).clamp(0.0, 1.0);
        let g = q * (n - 1.0);
        let near = (g - g.round_ties_even()).abs() * (a1 - a0).abs() / (n - 1.0) * r;
        let rim = lf(q) * (1.0 - notch * (PI * (g - g.floor())).sin().powf(0.8));
        let th = 0.5 * t * (1.25 - 0.3 * (r / lf(q)).clamp(0.0, 1.0)) + ray_h * (1.0 - (near / 0.42).powi(2)).clamp(0.0, 1.0);
        let off = (a0 - a).max(a - a1) * r;
        let e = fp_edge;
        let th = th * (1.0 - (off.max(0.0) / e).powi(2)).clamp(0.05, 1.0).sqrt();
        let d = (p[2].abs() - th).max((r - rim).max(off - e).max(inner - r));
        d * 0.75
    };
    let c = c;
    Func(in_frame(c, mm, fn_), c - V3::splat(lm), c + V3::splat(lm))
}

/// Small fish at c swimming along d, curved sideways by `bend`.
fn fish(cfg: &Cfg, f: &mut Field, c: V3, d: V3, up: V3, ll: f64, bend: f64, k: f64) {
    let d = d.unit();
    let up = (up - d * up.dot(d)).unit();
    let s = d.cross(up);
    let at = |t: f64| c + d * ll * t + s * bend * ll * (t * t - 0.1);
    let qq = linspace(0.5, -0.36, 9).map(|t| at(t)).collect::<Vec<_>>();
    let w = vec![0.05, 0.115, 0.165, 0.185, 0.18, 0.155, 0.12, 0.085, 0.065].into_iter().map(|q| q * ll).collect::<Vec<_>>();
    f.add(Tube::new(&qq, &w.iter().map(|w| w.max(cfg.pick(0.34, 0.52))).collect::<Vec<_>>(), true), k);
    let t = cfg.pick(0.62, 1.05);
    let back = (at(-0.4) - at(-0.3)).unit();
    f.add(
        fin(cfg, at(-0.33), up, back, move |q: f64| ll * (0.2 + 0.17 * (2.0 * q - 1.0).abs()), -48.0, 48.0, 5.0, t, 0.1, 0.0),
        0.08,
    );
    f.add(fin(cfg, at(0.1), back, up, move |q: f64| ll * (0.33 - 0.1 * q), -10.0, 62.0, 4.0, t, 0.12, 0.0), 0.08);
    for sg in [-1.0, 1.0] {
        f.add(Sphere(at(0.36) + s * sg * 0.105 * ll + up * 0.045 * ll, 0.05 * ll + 0.05), 0.02);
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1001;
    let diam = 50.0;
    let (rr, hh, r_top) = base_dims(diam);
    let fdm = cfg.fdm;
    let h = cfg.vox(0.165);
    let at_z = |z: f64| hh + z;
    let mut rng = Rng::new(seed);
    let (nz, n1, n2) = (Noise3::new(1.0, seed), Noise2::new(7.0, seed + 1), Noise2::new(2.2, seed + 2));
    let pose = Pose {
        scale: 1.8,
        pelvis: v(0.6, 2.0, at_z(22.0)),
        pelvis_rot: v(3.0, 0.0, 6.0),
        chest_rot: v(-5.0, 3.0, -10.0),
        head_rot: v(9.0, -3.0, 8.0),
        head_scale: 1.02,
        span_mul: 1.16,
        ankle: Sides(v(-2.0, 2.0, at_z(8.0)), v(2.0, 2.0, at_z(8.0))),
        hand: Sides(v(-16.2, -6.2, at_z(31.0)), v(15.6, -7.6, at_z(37.2))),
        elbow_pole: Sides(v(-0.9, 0.7, -0.5), v(0.7, 0.5, -1.0)),
        ..Pose::default()
    };
    let jt = pose.solve();
    let (s, hs, rc, rp, rh) = (jt.s, jt.hs, jt.rc, jt.rp, jt.rh);
    let pc = |q: V3| jt.chest + rc * (q * s);
    let ppp = |q: V3| jt.pelvis + rp * (q * s);
    let pppp = |q: V3| jt.head + rh * (q * hs);
    let ee = |q: V3, r: V3, mm: Option<M3>| Ellipsoid(pppp(q), r * hs, mm.map_or(rh, |mm| rh * mm));
    let ec = |q: V3, r: V3, mm: Option<M3>| Ellipsoid(pc(q), r * s, mm.map_or(rc, |mm| rc * mm));
    let mut f = Field::new(v(-rr - 0.5, -rr - 0.5, hh - 0.7), v(rr + 0.5, rr + 0.5, at_z(61.0)), h);
    // torso: a heavy chest over a solid belly
    let mut ops = pose::torso(&jt, 0.55, 1.2);
    ops.push(add(ec(v(0.0, 0.9, 2.6), v(2.6, 1.6, 1.6), None), 1.0));
    for sx in [-1.0, 1.0] {
        ops.push(add(ec(v(sx * 1.62, -1.62, 0.9), v(1.8, 0.95, 1.3), Some(rot(0.0, sx * 12.0, 0.0))), 0.5));
        ops.push(add(ec(v(sx * 3.1, 0.0, -0.4), v(0.95, 1.6, 2.3), None), 0.6));
        for i in 0..3 {
            // serratus
            ops.push(add(
                ec(
                    v(sx * (2.75 - 0.08 * i as f64), -1.4, -0.75 - 0.8 * i as f64),
                    v(0.75, 0.5, 0.36),
                    Some(rot(0.0, sx * 28.0, 0.0)),
                ),
                0.35,
            ));
        }
    }
    ops.push(add(Ellipsoid(ppp(v(0.0, -0.75, 2.5)), v(2.45, 1.95, 2.0) * s, rp), 0.8)); // belly
    f.apply_ops(&ops);
    f.sub(Tube::new(&[pc(v(0.0, -3.3, 2.1)), pc(v(0.0, -3.1, 0.6)), pc(v(0.0, -2.75, -0.8))], &[0.45, 0.55, 0.3], false), 0.4);
    let nv = f.surface_point(ppp(v(0.0, 0.0, 2.0)), rp * v(0.0, -1.0, 0.0), 9.0).ok_or("no skin where nv belongs")?;
    f.sub(Sphere(nv - UP * 0.1, 0.5), 0.25);
    // bare arms
    let mut ao = Vec::new();
    ao.extend(pose::arm(&jt, -1.0, 1.16, false));
    ao.extend(pose::arm(&jt, 1.0, 1.16, false));
    for sx in [-1.0, 1.0] {
        let (sh, el, wr) = (jt.sh[sx], jt.elbow[sx], jt.wrist[sx]);
        let ax = (el - sh).unit();
        let fr = ax.cross((wr - el).unit()).cross(ax).unit();
        let mm = M3([fr.cross(ax), fr, ax]);
        let ln = (el - sh).len();
        ao.push(add(Ellipsoid(sh + ax * ln * 0.55 + fr * 1.05, v(1.6, 1.55, 3.0), mm), 0.25));
        for o in [-0.7, 0.7] {
            ao.push(add(Ellipsoid(sh + ax * ln * 0.5 - fr * 1.1 + mm.0[0] * o, v(1.25, 1.3, 3.2), mm), 0.25));
        }
        ao.push(add(Ellipsoid(sh + ax * 0.6 + v(sx * 0.4, 0.0, 0.3), v(2.7, 2.6, 3.0), mm), 0.4));
        let fa = (wr - el).unit();
        let mf = M3([fr.cross(fa).unit(), (fr - fa * fr.dot(fa)).unit(), fa]);
        for o in [-0.8, 0.8] {
            ao.push(add(Ellipsoid(el + fa * 2.7 + mf.0[0] * o, v(1.2, 1.5, 2.8), mf), 0.25));
        }
    }
    f.apply_ops(&ao);
    // scales on the back, the flanks and the outside of the upper arms
    let amp = cfg.pick(0.3, 0.34);
    let (back_w, arm_w) = (cfg.pick(1.75, 2.1), cfg.pick(1.6, 2.0));
    let arms = [-1.0, 1.0].map(|sx| (jt.sh[sx], basis((jt.elbow[sx] - jt.sh[sx]).unit(), v(sx, 0.5, 0.3))));
    f.map(|p, d| {
        if d.abs() >= 1.0 || p[2] <= at_z(19.0) || p[2] >= at_z(41.0) {
            return d;
        }
        let lc = rc.inv(p - jt.chest);
        let th = lc[0].atan2(lc[1]); // 0 down the spine
        let (mut pat, mut depth) = (scales(th * 5.6, lc[2], back_w), ((1.95 - th.abs()) / 0.3).clamp(0.0, 1.0));
        for (sh, mm) in arms {
            let la = mm.inv(p - sh);
            if la[0].hypot(la[1]) < 4.0 && la[2] > -0.5 && lc[0].abs() > 6.3 {
                let an = la[0].atan2(la[1]);
                pat = scales(an * 2.6, -la[2], arm_w);
                depth = ((1.75 - an.abs()) / 0.35).clamp(0.0, 1.0) * ((8.6 - la[2]) / 1.5).clamp(0.0, 1.0);
            }
        }
        d - amp * pat * depth
    });
    // finned spine
    let mut sp = Vec::new();
    for z in linspace(3.1, -3.4, 9) {
        let p = f.surface_point(pc(v(0.0, 0.0, z)), rc * v(0.0, 1.0, 0.0), 9.0).ok_or("no skin where p belongs")?;
        sp.push(p);
    }
    for (i, p) in sp.iter().copied().enumerate() {
        let ll = 3.3 - 1.7 * (i as f64 - 3.0).abs() / 5.0;
        let d = (rc * v(0.0, 1.0, 0.75)).unit();
        f.add(Cone(p - d * 0.9, p + d * ll, cfg.pick(0.55, 0.68), cfg.pick(0.32, 0.52)), 0.15);
        if i > 0 {
            let (a, laa) = (sp[i - 1], 3.3 - 1.7 * (i as f64 - 4.0).abs() / 5.0);
            for u in linspace(0.0, 1.0, 6) {
                // web between the spines
                let b0 = a + (p - a) * u;
                f.add(
                    Cone(
                        b0 - d * 0.8,
                        b0 + d * (laa + (ll - laa) * u) * (0.8 - 0.22 * (PI * u).sin()),
                        cfg.pick(0.34, 0.54),
                        cfg.pick(0.34, 0.54),
                    ),
                    0.1,
                );
            }
        }
    }
    // waterspout: a twisting column of ridged water, swaying from the jar up to the hips
    let zs = vec![-1.0, 1.0, 3.5, 7.0, 11.0, 15.0, 18.5, 21.5, 24.0];
    let rs = vec![11.0, 8.6, 5.9, 4.5, 4.5, 5.2, 5.9, 6.0, 5.0];
    let cx = vec![1.5, 1.5, 1.7, 2.2, 2.3, 1.7, 1.0, 0.6, 0.6];
    let cy = vec![2.5, 2.5, 2.5, 2.7, 3.1, 3.0, 2.4, 2.0, 2.0];
    let zz = linspace(-1.0, 24.0, 126).collect::<Vec<_>>();
    let hann = (1..20).map(|i| 0.5 - 0.5 * (2.0 * PI * i as f64 / 20.0).cos()).collect::<Vec<_>>();
    let hann = hann.iter().map(|w| w / hann.iter().sum::<f64>()).collect::<Vec<_>>();
    let smooth =
        |vv: &[f64]| averaged(&(-9..135).map(|i: i64| interp(zz[i.clamp(0, 125) as usize], &zs, vv)).collect::<Vec<_>>(), &hann);
    let (r_t, x_t, y_t) = (smooth(&rs), smooth(&cx), smooth(&cy));
    let n3 = Noise3::new(3.0, seed + 5);
    let spout = |p: V3| {
        let (xx, yy, zzz) = (p[0], p[1], p[2]);
        let z = zzz - hh;
        let (dx, dy) = (xx - interp(z, &zz, &x_t), yy - interp(z, &zz, &y_t));
        let (r, a) = (dx.hypot(dy), dy.atan2(dx));
        let w = 0.55 * n3.at(v(xx, yy, zzz * 0.5));
        let ph = a + 0.26 * z + w;
        let rid = 1.0 * (1.0 - ((2.0 * ph).sin().powi(2) + 0.03).sqrt()).clamp(0.0, 1.0).powf(1.3)
            + 0.5 * (1.0 - ((4.5 * ph + 0.12 * z + 1.0).sin().powi(2) + 0.06).sqrt()).clamp(0.0, 1.0).powf(1.2);
        let fine = cfg.pick(0.16, 0.0) * (17.0 * ph + 2.0 * w).sin();
        smax((r - interp(z, &zz, &r_t) - rid * (0.55 + 0.05 * z).clamp(0.0, 1.05) - fine + 0.5) * 0.7, z - 23.5, 0.8)
    };
    f.add(Func(spout, v(-13.0, -12.0, hh - 0.6), v(16.0, 16.0, at_z(24.0))), 0.9);
    let col = |z: f64| v(interp(z, &zz, &x_t), interp(z, &zz, &y_t), at_z(z));
    // loose ropes of water winding up round it, their ends breaking away in a curl
    for [a0, z0, z1, turn, r0] in [[0.3, 1.0, 14.5, 3.9, 1.25], [2.4, 0.5, 18.0, 4.4, 1.25], [4.5, 1.5, 11.0, 3.3, 1.2]] {
        let mut pts = Vec::new();
        for t in linspace(0.0, 1.0, 16) {
            let z = z0 + (z1 - z0) * t;
            let a = a0 + turn * t;
            let o = interp(z, &zz, &r_t) - 0.05 + 1.6 * (t - 0.75).max(0.0) / 0.25;
            pts.push(col(z) + v(a.cos(), a.sin(), 0.0) * o);
        }
        let a = a0 + turn;
        let (o, tn) = (v(a.cos(), a.sin(), 0.0), v(-a.sin(), a.cos(), 0.0));
        let e = pts[pts.len() - 1];
        pts.push(e + o * 1.2 + tn * 1.6 + UP * 0.2);
        pts.push(e + o * 1.9 + tn * 1.9 - UP * 1.2);
        pts.push(e + o * 1.2 + tn * 1.5 - UP * 2.1);
        let qq = spline(&pts, 4);
        f.add(
            Tube::new(
                &qq,
                &linspace(0.0, 1.0, qq.len())
                    .map(|t| interp(t, &[0.0, 0.6, 0.85, 1.0], &[r0, r0, 0.85, cfg.pick(0.4, 0.62)]))
                    .collect::<Vec<_>>(),
                true,
            ),
            1.3,
        );
    }
    // breaking claws of foam where the body leaves the water
    for (row, (n, z0, r0, sc)) in [(11, 16.6, 5.4, 1.1), (12, 18.9, 5.7, 0.92)].into_iter().enumerate() {
        for i in 0..n {
            let a = 2.0 * PI * (i as f64 + 0.5 * row as f64) / n as f64 + rng.uniform(-0.1, 0.1);
            let (o, tn) = (v(a.cos(), a.sin(), 0.0), v(-a.sin(), a.cos(), 0.0));
            let l = sc * rng.uniform(0.85, 1.2);
            let b = col(z0) + o * r0;
            let pts = vec![
                b - o * 0.8 - UP * 1.6 - tn * 0.8,
                b + o * 0.7 * l + UP * 0.7 * l,
                b + o * 2.0 * l + UP * 2.2 * l + tn * 0.7,
                b + o * 3.5 * l + UP * 2.4 * l + tn * 1.3,
                b + o * 4.1 * l + UP * 1.3 * l + tn * 1.6,
                b + o * 3.5 * l + UP * 0.6 * l + tn * 1.6,
            ];
            let qq = spline(&pts, 4);
            f.add(
                Tube::new(
                    &qq,
                    &linspace(0.0, 1.0, qq.len())
                        .map(|t| interp(t, &[0.0, 0.4, 0.75, 1.0], &[1.5 * l, 1.15 * l, 0.72 * l, cfg.pick(0.32, 0.58)]))
                        .collect::<Vec<_>>(),
                    true,
                ),
                0.45,
            );
        }
    }
    // belt: a twisted cord with a scallop clasp
    let bc = ppp(v(0.0, 0.0, 1.25));
    for ph in [0.0, PI] {
        let mut ring = Vec::new();
        for a in linspace(0.0, 2.0 * PI, 97) {
            let d = rp * v(a.sin(), -a.cos(), 0.0);
            let g = if a.abs() < 7.0 { f.surface_point(bc, d, 9.5) } else { None };
            let w = 12.0 * a + ph;
            ring.push((g.map_or(5.6, |g| (g - bc).len()), d, w));
        }
        let n = ring.len();
        let around = (n - 7..n - 1).chain(0..n).chain(1..7).map(|i| ring[i].0.min(6.6)).collect::<Vec<_>>();
        let rad = averaged(&around, &[1.0 / 13.0; 13]);
        f.add(
            Tube::new(
                &rad.iter()
                    .copied()
                    .zip(ring.iter().copied())
                    .map(|(rrr, (_, d, w))| bc + d * (rrr + 0.2 + 0.38 * w.cos()) + UP * (0.5 * w.sin()))
                    .collect::<Vec<_>>(),
                &vec![0.62; 97],
                false,
            ),
            0.04,
        );
    }
    let shell = |f: &mut Field, c: V3, up: V3, out: V3, lll: f64, k: f64| {
        let (up, out) = (up.unit(), out.unit());
        let out = (out - up * out.dot(up)).unit();
        let mm = M3([up.cross(out), up, out]);
        let ribs = 9.0;
        let fn_ = move |p: V3| {
            let (r, a) = ((p[0] * p[0] + (p[1] + 0.0).powi(2)).sqrt() + 1e-06, p[0].atan2(p[1]));
            let q = (r / lll).clamp(0.0, 1.2);
            let g = a / 1.25 * ribs / 2.0;
            let rib = (PI * g).cos().abs();
            let rim = lll * (1.0 - 0.1 * (1.0 - rib)) * (a.clamp(-1.4, 1.4) * 0.45).cos();
            let dome = 0.34 * lll * (1.0 - 0.95 * q.clamp(0.0, 1.1).powi(2))
                + cfg.pick(0.3, 0.26) * rib * (q * 2.0).clamp(0.0, 1.0)
                + 0.12 * (q * 16.0).sin();
            (p[2] - dome).max(dome - cfg.pick(1.0, 1.5) - p[2]).max((r - rim).max((a.abs() - 1.35) * r - 0.4)) * 0.7
        };
        f.add(Func(in_frame(c, mm, fn_), c - V3::splat(lll * 1.2), c + V3::splat(lll * 1.2)), k);
        f.add(Ellipsoid(c + out * 0.35, v(0.34 * lll, 0.2 * lll, 0.24 * lll), mm), 0.08);
    };
    let front = rp * v(0.0, -1.0, 0.0);
    let p = f.surface_point(bc, front, 9.5).ok_or("no skin where p belongs")?;
    shell(&mut f, p - UP * 1.7 + front * 0.5, UP, front, 3.6, 0.05);
    // shell shoulder plates over a second, larger one
    for sx in [-1.0, 1.0] {
        let (sh, el) = (jt.sh[sx], jt.elbow[sx]);
        let ax = (el - sh).unit();
        let out = v(sx * 0.75, -0.15, 1.0).unit();
        let dn = (ax * 0.5 + v(sx * 0.8, -0.1, -0.35)).unit();
        let c = sh + out * 2.0 - dn * 2.6;
        shell(&mut f, c + dn * 1.7 - out * 0.35, dn, out, 6.0, 0.05);
        shell(&mut f, c, dn, out, 5.2, 0.05);
    }
    // bracers with a fin on each forearm
    for sx in [-1.0, 1.0] {
        let (el, wr) = (jt.elbow[sx], jt.wrist[sx]);
        let ax = (wr - el).unit();
        let ln = (wr - el).len();
        let (aa, bb) = (el + ax * ln * 0.42, el + ax * ln * 0.95);
        f.add(Cone(aa, bb, 2.1, 1.65), 0.0);
        for [t, rrr] in [[0.0, 2.15], [0.5, 1.9], [1.0, 1.72]] {
            f.add(Ring(aa + (bb - aa) * t, ax.unit(), rrr, 0.42), 0.08);
        }
        let o = v(sx * 0.75, 0.75, -0.1).unit();
        let o = (o - ax * o.dot(ax)).unit();
        f.add(
            fin(
                cfg,
                el + ax * ln * 0.66 + o * 0.9,
                o,
                -ax,
                |q: f64| 6.6 - 2.3 * q,
                14.0,
                100.0,
                6.0,
                cfg.pick(0.62, 1.1),
                0.18,
                0.0,
            ),
            0.12,
        );
    }
    // the anchor, its ring end in the sea, and the hand round it
    let hr = jt.hand[-1.0];
    let ta = v(-13.6, -7.8, at_z(0.0));
    let ax = (hr - ta).unit();
    let sw = v(1.0, -0.25, 0.0);
    let sw = (sw - ax * sw.dot(ax)).unit();
    let nw = ax.cross(sw);
    let aaa = |a: f64, b: f64, c: f64| ta + ax * a + sw * b + nw * c;
    f.add(Cone(aaa(-0.6, 0.0, 0.0), aaa(38.0, 0.0, 0.0), cfg.pick(0.68, 0.74), 0.72), 0.0);
    f.add(Cone(aaa(38.0, 0.0, 0.0), aaa(53.0, 0.0, 0.0), 0.72, 1.15), 0.05);
    f.add(Cone(aaa(52.6, 0.0, 0.0), aaa(54.4, 0.0, 0.0), 1.5, 0.75), 0.25); // the crown
    for g in [-1.0, 1.0] {
        let arc = vec![
            aaa(53.0, 0.0, 0.0),
            aaa(52.4, g * 2.2, 0.0),
            aaa(50.4, g * 4.4, 0.0),
            aaa(47.4, g * 5.7, 0.0),
            aaa(45.6, g * 6.0, 0.0),
        ];
        let qq = spline(&arc, 6);
        f.add(Tube::new(&qq, &linspace(1.15, 0.7, qq.len()).collect::<Vec<_>>(), false), 0.25);
        // fluke: a pointed palm on the inside of the arm's end
        let mm = M3([nw, sw * g, nw.cross(sw * g)]);
        let zss = if mm.0[2].dot(ax) > 0.0 { 1.0 } else { -1.0 };
        let palm = move |p: V3| {
            let z = p[2] * zss;
            let hw = interp(z, &[-3.0, -1.2, 0.0, 3.0], &[0.25, 1.75, 1.9, 0.35]);
            (p[0].abs() - hw).max(p[1].abs() - cfg.pick(0.5, 0.65)).max(z.abs() - 2.9) * 0.8
        };
        let c = aaa(47.0, g * 5.0, 0.0);
        f.add(Func(in_frame(c, mm, palm), c - V3::splat(3.6), c + V3::splat(3.6)), 0.12);
    }
    f.add(Cone(aaa(11.0, 0.0, -4.2), aaa(11.0, 0.0, 4.2), 0.72, 0.72), 0.08); // the stock
    for g in [-1.0, 1.0] {
        f.add(Sphere(aaa(11.0, 0.0, g * 4.4), 1.05), 0.08);
    }
    f.add(Ellipsoid(aaa(11.0, 0.0, 0.0), v(1.25, 1.25, 1.25), M3::ID), 0.1);
    // the broken chain, wound round the shank from the ring up
    for i in 0..9 {
        let a = 1.15 * i as f64;
        let o = sw * a.cos() + nw * a.sin();
        let tn = nw * a.cos() - sw * a.sin();
        let d = (tn * 1.35 + ax * 0.9).unit();
        let c = aaa(2.6 + 0.82 * i as f64, 0.0, 0.0) + o * 1.05;
        let nn = if i % 2 == 1 { o } else { d.cross(o).unit() };
        f.add(
            Tube::new(
                &linspace(0.0, 2.0 * PI, 15).map(|t| c + d * 0.85 * t.cos() + nn.cross(d) * 0.55 * t.sin()).collect::<Vec<_>>(),
                &vec![cfg.pick(0.33, 0.46); 15],
                false,
            ),
            0.05,
        );
    }
    f.add(Cone(jt.wrist[-1.0], hr + (jt.wrist[-1.0] - hr).unit() * 0.8, 0.8 * s, 0.68 * s), 0.4);
    let (mut fb, fd) = pose::fist(cfg, hr, ax, (hr - jt.elbow[-1.0]).unit() * 0.2 + v(-1.0, 0.2, 0.0), 1.85);
    fb.extend(fd);
    f.apply_ops(&fb);
    // the open left hand under a globe of water
    let hl = jt.hand[1.0];
    let gr = 3.9;
    let gc = hl + v(0.3, -0.5, gr + 0.75);
    f.add(Cone(jt.wrist[1.0], hl, 0.8 * s, 0.66 * s), 0.4);
    let fw = v(0.25, -1.0, 0.05).unit();
    let sd = v(-fw[1], fw[0], 0.0);
    f.add(Ellipsoid(hl + fw * 0.2, v(1.95, 0.95, 1.9), M3([sd, UP, -fw])), 0.5);
    for (_, [a, l]) in [[-0.62_f64, 0.92_f64], [-0.2, 1.02], [0.2, 1.0], [0.6, 0.88], [-1.75, 0.8]].into_iter().enumerate() {
        // fingers cupping it
        let d = fw * a.cos() + sd * a.sin();
        let pts = vec![hl + d * 0.6, hl + d * 2.2 * l + UP * 0.05, hl + d * 3.6 * l + UP * 1.0, hl + d * 4.35 * l + UP * 2.3];
        let qq = spline(&pts, 4);
        f.add(Tube::new(&qq, &linspace(0.7, cfg.pick(0.45, 0.6), qq.len()).collect::<Vec<_>>(), false), 0.14);
    }
    let tilt = v(0.35, -0.25, 1.0).unit();
    let e1 = tilt.cross(v(0.0, 1.0, 0.0)).unit();
    let e2 = tilt.cross(e1);
    let globe = |p: V3| {
        let (dx, dy, dz) = (p[0] - gc[0], p[1] - gc[1], p[2] - gc[2]);
        let r = (dx * dx + dy * dy + dz * dz).sqrt() + 1e-06;
        let t = (dx * tilt[0] + dy * tilt[1] + dz * tilt[2]) / r;
        let a = (dx * e2[0] + dy * e2[1] + dz * e2[2]).atan2(dx * e1[0] + dy * e1[1] + dz * e1[2]);
        (r - gr - 0.13 * (4.0 * a + 6.0 * t + 0.6 * (2.0 * a).sin()).sin() * (1.25 - t * t).clamp(0.0, 1.0)) * 0.85
    };
    f.add(Func(globe, gc - V3::splat(gr) - V3::splat(0.8), gc + V3::splat(gr) + V3::splat(0.8)), 0.12);
    let top = gc + tilt * (gr - 0.3);
    fish(cfg, &mut f, top + UP * 2.7 - v(0.5, 0.0, 0.0), v(-0.62, -0.1, 0.8), v(0.8, 0.0, 0.6), 7.0, 0.35, 0.12);
    for i in 0..7 {
        // the splash it leaves
        let a = 2.0 * PI * i as f64 / 7.0;
        let o = e1 * a.cos() + e2 * a.sin();
        let l = rng.uniform(0.8, 1.25);
        let qq = spline(
            &[
                top + o * 1.0 - tilt * 0.5,
                top + o * 1.6 + tilt * 0.6 * l,
                top + o * 2.4 + tilt * 1.4 * l,
                top + o * 3.1 + tilt * 1.2 * l,
            ],
            4,
        );
        f.add(Tube::new(&qq, &linspace(0.85, cfg.pick(0.36, 0.58), qq.len()).collect::<Vec<_>>(), true), 0.35);
    }
    // head
    f.apply_ops(&vec![
        add(ee(v(0.0, 0.2, 0.1), v(1.95, 2.2, 2.2), None), 0.35),
        add(ee(v(0.0, -0.7, -1.2), v(1.75, 1.55, 1.55), None), 0.7),
        add(ee(v(0.0, -1.75, 0.55), v(1.5, 0.6, 0.42), None), 0.35),
    ]);
    for sx in [-1.0, 1.0] {
        f.add(ee(v(sx * 1.1, -1.7, -0.6), v(0.65, 0.6, 0.42), None), 0.3);
        f.sub(ee(v(sx * 0.76, -2.34, -0.02), v(0.54, 0.5, 0.36), None), 0.14);
        f.add(Sphere(pppp(v(sx * 0.74, -1.83, -0.03)), 0.37 * hs), 0.03);
        if !fdm {
            f.sub(Sphere(pppp(v(sx * 0.72, -2.24, -0.05)), 0.13 * hs), 0.03);
        }
        f.add(ee(v(sx * 0.74, -2.1, 0.27), v(0.56, 0.22, 0.15), Some(rot(0.0, sx * 16.0, 0.0))), 0.07);
        f.add(ee(v(sx * 0.74, -2.06, -0.34), v(0.5, 0.2, 0.13), None), 0.07);
        f.add(
            Tube::new(
                &spline(&[pppp(v(sx * 0.26, -2.42, 0.36)), pppp(v(sx * 0.9, -2.45, 0.78)), pppp(v(sx * 1.7, -1.85, 1.0))], 4),
                &linspace(0.62, 0.4, 9).collect::<Vec<_>>(),
                false,
            ),
            0.1,
        );
        f.add(Sphere(pppp(v(sx * 0.46, -2.38, -0.72)), 0.36 * hs), 0.14); // broad nostrils
        // webbed ears
        let rrr = rh * v(sx * 1.0, 0.45, 0.35);
        f.add(
            fin(
                cfg,
                pppp(v(sx * 1.5, 0.15, -0.35)),
                rh * v(0.0, 0.25, -1.0),
                rrr,
                |q: f64| 6.2 - 2.6 * q,
                -30.0,
                62.0,
                6.0,
                cfg.pick(0.62, 1.1),
                0.22,
                0.0,
            ),
            0.15,
        );
    }
    f.add(Cone(pppp(v(0.0, -2.1, 0.25)), pppp(v(0.0, -2.62, -0.62)), 0.36 * hs, 0.48 * hs), 0.16);
    f.add(ee(v(0.0, -2.15, -1.75), v(0.75, 0.4, 0.26), None), 0.1);
    f.sub(Cone(pppp(v(-0.6, -2.55, -1.47)), pppp(v(0.6, -2.55, -1.47)), 0.15 * hs, 0.15 * hs), 0.08);
    // rayed fin from brow to nape
    f.add(
        fin(
            cfg,
            pppp(v(0.0, 0.35, 0.2)),
            rh * v(0.0, 1.0, 0.0),
            rh * v(0.0, -0.32, 1.0),
            |q: f64| 9.4 - 0.6 * q - 2.6 * q * q,
            0.0,
            122.0,
            10.0,
            cfg.pick(0.66, 1.15),
            0.16,
            0.0,
        ),
        0.2,
    );
    // circlet with a pearl
    let cn = rh * v(0.0, 0.1, 1.0).unit();
    let (x1, y1) = (rh * v(1.0, 0.0, 0.0), cn.cross(rh * v(1.0, 0.0, 0.0)));
    let cc = pppp(v(0.0, 0.25, 1.2));
    let rrrr = |a: f64| (x1 * 1.92 * a.sin() - y1 * 2.2 * a.cos()) * hs;
    let bandp = linspace(0.0, 2.0 * PI, 49)
        .map(|a| cc + rrrr(a) + cn * 0.9 * (-(a.min(2.0 * PI - a) / 0.4).powi(2)).exp())
        .collect::<Vec<_>>();
    for [dz, r] in [[-0.34, 0.36], [0.34, 0.36]] {
        f.add(Tube::new(&bandp.iter().copied().map(|p| p + cn * dz).collect::<Vec<_>>(), &vec![r; 49], false), 0.1);
    }
    f.add(Sphere(bandp[0] + rrrr(0.0).unit() * 0.35, 0.95), 0.04);
    let head_top = pppp(v(0.0, 0.2, 2.3))[2] - hh;
    // beard: locks of running water that part and curl at the ends
    for (row, (nb, y0, z0, ln0)) in [(9, -1.0, -1.3, 4.6), (8, -1.45, -1.95, 6.2), (5, -1.8, -2.35, 7.6)].into_iter().enumerate()
    {
        let mut locks = Vec::new();
        for j in 0..nb {
            let u = -1.0 + 2.0 * j as f64 / (nb as f64 - 1.0);
            let p = pppp(v(1.75 * u * (1.0 - 0.2 * row as f64), y0 + 0.95 * u * u, z0 + 0.95 * u * u));
            let o = (rh * v(u * 0.8, -1.0, -0.2)).unit();
            let sdd = rh * v(if u > 0.05 { 1.0 } else { -1.0 }, 0.0, 0.0);
            let ln = ln0 * rng.uniform(0.88, 1.1) * (1.0 - 0.18 * u * u);
            let w = rng.uniform(0.3, 0.7);
            let mut pts = vec![
                p,
                p + o * 0.9 - UP * ln * 0.25 + sdd * w,
                p + o * 1.1 - UP * ln * 0.52 - sdd * w * 0.5,
                p + o * 1.0 - UP * ln * 0.8 + sdd * 0.3,
                p + o * 1.3 - UP * ln * 0.97 + sdd * 1.3,
                p + o * 1.7 - UP * ln * 0.86 + sdd * 2.2,
                p + o * 1.8 - UP * ln * 0.74 + sdd * 1.6,
            ];
            for i in 1..pts.len() {
                // lies on the chest, or on the layer before
                if let Some(g) = f.surface_point(v(pts[i][0], jt.chest[1], pts[i][2]), v(0.0, -1.0, 0.0), 12.0) {
                    pts[i][1] = pts[i][1].min(g[1] - 0.35);
                }
            }
            locks.push(pts);
        }
        for pts in locks {
            let qq = spline(&pts, 5);
            let w = linspace(0.0, 1.0, qq.len())
                .map(|t| interp(t, &[0.0, 0.35, 0.7, 1.0], &[0.75, 1.0, 0.72, cfg.pick(0.34, 0.56)]))
                .collect::<Vec<_>>();
            f.add(Displace(Tube::new(&qq, &w, true), |p: V3| 0.09 * nz.at(v(p[0] * 2.0, p[1] * 2.0, p[2] * 0.7)), 0.1), 0.04);
        }
    }
    for sx in [-1.0, 1.0] {
        // moustache, long and swept out
        let qq = spline(
            &[
                pppp(v(sx * 0.12, -2.55, -1.12)),
                pppp(v(sx * 0.95, -2.5, -1.35)),
                pppp(v(sx * 1.75, -2.2, -1.95)),
                pppp(v(sx * 2.5, -2.2, -2.3)),
                pppp(v(sx * 3.1, -2.3, -1.8)),
                pppp(v(sx * 2.8, -2.4, -1.3)),
            ],
            5,
        );
        f.add(
            Tube::new(
                &qq,
                &linspace(0.0, 1.0, qq.len())
                    .map(|t| interp(t, &[0.0, 0.3, 1.0], &[0.5, 0.68, cfg.pick(0.34, 0.55)]))
                    .collect::<Vec<_>>(),
                true,
            ),
            0.06,
        );
    }
    // the rock, the brass jar and its stopper
    let rocks = [
        [-4.0, -14.6, 9.6, 6.0, 2.6, 12.0],
        [15.5, 9.8, 5.2, 4.6, 4.0, 9.0],
        [11.5, 14.5, 4.0, 3.4, 2.4, 8.0],
        [6.8, -17.8, 3.6, 3.2, 1.9, 8.0],
        [-16.5, 9.5, 4.0, 4.6, 2.6, 9.0],
    ];
    for [x, y, rx, ry, zt, n] in rocks.iter().copied() {
        let (mut ns, mut ds) = (vec![UP, v(0.12, -0.3, 1.0), v(-0.25, 0.15, 1.0)], vec![zt, zt + 0.6, zt + 0.7]);
        for i in 0..n as usize {
            let a = 2.0 * PI * i as f64 / n + rng.uniform(-0.2, 0.2);
            ns.push(v(a.cos(), a.sin(), rng.uniform(0.1, 0.6)));
            ds.push(1.0 / (a.cos() / rx).hypot(a.sin() / ry) * rng.uniform(0.92, 1.08));
        }
        f.add(
            Displace(
                Facets(v(x, y, at_z(0.0)), ns.into_iter().zip(ds).map(|(n, d)| (n.unit(), d)).collect(), rx.max(ry) + 4.0),
                |p: V3| 0.2 * nz.at(v(p[0] * 0.7, p[1] * 0.7, p[2] * 0.9)) + 0.07 * nz.at(v(p[0] * 2.2, p[1] * 2.2, p[2] * 2.2)),
                0.3,
            ),
            0.15,
        );
    }
    let ja = v(0.93, 0.34, 0.2).unit(); // the jar's axis, foot to mouth
    let j0 = v(-10.6, -14.6, at_z(5.0));
    let mj = basis(ja, UP);
    let prof_z = vec![-0.5, 0.0, 0.7, 1.2, 2.5, 4.5, 6.5, 8.2, 9.4, 10.2, 11.6, 12.0, 12.8, 13.1];
    let prof_r = vec![2.1, 2.3, 2.0, 1.7, 2.7, 3.55, 3.6, 2.8, 1.75, 1.45, 1.5, 2.3, 2.35, 1.9];
    let net_r = cfg.pick(0.3, 0.42);
    let jar = |p: V3| {
        let (r, a) = (p[0].hypot(p[1]), p[0].atan2(p[1]));
        let mut d = r - interp(p[2], &prof_z, &prof_r);
        for [zc, w] in [[3.1, 0.3], [7.9, 0.3], [10.3, 0.28]] {
            // raised bands
            d = d - 0.28 * (1.0 - ((p[2] - zc) / w).powi(2)).clamp(0.0, 1.0);
        }
        // swirling gadroons
        let flute = 0.16 * (6.0 * a + 1.1 * (p[2] - 5.5)).sin().abs() * (1.6 - (p[2] - 5.5).abs()).clamp(0.0, 1.0);
        ((d - flute) * 0.72).max((-0.4 - p[2]).max(p[2] - 13.0))
    };
    f.add(Func(in_frame(j0, mj, jar), j0 - v(5.0, 5.0, 5.0), j0 + ja * 13.0 + v(5.0, 5.0, 5.0)), 0.05);
    for sg in [-1.0, 1.0] {
        // handles from shoulder to neck
        let w = mj.0[0] * sg * 0.75 + mj.0[1] * 0.66;
        f.add(
            Tube::new(
                &spline(
                    &[j0 + ja * 7.6 + w * 2.6, j0 + ja * 8.4 + w * 4.0, j0 + ja * 10.0 + w * 3.9, j0 + ja * 10.7 + w * 1.4],
                    5,
                ),
                &vec![cfg.pick(0.44, 0.58); 16],
                false,
            ),
            0.12,
        );
    }
    // the net: diagonal cords over the foot half of the jar, spilling onto the rock
    let mut knots: Vec<((i32, i64), V3)> = Vec::new();
    for sg in [-1.0, 1.0] {
        for i in 0..9 {
            let mut pts = Vec::new();
            for t in linspace(0.0, 1.0, 14) {
                let z = -0.2 + 5.6 * t;
                let a = 2.0 * PI * i as f64 / 9.0 + sg * 1.05 * t;
                let r = interp(z, &prof_z, &prof_r) + 0.18;
                pts.push(j0 + ja * z + (mj.0[0] * a.sin() + mj.0[1] * a.cos()) * r);
            }
            f.add(Tube::new(&pts, &vec![net_r; 14], false), 0.05);
            for m in 0..4 {
                let z = -0.2 + 5.6 * (m as f64 * PI / 9.0 / 1.05);
                let a = 2.0 * PI * i as f64 / 9.0 + sg * m as f64 * PI / 9.0;
                let r = interp(z, &prof_z, &prof_r) + 0.25;
                let at = j0 + ja * z + (mj.0[0] * a.sin() + mj.0[1] * a.cos()) * r;
                let key = (m, (a.to_degrees().round_ties_even() as i64).rem_euclid(360));
                match knots.iter_mut().find(|k| k.0 == key) {
                    Some(k) => k.1 = at,
                    None => knots.push((key, at)),
                }
            }
        }
    }
    for (_, p) in knots {
        f.add(Sphere(p, net_r + 0.14), 0.04);
    }
    // the water leaving the jar's mouth and turning up into the spout
    let m0 = j0 + ja * 12.2;
    let qq = spline(&[m0, m0 + ja * 2.6 + UP * 0.2, v(5.2, -4.6, at_z(5.6)), v(5.6, 0.2, at_z(7.6)), v(4.2, 4.0, at_z(10.0))], 7);
    f.add(
        Tube::new(
            &qq,
            &linspace(0.0, 1.0, qq.len()).map(|t| interp(t, &[0.0, 0.15, 0.5, 1.0], &[1.75, 1.9, 2.5, 2.2])).collect::<Vec<_>>(),
            true,
        ),
        0.7,
    );
    for i in 0..5 {
        // strands twisting along it
        let mut pp = Vec::new();
        for (t, qqq) in linspace(0.0, 1.0, qq.len()).zip(qq.iter().copied()) {
            let a = 2.0 * PI * i as f64 / 5.0 + 3.2 * t;
            let r = interp(t, &[0.0, 0.15, 0.5, 1.0], &[1.6, 1.8, 2.4, 2.1]);
            pp.push(qqq + (v(ja[1], -ja[0], 0.0) * a.cos() + UP * a.sin()) * r);
        }
        f.add(Tube::new(&pp, &vec![0.5; pp.len()], false), 0.35);
    }
    // lead stopper with the seal, prised out and leaning on the rock
    let cs = v(5.6, -17.2, at_z(2.6));
    let nss = v(0.1, -0.75, 0.75).unit();
    let ms = basis(nss, UP);
    f.add(Cone(cs - nss * 2.4, cs - nss * 1.2, 1.2, 1.5), 0.08);
    f.add(
        Func(
            in_frame(cs, ms, |p: V3| (p[0].hypot(p[1]) - 2.35).max(p[2].abs() - 0.62)),
            cs - V3::splat(3.0),
            cs + V3::splat(3.0),
        ),
        0.05,
    );
    f.add(Ring(cs + nss * 0.62, nss.unit(), 2.1, 0.32), 0.05);
    for sg in [0.0_f64, PI] {
        // two interlaced triangles
        let tt = (0..4)
            .map(|i| {
                cs + nss * 0.62
                    + (ms.0[0] * (sg + 2.0 * PI * i as f64 / 3.0).sin() + ms.0[1] * (sg + 2.0 * PI * i as f64 / 3.0).cos()) * 1.75
            })
            .collect::<Vec<_>>();
        f.add(Tube::new(&tt, &vec![cfg.pick(0.24, 0.32); 4], false), 0.03);
    }
    // a fish riding up the back of the spout
    for [a, z, tw, ll] in [[1.75_f64, 9.5_f64, 0.6_f64, 7.8_f64]] {
        let (o, tn) = (v(a.cos(), a.sin(), 0.0), v(-a.sin(), a.cos(), 0.0));
        let d = (UP + tn * tw).unit();
        fish(cfg, &mut f, col(z) + o * (interp(z, &zz, &r_t) + 1.5), d, tn * -tw.signum() + UP * 0.2, ll, 0.12, 0.12);
    }
    // branching coral and a starfish on the back rocks
    for (V3([x, y, zt]), ll) in [(v(15.8, 9.6, 3.6), 6.4), (v(-16.8, 9.8, 2.2), 5.2)] {
        for i in 0..5 {
            let a = 2.0 * PI * i as f64 / 5.0 + 0.4;
            let b = v(x, y, at_z(zt));
            let d = v(0.5 * a.cos(), 0.5 * a.sin(), 1.0).unit();
            let m = b + d * ll * 0.55;
            f.add(Cone(b - UP * 0.6, m, 0.75, 0.62), 0.25);
            for sg in [-1.0, 1.0] {
                let e = (d + v(-a.sin(), a.cos(), 0.0) * 0.55 * sg).unit();
                let tip = m + e * ll * 0.38 * rng.uniform(0.8, 1.15);
                f.add(Cone(m, tip, 0.6, 0.5), 0.2);
                f.add(Sphere(tip, cfg.pick(0.56, 0.62)), 0.1);
            }
        }
    }
    // the sea, drawn into a whirl round the spout
    let sea_z = |x: f64, y: f64| {
        let w = 2.4 * n1.at(x, y);
        let (dx, dy) = (x - 1.5, y - 2.5);
        let (r, a) = (dx.hypot(dy), dy.atan2(dx));
        let c1 = 1.0 - (2.5 * a - 0.34 * r + 0.35 * w).sin().abs();
        let c2 = 1.0 - (0.42 * x - 0.3 * y + w).sin().abs();
        let rim = (((x * x + y * y).sqrt() - 20.0) / 4.0).clamp(0.0, 1.0);
        at_z(0.75)
            + cfg.pick(1.0, 0.8)
                * (1.35 * c1.powf(cfg.pick(2.0, 1.3)) + 0.45 * c2.powf(cfg.pick(2.0, 1.3)) + 0.16 * n2.at(x, y))
                * (1.0 - 0.5 * rim)
            - 1.0 * rim
    };
    f.add(Func(|p: V3| (p[2] - sea_z(p[0], p[1])) * 0.72, v(-rr, -rr, hh - 0.6), v(rr, rr, at_z(3.6))), 0.3);
    for [x, y, rx, ry, _, _] in rocks.iter().copied() {
        // foam at the waterline
        for a in arange(0.0, 2.0 * PI, 1.25 / rx.max(ry)).collect::<Vec<_>>() {
            let mut c = v(x + rx * 1.04 * a.cos(), y + ry * 1.04 * a.sin(), 0.0);
            if c[0].hypot(c[1]) < r_top - 1.5 {
                c[2] = sea_z(c[0], c[1]) - 0.05;
                f.add(Sphere(c + V3(std::array::from_fn(|_| rng.uniform(-0.3, 0.3))), rng.uniform(0.6, 0.95)), 0.45);
            }
        }
    }
    if fdm {
        // every surface a little fuller, as the catalog's FDM builds do (humanoid.FDM_GROW)
        f.map(|_, d| d - 0.12);
    }
    // clip to the base
    f.floor(hh - 0.6);
    f.map(|p, d| d.max(p[0].hypot(p[1]) - (r_top - 0.3) - 0.6 * ((p[2] - at_z(6.0)) / 6.0).clamp(0.0, 1.0)));
    f.fill_voids();
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    let m = grounded(f.to_solid()?, 0.5, hh);
    figure(bevel_base(diam, cfg).union(&m), &[("head_top", head_top)])
}

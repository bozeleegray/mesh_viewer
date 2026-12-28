//! Raijin, Medium, 25 mm base: the thunder god of Japanese myth, a fierce, demon-like deity who rides the storm clouds
//! beating a ring of taiko drums to make thunder, and who is said to eat the navels of children (so they cover their
//! bellies in a storm); the partner of the wind god Fujin. He strides on a billowing storm cloud inside an arc of linked
//! taiko drums, his right drumstick raised high over his head and the left drawn back to strike, a broad forked
//! lightning bolt cracking down from the drums to the cloud, a sash knotted at his back where the drum ring is tied on,
//! his flame-like mane streaming and his face a snarl.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::rot;
use crate::geom::{M3, Pair, UP, V3, frame, linspace, v};
use crate::kits::common::over;
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Displace, Ellipsoid, Field, Func, Prim, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const YAW: f64 = -12.0;
/// Flat-faced drum: a barrel of radius r (bellied by `bulge` at the middle) and half-length h along unit axis a,
/// flat heads, edges rounded by e.
fn drum(c: V3, a: V3, r: f64, h: f64, bulge: f64, e: f64) -> impl Prim {
    let pad = r + bulge + 0.1;
    let (lo, hi) = (c - V3::splat(pad) - V3::splat(h), c + V3::splat(pad) + V3::splat(h));
    let fn_ = move |p: V3| {
        let (dx, dy, dz) = (p[0] - c[0], p[1] - c[1], p[2] - c[2]);
        let t = dx * a[0] + dy * a[1] + dz * a[2];
        let q = (dx * dx + dy * dy + dz * dz - t * t).max(0.0).sqrt();
        let s = (t / h).clamp(-1.0, 1.0);
        let rr = r + bulge * (1.0 - s * s);
        let (u, vv) = (q - rr + e, t.abs() - h + e);
        (u.max(0.0).powi(2) + vv.max(0.0).powi(2)).sqrt() + u.max(vv).min(0.0) - e
    };
    Func(fn_, lo, hi)
}

/// Mitsudomoe embossed by ht on the plane through c with outward normal a: three commas of outer radius R.
fn tomoe(c: V3, a: V3, up: V3, rr: f64, ht: f64) -> impl Prim {
    let w = a.unit();
    let u = up.cross(w).unit();
    let vv = w.cross(u);
    let mut samples = Vec::new();
    for k in 0..3 {
        let phi = (90.0 + 120.0 * k as f64).to_radians();
        for s in linspace(0.0, 1.0, 14) {
            let ang = phi - 150.0_f64.to_radians() * s;
            let rad = rr * (0.38 + 0.55 * s);
            let wid = rr * (0.3 * (1.0 - s).powf(0.8) + 0.07);
            samples.push((rad * ang.cos(), rad * ang.sin(), wid));
        }
    }
    let (lo, hi) = (c - V3::splat(rr) - V3::splat(0.2), c + V3::splat(rr) + V3::splat(0.2));
    let fn_ = move |p: V3| {
        let (dx, dy, dz) = (p[0] - c[0], p[1] - c[1], p[2] - c[2]);
        let pu = dx * u[0] + dy * u[1] + dz * u[2];
        let pv = dx * vv[0] + dy * vv[1] + dz * vv[2];
        let pw = dx * w[0] + dy * w[1] + dz * w[2];
        let mut d2 = f64::INFINITY;
        for (su, sv, sw) in samples.iter().copied() {
            let dd = ((pu - su).powi(2) + (pv - sv).powi(2)).sqrt() - sw;
            d2 = d2.min(dd);
        }
        d2.max((pw - ht / 2.0 + 0.05).abs() - ht / 2.0 - 0.05)
    };
    Func(fn_, lo, hi)
}

/// 2D distance to a chain of tapered capsules through the centreline cl = [(u, v, half-width), ...].
fn chain_sdf(pu: f64, pv: f64, cl: &[V3]) -> f64 {
    let mut d = f64::INFINITY;
    for (V3([x0, y0, w0]), V3([x1, y1, w1])) in cl.windows(2).map(|w| (w[0], w[1])) {
        let (ex, ey) = (x1 - x0, y1 - y0);
        let t = (((pu - x0) * ex + (pv - y0) * ey) / (ex * ex + ey * ey)).clamp(0.0, 1.0);
        let dd = ((pu - x0 - ex * t).powi(2) + (pv - y0 - ey * t).powi(2)).sqrt() - (w0 + (w1 - w0) * t);
        d = d.min(dd);
    }
    d
}

/// Flat ribbon of thickness th: the union of 2D capsule chains in the plane (O; eu, ev), edges rounded by e.
fn slab(oo: V3, eu: V3, ev: V3, chains: Vec<Vec<V3>>, th: f64, e: f64) -> impl Prim {
    let en = eu.cross(ev).unit();
    let wmax = chains.iter().flatten().map(|q| q[2]).fold(f64::MIN, f64::max);
    let corners = || chains.iter().flatten().map(|q| oo + eu * q[0] + ev * q[1]);
    let lo = corners().reduce(V3::min).unwrap_or(oo) - V3::splat(th + wmax + 0.2);
    let hi = corners().reduce(V3::max).unwrap_or(oo) + V3::splat(th + wmax + 0.2);
    let fn_ = move |p: V3| {
        let (dx, dy, dz) = (p[0] - oo[0], p[1] - oo[1], p[2] - oo[2]);
        let pu = dx * eu[0] + dy * eu[1] + dz * eu[2];
        let pv = dx * ev[0] + dy * ev[1] + dz * ev[2];
        let pn = dx * en[0] + dy * en[1] + dz * en[2];
        let d2 = chains.iter().map(|cl| chain_sdf(pu, pv, cl)).fold(f64::INFINITY, f64::min);
        let (a, b) = (d2 + e, pn.abs() - th / 2.0 + e);
        (a.max(0.0).powi(2) + b.max(0.0).powi(2)).sqrt() + a.max(b).min(0.0) - e
    };
    Func(fn_, lo, hi)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 10101;
    let (_, hh, r_top) = base_dims(25.0);
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, hh + 21.0), cfg.vox(0.075));
    let nz = Noise3::new(0.8, seed);
    let mut rng = Rng::new(seed);
    let gg = hh + 0.2;
    // billowing storm cloud of puffs with curling wisps (as the Fujin's)
    let cc = v(0.0, 0.5, gg + 2.0);
    f.add(
        Displace(
            Ellipsoid(v(0.0, 0.5, gg + 0.8), v(7.4, 6.4, 2.6), M3::ID),
            |p: V3| 0.15 * nz.at(v(p[0] * 1.5, p[1] * 1.5, p[2] * 1.5)),
            0.2,
        ),
        0.5,
    );
    for _ in 0..16 {
        let a = rng.uniform(0.0, 2.0 * PI);
        let r = rng.uniform(0.5, 6.5);
        let p = cc + v(r * a.cos(), r * a.sin() * 0.8, rng.uniform(-1.5, 1.2));
        f.add(Displace(Sphere(p, rng.uniform(1.6, 2.4)), |p: V3| 0.12 * nz.at(v(p[0] * 2.0, p[1] * 2.0, p[2] * 2.0)), 0.15), 0.7);
    }
    for a in [2.74_f64, 1.97, -1.2, -2.4] {
        // curling cloud wisps, mirrored from the Fujin's and clear of the bolt's foot
        let b = cc + v(6.5 * a.cos(), 5.0 * a.sin(), 0.5);
        f.add(
            Tube::new(
                &spline(&[b, b + v(1.0 * a.cos(), 1.0 * a.sin(), 1.2), b + v(0.3 * a.cos(), 0.3 * a.sin(), 2.2)], 2),
                &[0.8, 0.7, 0.6, 0.5, 0.45],
                false,
            ),
            0.3,
        );
    }
    let ccc = gg + 3.6;
    let hip = v(0.0, 0.5, ccc + 3.6);
    let rz = rot(0.0, 0.0, YAW);
    let piv = hip;
    let tt = |p: V3| {
        // the figure's local frame -> world: turned by YAW about the hip
        piv + rz * (p - piv)
    };
    let td = |d: V3| rz * d;
    let tube = |f: &mut Field, pts: &[V3], rs: &[f64], k: f64| {
        f.add(Tube::new(&pts.iter().copied().map(|p| tt(p)).collect::<Vec<_>>(), &rs, false), k);
    };
    let ell = |f: &mut Field, c: V3, rad: V3, k: f64| {
        f.add(Ellipsoid(tt(c), rad, rz), k);
    };
    let sph = |f: &mut Field, c: V3, r: f64, k: f64, sub_: bool| {
        if sub_ {
            f.sub(Sphere(tt(c), r), k);
        } else {
            f.add(Sphere(tt(c), r), k);
        }
    };
    let cone = |f: &mut Field, a: V3, b: V3, ra: f64, rb: f64, k: f64| {
        f.add(Cone(tt(a), tt(b), ra, rb), k);
    };
    // muscular striding body (the Fujin's stance mirrored: left foot forward)
    for [sx, dy, bend, lift] in [[1.0, -1.6, 0.8, 0.0], [-1.0, 1.4, -0.3, 0.0]] {
        let ft = v(sx * 1.6, 0.5 + dy, ccc + 0.4 + lift);
        let kn = (hip + ft) / 2.0 + v(sx * 0.8, if dy < 0.0 { -0.6 } else { 0.4 }, bend);
        tube(&mut f, &[hip + v(sx * 0.8, 0.0, 0.0), kn, ft + v(0.0, 0.0, 0.5)], &[1.0, 0.8, 0.6], 0.3);
        sph(&mut f, kn, 0.75, 0.15, false);
        ell(&mut f, ft + v(0.0, -0.5, 0.2), v(0.6, 1.1, 0.4), 0.15);
    }
    ell(&mut f, hip + v(0.0, 0.0, 0.3), v(1.6, 1.2, 1.0), 0.4);
    for j in 0..8 {
        // tiger-skin loincloth
        let a = j as f64 * 2.0 * PI / 8.0;
        let p = hip + v(1.5 * a.cos(), 1.15 * a.sin(), -0.1);
        cone(&mut f, p, p + v(0.4 * a.cos() + 0.25, 0.3 * a.sin() + 0.3, -1.4), 0.45, cfg.r_feature(0.36), 0.12);
    }
    let tc = hip + v(0.0, -0.2, 2.6);
    ell(&mut f, tc, v(2.0, 1.5, 2.0), 0.6);
    for sx in [-1.0, 1.0] {
        ell(&mut f, tc + v(sx * 0.8, -1.25, 0.6), v(0.8, 0.4, 0.6), 0.25); // pecs
    }
    for z in [-0.3, -0.9] {
        ell(&mut f, tc + v(0.0, -1.4, z), v(0.9, 0.3, 0.28), 0.2); // abs
    }
    let ss = spline(&[tc + v(1.0, 0.6, 1.4), tc + v(2.5, 2.0, 0.8), tc + v(3.6, 4.0, 1.6), tc + v(4.4, 5.4, 0.6)], 2);
    // flying scarf, streaming to his left (the Fujin's to his right)
    tube(&mut f, &ss, &linspace(0.55, 0.45, ss.len()).collect::<Vec<_>>(), 0.15);
    // the arc of eight linked flat-faced taiko drums behind him
    let hc = tc + v(0.0, -0.6, 2.7);
    let rc = hc + v(0.0, 2.4, 0.4);
    let rr = 5.2;
    let ring =
        linspace(-20.0, 200.0, 23).map(|a| rc + v(rr * a.to_radians().cos(), 0.0, rr * a.to_radians().sin())).collect::<Vec<_>>();
    tube(&mut f, &ring, &vec![0.5; ring.len()], 0.3); // linking ring
    let kn0 = tc + v(0.0, 1.55, 0.9); // sash knot on his back
    tube(&mut f, &[kn0, rc + v(0.0, 0.0, -0.4)], &[0.6, 0.5], 0.3); // ring strut
    let fwd = td(v(0.0, -1.0, 0.0));
    for j in 0..8 {
        let a = (-15.0 + 210.0 * j as f64 / 7.0).to_radians();
        let p = tt(rc + v(rr * a.cos(), 0.0, rr * a.sin()));
        let (hl, rd) = (0.72, 1.02);
        f.add(drum(p, fwd, rd, hl, 0.12, 0.08), 0.05); // bellied barrel with flat heads
        for sgn in [1.0, -1.0] {
            f.add(Ring(p + fwd * sgn * (hl - 0.22), fwd.unit(), rd + 0.04, cfg.pick(0.17, 0.2)), 0.05); // rim hoop
            let nr = cfg.pick(10.0, 8.0) as usize;
            let (u, vv, _) = frame(fwd, UP);
            for i in 0..nr {
                // rivet ring round the barrel beside each head
                let t = 2.0 * PI * (i as f64 + (if sgn > 0.0 { 0.5 } else { 0.0 })) / nr as f64;
                let q = p + fwd * sgn * (hl - 0.5) + (u * t.cos() + vv * t.sin()) * (rd + 0.06);
                f.add(Sphere(q, cfg.pick(0.2, 0.22)), 0.05);
            }
        }
        let up = (p - tt(rc)).unit();
        f.add(tomoe(p + fwd * hl, fwd, up, 0.85, cfg.pick(0.2, 0.22)), 0.02); // mitsudomoe on the front head
        f.add(Sphere(p - fwd * (hl + 0.05), 0.3), 0.05); // boss on the back head
    }
    // sash knot where the strut meets his back: knot, two loops, two flowing ends
    ell(&mut f, kn0, v(0.6, 0.45, 0.5), 0.15);
    // band over his back
    tube(
        &mut f,
        &[tc + v(-1.4, 0.9, 1.6), kn0 + v(-0.3, 0.0, 0.1), kn0 + v(0.3, 0.0, -0.1), tc + v(1.5, 0.9, 0.4)],
        &[0.32, 0.36, 0.36, 0.32],
        0.12,
    );
    for sx in [-1.0, 1.0] {
        let ll = spline(
            &[
                kn0 + v(sx * 0.3, 0.1, 0.15),
                kn0 + v(sx * 0.8, 0.45, 0.65),
                kn0 + v(sx * 1.45, 0.55, 0.35),
                kn0 + v(sx * 1.3, 0.5, -0.25),
                kn0 + v(sx * 0.4, 0.2, -0.15),
            ],
            3,
        );
        tube(&mut f, &ll, &vec![cfg.pick(0.34, 0.34); ll.len()], 0.1); // bow loop
    }
    for (dx, dz, ln) in [(0.25, 0.0, 1.0), (-0.15, -0.2, 0.8)] {
        let ee = spline(
            &[
                kn0 + v(dx, 0.2, -0.3 + dz),
                kn0 + v(dx + 0.5, 0.75, -1.2 + dz),
                kn0 + v(dx + 1.3 * ln, 1.3, -1.9 + dz),
                kn0 + v(dx + 2.3 * ln, 1.55, -2.0 + dz),
                kn0 + v(dx + 3.0 * ln, 2.0, -1.5 + dz),
            ],
            3,
        );
        // flowing ends streaming in the storm wind
        tube(&mut f, &ee, &linspace(0.4, cfg.r_feature(0.34), ee.len()).collect::<Vec<_>>(), 0.1);
    }
    // arms: right drumstick raised high overhead, left drawn back to strike
    let arms = Pair([
        [v(-1.3, -0.4, 1.5), v(-0.4, -0.5, 1.9), v(0.7, 0.7, 1.9)],
        [v(1.6, -0.2, 0.9), v(0.8, 0.0, 1.4), v(1.2, 0.5, 1.9)],
    ]);
    for sx in [-1.0, 1.0] {
        let sh = tc + v(sx * 2.0, -0.2, 1.4);
        let [de, dh, ds] = arms[sx];
        let el = sh + de;
        let hd = el + dh;
        tube(&mut f, &[sh, el, hd], &[0.95, 0.75, 0.65], 0.35);
        sph(&mut f, hd, 0.7, 0.15, false);
        let tip = hd + ds;
        tube(&mut f, &[hd - ds.unit() * 0.5, tip], &[0.34, 0.34], 0.05); // drumstick
        sph(&mut f, tip, 0.42, 0.03, false);
    }
    // the head: flame-like mane, horns, bulging eyes, fanged snarl
    tube(&mut f, &[tc + v(0.0, -0.2, 1.6), hc + v(0.0, 0.3, -0.8)], &[0.8, 0.75], 0.4);
    ell(&mut f, hc, v(1.3, 1.3, 1.4), 0.3);
    ell(&mut f, hc + v(0.0, -1.05, 0.55), v(1.1, 0.4, 0.3), 0.15);
    for sx in [-1.0, 1.0] {
        let e = hc + v(sx * 0.5, -1.15, 0.2);
        sph(&mut f, e, 0.34, 0.03, false);
        sph(&mut f, e + v(0.0, -0.27, 0.0), if cfg.r_feature(0.15) == 0.15 { 0.15 } else { 0.17 }, 0.02, true);
        cone(&mut f, hc + v(sx * 0.4, -1.2, 0.62), hc + v(sx * 0.95, -1.05, 0.8), 0.24, 0.2, 0.06); // heavy brows
        cone(&mut f, hc + v(sx * 0.5, -0.4, 1.0), hc + v(sx * 0.85, -0.3, 2.2), 0.34, cfg.r_feature(0.15), 0.03); // horns
        cone(
            &mut f,
            hc + v(sx * 0.5, -1.15, -0.75),
            hc + v(sx * 0.55, -1.2, -0.25),
            if cfg.r_feature(0.2) == 0.2 { 0.2 } else { 0.22 },
            cfg.r_feature(0.12),
            0.02,
        );
    }
    cone(&mut f, hc + v(0.0, -1.2, 0.2), hc + v(0.0, -1.6, -0.25), 0.35, 0.45, 0.12);
    f.sub(Ellipsoid(tt(hc + v(0.0, -1.1, -0.6)), v(0.75, 0.32, 0.25), rz), 0.04); // snarl
    ell(&mut f, hc + v(0.0, 0.45, 0.35), v(1.35, 1.1, 1.3), 0.3); // mane mass behind the scalp
    for (row, (n, zr, ln)) in [(11, 0.7, 1.0), (8, 0.1, 0.8)].into_iter().enumerate() {
        for j in 0..n {
            let a = (-125.0 + 250.0 * j as f64 / (n - 1) as f64).to_radians() + 0.12 * row as f64;
            let d = v(a.sin(), a.cos(), 0.0);
            let root = hc + d * 1.0 + v(0.0, 0.35, zr);
            let wig = rng.uniform(-0.35, 0.35);
            let ll = ln * rng.uniform(0.85, 1.2) * (1.0 - (if row == 0 { 0.25 * a.cos().abs() } else { 0.0 }));
            let side = v(0.35, 0.0, 0.0); // the mane licks toward his left, in step with the scarf
            let pts = vec![
                root,
                root + d * 0.75 + v(0.0, 0.35, 0.8) * ll,
                root + d * 1.15 + v(wig, 0.75, 1.5) * ll + side * 0.5,
                root + d * 1.05 + v(-wig, 1.2, 2.25) * ll + side,
            ];
            let qq = spline(&pts, 3);
            let swell = linspace(0.0, PI, qq.len()).map(|t| 1.0 + 0.25 * t.sin());
            let rs = linspace(0.55, cfg.r_feature(0.36), qq.len())
                .zip(swell)
                .map(|(r, s)| (r * s).max(cfg.r_feature(0.36)))
                .collect::<Vec<_>>();
            tube(&mut f, &qq, &rs, 0.14); // tapering, curling flame tongue
        }
    }
    let head_top = tt(rc)[2] + rr + 1.2 - hh;
    // broad, flat, forked lightning bolt from the lowest drum down to the cloud
    let a = (-15.0_f64).to_radians();
    let top = tt(rc + v(rr * a.cos(), -1.15, rr * a.sin() - 0.6));
    let bot_z = gg + 1.2;
    let lb = top[2] - bot_z;
    let sv = lb / 10.7;
    let eu = td(v(1.0, 0.0, 0.0));
    let ev = v(0.0, 0.0, 1.0);
    let main = vec![
        v(0.0, 0.6, 0.85),
        v(1.3, -3.4, 0.75),
        v(-0.4, -4.1, 0.7),
        v(1.0, -7.4, 0.62),
        v(-0.3, -8.1, 0.55),
        v(0.3, -10.9, 0.5),
    ];
    let fork1 = vec![v(1.2, -3.5, 0.4), v(2.2, -4.7, 0.38), v(1.8, -5.0, 0.34), v(2.7, -6.4, 0.24)];
    let fork2 = vec![v(-0.25, -7.95, 0.38), v(-1.3, -9.0, 0.34), v(-1.0, -9.3, 0.3), v(-1.7, -10.4, 0.24)];
    let chains = [main, fork1, fork2]
        .into_iter()
        .map(|cl| cl.iter().copied().map(|V3([x, y, w])| v(1.2 * x * sv, y * sv, w)).collect::<Vec<_>>())
        .collect::<Vec<_>>();
    f.add(slab(top, eu, ev, chains, cfg.pick(0.8, 0.8), 0.12), 0.05);
    // clip to the base
    if cfg.fdm {
        f.map(|_, d| d - 0.2);
    }
    f.floor(hh - 0.6);
    f.within(r_top - 0.3);
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    let m = over(f.to_solid()?, 1.0);
    let base = textured_base(25.0, Style::Rocky, seed, cfg)?;
    figure(base.union(&m), &[("head_top", head_top)])
}

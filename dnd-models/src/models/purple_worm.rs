//! Purple Worm, Gargantuan in the SRD, on the 50 mm Large base like the other Huge and larger figures: a
//! tunnelling giant erupting through the floor of an abandoned mine, its head arched over the prey below.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{interp, rot, v, M3, UP, V3};
use crate::kits::arthro::{segment, spike, Skin, Station, Sweep};
use crate::kits::monster::num::{arange, one_piece};
use crate::kits::monster::undead;
use crate::kits::place::frame;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, smax, Cone, Cuboid, Displace, Ellipsoid, Field, Func};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::Arc;

const DIAM: f64 = 50.0;
const LOBES: [f64; 3] = [PI / 2.0, PI * 7.0 / 6.0, PI * 11.0 / 6.0];

/// Displace the skin of field f near sweep sw: ring segments, dorsal bands, belly wrinkles and pores.
fn relief(cfg: &Cfg, f: &mut Field, sw: &Sweep, joints: &[f64], seed: u64, fade: Option<[f64; 2]>) {
    let fdm = cfg.fdm;
    let skin = sw.skin();
    let (n1, n2) = (Noise3::new(2.6, seed), Noise3::new(0.75, seed + 1));
    f.map(|p, d| {
        if d.abs() >= 1.6 {
            return d;
        }
        let Skin { dist, s, a, r } = skin(p);
        let j = segment(joints, s);
        let ln = joints[j + 1] - joints[j];
        let u = (s - joints[j]) / ln;
        let back = 1.0 / (1.0 + ((a.abs() - 1.75) / 0.09).exp()); // armor bands over the back and flanks
        let amp = (r / 5.5).clamp(0.35, 1.0);
        // every segment swells toward its rear edge, then drops into the joint in front of the next one
        let mut band = 0.75 * (u / 0.78).clamp(0.0, 1.0).powf(0.7) * ((1.0 - u) / 0.14).clamp(0.0, 1.0).powf(0.6);
        let groove = (-(u.min(1.0 - u) * ln / 0.32).powi(2)).exp();
        let belly = 0.24 * (2.0 * PI * u).sin().abs().powf(0.7) - 0.1;
        if fdm {
            // rounder rear lips: a sharp step leaves thin ridges where the rings crowd on an inner bend
            band *= 0.8;
        }
        let mut disp = back * band + (1.0 - back) * belly - 0.22 * groove;
        let v1 = n1.at(p);
        disp += 0.16 * v1 + (if fdm { 0.05 } else { 0.09 }) * n2.at(p);
        // growth lines along the plates: shallow and resin only
        if !fdm {
            disp -= 0.07 * back * (a * 26.0 + 3.0 * v1).cos().clamp(0.0, 1.0).powi(6) * (u * 3.0).clamp(0.0, 1.0);
        }
        // breathing pore on each flank: raised rim round a pit
        if r > cfg.pick(2.2, 4.8) && s > cfg.pick(0.0, 22.0) {
            let q = (r * (a.abs() - 1.98)).hypot((u - 0.5) * ln);
            let pr = 0.55 * amp + 0.12;
            disp += 0.38 * (-((q - pr) / 0.22).powi(2)).exp() - 0.35 * (-(q / (0.6 * pr)).powi(2)).exp();
        }
        let mut w = ((1.6 - (dist - r).abs()) / 0.6).clamp(0.0, 1.0);
        if let Some([a, b]) = fade {
            w *= ((s - a) / (b - a)).clamp(0.0, 1.0);
        }
        d - amp * disp * w
    });
}

/// Outer radius of the jaw lobes at distance t in front of the mouth rim: flaring, then hooking inward.
fn lobe_profile(t: f64) -> f64 {
    6.0 + 0.62 * t - 0.066 * (t * t)
}

/// Three jaw lobes and the toothed throat at the mouth centre C, opening along the unit vector a.
fn head(cfg: &Cfg, f: &mut Field, cc: V3, a: V3, up: V3) {
    let u = (up - a * up.dot(a)).unit();
    let s = a.cross(u);
    let lb: f64 = 9.2;
    let wall = cfg.pick(1.5, 1.7);
    let nz = Arc::new(Noise3::new(1.0, 77));
    let local = |p: V3| {
        let (dx, dy, dz) = (p[0] - cc[0], p[1] - cc[1], p[2] - cc[2]);
        let t = dx * a[0] + dy * a[1] + dz * a[2];
        let x = dx * s[0] + dy * s[1] + dz * s[2];
        let y = dx * u[0] + dy * u[1] + dz * u[2];
        v(t, (x * x + y * y).sqrt(), y.atan2(x))
    };
    let skull = |p: V3| {
        let V3([t, rho, ph]) = local(p);
        let folds = 0.3 * (10.5 * ph + 0.35 * t).sin().abs().powf(0.6) + 0.12 * nz.at(p);
        (((t + 1.6) / 1.4).powi(2) + (rho - 4.0).max(0.0).powi(2)).sqrt() - 2.15 - folds
    };
    let lobes = |p: V3| {
        let V3([t, rho, ph]) = local(p);
        let k = ((ph - LOBES[0]) / (2.0 * PI / 3.0)).round_ties_even();
        let dp = ph - LOBES[0] - k * 2.0 * PI / 3.0;
        let tc = t.clamp(-2.0, lb);
        let out = lobe_profile(tc);
        // armour ridges across the lobe and a keel down its middle
        let rid = 0.3 * (2.0 * PI * tc / 2.1).sin().clamp(-0.4, 1.0) + 0.55 * (-(dp * rho / 0.75).powi(2)).exp();
        let side = (dp.abs() - 57.0f64.to_radians() * (1.0 - (tc.max(0.0) / lb).powf(1.7)).clamp(0.0, 1.0).sqrt()) * rho;
        let th = wall + 0.5 * (1.0 - tc / 5.0).clamp(0.0, 1.0);
        let shell = smax(rho - out - rid * ((tc + 1.0) / 2.0).clamp(0.0, 1.0), out - th - rho, 0.3);
        smax(smax(shell, side * 0.9, 0.7), (-2.0 - t).max(t - lb), 0.5) * 0.9
    };
    let cap = |p: V3| {
        let V3([t, rho, _]) = local(p);
        (-0.6 - t).max(rho - 7.5)
    };
    f.sub(Func(cap, cc - V3::splat(8.5), cc + V3::splat(8.5)), 0.0);
    let ext = 11.5;
    f.add(Func(skull, cc - V3::splat(8.5), cc + V3::splat(8.5)), 1.2);
    f.add(Func(lobes, cc - V3::splat(ext), cc + V3::splat(ext)), 0.8);
    let gullet = |p: V3| {
        let V3([t, rho, _]) = local(p);
        let r = interp(t.clamp(-10.0, 2.0), &[-10.0, -7.0, -3.0, 0.0, 2.0], &[1.4, 2.3, 3.5, 4.4, 4.7]);
        (rho - r + 0.28 * (2.0 * PI * t / 2.0).sin()).max((t - 1.6).max(-10.0 - t)) * 0.93
    };
    f.sub(Func(gullet, cc - V3::splat(11.0), cc + V3::splat(11.0)), 0.35);
    let tip = cfg.pick(0.3, 0.6);
    for [t0, r0, n, ln, off] in [[0.3, 4.75, 15.0, 2.5, 0.0], [-2.3, 4.0, 12.0, 2.1, 0.5], [-4.9, 3.3, 9.0, 1.7, 0.0]]
        [..cfg.pick(3.0, 2.0) as usize]
        .iter()
        .copied()
    {
        let n = cfg.pick(n, n - 4.0);
        for i in 0..n as usize {
            let pt = 2.0 * PI * (i as f64 + off) / n + 0.1;
            let e = s * pt.cos() + u * pt.sin();
            let b = cc + a * t0 + e * r0;
            for c in &spike(b, -e * 0.8 + a * 0.62, ln, cfg.pick(0.52, 0.75), tip, -e * 0.2 - a * 0.1) {
                f.add(c, 0.12);
            }
        }
    }
    for p0 in LOBES {
        // hooked fang on the tip of each lobe
        let e = s * p0.cos() + u * p0.sin();
        let b = cc + a * (lb - 1.0) + e * (lobe_profile(lb - 1.0) - 0.75);
        for c in &spike(b, a - e * 0.35, 3.2, 1.0, tip, -e * 0.38) {
            f.add(c, 0.35);
        }
        // teeth along both margins of the lobe
        for sg in [-1.0, 1.0] {
            for t in (if cfg.fdm { &[2.0, 4.8][..] } else { &[1.6, 3.2, 4.8, 6.3] }).iter().copied() {
                let pt = p0 + sg * (57.0f64.to_radians() * f64::sqrt(1.0 - (t / lb).powf(1.7)) - 0.11);
                let e = s * pt.cos() + u * pt.sin();
                let b = cc + a * t + e * (lobe_profile(t) - wall + 0.2);
                for c in &spike(b, -e + a * 0.45, 1.9 - 0.08 * t, cfg.pick(0.5, 0.75), tip, V3::splat(0.0)) {
                    f.add(c, 0.15);
                }
            }
        }
    }
}

/// Heaved slabs leaning outward round a hole of radius r_hole at c, over a skirt of spoil and rubble.
fn breach(f: &mut Field, c: [f64; 2], r_hole: f64, h: f64, rng: &mut Rng, n: usize, size: f64) {
    let nz = Arc::new(Noise3::new(1.5, rng.integers(0, 1 << 30) as u64));
    f.add(Displace(Ellipsoid(v(c[0], c[1], h - 0.2), v(r_hole + 3.0, r_hole + 3.0, 2.3 * size), M3::ID), |p: V3| 0.5 * nz.at(p), 0.5), 0.6);
    for i in 0..n {
        let p0 = 2.0 * PI * (i as f64 + rng.uniform(-0.25, 0.25)) / n as f64;
        let e = v(p0.cos(), p0.sin(), 0.0);
        let (w, l) = (size * rng.uniform(1.5, 2.4), size * rng.uniform(2.0, 3.1));
        let lean = rng.uniform(35.0, 60.0);
        let r = rot(0.0, 0.0, p0.to_degrees()) * rot(rng.uniform(-14.0, 14.0), -lean, rng.uniform(-20.0, 20.0));
        let q = v(c[0], c[1], h + 1.3 * size) + e * (r_hole + 1.5 * size);
        f.add(Displace(Cuboid(q, v(l, w, 0.75 * size), 0.15, r), |p: V3| 0.18 * nz.at(v(2.0 * p[0], 2.0 * p[1], 2.0 * p[2])), 0.2), 0.1);
    }
    for _ in 0..3 * n {
        let (p0, d) = (rng.uniform(0.0, 2.0 * PI), r_hole + rng.uniform(2.2, 6.0) * size);
        let g = rng.uniform(0.6, 1.25) * size;
        f.add(
            Cuboid(
                v(c[0] + d * p0.cos(), c[1] + d * p0.sin(), h + 0.45 * g),
                v(g, g * 0.8, g * 0.75),
                0.15,
                rot(rng.uniform(0.0, 90.0), rng.uniform(0.0, 90.0), rng.uniform(0.0, 90.0)),
            ),
            0.1,
        );
    }
}

/// A track crossing the front of the base, its far end wrenched up by the worm.
fn mine_track(cfg: &Cfg, f: &mut Field, h: f64) {
    let (o, d) = (v(-15.5, -14.5, h), v(1.0, 0.18, 0.0).unit());
    let n = v(-d[1], d[0], 0.0);
    let lift = |t: f64| 0.034 * (t - 15.0).max(0.0).powi(2);
    let (gauge, z0) = (2.5, 1.0);
    let nz = Arc::new(Noise3::new(1.1, 5));
    for (t, turn) in [(1.0, 0.0), (5.2, 0.0), (9.4, 0.0), (13.6, 5.0), (17.8, 0.0), (22.0, -9.0)] {
        let c = o + d * t + v(0.0, 0.0, 0.45 + lift(t));
        let yaw = n[1].atan2(n[0]).to_degrees() + turn;
        let r = rot(0.0, 0.0, yaw) * rot(3.9 * (t - 15.0).max(0.0), 0.0, 0.0);
        f.add(Cuboid(c, v(3.9, 1.0, 0.65), 0.15, r), 0.05);
        if lift(t) > 0.1 {
            // spoil heaved up under the lifted end
            f.add(
                Displace(Ellipsoid(c - v(0.0, 0.0, lift(t) + 0.6), v(3.4, 2.6, lift(t) + 0.7), M3::ID), |p: V3| 0.45 * nz.at(p), 0.45),
                0.2,
            );
        }
    }
    for (sg, end) in [(-1.0, 26.5), (1.0, 23.0)] {
        let ts = arange(-1.5, end, 1.0).collect::<Vec<_>>();
        let pts = ts.iter().copied().map(|t| o + d * t + n * sg * gauge + v(0.0, 0.0, z0 + lift(t) + 0.45)).collect::<Vec<_>>();
        for (p0, q) in pts.windows(2).map(|w| (w[0], w[1])) {
            let (m, ax) = ((p0 + q) / 2.0, q - p0);
            let r = M3([ax.unit(), n, ax.unit().cross(n)]);
            f.add(Cuboid(m, v(ax.len() / 2.0 + 0.15, 0.55, 0.75), 0.12, r), 0.0);
            f.add(Cuboid(m + r.0[2] * 0.55, v(ax.len() / 2.0 + 0.15, 0.8, cfg.pick(0.33, 0.5)), 0.12, r), 0.0);
        }
    }
}

fn pickaxe(cfg: &Cfg, f: &mut Field, p: [f64; 2], yaw: f64, h: f64) {
    let r = rot(0.0, 0.0, yaw);
    let q = |x: f64, y: f64, z: f64| v(p[0], p[1], h) + r * v(x, y, z);
    f.add(Cone(q(0.0, 0.0, 0.75), q(9.0, 0.0, 0.75), cfg.r_haft(0.55), cfg.r_haft(0.62)), 0.0);
    f.add(Cuboid(q(0.0, 0.0, 0.8), v(0.9, 0.9, 0.85), 0.2, r), 0.1);
    for sg in [-1.0, 1.0] {
        f.add(Cone(q(0.0, 0.0, 0.8), q(0.35, sg * 2.2, 0.75), 0.8, 0.65), 0.1);
        f.add(Cone(q(0.35, sg * 2.2, 0.75), q(1.2, sg * 4.0, 0.6), 0.65, cfg.r_feature(0.35)), 0.1);
    }
}

/// Hexagonal crystal with a pointed end, rooted at c along d.
fn crystal(f: &mut Field, c: V3, d: V3, length: f64, r: f64) {
    let M3([u, vv, w]) = frame(d, UP);
    let func_ = |p: V3| {
        let (dx, dy, dz) = (p[0] - c[0], p[1] - c[1], p[2] - c[2]);
        let x = dx * u[0] + dy * u[1] + dz * u[2];
        let y = dx * vv[0] + dy * vv[1] + dz * vv[2];
        let t = dx * w[0] + dy * w[1] + dz * w[2];
        let hexa = x.abs().max((0.5 * x + 0.866 * y).abs().max((0.5 * x - 0.866 * y).abs()));
        (hexa - r).max(-1.0 - t).max((hexa * 1.3 + t - length) / 1.64)
    };
    let e = length + r + 1.0;
    f.add(Func(func_, c - V3::splat(e), c + V3::splat(e)), 0.05);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1154;
    let dd = DIAM;
    let (_, top_, r_top) = base_dims(dd);
    let mut rng = Rng::new(seed);
    let h = cfg.vox(cfg.pick(0.165, 0.17));
    let vv = |x: f64, y: f64, z: f64| v(x, y, top_ + z);
    // ---- main body, from the mouth back and down into the ground
    let aim = v(-0.14, -0.93, -0.3).unit();
    let mouth = vv(-1.4, -7.6, 33.0);
    let main = Sweep::new(
        &[
            mouth - aim * 1.0,
            mouth - aim * 5.0,
            vv(-0.2, 1.6, 36.2),
            vv(1.2, 6.6, 33.2),
            vv(2.6, 9.6, 26.8),
            vv(2.8, 9.4, 19.5),
            vv(1.6, 7.0, 12.5),
            vv(0.6, 4.6, 6.0),
            vv(0.4, 3.6, -3.0),
        ],
        &[5.6, 5.4, 5.2, 5.3, 5.6, 6.0, 6.4, 6.7, 6.9],
        &[
            v(0.0, 0.0, 1.0),
            v(0.0, 0.2, 1.0),
            v(0.0, 0.6, 1.0),
            v(0.0, 1.0, 0.6),
            v(0.0, 1.0, 0.0),
            v(0.0, 1.0, 0.0),
            v(0.0, 1.0, 0.0),
            v(0.0, 1.0, 0.0),
            v(0.0, 1.0, 0.0),
        ],
    );
    let mut f = Field::new(v(-r_top, -r_top, top_ - 0.8), v(r_top, r_top, top_ + 46.0), h);
    f.apply_ops(&undead::tube_chunks(&main.p, &main.r, 12, true).into_iter().map(|tb| add(tb, 0.2)).collect::<Vec<_>>());
    let jm = main.rings(0.46);
    relief(cfg, &mut f, &main, &jm, seed, Some([1.5, 4.0]));
    // ---- keel of blunt knobs down the spine
    for (j0, j1) in jm[2..].iter().zip(&jm[3..]) {
        let Station { p: p0, t, d, r, .. } = main.at(j0 + 0.62 * (j1 - j0));
        if p0[2] > top_ + 3.0 {
            for c in &spike(p0 + d * (r - 0.1), d + t * 0.7, 1.9, 0.95, cfg.pick(0.5, 0.65), V3::splat(0.0)) {
                f.add(c, 0.5);
            }
        }
    }
    // ---- loop of the body and the tail
    let lp = Sweep::new(
        &[
            vv(14.8, 11.6, -4.0),
            vv(15.2, 10.0, 1.5),
            vv(16.2, 6.8, 6.2),
            vv(16.9, 2.4, 7.6),
            vv(16.8, -2.0, 5.4),
            vv(16.0, -5.0, 0.6),
            vv(15.4, -6.0, -4.0),
        ],
        &[4.4, 4.3, 4.1, 3.9, 3.7, 3.5, 3.4],
        &[v(0.0, 1.0, 0.3), v(0.0, 1.0, 0.5), v(0.0, 0.4, 1.0), v(0.0, 0.0, 1.0), v(0.0, -0.4, 1.0), v(0.0, -1.0, 0.5), v(0.0, -1.0, 0.3)],
    );
    let tail = Sweep::new(
        &[
            vv(-14.4, 5.0, -4.0),
            vv(-14.8, 5.6, 2.0),
            vv(-15.8, 7.6, 8.0),
            vv(-16.0, 8.6, 13.5),
            vv(-15.2, 6.8, 18.6),
            vv(-14.2, 3.0, 21.0),
            vv(-13.8, -0.6, 20.2),
        ],
        &[3.3, 3.1, 2.7, 2.3, 1.9, 1.6, 1.4],
        &[v(0.0, 1.0, 0.0), v(0.0, 1.0, 0.0), v(0.0, 1.0, 0.0), v(0.0, 1.0, 0.3), v(0.0, 0.8, 1.0), v(0.0, 0.0, 1.0), v(0.0, -0.3, 1.0)],
    );
    for sw in [&lp, &tail] {
        let (lo, hi) = sw.p.iter().fold((sw.p[0], sw.p[0]), |(a, b), &p| (a.min(p), b.max(p)));
        let mut g = Field::new((lo - V3::splat(6.5)).max(f.lo), (hi + V3::splat(6.5)).min(v(r_top, r_top, top_ + 46.0)), h);
        // on the grid of f
        let i0: [usize; 3] = std::array::from_fn(|a| ((g.lo[a] - f.lo[a]) / h).round_ties_even() as usize);
        g.lo = f.lo + V3(i0.map(|i| i as f64)) * h;
        g.n = std::array::from_fn(|a| g.n[a].min(f.n[a] - i0[a]));
        g.d.truncate(g.n.iter().product());
        g.apply_ops(&undead::tube_chunks(&sw.p, &sw.r, 12, true).into_iter().map(|tb| add(tb, 0.15)).collect::<Vec<_>>());
        relief(cfg, &mut g, &sw, &sw.rings(0.55), seed + 7, None);
        let ([_, fy, fz], [_, gy, gz]) = (f.n, g.n);
        for (i, &d) in g.d.iter().enumerate() {
            let at = ((i / (gy * gz) + i0[0]) * fy + i / gz % gy + i0[1]) * fz + i % gz + i0[2];
            f.d[at] = f.d[at].min(d);
        }
    }
    // ---- venom bulb and hooked stinger
    let (p0, t) = (tail.p[tail.p.len() - 1], tail.t[tail.t.len() - 1]);
    f.add(Ellipsoid(p0 + t * 1.6, v(2.2, 2.2, 3.0), frame(t, UP)), 0.5);
    for sg in [-1.0, 0.0, 1.0] {
        let e = v(sg * 1.0, 0.0, if sg != 0.0 { 0.55 } else { 1.0 }).unit();
        for c in &spike(p0 + t * 0.6 + e * 1.8, e - t * 0.5, 1.9, 0.75, cfg.pick(0.45, 0.6), V3::splat(0.0)) {
            f.add(c, 0.3);
        }
    }
    for c in &spike(p0 + t * 3.6, t, 6.0, 1.15, cfg.pick(0.32, 0.5), v(0.0, 0.12, -0.42)) {
        f.add(c, 0.5);
    }
    // ---- head
    let up = main.d[0];
    head(cfg, &mut f, mouth, aim, up);
    // collar of backswept digging spikes
    let Station { p: pc, t: tc, d: dc, s: sc, r: rc } = main.at(4.6);
    for i in 0..9 {
        let a = 2.0 * PI * i as f64 / 9.0;
        let e = dc * a.cos() + sc * a.sin();
        let ln = 5.2 + 1.2 * a.cos();
        for c in &spike(pc + e * (rc - 0.2), e * 0.75 + tc * 0.8, ln, 1.25, cfg.pick(0.35, 0.65), tc * 0.25 - e * 0.12) {
            f.add(c, 0.6);
        }
    }
    // ---- the mine floor
    breach(&mut f, [0.5, 4.2], 6.8, top_, &mut rng, 11, 1.15);
    breach(&mut f, [15.0, 10.4], 3.4, top_, &mut rng, 6, 0.7);
    breach(&mut f, [15.9, -5.2], 3.2, top_, &mut rng, 6, 0.7);
    breach(&mut f, [-14.6, 5.4], 3.2, top_, &mut rng, 7, 0.75);
    mine_track(cfg, &mut f, top_);
    pickaxe(cfg, &mut f, [12.6, -16.2], 198.0, top_);
    for (c, d, ln, r) in [
        ([-9.0, 17.5], v(-0.2, 0.2, 1.0), 6.2, 1.35),
        ([-7.0, 18.6], v(0.5, 0.3, 1.0), 4.4, 1.05),
        ([-11.2, 17.2], v(-0.7, 0.1, 1.0), 4.0, 1.0),
        ([-8.6, 15.4], v(0.1, -0.6, 1.0), 3.2, 0.9),
    ] {
        crystal(&mut f, vv(c[0], c[1], 0.2), d, ln, r);
    }
    f.map(|p, d| d.max(top_ - 0.6 - p[2]));
    f.map(|p, d| d.max((p[0] * p[0] + p[1] * p[1]).sqrt() - (r_top - 0.2)));
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    let top = f.surface_point(main.at(8.0).p, v(0.0, 0.0, 1.0), 9.0);
    let head_top = top.map(|q| ("head_top", q[2] - top_));
    let m = f.to_solid()?;
    let base = textured_base(dd, Style::Rocky, seed, cfg)?;
    let solid = one_piece(base.union(&m))?;
    Ok(Built { pieces: vec![("", solid)], info: head_top.into_iter().collect() })
}

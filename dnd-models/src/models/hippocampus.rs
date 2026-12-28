//! Hippocampus, Large, 50 mm base: the sea-horse of Greek myth, a horse in front and a great fish behind. It
//! bursts up through the crest of a breaking wave with both forelegs striking, neighing, its webbed crest raised,
//! while its scaled tail sweeps round the base through the surf and lifts a broad forked fluke beside it.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, frame, interp, linspace, modulo, rot, v};
use crate::kits::monster::num::smoothstep;
use crate::kits::swept::{N, Place, Row, Sweep, tri, tube};
use crate::kits::undead::spline;
use crate::mesh::largest;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Op, Prim, Sphere, Tube, add, smin, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

/// The spine; see `Row`.
const SPINE: [Row; 13] = [
    (0.0, -9.0, 28.6, 1.45, 1.9, v(0.0, 1.0, 0.9)),
    (0.0, -6.5, 26.9, 1.65, 2.4, v(0.0, 1.0, 1.0)),
    (0.0, -4.2, 22.9, 2.1, 3.2, v(0.0, 1.0, 0.35)),
    (0.0, -3.0, 17.6, 3.5, 4.5, v(0.0, 1.0, 0.35)),
    (0.0, 0.2, 12.4, 4.1, 4.7, v(0.0, 1.0, 0.7)),
    (0.6, 5.4, 7.9, 3.8, 4.0, v(0.0, 0.8, 1.0)),
    (3.6, 11.8, 5.4, 3.2, 3.2, v(0.0, 0.2, 1.0)),
    (9.4, 14.9, 3.9, 2.7, 2.7, v(0.0, 0.0, 1.0)),
    (15.2, 11.6, 3.6, 2.3, 2.3, v(0.0, 0.0, 1.0)),
    (18.0, 4.8, 4.0, 1.95, 1.95, v(0.0, 0.1, 1.0)),
    (17.8, -1.6, 6.2, 1.6, 1.6, v(0.0, 0.7, 1.0)),
    (16.4, -5.0, 10.0, 1.2, 1.25, v(0.0, 1.0, 0.5)),
    (15.4, -6.0, 13.6, 0.85, 0.95, v(0.0, 1.0, 0.2)),
];

/// Fin height factor: pointed ray tips on resin, shallow rounded ones on FDM.
fn edge(cfg: &Cfg, tri: f64, depth: f64) -> f64 {
    if cfg.fdm {
        return 1.0 - 0.45 * depth * (0.5 + 0.5 * (PI * tri).cos());
    }
    1.0 - depth * (1.0 - tri.powf(1.6))
}

/// Relief 0..1 of overlapping scales, tips toward +sigma; n round the section, alternate rows offset.
fn scales(sig: f64, th: f64, n: f64, pitch: f64) -> f64 {
    let k0 = (sig / pitch).floor();
    let mut out = 0.0_f64;
    for j in 0..3 {
        let k = k0 - j as f64;
        let b = sig / pitch - k; // 0 at the root of the scale, tip at 2
        let a = th * n / (2.0 * PI) + 0.5 * modulo(k, 2.0);
        let a: f64 = 2.0 * (a - a.floor()) - 1.0;
        let tip = 0.85 + 1.15 * (1.0 - a * a).clamp(0.0, 1.0).sqrt();
        let keel = 0.14 * (1.0 - a.abs() / 0.3).clamp(0.0, 1.0);
        out = out.max(if b < tip { 0.2 + 0.4 * b * (1.0 - 0.35 * a * a) + keel } else { 0.0 });
    }
    out
}

/// Write the body, its scales and the fins keyed to it into the field.
fn sweep_field(cfg: &Cfg, f: &mut Field, sw: &Sweep) {
    let t_fin = cfg.pick(0.37, 0.6);
    let k_scale = cfg.pick(0.34, 0.26);
    let kn = &sw.knot;
    f.map(|q, old| {
        let Some(Place { s, u, v: vv, w, a, b, d }) = sw.place(q, 9.4) else { return old };
        let th = (u / a).atan2(vv / b); // 0 on the back
        let sig = interp(s, &sw.s, &sw.sigma);
        let side = th.abs();
        // the hide breaks up into scales behind the shoulder, sooner on the back than on the belly
        let wt = smoothstep(kn[3] + 1.0, kn[4] + 0.5, s - 1.2 * th.cos())
            * (1.0 - 0.6 * smoothstep(kn[kn.len() - 2], kn[kn.len() - 1], s));
        let belly = smoothstep(2.25, 2.4, side);
        let r = 0.5 * (a + b);
        let ph = sig / 0.27 + 0.25 * (2.2 * (PI - side)).cos();
        let plate = 0.25 + 0.6 * (ph - ph.floor());
        let rel = if d >= 1.5 { 0.0 } else { (1.0 - belly) * scales(sig, th, 16.0, 0.31) + belly * plate };
        let mut d = d - k_scale * wt * rel * (r / 3.0).clamp(0.5, 1.15);
        // fins: height along the spine, on raked rays
        for (s0, s1, hmax, pitch, rake, skew) in
            [(kn[0] - 0.2, kn[3] + 0.6, 4.1, 1.75, 0.75, 0.75), (kn[6] - 1.5, kn[10] + 0.5, 2.3, 1.6, 0.9, 1.0)]
        {
            let t = ((s - s0) / (s1 - s0)).clamp(0.0, 1.0);
            let e: f64 = vv - 0.9 * b;
            let ph = (s - rake * e.max(0.0)) / pitch;
            let tri = tri(ph);
            let hgt = hmax * (PI * t.powf(skew)).sin().powf(0.65) * edge(cfg, tri, 0.28);
            let ray = (-((1.0 - tri) * pitch / 2.0 / 0.24).powi(2)).exp();
            let thh = t_fin + 0.2 * (1.0 - e / 2.0).clamp(0.0, 1.0) + 0.17 * ray;
            let fin = (u.abs() - thh).max((e - hgt) * 0.8).max((-vv).max(w.abs() - 0.3));
            let fin = if t > 0.0 && t < 1.0 { fin } else { 9.0 };
            d = smin(d, fin, 0.3);
        }
        old.min(d)
    });
}

/// Webbed fan fin: apex c, opening along axis to +-spread (rad); fork > 0 shortens the middle.
fn fan(
    cfg: &Cfg,
    c: V3,
    axis: V3,
    nrm: V3,
    ll: f64,
    spread: f64,
    rays: f64,
    cup: f64,
    fork: f64,
    root: f64,
) -> impl Prim + 'static {
    let cfg = *cfg;
    let ax = axis.unit();
    let nn = nrm.perp(ax).unit();
    let sd = nn.cross(ax);
    let t = cfg.pick(0.38, 0.6);
    let rays = cfg.pick(rays, 3.0 + ((rays - 1.0) / 2.0).floor());
    let fn_ = move |at: V3| {
        let [p, o, m] = [ax, sd, nn].map(|e| (at - c).dot(e));
        let r = (p * p + o * o).sqrt() + 1e-06;
        let phi = o.atan2(p);
        let x = (phi / spread).clamp(-1.0, 1.0);
        let tri = tri((x + 1.0) * (rays - 1.0) / 2.0);
        let out = ll * (1.0 - fork * (1.0 - x.abs().powf(1.3))) * edge(&cfg, tri, 0.2);
        let dr = (1.0 - tri) * spread / (rays - 1.0) * r;
        let th = t + root * (1.0 - r / (0.45 * ll)).clamp(0.0, 1.0) + cfg.pick(0.18, 0.12) * (-(dr / 0.24).powi(2)).exp();
        let edge = (phi.abs() - spread) * r.min(2.0) - 0.25;
        ((m - cup * r * r / ll).abs() - th).max((r - out) * 0.85).max(edge) * 0.85
    };
    let e = ll + cup.abs() * ll * 0.3 + 0.6;
    Func(fn_, c - V3::splat(e), c + V3::splat(e))
}

/// Neighing horse head; local x left, y forward along the face, z up from the face.
fn head_ops(cfg: &Cfg, poll: V3, rr: M3, s: f64) -> (Vec<Op>, impl Fn(f64, f64, f64) -> V3) {
    let tt = move |x: f64, y: f64, z: f64| poll + rr * v(x, y, z) * s;
    let ee = |q: V3, r: V3, mm: M3| Ellipsoid(tt(q[0], q[1], q[2]), r * s, rr * mm);
    let cc = |a: V3, b: V3, r0: f64, r1: f64| Cone(tt(a[0], a[1], a[2]), tt(b[0], b[1], b[2]), r0 * s, r1 * s);
    let mut ops = vec![
        add(ee(v(0.0, 0.8, 0.1), v(1.4, 1.8, 1.45), M3::ID), 0.8),
        add(cc(v(0.0, 1.6, 0.45), v(0.0, 6.0, 0.1), 1.1, 0.8), 0.5),
        add(cc(v(0.0, 2.4, -0.3), v(0.0, 6.3, -0.3), 1.05, 0.85), 0.4),
        add(ee(v(0.0, 6.8, -0.15), v(1.0, 1.05, 0.98), M3::ID), 0.4),
        add(cc(v(0.0, 1.6, -1.6), v(0.0, 5.8, -3.1), 0.95, 0.6), 0.5),
        add(ee(v(0.0, 5.9, -3.15), v(0.78, 0.85, 0.62), M3::ID), 0.25),
    ];
    for x in [-1.0, 1.0] {
        // cheek facial crest orbit upper lid nostril
        ops.push(add(ee(v(x * 0.72, 1.8, -0.95), v(0.72, 1.6, 1.45), rot(-18.0, 0.0, 0.0)), 0.3));
        ops.push(add(cc(v(x * 0.92, 2.9, -0.15), v(x * 0.72, 4.9, -0.2), 0.24, 0.16), 0.25));
        ops.push(add(ee(v(x * 0.98, 2.2, 0.55), v(0.45, 0.8, 0.6), M3::ID), 0.3));
        ops.push(sub(ee(v(x * 1.45, 2.35, 0.5), v(0.3, 0.6, 0.42), M3::ID), 0.1));
        ops.push(add(Sphere(tt(x * 1.16, 2.35, 0.5), 0.4 * s), 0.03));
        ops.push(add(
            Tube::new(
                &[tt(x * 1.12, 1.6, 0.6), tt(x * 1.42, 2.1, 0.95), tt(x * 1.38, 2.6, 0.92), tt(x * 1.1, 3.1, 0.55)],
                &vec![cfg.r_feature(0.24); 4],
                false,
            ),
            0.1,
        ));
        ops.push(add(ee(v(x * 0.62, 7.35, 0.25), v(0.42, 0.6, 0.52), M3::ID), 0.2));
        ops.push(sub(ee(v(x * 0.92, 7.6, 0.28), v(0.32, 0.34, 0.3), M3::ID), 0.08));
        // ear: leaf, cupped forward and out
        let mm = rr * rot(28.0, x * 20.0, -x * 25.0);
        let ec = tt(x * 0.8, -0.1, 2.35);
        let t = cfg.pick(0.42, 0.62);
        ops.push(add(Ellipsoid(ec, v(0.62, t, 1.6) * s, mm), 0.25));
        ops.push(sub(Ellipsoid(ec + mm * v(0.0, t * 1.05, 0.15) * s, v(0.36, t * 0.7, 1.0) * s, mm), 0.08));
    }
    let w = cfg.pick(0.0, 0.06);
    // tongue incisors
    ops.push(add(
        Tube::new(&[tt(0.0, 3.2, -2.0), tt(0.0, 4.8, -2.15), tt(0.0, 6.0, -2.35)], &[0.55 * s, 0.5 * s, 0.38 * s], false),
        0.1,
    ));
    ops.push(add(Cuboid(tt(0.0, 7.15, -1.0), v(0.52 + w, 0.32 + w, 0.36) * s, 0.1, rr), 0.05));
    ops.push(add(Cuboid(tt(0.0, 6.45, -2.72), v(0.44 + w, 0.28 + w, 0.36) * s, 0.1, rr), 0.05));
    for x in [-0.25, 0.0, 0.25] {
        ops.push(sub(Cuboid(tt(x, 7.6, -1.15), v(0.05, 0.3, 0.25) * s, 0.0, rr), 0.02));
    }
    (ops, tt)
}

/// Foreleg from the elbow; hoof tip at ho.
fn leg_ops(cfg: &Cfg, el: V3, kn: V3, fl: V3, ho: V3, sx: f64) -> Vec<Op> {
    let (fa, ca) = ((kn - el).unit(), (fl - kn).unit());
    let along = |d: V3| {
        let (a, b, c) = frame(d, UP);
        M3([a, b, c])
    };
    let ax = (ho - fl).unit();
    let side = v(1.0, 0.0, 0.0);
    let mut front = side.cross(ax).unit();
    if front.dot(kn - el) < 0.0 && front.dot(el - fl) > 0.0 {
        front = -front;
    }
    let mh = M3([front.cross(ax).unit(), front, ax]);
    // tendon coronet
    let mut ops = vec![
        add(Cone(el, kn, 1.5, 0.95), 0.8),
        add(Ellipsoid(el + fa * 1.9 + v(sx * 0.35, 0.0, 0.2), v(1.35, 1.5, 2.8), along(fa)), 0.7),
        add(Ellipsoid(kn, v(0.98, 1.05, 1.15), along(fa + ca)), 0.25),
        add(Cone(kn, fl, 0.76, 0.66), 0.3),
        add(Tube::new(&[kn + ca * 0.9 - front * 0.45, fl - ca * 0.4 - front * 0.45], &[0.42, 0.45], false), 0.2),
        add(Ellipsoid(fl, v(0.86, 0.92, 0.9), along(ca)), 0.25),
        add(Cone(fl, ho - ax * 1.3, 0.7, 0.72), 0.25),
        add(Ellipsoid(ho - ax * 1.35, v(0.98, 1.02, 0.34), mh), 0.12),
        add(Cone(ho - ax * 1.2, ho + ax * 0.5, 0.88, 1.28), 0.08),
        sub(Cuboid(ho + ax * 2.0, v(3.0, 3.0, 2.0), 0.0, mh), 0.08),
        sub(Sphere(ho + ax * 0.55, 0.75), 0.1),
    ];
    let back = -front;
    ops.push(add(fan(cfg, fl + back * 0.3, (back * 1.0 - ca * 0.35).unit(), side, 3.0, 0.75, 5.0, 0.12 * sx, 0.0, 0.35), 0.2));
    ops
}

/// Sea surface z(x, y): a swell that heaps into a wave breaking forward under the chest.
fn sea_height(hh: f64, seed: u64) -> impl Fn(f64, f64) -> f64 + Sync {
    let (n1, n2, n3) = (Noise2::new(5.0, seed), Noise2::new(1.6, seed + 1), Noise2::new(3.0, seed + 2));
    let z = move |xx: f64, yy: f64| {
        let warp = 1.3 * n3.at(xx, yy);
        let y0 = -3.6 + 0.045 * xx.powi(2) + 0.5 * n1.at(xx, yy); // crest line, horns trailing back
        let e = yy - y0;
        let prof = if e < 0.0 { (-(e / 2.0).powi(2)).exp() } else { (-(e / 6.5).powi(2)).exp() };
        let wave = 4.6 * prof * (-(xx / 10.5).powi(2)).exp();
        let streak = 0.2 * (2.6 * xx + 1.6 * warp + 0.25 * yy).sin() * (wave / 2.0).clamp(0.0, 1.0);
        let calm = 1.0 - 0.75 * smoothstep(16.0, 23.0, (xx.powi(2) + yy.powi(2)).sqrt());
        let chop = 0.42 * (0.62 * yy + 0.28 * xx + warp).sin() + 0.2 * (1.35 * yy - 0.7 * xx + 1.5 * warp).sin();
        let sharp = -0.3 * n2.at(xx, yy).abs() + 0.1;
        let rim = 1.2 * smoothstep(18.5, 23.8, (xx.powi(2) + yy.powi(2)).sqrt());
        hh + 1.75 + wave + streak + (chop + sharp) * calm - rim
    };
    z
}

/// Foam: lips and fingers along the crest, collars where the body breaks the surface, drops.
fn sea_ops(cfg: &Cfg, sea: impl Fn(f64, f64) -> f64, sw: &Sweep, rng: &mut Rng) -> Vec<Op> {
    let mut ops = Vec::new();
    let at = |x: f64, y: f64, dz: f64| v(x, y, sea(x, y) + dz);
    let mut lip = Vec::new();
    for x in linspace(-12.5, 12.5, 26) {
        // the curling lip, one ragged roll along the crest
        let k = (-(x / 9.0).powi(2)).exp();
        lip.push(
            at(x, -4.1 + 0.045 * x * x - 1.0 * k + rng.normal(0.0, 1.0) * 0.18, 0.0).zip(v(1.0, 1.0, 0.0), |a, b| a * b)
                + v(0.0, 0.0, sea(x, -3.4 + 0.045 * x * x) + 0.1 * rng.normal(0.0, 1.0) - 0.15 + 0.35 * k),
        );
    }
    let ll = spline(&lip, 3);
    let q = linspace(-1.0, 1.0, ll.len());
    ops.push(add(
        Tube::new(&ll, &q.map(|q| 0.55 + 0.65 * (-(q / 0.6).powi(2)).exp() + 0.1 * (23.0 * q).sin()).collect::<Vec<_>>(), false),
        0.9,
    ));
    for i in 0..lip.len() {
        // short tongues of foam spilling off it, uneven in width and reach
        let x = -12.5 + i as f64;
        let k = (-(x / 9.0).powi(2)).exp();
        let w = rng.uniform(0.45, 0.95);
        let a = lip[i] + v(rng.normal(0.0, 1.0) * 0.25, -0.3, 0.15);
        let b = a + v(rng.normal(0.0, 1.0) * 0.35, -(0.6 + 1.0 * k) * rng.uniform(0.6, 1.3), -0.35);
        let c = b + v(rng.normal(0.0, 1.0) * 0.2, -0.25, -rng.uniform(0.3, 1.2) * (0.5 + k));
        ops.push(add(tube(&[a, b, c], w, (0.55 * w).max(cfg.r_feature(0.36)), 4), 0.45));
    }
    // collars along the submerged tail, both sides of the waterline
    for k in (6 * N..sw.p.len() - 30).step_by(9) {
        for sg in [-1.0, 1.0] {
            let (pp, r) = (sw.p[k], sw.a[k]);
            let q = pp + sw.u[k] * sg * r * 0.98;
            let z = sea(q[0], q[1]);
            let hgt = (z - pp[2]).abs();
            if hgt > r || q[0].hypot(q[1]) > 21.6 {
                continue;
            }
            let q = pp + v(sw.u[k][0], sw.u[k][1], 0.0).unit() * sg * ((r * r - hgt * hgt).sqrt() + 0.25);
            let rr = rng.uniform(0.5, 0.85);
            ops.push(add(
                Ellipsoid(v(q[0], q[1], z + 0.05), v(rr * 1.25, rr, rr * 0.75), rot(0.0, 0.0, rng.uniform(0.0, 180.0))),
                0.35,
            ));
        }
    }
    // burst of water where the fluke lifts out
    let k = 9 * N..sw.p.len();
    let apart = |k: usize| (sw.p[k][2] - sw.b[k] * 0.6 - sea(sw.p[k][0], sw.p[k][1])).abs();
    let k = k.min_by(|&a, &b| apart(a).total_cmp(&apart(b))).unwrap_or(0);
    let c = sw.p[k];
    for j in 0..9 {
        let t = 2.0 * PI * j as f64 / 9.0 + rng.uniform(-0.2, 0.2);
        let o = v(t.cos(), t.sin(), 0.0);
        let mut b = c + o * 1.75;
        if b[0].hypot(b[1]) > 21.4 {
            continue;
        }
        b[2] = sea(b[0], b[1]) - 0.2;
        let ll = rng.uniform(1.1, 2.3);
        ops.push(add(
            tube(
                &[b, b + o * 0.3 + v(0.0, 0.0, ll * 0.6), b + o * 0.9 + v(0.0, 0.0, ll), b + o * 1.4 + v(0.0, 0.0, ll * 0.85)],
                0.8,
                cfg.r_feature(0.38),
                4,
            ),
            0.4,
        ));
    }
    ops
}

/// A barnacled amphora adrift, and a rock with a starfish.
fn prop_ops(cfg: &Cfg, hh: f64, seed: u64) -> Vec<Op> {
    let mut ops = Vec::new();
    let c = v(-12.4, -12.0, hh + 2.7);
    let d = v(-0.62, 0.55, 0.62).unit(); // neck of the jar
    let (e1, e2, _) = frame(d, UP);
    let prof_h = [-4.6, -4.0, -2.4, 0.0, 1.6, 2.5, 3.1, 4.6, 4.8, 5.3, 5.45];
    let prof_r = [0.45, 0.8, 1.9, 2.7, 2.45, 1.55, 1.0, 0.95, 1.35, 1.35, 1.2];
    let jar = move |p: V3| {
        let [h, a, b] = [d, e1, e2].map(|e| (p - c).dot(e));
        let r = (a * a + b * b).sqrt();
        let mut rr = interp(h, &prof_h, &prof_r);
        for g in [1.25, 0.75, -0.75, -1.25] {
            // painted bands, incised
            rr = rr - 0.13 * (-((h - g) / 0.13).powi(2)).exp();
        }
        let th = b.atan2(a);
        let zig = (h - 0.32 * (2.0 * (2.0 * modulo(th * 9.0 / (2.0 * PI), 1.0) - 1.0).abs() - 1.0)).abs();
        let rr = rr - (if h.abs() < 0.62 { 0.14 * (1.0 - zig / 0.17).clamp(0.0, 1.0) } else { 0.0 });
        ((r - rr) * 0.7).max((h - 5.45).max(-4.7 - h))
    };
    ops.push(add(Func(jar, c - V3::splat(6.0), c + V3::splat(6.0)), 0.1));
    ops.push(sub(Cone(c + d * 4.0, c + d * 6.2, cfg.pick(0.6, 0.4), cfg.pick(0.85, 0.65)), 0.05));
    for sg in [-1.0, 1.0] {
        let o = e1 * sg;
        ops.push(add(
            tube(
                &[c + d * 4.3 + o * 0.8, c + d * 4.5 + o * 1.9, c + d * 3.4 + o * 2.3, c + d * 1.7 + o * 2.1],
                cfg.pick(0.36, 0.58),
                cfg.pick(0.36, 0.58),
                5,
            ),
            0.1,
        ));
    }
    for (a, h, r) in [(1.9_f64, 1.8_f64, 0.55_f64), (2.5, 1.1, 0.7), (2.2, -1.7, 0.6), (3.0, 1.9, 0.5), (1.3, -0.3, 0.5)] {
        let n = e1 * a.cos() + e2 * a.sin();
        let q = c + d * h + n * interp(h, &prof_h, &prof_r);
        ops.push(add(Cone(q - n * 0.2, q + n * 0.42, r, r * 0.62), 0.05));
        ops.push(sub(Sphere(q + n * cfg.pick(0.62, 0.72), r * cfg.pick(0.45, 0.4)), 0.03));
    }
    // rock
    let nz = Noise3::new(1.7, seed + 9);
    let k = v(-15.2, 6.4, hh + 1.9);
    let rot_ = rot(12.0, -10.0, 25.0);
    let rock = move |p: V3| {
        let ll = rot_.inv(p - k);
        let mut dd = f64::MIN;
        for (nn, o) in [
            (v(1.0, 0.2, 0.3), 3.5),
            (v(-1.0, 0.1, 0.5), 3.2),
            (v(0.2, 1.0, 0.4), 3.6),
            (v(-0.1, -1.0, 0.5), 3.3),
            (v(0.1, -0.1, 1.0), 2.5),
            (v(0.8, 0.7, 0.8), 3.5),
            (v(-0.7, 0.8, 0.7), 3.3),
            (v(0.7, -0.8, 0.7), 3.2),
            (v(-0.8, -0.7, 0.8), 3.1),
        ] {
            let nn = nn.unit();
            let vv = ll.dot(nn) - o;
            dd = dd.max(vv);
        }
        (dd + 0.3 * nz.at(p)) * 0.8
    };
    ops.push(add(Func(rock, k - V3::splat(5.0), k + V3::splat(5.0)), 0.15));
    let n = (rot_ * v(0.1, -0.1, 1.0)).unit();
    let q = k + n * 2.45;
    let (u, vv, _) = frame(n, UP);
    for j in 0..5 {
        // starfish, one arm curled
        let a = 2.0 * PI * j as f64 / 5.0 + 0.3;
        let (o, p) = (u * a.cos() + vv * a.sin(), -u * a.sin() + vv * a.cos());
        ops.push(add(
            tube(&[q + n * 0.1, q + o * 1.1 + n * 0.1, q + o * 2.1 + p * 0.45 - n * 0.2], 0.62, cfg.r_feature(0.34), 4),
            0.12,
        ));
        for m in [0.5, 1.0, 1.5] {
            ops.push(add(Sphere(q + o * m + n * (0.62 - 0.16 * m), 0.17), 0.04));
        }
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 6161;
    let diam = 50.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.125, 0.128));
    let mut rng = Rng::new(seed);
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top + 0.4, r_top, hh + 36.0), h);
    let sw = Sweep::new(&SPINE, hh);
    sweep_field(cfg, &mut f, &sw);
    let ww = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let mut ops = Vec::new();
    // shoulder, breast and neck muscles
    ops.push(add(Ellipsoid(ww(0.0, -6.2, 15.6), v(2.6, 2.0, 3.2), rot(-25.0, 0.0, 0.0)), 1.2));
    for x in [-1.0, 1.0] {
        let up = if x > 0.0 { 1.0 } else { 0.0 };
        // shoulder blade breast upper arm neck strap
        ops.push(add(Ellipsoid(ww(x * 2.75, -2.9, 16.6), v(1.35, 2.2, 4.2), rot(30.0, 0.0, 0.0)), 0.8));
        ops.push(add(Ellipsoid(ww(x * 1.35, -7.0, 15.4), v(1.5, 1.6, 2.4), rot(-15.0, 0.0, x * 12.0)), 0.5));
        ops.push(add(Ellipsoid(ww(x * 2.9, -4.6, 13.9 + 0.4 * up), v(1.4, 2.2, 1.9), rot(20.0, 0.0, 0.0)), 0.6));
        ops.push(add(tube(&[ww(x * 0.7, -8.0, 25.8), ww(x * 1.65, -7.0, 21.4), ww(x * 1.7, -6.6, 17.4)], 0.55, 0.8, 5), 0.7));
    }
    // forelegs: left striking high, right folded
    ops.extend(leg_ops(cfg, ww(3.1, -6.4, 13.8), ww(3.3, -12.4, 16.0), ww(3.3, -15.7, 12.4), ww(3.3, -16.9, 9.9), 1.0));
    ops.extend(leg_ops(cfg, ww(-3.1, -6.2, 13.2), ww(-3.4, -11.9, 12.4), ww(-3.3, -11.8, 7.6), ww(-3.3, -10.4, 5.4), -1.0));
    // head, turned a little to its right
    let poll = ww(0.0, -9.3, 28.7);
    let (yaw, pitch) = ((-14.0_f64).to_radians(), (-30.0_f64).to_radians());
    let fy = v(yaw.sin() * pitch.cos(), -yaw.cos() * pitch.cos(), pitch.sin());
    let lx = fy.cross(v(0.0, 0.0, 1.0)).unit();
    let lx = if lx[0] > 0.0 { lx } else { -lx };
    let mut uz = lx.cross(fy);
    if uz[2] < 0.0 {
        uz = -uz;
    }
    let h_r = M3([lx, fy, uz]);
    let (hops, ttt) = head_ops(cfg, poll, h_r, 1.2);
    ops.extend(hops);
    for x in [-1.0, 1.0] {
        ops.push(add(
            fan(
                cfg,
                ttt(x * 1.15, 0.7, -0.9),
                h_r * v(x * 0.75, -1.0, 0.05),
                h_r * v(x * 1.0, 0.75, 0.0),
                3.5,
                0.8,
                5.0,
                0.1,
                0.0,
                0.4,
            ),
            0.2,
        ));
    }
    // hip fins and fluke
    let i = (4.75 * N as f64) as usize;
    for x in [-1.0, 1.0] {
        let n_out = (sw.u[i] * (if sw.u[i][0] * x > 0.0 { 1.0 } else { -1.0 }) - sw.d[i] * 0.25).unit();
        let c = sw.p[i] + n_out * (sw.a[i] - 0.3);
        ops.push(add(
            fan(
                cfg,
                c,
                (n_out * 0.75 + sw.t[i] * 0.6 + v(0.0, 0.0, 0.75)).unit(),
                (n_out.cross(sw.t[i]) * 0.5 + n_out - sw.t[i] * 0.4).unit(),
                5.2,
                0.62,
                6.0,
                0.12,
                0.0,
                0.6,
            ),
            0.35,
        ));
    }
    let (tp, tt) = (sw.p[sw.p.len() - 1], sw.t[sw.t.len() - 1]);
    ops.push(add(
        fan(cfg, tp - tt * 1.0, (tt + v(-0.05, 0.0, 0.3)).unit(), v(-0.5, -0.86, 0.1), 8.6, 1.02, 11.0, 0.12, 0.45, 0.6),
        0.4,
    ));
    // sea and props
    let sea = sea_height(hh, seed);
    let pops = prop_ops(cfg, hh, seed);
    f.apply_ops(&ops);
    f.apply_ops(&pops);
    f.map(|p, d| smin(d, (p[2] - sea(p[0], p[1])) * 0.75, 0.25));
    f.apply_ops(&sea_ops(cfg, &sea, &sw, &mut rng));
    f.floor(hh - 0.6);
    f.within(r_top - 0.25);
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    f.fill_voids(); // fill the specks of air sealed in where foam, scales and body meet
    let head_top = ttt(0.0, 0.5, 1.5)[2] - hh;
    let m = f.to_solid()?;
    let m = largest(m);
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    figure(base.union(&m), &[("head_top", head_top)])
}

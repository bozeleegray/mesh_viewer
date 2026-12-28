//! Swarm of Piranhas (#1095), Medium, 25 mm base: a river that boils. A treasure hunter's dugout has gone down by the stern
//! and its owner with it; all that still shows is an arm, stripped to the bone, holding the stolen idol up out of the water.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, frame, interp, linspace, modulo, rot, v};
use crate::kits::insect::polygon;
use crate::kits::monster::num::one_piece;
use crate::kits::undead::spline;
use crate::noise::Noise2;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Op, Sphere, Tube, add, smin, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const SEA: f64 = 1.7;
const PROF_X: [f64; 10] = [-4.0, -3.3, -2.4, -1.0, 0.7, 2.2, 3.4, 4.2, 4.7, 5.0];
const TOP: [f64; 10] = [0.62, 0.7, 1.2, 2.25, 2.75, 2.45, 1.95, 1.55, 1.22, 0.85];
const BOT: [f64; 10] = [-0.6, -0.65, -1.1, -2.2, -2.9, -2.95, -2.8, -2.65, -2.5, -2.15];
const WID: [f64; 10] = [0.42, 0.5, 0.7, 1.12, 1.42, 1.5, 1.38, 1.15, 0.95, 0.7];
/// Outlines of the fins and the tail in the plane of symmetry.
const FINS: [&[[f64; 2]]; 3] = [
    &[[1.1, 2.2], [0.4, 4.3], [-0.3, 4.4], [-1.6, 3.1], [-2.1, 2.2], [-2.0, 0.9]],
    &[[-0.1, -2.0], [-0.8, -4.0], [-1.4, -3.7], [-2.9, -1.6], [-3.1, -0.3], [-1.2, -1.0]],
    &[[-3.1, 0.5], [-5.3, 2.9], [-5.9, 2.7], [-5.1, 0.0], [-5.9, -2.7], [-5.3, -2.9], [-3.1, -0.5]],
];
const MOUTH: [[f64; 2]; 3] = [[3.2, -0.6], [5.8, 0.7], [5.8, -1.85]];
const BLUNT_TAIL: [[f64; 2]; 7] = [[-3.1, 0.6], [-4.9, 2.6], [-5.6, 2.3], [-5.35, 0.0], [-5.6, -2.3], [-4.9, -2.6], [-3.1, -0.6]];
/// The gape with triangular teeth along both of its edges.
fn toothed(cfg: &Cfg, teeth: usize) -> Vec<[f64; 2]> {
    let [a, upper, lower] = MOUTH;
    let mut jag = vec![a];
    for (edge, sgn) in [(upper, -1.0), (lower, 1.0)] {
        let l = (edge[0] - a[0]).hypot(edge[1] - a[1]);
        let d = [(edge[0] - a[0]) / l, (edge[1] - a[1]) / l];
        let at = |t: f64, side: f64| [a[0] + d[0] * t - d[1] * sgn * side, a[1] + d[1] * t + d[0] * sgn * side];
        let mut row = Vec::new();
        let w = 1.5 / teeth as f64;
        for i in 0..teeth {
            let t = 0.75 + i as f64 * w;
            row.extend([at(t, 0.0), at(t + w * 0.5, cfg.pick(0.52, 0.3).min(0.32 * t)), at(t + w, 0.0)]);
        }
        row.push(edge);
        if sgn > 0.0 {
            row.reverse();
        }
        jag.extend(row);
    }
    jag
}

/// One fish of length 10.5 s with its middle at c. bend: sideways swing of the tail (mm at s = 1).
fn piranha(cfg: &Cfg, o: &mut Vec<Op>, c: V3, fwd: V3, up: V3, s: f64, bend: f64, k: f64) -> impl Fn(V3) -> V3 {
    let c = c;
    let x = fwd.unit();
    let y = up.cross(x).unit();
    let rrr = M3([x, y, x.cross(y)]);
    let fins = [FINS[0], FINS[1], cfg.choose(FINS[2], &BLUNT_TAIL[..])];
    let jag = toothed(cfg, cfg.choose(3, 2));
    let cfg2 = *cfg;
    let th = cfg.pick(0.9, 1.35) / s;
    let sc = cfg.pick(0.85, 1.25);
    let shift = move |lx: f64| ((1.5 - lx) / 6.5).clamp(0.0, 1.2).powi(2) * bend;
    let fn_ = move |at: V3| {
        let diam = v(at[0] - c[0], at[1] - c[1], at[2] - c[2]);
        let V3([lx, ly, lz]) = rrr.inv(diam) / s;
        let ly = ly - shift(lx);
        let q = lx.clamp(-4.0, 5.0);
        let [t, b, w] = [TOP, BOT, WID].map(|p| interp(q, &PROF_X, &p));
        let (m, h) = ((t + b) / 2.0, (t - b) / 2.0);
        let zz = lz - m;
        let k0 = ((ly / w).powi(2) + (zz / h).powi(2)).sqrt();
        let k1 = ((ly / w.powi(2)).powi(2) + (zz / h.powi(2)).powi(2)).sqrt() + (1e-06);
        let body = (k0 * (k0 - 1.0) / k1).max(-w.min(h));
        let ex = (lx - q).abs();
        let body = if ex > 0.0 { body.max(0.0).hypot(ex) } else { body };
        // scales behind the gill cover, the cover itself, the lateral line
        let side = ((2.0 - lx) / 0.5).clamp(0.0, 1.0) * (((lx + 3.7) / 0.6).clamp(0.0, 1.0));
        let (u, vv) = (lx / sc, lz / (0.72 * sc));
        let body = body + (side * 0.13) * (0.5 - (((u + vv) * PI).sin() * ((u - vv) * PI).sin()).abs().sqrt());
        let rho = (lx - 3.5).hypot(lz + 0.35);
        let body = body + (if lx < 3.2 { 0.2 * (-((rho - 1.6) / 0.17).powi(2)).exp() } else { 0.0 })
            - (if lx < 3.2 { 0.07 * (-((rho - 1.25) / 0.3).powi(2)).exp() } else { 0.0 });
        // mouth: toothed edges at the lips, a plain hollow inside
        let (mut gape, open) = (polygon([lx, lz], &jag), polygon([lx, lz], &MOUTH));
        if !cfg2.fdm {
            // a gap in the middle of the front teeth, and a hollow behind them
            gape = gape.min(open.max((ly.abs() - 0.13).max(4.0 - lx)));
            gape = gape.min(open.max(ly.abs() - (w - 0.8)).max(lx - 4.2));
        }
        let mut body = body.max(-gape);
        for (i, tab) in fins.iter().copied().enumerate() {
            let ray = if i < 2 { ((lx + lz * 0.3) * 6.2).sin() } else { (17.0 * lz.atan2(-lx - 1.6)).sin() };
            let rr = cfg2.pick(0.22, 0.42); // rounded edges
            let (fa, fb) =
                (polygon([lx, lz], tab) - cfg2.pick(0.08, 0.2) + rr, ly.abs() - (th / 2.0) - ray * cfg2.pick(0.08, 0.05) + rr);
            let f2 = fa.max(0.0).hypot(fb.max(0.0)) + fa.max(fb).min(0.0) - rr;
            body = smin(body, f2, 0.3);
        }
        body * s * 0.85
    };
    let e = 6.3 * s;
    o.push(add(Func(fn_, c - V3::splat(e), c + V3::splat(e)), k));
    let pp = move |q: V3| c + rrr * (q + v(0.0, shift(q[0]), 0.0)) * s;
    for sd in [-1.0, 1.0] {
        o.push(add(Sphere(pp(v(3.55, sd * 0.98, 0.62)), 0.66 * s), 0.05));
        o.push(sub(Sphere(pp(v(3.62, sd * 1.75, 0.64)), 0.27 * s), 0.03));
        let (root, tip) = (pp(v(1.75, sd * 1.25, -1.35)), pp(v(0.2, sd * 2.35, -2.0)));
        let ax = (tip - root).unit();
        o.push(add(
            Ellipsoid(
                (root + tip) / 2.0,
                v(1.35 * s, cfg.pick(0.42, 0.62), 0.72 * s),
                M3([ax, rrr.0[2].cross(ax).unit(), ax.cross(rrr.0[2].cross(ax)).unit()]),
            ),
            0.12,
        ));
    }
    pp
}

/// Long bone through pts with swollen ends.
fn bone(o: &mut Vec<Op>, pts: &[V3], r: f64, ends: f64) {
    let sp = spline(pts, 5);
    o.push(add(Tube::new(&sp, &vec![r; sp.len()], false), 0.1));
    for q in [pts[0], pts[pts.len() - 1]] {
        o.push(add(Sphere(q, r * ends), 0.25));
    }
}

/// Squat idol with folded arms and a stepped headdress; c is the middle of its foot.
fn idol(cfg: &Cfg, o: &mut Vec<Op>, c: V3, mm: M3, s: f64) {
    let pp = |q: V3| c + mm * (q * s);
    let bb = |o: &mut Vec<Op>, q: V3, e: V3, r: f64| o.push(add(Cuboid(pp(q), e * s, r * s, mm), 0.06));
    bb(o, v(0.0, 0.0, 0.5), v(1.75, 1.35, 0.5), 0.12);
    bb(o, v(0.0, 0.0, 2.1), v(1.4, 1.1, 1.35), 0.4);
    bb(o, v(0.0, 0.0, 4.5), v(1.75, 1.3, 1.35), 0.35);
    bb(o, v(0.0, 0.0, 6.05), v(2.15, 1.45, 0.4), 0.12);
    bb(o, v(0.0, 0.1, 6.9), v(1.55, 1.1, 0.55), 0.12);
    bb(o, v(0.0, 0.1, 7.8), v(0.95, 0.8, 0.55), 0.12);
    for sx in [-1.0, 1.0] {
        bb(o, v(sx * 1.95, 0.0, 4.4), v(0.4, 0.75, 0.75), 0.25); // ear discs
        o.push(sub(Cuboid(pp(v(sx * 0.72, -1.4, 5.0)), v(0.44, 0.4, 0.27) * s, 0.08, mm * rot(0.0, sx * 12.0, 0.0)), 0.04));
        o.push(add(
            Tube::new(
                &[pp(v(sx * 1.35, -0.3, 2.9)), pp(v(sx * 1.45, -0.95, 2.1)), pp(v(sx * 0.35, -1.25, 1.9))],
                &vec![0.42 * s; 3],
                false,
            ),
            0.08,
        ));
        if !cfg.fdm {
            o.push(sub(Cuboid(pp(v(sx * 1.2, -1.5, 6.05)), v(0.2, 0.3, 0.6) * s, 0.0, mm), 0.03));
        }
    }
    bb(o, v(0.0, -1.35, 4.5), v(0.3, 0.32, 0.5), 0.15);
    o.push(sub(Cuboid(pp(v(0.0, -1.4, 3.7)), v(0.85, 0.42, 0.25) * s, 0.06, mm), 0.04));
    if !cfg.fdm {
        o.push(sub(Cuboid(pp(v(0.0, -1.5, 6.05)), v(0.2, 0.3, 0.6) * s, 0.0, mm), 0.03));
    }
}

/// Prow of a dugout from c (under water) along axis to its tip; open_dir is the side the hollow faces.
fn canoe(
    o: &mut Vec<Op>,
    c: V3,
    axis: V3,
    open_dir: V3,
    ll: f64,
    ww: f64,
    wall: f64,
    seed: u64,
) -> impl Fn(f64, f64, f64) -> [V3; 2] {
    let ax = axis.unit();
    let op = (open_dir - ax * open_dir.dot(ax)).unit();
    let sd = ax.cross(op);
    let n2 = Noise2::new(1.1, seed);
    let fn_ = move |p: V3| {
        let diam = v(p[0] - c[0], p[1] - c[1], p[2] - c[2]);
        let [a, u, vv] = [ax, sd, op].map(|e| e.dot(diam));
        let t = (a / ll).clamp(0.0, 1.0);
        let vv = vv - 2.2 * t.powi(3); // the stem sweeps up
        let b = ww * (1.0 - t.powf(1.9)).clamp(0.13, 1.0);
        let dep = 4.3 * (1.0 - 0.72 * t.powf(2.2)).clamp(0.2, 1.0);
        // V-shaped section: round at the rim, sharp along the keel
        let r = |bb: f64, dd: f64| {
            (((u / bb).abs().powf(1.25) + (vv.min(0.0) / dd).abs().powf(1.25)).powf(0.8) - 1.0) * bb.min(dd) * 0.8
        };
        let hull = r(b, dep) + 0.1 * n2.at(a * 0.45, u * 1.2 + vv);
        // chevrons carved over the bow, pointing at the tip
        let zig = (modulo((u.abs() + 0.0) * 0.9 + a, 2.6) - 1.3).abs();
        let hull = hull
            + (if vv < -0.6 {
                0.24 * (-(zig / 0.24).powi(2)).exp() * ((t - 0.5) / 0.03).clamp(0.0, 1.0) * ((0.86 - t) / 0.03).clamp(0.0, 1.0)
            } else {
                0.0
            });
        let keel = (u.abs() - 0.55).max((-(vv + dep + 0.55)).max(vv + dep * 0.5));
        let hull = smin(hull, keel, 0.3);
        let hollow = r((b - wall).max(0.05), (dep - wall).max(0.05)).max(a - (ll - 5.0));
        let out = hull.max(-hollow).max(vv - 0.35);
        out.max(a - ll) * 0.75
    };
    o.push(add(
        Func(fn_, c.min(c + ax * ll) - V3::splat(ww) - V3::splat(3.0), c.max(c + ax * ll) + V3::splat(ww) + V3::splat(3.0)),
        0.0,
    ));
    move |t: f64, side: f64, dv: f64| {
        [c + ax * ll * t + sd * side * (ww * (1.0 - t.powf(1.9)).max(0.13) - wall / 2.0) + op * (2.2 * t.powi(3) + 0.3 + dv), sd]
    }
}

/// Ring of splash tongues round a fish that breaks the surface.
fn crown(
    cfg: &Cfg,
    o: &mut Vec<Op>,
    x: f64,
    y: f64,
    r: f64,
    n: usize,
    hgt: f64,
    rng: &mut Rng,
    z0: f64,
    lean: [f64; 2],
    gap: Option<f64>,
) {
    for j in 0..n {
        let a = 2.0 * PI * (j as f64 + rng.uniform(-0.25, 0.25)) / n as f64;
        if gap.is_some_and(|gap| (a - gap).cos() > 0.75) {
            continue;
        }
        let d = v(a.cos(), a.sin(), 0.0);
        let hh = hgt * rng.uniform(0.6, 1.15);
        let p = v(x, y, z0) + d * r;
        let q = p + d * 0.5 + UP * hh * 0.6 + v(lean[0], lean[1], 0.0) * 0.4;
        let t = p + d * 1.35 + UP * hh + v(lean[0], lean[1], 0.0);
        let lim = 12.5 - 0.75;
        let [p, q, t] = [p, q, t].map(|p| {
            let k = (lim / p[0].hypot(p[1])).min(1.0);
            v(p[0] * k, p[1] * k, p[2])
        });
        o.push(add(
            Tube::new(&spline(&[p - UP * 0.8, q, t], 4), &linspace(1.05, cfg.pick(0.46, 0.62), 9).collect::<Vec<_>>(), false),
            0.45,
        ));
        o.push(add(Sphere(t, cfg.pick(0.58, 0.74)), 0.15));
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1095;
    let diam = 25.0;
    let (rr, hh, r_top) = base_dims(diam);
    let mut rng = Rng::new(seed);
    let vv = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let mut f = Field::new(v(-rr - 0.3, -rr - 0.3, hh - 0.7), v(rr + 0.3, rr + 0.3, hh + 33.0), cfg.vox(0.13));
    // fish: middle, heading, up, scale, tail swing
    let arm = vec![vv(1.6, 1.6, -1.0), vv(1.0, 0.8, 7.0), vv(0.3, -0.2, 14.6)];
    let names = ["front", "left", "right", "arm_l", "arm_r", "idol", "canoe", "back", "fin_l", "fin_r"];
    let fish = [
        (vv(-0.6, -7.0, 5.6), v(-0.12, -0.72, 0.75), v(0.15, 0.8, 0.7), 1.08, 0.9),
        (vv(7.0, -3.2, 5.6), v(0.42, -0.35, 0.9), v(0.75, -0.5, -0.4), 1.0, -1.2),
        (vv(-7.4, -2.6, 6.2), v(-0.35, -0.3, 0.92), v(-0.8, -0.45, -0.4), 1.0, 1.2),
        (vv(4.9, -0.6, 11.6), v(-0.93, 0.10, -0.10), v(0.05, -0.2, 1.0), 0.88, 1.6),
        (vv(-3.4, -1.5, 14.6), v(0.80, 0.22, -0.02), v(0.3, -0.15, 1.0), 0.88, -1.6),
        (vv(6.2, 1.8, 20.8), v(-0.78, -0.48, 0.40), v(0.35, 0.0, 0.95), 0.95, 1.4),
        (vv(-7.6, 3.3, 13.2), v(0.64, 0.60, 0.25), v(-0.2, 0.0, 1.0), 0.9, 1.2),
        (vv(6.2, 7.2, 4.6), v(0.3, 0.45, 0.85), v(0.5, 0.65, -0.5), 0.92, 1.0),
        (vv(3.6, -9.3, 0.6), v(0.9, 0.25, 0.12), v(0.0, -0.1, 1.0), 0.72, 0.8),
        (vv(-5.3, -8.2, 0.8), v(-0.9, 0.32, 0.1), v(0.0, -0.1, 1.0), 0.7, 0.8),
    ];
    let named = |q: &str| names.iter().position(|n| *n == q).unwrap_or(0);
    // water
    let (n2, n3) = (Noise2::new(3.0, seed), Noise2::new(1.2, seed + 1));
    let rings = ["front", "left", "right", "back"]
        .into_iter()
        .map(|q| [fish[named(q)].0[0], fish[named(q)].0[1] + (if q == "front" { 1.5 } else { 0.0 })])
        .collect::<Vec<_>>();
    let water = move |p: V3| {
        let (x, y) = (p[0], p[1]);
        let r = x.hypot(y);
        let mut h = SEA + 0.3 * n2.at(x, y) + 0.14 * n3.at(x, y) + 0.9 * (-(r / 5.5).powi(2)).exp();
        for [cx, cy] in rings.iter() {
            let q = (x - cx).hypot(y - cy);
            h = h + 0.3 * (2.6 * (q - 2.4)).cos() * (-((q - 2.4) / 2.6).powi(2)).exp();
        }
        let h = h - 1.2 * ((r - r_top + 1.3) / 1.3).clamp(0.0, 1.0).powi(2);
        ((p[2] - hh - h) * 0.8).max(r - r_top + 0.05)
    };
    let mut o = Vec::new();
    o.push(add(Func(water, v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, hh + 3.6)), 0.0));
    // canoe behind
    let cc = vv(-1.6, 4.4, -2.0);
    let rim = canoe(&mut o, cc, v(-0.24, 0.17, 1.0), v(0.12, -1.0, 0.1), 24.5, 4.8, cfg.pick(1.6, 2.1), seed);
    for (t, sd, r) in [(0.42, 1.0, 1.0), (0.5, 1.0, 0.8), (0.66, 1.0, 0.85), (0.36, -1.0, 0.9), (0.78, -1.0, 0.7)] {
        let [q, across] = rim(t, sd, 0.5);
        o.push(sub(Cone(q - across * 2.0, q + across * 2.0, r, r), 0.05));
    }
    f.apply_ops(&o);
    // arm and idol
    let mut o = Vec::new();
    let rb = cfg.pick(0.62, 0.78);
    let side = v(0.95, -0.1, 0.1);
    let wrist = arm[arm.len() - 1];
    bone(&mut o, &[arm[0] + side * 0.4, arm[1] + side * 1.2, wrist + side * 0.75], rb, 1.35);
    bone(&mut o, &[arm[0] - side * 0.4, arm[1] - side * 0.95, wrist - side * 0.7], rb, 1.35);
    let mm = rot(8.0, -7.0, 10.0);
    let foot = wrist + vv(-0.35, -0.9, 3.0) - vv(0.0, 0.0, 0.0);
    for (q, r) in [(v(0.75, 0.0, 0.7), 0.85), (v(-0.7, 0.0, 0.7), 0.85), (v(0.0, -0.1, 1.4), 0.95)] {
        // wrist bones
        o.push(add(Sphere(wrist + q, r), 0.15));
    }
    idol(cfg, &mut o, foot, mm, 0.98);
    let pp = |q: V3| foot + mm * q;
    let rf = cfg.pick(0.52, 0.72);
    let palm = wrist + UP * 1.6;
    for (i, zz) in [3.4, 2.45, 1.5].into_iter().enumerate() {
        // fingers come round its right side to the front
        let kn = pp(v(-2.3 - 0.1 * i as f64, 0.5, zz - 0.1));
        o.push(add(
            Tube::new(&spline(&[palm + v(-0.3, 0.3, 0.0), pp(v(-1.9, 1.5, zz * 0.5 - 0.3)), kn], 4), &vec![rf * 1.05; 9], false),
            0.12,
        ));
        let (mid, tip) = (pp(v(-1.95, -1.6, zz)), pp(v(-0.35, -1.95, zz - 0.15)));
        for [a, b] in [[kn, mid], [mid, tip]] {
            o.push(add(Cone(a, b, rf, rf * 0.92), 0.06));
            o.push(add(Sphere(a, rf * 1.32), 0.1));
        }
        o.push(add(Sphere(tip, rf * 1.12), 0.1));
    }
    let (kn, mid, tip) = (pp(v(2.0, 0.6, 0.5)), pp(v(2.1, -1.1, 1.7)), pp(v(1.1, -1.9, 2.6))); // thumb
    for [a, b] in [[palm + v(0.3, 0.0, 0.0), kn], [kn, mid], [mid, tip]] {
        o.push(add(Cone(a, b, rf * 1.05, rf), 0.08));
        o.push(add(Sphere(b, rf * 1.3), 0.1));
    }
    // rag of a sleeve round the elbow
    for j in 0..7 {
        let a = 2.0 * PI * j as f64 / 7.0;
        let d = v(a.cos(), a.sin(), 0.0);
        let b = v(1.35, 1.3, hh + 1.6);
        o.push(add(
            Tube::new(
                &[b + d * 1.7, b + d * 1.95 + UP * 1.7, b + d * (2.3 + 0.4 * (j % 2) as f64) + UP * (2.5 + 0.9 * (j % 3) as f64)],
                &[0.95, 0.75, cfg.pick(0.5, 0.65)],
                false,
            ),
            0.4,
        ));
    }
    // fish
    let mut tail = Vec::new();
    for (c, d, u, s, bend) in fish {
        tail.push(piranha(cfg, &mut o, c, d, u, s, bend, 0.12)(v(-4.6, 0.0, 0.0)));
    }
    // ropes of water behind the leapers
    let mut rope = |a: V3, via: &[V3], end: V3, r0: f64, r1: f64| {
        let sp = spline(&[&[a][..], via, &[end]].concat(), 6);
        let n = sp.len();
        o.push(add(Tube::new(&sp, &linspace(r0, r1, n).collect::<Vec<_>>(), false), 0.35));
        for ph in [0.0, PI] {
            let mut pts = Vec::new();
            for i in 1..n - 1 {
                let (e1, e2, _) = frame(sp[i + 1] - sp[i - 1], v(0.2, 1.0, 0.1));
                let w = ph + 0.55 * i as f64;
                pts.push(sp[i] + (e1 * w.cos() + e2 * w.sin()) * (interp(i as f64, &[0.0, n as f64], &[r0, r1]) * 0.85));
            }
            o.push(add(Tube::new(&pts, &vec![cfg.pick(0.42, 0.55); pts.len()], false), 0.25));
        }
    };
    rope(tail[named("idol")], &[vv(9.9, 3.6, 13.0), vv(9.0, 3.4, 6.5)], vv(7.6, 3.0, 0.8), cfg.pick(0.75, 0.9), 1.7);
    rope(tail[named("canoe")], &[vv(-10.6, 0.8, 7.5)], vv(-9.2, 1.0, 0.8), cfg.pick(0.75, 0.9), 1.6);
    // splashes
    for (q, r, n, hg, ln) in [
        ("front", 2.4, 9, 2.6, [0.0, 0.0]),
        ("left", 2.3, 9, 2.8, [0.3, 0.0]),
        ("right", 2.3, 9, 2.8, [-0.3, 0.0]),
        ("back", 2.2, 8, 2.6, [0.2, 0.2]),
    ] {
        let (c, d) = (fish[named(q)].0, fish[named(q)].1.unit());
        let e = c - d * (c[2] - hh - SEA) / d[2].max(0.3);
        crown(cfg, &mut o, e[0], e[1], r, n, hg, &mut rng, hh + SEA, ln, Some(d[1].atan2(d[0])));
    }
    f.apply_ops(&o);
    if cfg.fdm {
        f.map(|_, d| d - 0.06); // everything grows a little
    }
    f.floor(hh - 0.6);
    f.map(|p, d| d.max((p[0].powi(2) + p[1].powi(2)).sqrt() - (r_top - 0.05) - 0.85 * ((p[2] - hh - 0.4) / 1.5).clamp(0.0, 1.0)));
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    f.fill_voids();
    let top = f.d.iter().enumerate().filter(|(_, d)| **d < 0.0).map(|(i, _)| i % f.n[2]).max().unwrap_or(0);
    let fig_top = f.lo[2] + f.h * top as f64 - hh;
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    figure(one_piece(base.union(&f.to_solid()?))?, &[("fig_top", fig_top)])
}

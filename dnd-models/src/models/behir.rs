//! Behir, Huge in the SRD, on the 50 mm Large base like the other Huge figures: a twelve-legged serpentine
//! lightning-breather wound up a natural stone column, its head thrust out over the floor it has just scorched.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{basis, interp, linspace, modulo, rot, v, M3, V3};
use crate::kits::limbs::FlatCone;
use crate::kits::monster::num::{arange, arclen, cumsum, gradient, interp3, largest, nearest, smoothstep, units, FieldExt};
use crate::kits::monster::{undead, young_dragon};
use crate::kits::parts;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Cuboid, Displace, Ellipsoid, Field, Func, Op, Prim};
use crate::{Built, Cfg, Result};
use std::collections::BTreeMap;
use std::f64::consts::PI;
use std::sync::Arc;

const DIAM: f64 = 50.0;
const COL: [f64; 2] = [0.5, 4.0];
const COL_H: f64 = 25.0;

/// Mean column radius at height z above the base top: flared foot, narrow waist, widening again at the top.
fn col_r(z: f64) -> f64 {
    4.3 + 2.6 * (-(z.max(0.0)) / 3.0).exp() + 0.9 * ((z - 14.0) / 11.0).clamp(0.0, 1.0).powi(2)
}

/// Control points (base top at z = 0), radii and back directions from the neck to the tail tip.
fn spine() -> (Vec<V3>, Vec<f64>, Vec<V3>) {
    let mut pts = vec![v(-3.6, -8.2, 30.6), v(-4.6, -5.4, 30.6), v(-6.2, -2.0, 28.4)];
    let mut rad = vec![2.1, 2.3, 2.7];
    let mut dors = vec![v(0.0, 0.15, 1.0), v(-0.2, 0.3, 1.0), v(-0.7, 0.3, 0.8)];
    for a in arange(180.0, -121.0, -25.0) {
        // down round the column
        let z = interp(a, &[-120.0, -95.0, 180.0], &[3.0, 4.6, 24.0]);
        let r = interp(a, &[-120.0, -40.0, 80.0, 180.0], &[2.75, 3.2, 3.2, 2.9]);
        let q = col_r(z) + r + 0.1 + 1.6 * ((-70.0 - a) / 50.0).clamp(0.0, 1.0);
        let e = [a.to_radians().cos(), a.to_radians().sin()];
        let w = ((-60.0 - a) / 60.0).clamp(0.0, 1.0);
        pts.push(v(COL[0] + q * e[0], COL[1] + q * e[1], z));
        rad.push(r);
        dors.push(v((1.0 - w) * e[0], (1.0 - w) * e[1], 0.25 + 0.9 * w));
    }
    for (a, q, z, r) in [
        (-143.0, 14.6, 2.3, 2.5),
        (-166.0, 17.0, 2.05, 2.25),
        (-190.0, 18.6, 1.8, 2.0),
        (-214.0, 19.4, 1.6, 1.75),
        (-238.0, 19.6, 1.4, 1.5),
        (-262.0, 19.5, 1.2, 1.25),
        (-286.0, 19.3, 1.1, 1.05),
        (-308.0, 19.1, 1.3, 0.85),
        (-326.0, 18.6, 2.9, 0.68),
        (-338.0, 17.6, 5.4, 0.55),
    ] {
        let a = f64::to_radians(a);
        pts.push(v(q * a.cos(), q * a.sin(), z));
        rad.push(r);
        dors.push(v(0.0, 0.0, 1.0));
    }
    (pts, rad, dors)
}

/// A spline body: points, radii, arc length and a frame (tangent T toward the tail, dorsal D, side S).
struct Sweep {
    p: Vec<V3>,
    /// Arc length at each point.
    s: Vec<f64>,
    r: Vec<f64>,
    t: Vec<V3>,
    d: Vec<V3>,
    side: Vec<V3>,
    l: f64,
}

impl Sweep {
    fn new(cfg: &Cfg, pts: &[V3], rad: &[f64], dors: &[V3], n: usize) -> Sweep {
        let p = young_dragon::catmull(pts, n);
        let s = arclen(&p);
        let k = (0..pts.len()).map(|i| i as f64).collect::<Vec<_>>();
        let u = linspace(0.0, pts.len() as f64 - 1.0, p.len()).collect::<Vec<_>>();
        let r = u.iter().map(|&a| interp(a, &k, rad).max(cfg.r_haft(0.5))).collect::<Vec<_>>();
        let t = units(&gradient(&p));
        let d = u
            .iter()
            .zip(&t)
            .map(|(&a, &t)| {
                let hint = interp3(a, &k, dors);
                (hint - t * hint.dot(t)).unit()
            })
            .collect::<Vec<_>>();
        let side = t.iter().zip(&d).map(|(t, d)| t.cross(*d)).collect();
        let l = s[s.len() - 1];
        Sweep { p, s, r, t, d, side, l }
    }
    /// Point, tangent, dorsal direction, side and radius at arc length s.
    fn at(&self, s: f64) -> (V3, V3, V3, V3, f64) {
        let q = |a: &[V3]| interp3(s, &self.s, a);
        (q(&self.p), q(&self.t), q(&self.d), q(&self.side), interp(s, &self.s, &self.r))
    }
}

/// Keeled scales on the back and flanks and shingled belly scutes, in body coordinates.
fn relief(f: &mut Field, sw: &Sweep, seed: u64) {
    let fine = linspace(0.0, sw.l, (sw.l / 0.08) as usize).collect::<Vec<_>>();
    let at = fine.iter().map(|&s| sw.at(s)).collect::<Vec<_>>();
    let c = at.iter().map(|a| a.0).collect::<Vec<_>>();
    // scale rows get shorter toward the tail with the radius: integrate 1 / pitch
    let steps = (1..fine.len()).map(|i| (fine[i] - fine[i - 1]) / (0.52 * at[i].4).clamp(0.75, 1.5)).collect::<Vec<_>>();
    let rows = [vec![0.0], cumsum(&steps)].concat();
    let n1 = Noise3::new(1.8, seed);
    f.map(|p, d| {
        if d.abs() >= 1.0 {
            return d;
        }
        let (i, dist) = nearest(&c, p);
        let (s, q, (_, _, dorsal, side, rr)) = (fine[i], rows[i], at[i]);
        let vv = p - c[i];
        let a = vv.dot(side).atan2(vv.dot(dorsal)); // 0 on the spine, +-pi on the belly
        let amp = (rr / 2.8).clamp(0.45, 1.0);
        let mut best: f64 = -1.0;
        for k in [0.0, 0.5] {
            // two interleaved rows of pointed, keeled scales, the higher one showing
            let u = q + k - (q + k).floor(); // 0 at the front of the scale, 1 at its point
            let w = a * 14.0 / (2.0 * PI) + k;
            let w = (w - w.round_ties_even()).abs() * 2.0; // 0 on the keel, 1 at the side
            let half = f64::clamp(1.0 - ((u - 0.35) / 0.65).clamp(0.0, 1.0).powi(2), 0.0, 1.0).sqrt();
            let inside = ((half - w) / 0.22).clamp(0.0, 1.0);
            best = best.max(inside * (0.35 + 0.65 * u) + 0.3 * inside * (-(w / 0.22).powi(2)).exp());
        }
        let scales = 0.34 * best - 0.12;
        let ub = modulo(q * 0.8, 1.0);
        let scute = 0.26 * smoothstep(0.0, 0.75, ub) * smoothstep(1.0, 0.86, ub) - 0.08;
        let belly = smoothstep(2.05, 2.25, a.abs());
        let disp = amp * ((1.0 - belly) * scales + belly * scute + 0.05 * n1.at(p));
        d - disp * f64::clamp((1.0 - (dist - rr).abs()) / 0.4, 0.0, 1.0) * smoothstep(0.0, 1.5, s)
    });
}

/// Fine pebbly scales on the head and limbs: cells round points jittered about a grid of 0.62 mm.
fn pebbles(g: &mut Field, rng: &mut Rng) {
    let key = |p: V3| p.0.map(|x| (x / 0.62).round_ties_even() as i64);
    let mut cells = BTreeMap::new();
    let [_, ny, nz] = g.n;
    for (i, d) in g.d.iter().enumerate() {
        if d.abs() < 0.5 {
            let p = g.lo + v((i / (ny * nz)) as f64, (i / nz % ny) as f64, (i % nz) as f64) * g.h;
            cells.insert(key(p), V3::default());
        }
    }
    for (k, c) in &mut cells {
        *c = V3(k.map(|a| a as f64 * 0.62)) + v(rng.uniform(-0.22, 0.22), rng.uniform(-0.22, 0.22), rng.uniform(-0.22, 0.22));
    }
    g.map(|p, d| {
        if d.abs() >= 0.5 {
            return d;
        }
        let (k, mut near) = (key(p), [f64::MAX; 2]);
        for i in 0..125 {
            if let Some(&c) = cells.get(&[k[0] + i / 25 - 2, k[1] + i / 5 % 5 - 2, k[2] + i % 5 - 2]) {
                let q = (p - c).len();
                near = if q < near[0] { [q, near[0]] } else { [near[0], near[1].min(q)] };
            }
        }
        d - (0.11 * smoothstep(0.0, 0.2, near[1] - near[0]) - 0.06)
    });
}

/// Long crocodilian head at c (local -Y forward, +Z up): body ops, detail ops, eyes and a point under the crown.
fn head_ops(cfg: &Cfg, c: V3, rm: M3, gape: f64) -> (Vec<Op>, Vec<Op>, (Vec<[V3; 2]>, V3)) {
    let cc = c;
    let p = |q: V3| cc + rm * q;
    let hinge = v(0.0, 0.9, -0.9);
    let rj = rot(gape, 0.0, 0.0);
    let j = |q: V3| p(hinge + rj * (q - hinge));
    let e = |q: V3, rad: V3, rr: Option<M3>| Ellipsoid(p(q), rad, rr.map_or(rm, |rr| rm * rr));
    let tip = cfg.pick(0.16, 0.46);
    let mut body = vec![
        add(e(v(0.0, 0.5, 0.2), v(2.6, 2.8, 1.9), None), 0.0),
        add(e(v(0.0, -3.6, 0.0), v(1.75, 3.9, 1.05), None), 1.0),
        add(e(v(0.0, -7.5, 0.05), v(1.55, 1.35, 0.95), None), 0.6),
        add(e(v(0.0, -7.6, 0.75), v(0.95, 0.8, 0.5), None), 0.4),
    ]; // bulbous snout tip
    for sx in [-1.0, 1.0] {
        body.push(add(Cone(p(v(sx * 1.55, -2.3, 1.15)), p(v(sx * 1.95, 1.2, 1.55)), 0.5, 0.75), 0.4)); // brow
        body.push(add(Cone(p(v(sx * 0.7, -6.8, 0.75)), p(v(sx * 1.2, -2.6, 1.05)), 0.32, 0.42), 0.35)); // snout ridge
        body.push(add(e(v(sx * 2.0, 0.6, -0.5), v(1.1, 1.9, 1.3), None), 0.6)); // jaw muscle
    }
    body.push(add(Ellipsoid(j(v(0.0, -3.2, -1.45)), v(1.6, 4.2, 0.65), rm * rj), 0.35));
    body.push(add(Ellipsoid(j(v(0.0, -6.8, -1.4)), v(1.25, 1.0, 0.7), rm * rj), 0.4));
    body.push(sub(Ellipsoid(j(v(0.0, -3.8, -0.75)), v(0.95, 3.0, 0.42), rm * rj), 0.2));
    body.push(add(e(v(0.0, 2.0, -1.2), v(1.8, 2.0, 1.4), None), 0.8));
    let mut det = Vec::new();
    // tongue, arched off the floor of the mouth
    det.extend(parts::bezier_tube_ops(j(v(0.0, -0.6, -0.9)), j(v(0.0, -3.2, -0.3)), j(v(0.0, -5.4, -0.7)), 0.7, 0.5, 8, 0.15));
    let n_t = if cfg.fdm { 5 } else { 7 };
    for sx in [-1.0, 1.0] {
        det.push(sub(Ellipsoid(p(v(sx * 0.5, -8.15, 0.95)), v(0.24, 0.34, 0.24), rm), 0.08));
        for i in 0..n_t {
            let u = i as f64 / (n_t as f64 - 1.0);
            let big = cfg.pick(1.0, 0.95) * (if [1, 4].contains(&i) { 1.35 } else { 0.85 }) * (1.0 - 0.25 * u);
            let (y, x) = (-7.9 + 6.3 * u, sx * (1.05 + 0.62 * smoothstep(0.0, 0.25, u) - 0.12 * (PI * u).sin()));
            det.push(add(Cone(p(v(x, y, -0.45)), p(v(x * 1.05, y - 0.1, -0.7 - big)), cfg.pick(0.42, 0.62), tip), 0.08));
            let (y, x) = (-7.4 + 6.0 * u, sx * (0.95 + 0.4 * smoothstep(0.0, 0.25, u)));
            det.push(add(Cone(j(v(x, y, -1.2)), j(v(x * 1.08, y - 0.1, -0.8 + 0.85 * big)), cfg.pick(0.4, 0.6), tip), 0.08));
        }
        // long horns: up, back and slightly in at the tips, with growth rings
        let b = vec![p(v(sx * 1.5, 1.6, 1.4)), p(v(sx * 3.1, 5.4, 4.4)), p(v(sx * 2.5, 9.6, 3.9))];
        det.extend(parts::bezier_tube_ops(b[0], b[1], b[2], 0.95, cfg.pick(0.24, 0.5), 16, 0.25));
        for t in [0.14, 0.23, 0.32, 0.41, 0.5] {
            let q = b[0] * f64::powi(1.0 - t, 2) + b[1] * (2.0 * t * (1.0 - t)) + b[2] * (t * t);
            let d = ((b[1] - b[0]) * (1.0 - t) + (b[2] - b[1]) * t).unit();
            let r = 0.95 - 0.7 * t;
            det.push(add(Ellipsoid(q, v(r + 0.2, r + 0.2, 0.3), basis(d, v(0.0, 0.0, 1.0))), 0.12));
        }
        for (y, z, ln) in [(0.4, -0.9, 1.7), (1.7, -0.4, 2.3), (2.3, 0.5, 2.0)] {
            // cheek spikes
            let q = p(v(sx * 2.5, y, z));
            det.push(add(Cone(q, q + rm * v(sx * 0.55 * ln, 0.8 * ln, 0.1), cfg.pick(0.55, 0.7), cfg.pick(0.2, 0.5)), 0.25));
        }
    }
    for y in [-5.6, -4.4, -3.2, -2.0] {
        // midline scutes on the snout
        det.push(add(e(v(0.0, y, 0.95 + 0.06 * (y + 5.6)), v(0.42, 0.5, 0.38), None), 0.12));
    }
    let eyes = [-1.0, 1.0].into_iter().map(|sx| [p(v(sx * 0.9, -1.5, 0.55)), rm * v(sx, -0.35, 0.12).unit()]).collect::<Vec<_>>();
    (body, det, (eyes, p(v(0.0, 0.0, 0.4))))
}

/// Hooked claw from the toe tip a along d, curling toward down.
fn claw(cfg: &Cfg, a: V3, d: V3, down: V3) -> Vec<Op> {
    parts::bezier_tube_ops(a, a + d * 0.85, a + d * 1.2 + down * 0.8, cfg.pick(0.46, 0.66), cfg.pick(0.2, 0.48), 7, 0.08)
}

/// A stout reptilian leg from the shoulder sh to a foot whose sole faces -out, toes fanned round fwd.
fn leg(cfg: &Cfg, sh: V3, foot: V3, fwd: V3, out: V3, pole: V3, r: f64, claws_down: V3, toes: usize) -> (Vec<Op>, Vec<Op>) {
    let (out, fwd) = (out.unit(), (fwd - out.unit() * fwd.dot(out.unit())).unit());
    let side = out.cross(fwd);
    let wrist = foot + out * 0.9 - fwd * 0.5;
    let el = (sh + wrist) / 2.0 + pole;
    let mut body = vec![
        add(Ellipsoid(sh, v(1.35 * r, 1.35 * r, 1.35 * r), M3::ID), 0.9),
        add(
            young_dragon::limb_tube(&[sh, el, wrist, foot + out * 0.45], &[1.2 * r, 0.95 * r, 0.7 * r, 0.75 * r], 7, &[(0.17, 0.2 * r)]),
            0.4,
        ),
        add(Ellipsoid(foot + out * 0.4, v(1.0, 1.0, 0.6), M3([side, fwd, out])), 0.35),
    ];
    let mut det = Vec::new();
    for a in linspace(-52.0, 52.0, toes) {
        let a = a.to_radians();
        let d = fwd * a.cos() + side * a.sin();
        let tip = foot + d * 1.9 + out * 0.4;
        body.push(add(
            young_dragon::limb_tube(
                &[foot + d * 0.4 + out * 0.45, foot + d * 1.2 + out * 0.8, tip],
                &(if cfg.fdm { [0.66, 0.66, 0.62] } else { [0.58, 0.56, 0.5] }),
                6,
                &[],
            ),
            0.12,
        ));
        det.extend(claw(cfg, tip, d, claws_down));
    }
    (body, det)
}

/// The six pairs, front to back.
fn legs(cfg: &Cfg, sw: &Sweep, h: f64) -> [Vec<Op>; 2] {
    let (mut body, mut det) = (Vec::new(), Vec::new());
    let mut put = |o: (Vec<Op>, Vec<Op>)| {
        body.extend(o.0);
        det.extend(o.1);
    };
    // first pair: raised off the column, clawing forward
    let (p, _, d, s, r) = sw.at(8.0);
    for sg in [-1.0, 1.0] {
        let o = s * sg;
        let x = if o[0] > 0.0 { 1.0 } else { -1.0 };
        let sh = p + o * r * 0.8 - d * 0.6;
        let foot = sh + v(x * 2.6, -5.6, if x > 0.0 { -2.4 } else { -1.2 });
        put(leg(cfg, sh, foot, v(x * 0.1, -0.75, -0.6), v(0.0, -0.6, 0.8), v(x * 1.5, 1.2, -1.3), 1.0, v(0.0, 0.3, -1.0), 4));
    }
    // four pairs gripping the column, above and below the body
    for sv in [17.5, 27.0, 36.5, 46.0] {
        let (p, _, d, s, r) = sw.at(sv);
        for sg in [-1.0, 1.0] {
            let up = if s[2] * sg > 0.0 { 1.0 } else { -1.0 };
            let z = p[2] - h + up * (r + 2.7);
            let a = (p[1] - COL[1]).atan2(p[0] - COL[0]) + 0.16;
            let z = z.clamp(1.0, COL_H - 1.8);
            let e = v(a.cos(), a.sin(), 0.0);
            let foot = v(COL[0], COL[1], h + z) + e * (col_r(z) + 0.15);
            put(leg(
                cfg,
                p + s * sg * r * 0.72 + d * 0.2,
                foot,
                v(-e[1] * 0.7, e[0] * 0.7, up),
                e,
                e * 1.7 + v(0.0, 0.0, up * 1.1),
                0.95,
                -e,
                4,
            ));
        }
    }
    // last pair on the floor
    let (p, t, _, s, r) = sw.at(59.5);
    for sg in [-1.0, 1.0] {
        let o = (v(s[0], s[1], 0.0) * sg).unit();
        let mut foot = p + o * (r + 2.7) - t * 1.2;
        foot.0[2] = h + 0.25;
        put(leg(
            cfg,
            p + o * r * 0.75 + v(0.0, 0.0, 0.3),
            foot,
            o * 0.7 - t,
            v(0.0, 0.0, 1.0),
            o * 1.0 + v(0.0, 0.0, 1.6),
            0.95,
            v(0.0, 0.0, -1.0),
            4,
        ));
    }
    [body, det]
}

/// Backswept spines along the back, tallest behind the head and over the shoulders.
fn crest(cfg: &Cfg, sw: &Sweep) -> Vec<Op> {
    let (mut ops, mut s) = (Vec::new(), 1.6);
    let tf = cfg.pick(0.75, 1.1);
    while s < sw.l - 2.5 {
        let (p, t, d, _, r) = sw.at(s);
        let ln = interp(s, &[0.0, 6.0, 45.0, 75.0, sw.l], &[2.0, 2.8, 2.3, 1.5, 0.8]);
        let b = p + d * (r - 0.3);
        ops.push(add(FlatCone::new(b, b + d * ln + t * ln * 0.75, 0.3 * ln + 0.3, cfg.r_feature(0.15), tf, t).rounded(0.3 * tf), 0.25));
        s += 0.62 * ln + 0.5;
    }
    ops
}

/// Natural stone column with a broken top: flowstone ribs, bulging bands and rough skin.
fn column(h: f64, seed: u64) -> impl Prim {
    let (n1, n2) = (Arc::new(Noise3::new(4.0, seed)), Arc::new(Noise3::new(1.1, seed + 1)));
    let func_ = {
        let n1 = n1.clone();
        let n2 = n2.clone();
        move |p: V3| {
            let (dx, dy, z) = (p[0] - COL[0], p[1] - COL[1], p[2] - h);
            let a = dy.atan2(dx);
            let w = n1.at(v(p[0], p[1], p[2] * 0.35));
            let r = col_r(z)
                + 0.28 * (6.5 * a + 2.2 * w).sin().abs().powf(0.7)
                + 0.22 * (z * 1.25 + 2.5 * w).sin()
                + 0.35 * w
                + 0.12 * n2.at(p);
            let top = COL_H + 0.35 * dx - 0.25 * dy + 0.7 * w + 0.3 * n2.at(p);
            smax((dx * dx + dy * dy).sqrt() - r, (z - top) * 0.8, 1.6) * 0.85
        }
    };
    Func(func_, v(COL[0] - 8.5, COL[1] - 8.5, h - 0.6), v(COL[0] + 8.5, COL[1] + 8.5, h + COL_H + 4.5))
}

/// Fulgurite: branching veins of fused rock standing out of the floor round a small pit where the bolt struck.
fn fulgurite(f: &mut Field, h: f64, rng: &mut Rng) {
    fn grow(mut p: [f64; 2], a0: f64, n: usize, mut w: f64, depth: usize, rng: &mut Rng, segs: &mut Vec<([f64; 2], [f64; 2], f64, f64)>) {
        let mut sg = rng.choice(&[-1.0, 1.0]);
        for i in 0..n {
            let a = a0 + sg * rng.uniform(0.3, 0.55);
            sg = -sg;
            let l = rng.uniform(2.0, 2.9);
            let q = [p[0] + l * a.cos(), p[1] + l * a.sin()];
            if q[0].hypot(q[1]) > 21.6 {
                return;
            }
            let w1 = (0.85 * w).max(0.42);
            segs.push((p, q, w, w1));
            if depth > 0 && i == 1 {
                grow(q, a0 - 0.95 * sg, 2, w1, depth - 1, rng, segs);
            }
            (p, w) = (q, w1);
        }
    }
    let mut segs = Vec::new();
    let c = [-1.6, -15.2];
    for deg in [8.0, 62.0, 128.0, 186.0, 238.0, 305.0] {
        grow(c, f64::to_radians(deg), 4, 0.62, 1, rng, &mut segs);
    }
    f.add(Ellipsoid(v(c[0], c[1], h), v(2.4, 2.4, 0.8), M3::ID), 0.3);
    for (p, q, w0, w1) in segs {
        f.add(Cone(v(p[0], p[1], h + 0.2), v(q[0], q[1], h + 0.2), w0, w1), 0.12);
    }
    f.sub(Ellipsoid(v(c[0], c[1], h + 1.35), v(1.7, 1.7, 0.85), M3::ID), 0.2);
}

/// What is left of the last visitor: a helmet, a sword and a dented round shield.
fn relics(cfg: &Cfg, f: &mut Field, h: f64) {
    let (c, r) = (v(11.6, -14.2, h + 0.95), rot(14.0, 20.0, -20.0));
    let pt = |q: V3| c + r * q;
    f.add(Ellipsoid(c, v(2.8, 3.0, cfg.pick(0.6, 0.95)), r), 0.05); // brim
    f.add(Ellipsoid(pt(v(0.0, 0.0, 0.1)), v(1.85, 2.05, 2.2), r), 0.25); // skull
    let comb = linspace(0.35, PI - 0.35, 9).map(|t| pt(v(0.0, 2.05 * t.cos(), 0.1 + 2.25 * t.sin()))).collect::<Vec<_>>();
    for (p0, q) in comb.windows(2).map(|w| (w[0], w[1])) {
        f.add(Cone(p0, q, 0.42, 0.42), 0.08);
    }
    for t in [20.0, 55.0, 125.0, 160.0, 200.0, 235.0, 305.0, 340.0].map(f64::to_radians) {
        // rivets round the band
        f.add(Ellipsoid(pt(v(1.85 * t.cos(), 2.05 * t.sin(), 0.75)), v(0.32, 0.32, 0.32), M3::ID), 0.05);
    }
    // sword lying across the floor
    let (a, d) = (v(3.4, -18.8, h + 0.55), v(0.98, -0.12, 0.0).unit());
    let n = v(-d[1], d[0], 0.0);
    let qq = M3([d, n, v(0.0, 0.0, 1.0)]);
    f.add(Cuboid(a + d * 4.6, v(4.0, 0.75, cfg.pick(0.42, 0.65)), 0.15, qq), 0.05);
    f.add(Cone(a + d * 8.4, a + d * 9.7, 0.55, 0.35), 0.2);
    f.add(Cuboid(a + d * 0.6, v(0.42, 1.9, 0.5), 0.2, qq), 0.05);
    f.add(Cone(a + d * 0.6, a - d * 1.8, 0.48, 0.48), 0.05);
    f.add(Ellipsoid(a - d * 2.1, v(0.72, 0.72, 0.6), M3::ID), 0.05);
    // shield leaning on a stone
    let (c, n) = (v(17.2, -8.2, h + 1.7), v(0.45, -0.5, 0.75).unit());
    let u = n.cross(v(0.0, 0.0, 1.0)).unit();
    let b = M3([u, n.cross(u), n]);
    f.add(Ellipsoid(c - n * 1.7, v(2.4, 2.4, 1.5), b), 0.3);
    let slab = cfg.pick(0.5, 0.7);
    let disc = move |p: V3| {
        let V3([x, y, z]) = b.inv(p - c);
        let rho = (x * x + y * y).sqrt();
        let rim = 0.25 * (-((rho - 2.75) / 0.3).powi(2)).exp();
        let planks = -0.12 * (-((modulo(x / 1.1, 1.0) - 0.5).abs() / 0.09).powi(2)).exp() * f64::from(rho < 2.4);
        (rho - 3.05).max(z.abs() - slab - rim - planks) * 0.85
    };
    f.add(Func(disc, c - V3::splat(3.6), c + V3::splat(3.6)), 0.05);
    f.add(Ellipsoid(c + n * 0.5, v(0.85, 0.85, 0.7), b), 0.08);
}

fn stalagmites(f: &mut Field, top: f64, seed: u64) {
    let n = Arc::new(Noise3::new(0.9, seed));
    for (x, y, r, h) in [
        (-9.6, 9.0, 1.5, 6.2),
        (-7.8, 11.2, 1.1, 3.8),
        (-11.2, 6.6, 1.0, 2.8),
        (10.6, 14.2, 1.4, 5.0),
        (13.0, 12.2, 1.0, 3.0),
        (-17.4, -11.6, 1.3, 3.6),
        (-15.4, -13.6, 0.95, 2.2),
    ] {
        f.add(
            Displace(
                Cone(v(x, y, top), v(x + 0.1, y, top + h), r, 0.45),
                {
                    let n = n.clone();
                    move |p: V3| 0.22 * n.at(v(p[0], p[1], p[2] * 1.6))
                },
                0.25,
            ),
            0.6,
        );
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1104;
    let d = DIAM;
    let (_, top_, r_top) = base_dims(d);
    let mut rng = Rng::new(seed);
    let (pts, rad, dors) = spine();
    let sw = Sweep::new(cfg, &pts.iter().copied().map(|q| q + v(0.0, 0.0, top_)).collect::<Vec<_>>(), &rad, &dors, 10);
    let mut f = Field::new(v(-r_top, -r_top, top_ - 0.8), v(r_top, r_top, top_ + 41.0), cfg.vox(cfg.pick(0.14, 0.15)));
    // ---- the beast
    f.apply_ops(&undead::tube_chunks(&sw.p, &sw.r, 12, true).into_iter().map(|tb| add(tb, 0.1)).collect::<Vec<_>>());
    relief(&mut f, &sw, seed);
    let h_r = rot(14.0, 0.0, 14.0);
    let (hb, hd, (eyes, crown)) = head_ops(cfg, sw.p[0] + v(0.3, -2.4, 0.5), h_r, 30.0);
    let [lb, ld] = legs(cfg, &sw, top_);
    let mut g = Field::new(f.lo, f.lo + V3(f.n.map(|n| f.h * (n as f64 - 1.0))) - V3::splat(1e-6), f.h);
    g.apply_ops(&hb);
    g.apply_ops(&lb);
    pebbles(&mut g, &mut rng);
    let k = 0.5;
    f.zip(&g, |_, d, e| {
        let h = (0.5 + 0.5 * (e - d) / k).clamp(0.0, 1.0);
        e * (1.0 - h) + d * h - k * h * (1.0 - h)
    });
    f.apply_each(&crest(cfg, &sw));
    f.apply_each(&hd);
    f.apply_each(&ld);
    young_dragon::eye_details(&mut f, &eyes);
    let top = f.surface_point(crown, v(0.0, 0.0, 1.0), 4.0);
    let head_top = top.map(|top| top[2] - top_); // -> info

    // ---- the cave
    f.add(column(top_, seed + 3), 0.15);
    stalagmites(&mut f, top_, seed + 5);
    fulgurite(&mut f, top_, &mut Rng::new(seed + 9));
    relics(cfg, &mut f, top_);
    f.map(|p, d| d.max(top_ - 0.6 - p[2]));
    f.map(|p, d| d.max((p[0] * p[0] + p[1] * p[1]).sqrt() - (r_top - 0.2)));
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    let base = textured_base(d, Style::Rocky, seed, cfg)?;
    // only sub-millimetre crumbs cut off by the rim may be dropped
    let whole = base.union(&f.to_solid()?);
    if whole.decompose().iter().filter(|q| q.volume() > 0.5).count() > 1 {
        return Err("the figure is in pieces".into());
    }
    let solid = largest(whole);
    Ok(Built { pieces: vec![("", solid)], info: head_top.map(|t| ("head_top", t)).into_iter().collect() })
}

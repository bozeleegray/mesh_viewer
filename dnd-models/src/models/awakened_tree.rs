//! Awakened Tree (#1101), Huge in the SRD, on the 50 mm Large base like the other Huge figures: an old, leafless oak that
//! has torn itself out of the ground to go after the woodcutter whose axe still stands in its trunk.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, frame, interp, linspace, modulo, rot, v};
use crate::kits::common::tube_chunks;
use crate::kits::monster::num::{Cells, arclen, gradient, one_piece};
use crate::kits::undead::spline;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Op, Prim, Sphere, Tube, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::Arc;

/// Round limbs of wood and the skeleton they follow, which the bark is laid out on.
#[derive(Default)]
struct Wood {
    ops: Vec<Op>,
    p: Vec<V3>,
    t: Vec<V3>,
    u: Vec<V3>,
    r: Vec<f64>,
    s: Vec<f64>,
}

impl Wood {
    fn limb(&mut self, pts: &[V3], rs: &[f64], k: f64, n: usize) -> (Vec<V3>, Vec<V3>, Vec<f64>) {
        let line = spline(pts, n);
        let at = (0..rs.len()).map(|i| i as f64).collect::<Vec<_>>();
        let r = linspace(0.0, (rs.len() - 1) as f64, line.len()).map(|x| interp(x, &at, rs)).collect::<Vec<_>>();
        for (i, q) in tube_chunks(&line, &r, 10, true).into_iter().enumerate() {
            self.ops.push(add(q, if i == 0 { k } else { k.min(0.3) }));
        }
        let t = gradient(&line).into_iter().map(V3::unit).collect::<Vec<_>>();
        let mut u = t[0].cross(v(0.31, 0.52, 0.8)).unit();
        for &t in &t {
            // carry one side direction along the limb, so the bark does not jump
            u = (u - t * u.dot(t)).unit();
            self.u.push(u);
        }
        self.p.extend(&line);
        self.t.extend(&t);
        self.r.extend(&r);
        self.s.extend(arclen(&line).into_iter().map(|s| s + 37.0 * self.ops.len() as f64));
        (line, t, r)
    }

    /// Ridged bark in the band round the surface: grooves run along the grain and wind slowly round it.
    fn bark(&self, cfg: &Cfg, f: &mut Field, seed: u64, hollows: &[(V3, f64)]) {
        let near = Cells::new(&self.p, 1.5);
        let c = cfg.pick(0.85, 1.25);
        let (n1, n2) = (Noise3::with_size(1.0, seed, 96), Noise3::with_size(1.0, seed + 1, 64));
        let depth = cfg.pick(0.42, 0.34);
        f.ripple(1.0, |x| {
            let (mut i, mut least) = (0, f64::MAX);
            for (j, d) in near.nearest::<10>(x) {
                if d - self.r[j] < least {
                    (i, least) = (j, d - self.r[j]);
                }
            }
            let (rel, t, u, rr) = (x - self.p[i], self.t[i], self.u[i], self.r[i]);
            let a = rel.dot(t.cross(u)).atan2(rel.dot(u));
            let l = self.s[i] + rel.dot(t);
            let tw = a + 0.05 * l + 0.5 * n2.at(v(l / 5.0, 0.0, rr));
            let (x1, y1, z1) = (rr * tw.cos() / c, rr * tw.sin() / c, l / (5.5 * c));
            let ridge = (1.0 - n1.at(v(x1, y1, z1)).abs() / 0.30).clamp(0.0, 1.0);
            let cross = (1.0 - n1.at(v(x1 * 0.7 + 9.0, y1 * 0.7, z1 * 4.0)).abs() / 0.10).clamp(0.0, 1.0);
            let amp = ((rr - 0.55) / 1.4).clamp(0.0, 1.0) * depth;
            let w = hollows.iter().map(|&(h, q)| (((x - h).len() - q) / 0.8).clamp(0.0, 1.0)).product::<f64>();
            amp * (ridge + 0.35 * cross - 0.35) * w
        });
    }
}

/// A bough's end: crooked twigs spread like fingers, each with a bent joint.
fn twig_hand(cfg: &Cfg, ww: &mut Wood, p: V3, d: V3, up: V3, rng: &mut Rng, r: f64, reach: f64) {
    let tip = cfg.pick(0.42, 0.58);
    let side = d.cross(up).unit();
    for [a, ln] in [[-1.0_f64, 0.8_f64], [-0.45, 1.05], [0.05, 1.15], [0.55, 0.95], [1.5, 0.6]] {
        let o = (d * a.cos() + side * a.sin() + up * 0.25).unit();
        let b = p + o * reach * ln * 0.5;
        let c = b + (o - up * 0.45 + rng.normal3(0.0, 1.0) * 0.15).unit() * reach * ln * 0.42;
        let e = c + (o - up * 1.1).unit() * reach * ln * 0.34;
        ww.limb(&[p - d * 0.4, b, c, e], &[r * 0.75, r * 0.62, r * 0.5, tip], 0.3, 5);
        if ln > 0.9 {
            // a side twig from the knuckle
            ww.limb(&[b, b + (up + o * 0.4).unit() * 1.7], &[r * 0.45, tip], 0.2, 4);
        }
    }
}

/// Bare fork of the crown: a crooked limb that splits, kept inside the base and under the height limit.
fn grow(cfg: &Cfg, ww: &mut Wood, p: V3, mut d: V3, ln: f64, r: f64, depth: u32, rng: &mut Rng, hh: f64, r_in: f64) {
    let tip = cfg.pick(0.42, 0.58);
    let lift = v(0.0, 0.0, 0.18);
    let mut q = vec![p];
    for _ in 0..3 {
        d = (d + rng.normal3(0.0, 1.0) * 0.28 + lift).unit();
        let mut n = q[q.len() - 1] + d * ln / 3.0;
        let rad = n[0].hypot(n[1]);
        if rad > r_in {
            d = (d - v(n[0], n[1], 0.0) * 0.9 / rad).unit();
            n = q[q.len() - 1] + d * ln / 3.0;
        }
        q.push(n);
    }
    let r1 = tip.max(r * 0.68);
    ww.limb(&q, &[r, (r + r1) / 2.0, r1 * 1.03, r1], 0.35, 5);
    if depth == 0 {
        return;
    }
    let side = d.cross(rng.normal3(0.0, 1.0)).unit();
    for s in [-1.0, 1.0, 0.1].into_iter().take(if depth < 3 { 2 } else { 3 }) {
        grow(
            cfg,
            ww,
            q[q.len() - 1],
            (d + side * s * rng.uniform(0.6, 0.85)).unit(),
            ln * rng.uniform(0.68, 0.85),
            r1 * 0.92,
            depth - 1,
            rng,
            hh,
            r_in,
        );
    }
    if depth >= 2 {
        let s2 = side.cross(d);
        ww.limb(&[q[1], q[1] + (s2 + d * 0.6).unit() * 2.0, q[1] + (s2 + d).unit() * 3.8], &[r1 * 0.7, r1 * 0.5, tip], 0.25, 5);
    }
}

/// A cut length of wood from p along d: rough round, growth rings on both ends. Returns ops.
fn cut_wood(cfg: &Cfg, p: V3, d: V3, r: f64, ll: f64) -> Vec<Op> {
    let (u, vv, w) = frame(d, UP);
    let p = p;
    let nz = Noise3::new(1.0, 5);
    let dp = cfg.pick(0.13, 0.2);
    let pitch = cfg.pick(0.72, 1.1);
    let fn_ = move |at: V3| {
        let (dx, dy, dz) = (at[0] - p[0], at[1] - p[1], at[2] - p[2]);
        let [x, y, z] = [u, vv, w].map(|e| dx * e[0] + dy * e[1] + dz * e[2]);
        let a = y.atan2(x);
        let q = (x * x + y * y).sqrt();
        let rr = r * (1.0 + 0.05 * (3.0 * a + 1.0).sin() + 0.03 * (5.0 * a).sin());
        let bark = 0.16 * (1.0 - nz.at(v(a.cos() * r * 1.2, a.sin() * r * 1.2, z / 4.0)).abs() / 0.3).clamp(0.0, 1.0);
        let ring = if q < rr - 0.5 { dp * (2.0 * PI * q / (rr / r) / pitch).cos().clamp(0.0, 1.0).powi(3) } else { 0.0 };
        let crack = if x < r * 0.8 { if x > 0.2 { 0.3 * (1.0 - y.abs() / 0.2).clamp(0.0, 1.0) } else { 0.0 } } else { 0.0 };
        (q - rr + bark).max((-z).max(z - ll) + ring + crack) * 0.9
    };
    let (c, e) = (p + w * ll / 2.0, w.abs() * ll / 2.0 + V3::splat(r * 1.15));
    vec![add(Func(fn_, c - e, c + e), 0.05)]
}

/// Woodcutter's axe with its bit buried at p; the haft leaves along d, the blade edge lies along edge.
fn axe(cfg: &Cfg, p: V3, d: V3, edge: V3) -> Vec<Op> {
    let (d, edge) = (d.unit(), edge);
    let edge = (edge - d * edge.dot(d)).unit();
    let t = d.cross(edge);
    let rr = M3([t, edge, d]); // blade: thin along t, edge along d (the haft), bit towards edge
    let head = p - edge * 2.3;
    let mut ops = vec![add(Cuboid(head, v(cfg.pick(0.75, 0.85), 1.1, 1.15), 0.15, rr), 0.05)];
    ops.push(add(Cone(head, p + edge * 0.8, cfg.pick(0.7, 0.8), cfg.pick(0.45, 0.58)), 0.1));
    for s in [-1.0, 1.0] {
        ops.push(add(Cone(head + d * s * 0.6, p + edge * 0.6 + d * s * 1.5, cfg.pick(0.62, 0.7), cfg.pick(0.42, 0.56)), 0.2));
    }
    let qq =
        spline(&[head - d * 1.7, head + d * 1.5, head + d * 5.0 - edge * 0.12, head + d * 8.0, head + d * 9.2 + edge * 0.3], 5);
    ops.push(add(
        Tube::new(
            &qq,
            &linspace(0.0, 1.0, qq.len()).map(|t| interp(t, &[0.0, 0.7, 1.0], &[0.55, 0.55, 0.75])).collect::<Vec<_>>(),
            true,
        ),
        0.05,
    ));
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1101;
    let diam = 50.0;
    let (rrr, hh, r_top) = base_dims(diam);
    let mut rng = Rng::new(seed);
    let h = cfg.vox(0.17);
    let vv = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.8), v(r_top, r_top, hh + 50.0), h);
    // trunk: a core, and seven strands that come in as roots and wind up round it
    let axis =
        vec![v(0.2, 3.0, 5.0), v(0.0, 2.6, 10.0), v(-0.7, 1.4, 15.0), v(-0.8, 0.2, 20.0), v(0.0, -0.2, 25.0), v(0.8, 0.4, 29.5)];
    let (heights, xs, ys) = (
        axis.iter().map(|p| p[2]).collect::<Vec<_>>(),
        axis.iter().map(|p| p[0]).collect::<Vec<_>>(),
        axis.iter().map(|p| p[1]).collect::<Vec<_>>(),
    );
    let ax_at = |z: f64| [interp(z, &heights, &xs), interp(z, &heights, &ys)];
    let on_axis = |z: f64| vv(ax_at(z)[0], ax_at(z)[1], z);
    let mut ww = Wood::default();
    ww.limb(&axis.iter().copied().map(|p| vv(p[0], p[1], p[2])).collect::<Vec<_>>(), &[3.9, 3.6, 3.4, 3.4, 3.2, 2.4], 0.0, 6);
    let mut tops = Vec::new();
    let tip = cfg.pick(0.5, 0.62);
    let roots = [
        v(-100.0, 20.0, 1.2),
        v(-150.0, 21.5, 0.9),
        v(165.0, 19.0, 1.1),
        v(112.0, 18.5, 1.0),
        v(62.0, 18.0, 1.05),
        v(8.0, 21.0, 1.0),
        v(-52.0, 13.5, 0.95),
    ];
    for (i, V3([deg, reach, fat])) in roots.iter().copied().enumerate() {
        let a = deg.to_radians();
        let w = 0.24 * (-1.0_f64).powf(i as f64);
        let mut pp = Vec::new();
        for (t, z, da) in [
            (1.0, 0.2, 1.9 * w),
            (0.82, 0.8, -0.2 * w),
            (0.62, 1.5 + 0.7 * (i % 3) as f64, 1.2 * w),
            (0.42, 4.6 + 0.5 * (i % 2) as f64, 0.0),
        ] {
            let q = [(a + da).cos() * reach * t, (a + da).sin() * reach * t + 2.2 * (1.0 - t)];
            pp.push(vv(q[0], q[1], z));
        }
        for (z, da, rr) in
            [(8.2, 0.15, 3.7), (13.0, 0.5, 2.7), (18.0, 0.9, 2.5), (23.0, 1.35, 2.5), (27.5, 1.75, 2.4), (30.0, 2.0, 2.3)]
        {
            let c = ax_at(z);
            let q = [c[0] + rr * (a + da).cos(), c[1] + rr * (a + da).sin()];
            pp.push(vv(q[0], q[1], z));
        }
        let (qq, tt, r) = ww.limb(&pp, &[tip, 0.95 * fat, 1.35 * fat, 1.9 * fat, 2.1, 1.95, 1.9, 1.85, 1.6, 1.3], 0.45, 7);
        tops.push((qq[qq.len() - 1], a + 2.0));
        // side rootlets
        for (j, s) in [(9, 1.0), (15, -1.0)] {
            let b = qq[j];
            let o = tt[j].cross(v(0.0, 0.0, 1.0)).unit() * s;
            let mut e = b - tt[j] * 2.6 + o * 2.6;
            let mut e2 = b - tt[j] * 4.4 + o * 3.6;
            for q in [&mut e, &mut e2] {
                let m = q[0].hypot(q[1]);
                q[0] *= (21.5 / m).min(1.0);
                q[1] *= (21.5 / m).min(1.0);
            }
            (e[2], e2[2]) = (hh + 0.7, hh + 0.1);
            ww.limb(&[b, e, e2], &[r[j] * 0.7, r[j] * 0.55, tip], 0.35, 5);
        }
    }
    // the two arm boughs
    let aa = vec![vv(-2.5, 0.5, 21.5), vv(-7.6, 0.6, 24.6), vv(-12.4, -0.6, 25.0), vv(-14.6, -3.4, 29.6), vv(-13.6, -6.8, 33.4)];
    ww.limb(&aa, &[2.7, 2.3, 1.95, 1.6, 1.3], 1.2, 6);
    twig_hand(cfg, &mut ww, aa[aa.len() - 1], v(0.1, -0.8, 0.55).unit(), v(0.0, 0.55, 0.8).unit(), &mut rng, 1.25, 7.0);
    ww.limb(&[vv(-12.3, -0.3, 25.2), vv(-15.2, 2.0, 27.2), vv(-16.6, 2.6, 30.6)], &[1.1, 0.85, tip], 0.5, 6);
    let bb = vec![vv(2.5, 0.0, 20.5), vv(8.0, -0.6, 21.6), vv(12.6, -3.2, 19.6), vv(13.6, -8.0, 16.4), vv(12.0, -11.8, 14.6)];
    ww.limb(&bb, &[2.7, 2.3, 1.95, 1.6, 1.3], 1.2, 6);
    twig_hand(cfg, &mut ww, bb[bb.len() - 1], v(-0.25, -0.9, -0.15).unit(), v(0.1, -0.1, 1.0).unit(), &mut rng, 1.25, 6.4);
    ww.limb(&[vv(12.2, -2.9, 19.9), vv(15.6, -1.6, 21.6), vv(17.0, -1.8, 24.8)], &[1.1, 0.85, tip], 0.5, 6);
    ww.limb(&[vv(8.0, -0.4, 22.0), vv(9.2, 1.8, 25.0), vv(11.6, 2.4, 27.6)], &[1.1, 0.8, tip], 0.5, 6);
    // crown
    for (i, (p, a)) in tops.iter().copied().enumerate() {
        if [2, 4, 6].contains(&i) {
            continue;
        }
        let d = v(a.cos() * 0.95, a.sin() * 0.95 + 0.15, 0.85).unit();
        grow(cfg, &mut ww, p - d * 0.8, d, 7.4, 1.75, 2, &mut rng, hh, 17.5);
    }
    grow(cfg, &mut ww, vv(0.8, 0.5, 29.5), v(0.1, 0.3, 1.0).unit(), 7.0, 2.1, 3, &mut rng, hh, 15.0);
    f.apply_ops(&ww.ops);
    // face, cut before the bark so the bark fades out round it
    let skin = |z: f64, x: f64| f.surface_point(on_axis(z), v(x, -1.0, 0.0), 8.0).ok_or("no skin where the face belongs");
    let mouth = skin(14.6, 0.02)?;
    let eyes = [skin(20.0, -0.52)?, skin(20.0, 0.52)?];
    ww.bark(cfg, &mut f, seed, &[(mouth, 3.0), (eyes[0], 1.7), (eyes[1], 1.7)]);
    let mut fc = vec![sub(Ellipsoid(mouth + v(0.0, 0.9, 0.0), v(2.5, 3.6, 3.0), M3::ID), 0.35)];
    let mut ring = Vec::new();
    for t in linspace(0.0, 2.0 * PI, 29) {
        let (x, z) = (2.75 * t.cos() * (1.0 + 0.16 * t.sin()), 3.15 * t.sin() + 0.5 * t.cos().powi(2));
        let q = f.surface_point(on_axis(14.6) + v(x, 0.0, z), v(0.0, -1.0, 0.0), 9.0);
        ring.push(q.map_or(mouth + v(x, 0.0, z), |q| q));
    }
    let n = ring.len();
    let around = [n - 3, n - 2].into_iter().chain(0..n).chain([1, 2]).map(|i| ring[i][1]).collect::<Vec<_>>();
    let ys = around.windows(5).map(|w| w.iter().sum::<f64>() / 5.0).collect::<Vec<_>>();
    for (q, y) in ring.iter_mut().zip(&ys) {
        q[1] = *y;
    }
    fc.push(add(Tube::new(&ring, &vec![0.62; ring.len()], true), 0.7));
    for [t, ln] in [
        [0.62_f64, 1.9_f64],
        [0.98, 2.5],
        [1.36, 1.8],
        [1.72, 2.7],
        [2.14, 2.1],
        [2.55, 1.7],
        [-0.7, 1.7],
        [-1.1, 2.4],
        [-1.55, 1.7],
        [-2.0, 2.3],
        [-2.45, 1.6],
    ] {
        let mut q = mouth + v(2.6 * t.cos() * (1.0 + 0.16 * t.sin()), 0.0, 3.05 * t.sin() + 0.5 * t.cos().powi(2));
        q[1] = interp(modulo(t, 2.0 * PI), &linspace(0.0, 2.0 * PI, 29).collect::<Vec<_>>(), &ys) + 0.35;
        let e = q + v(-0.35 * t.cos(), 0.12, -t.sin()).unit() * ln;
        fc.push(add(Cone(q, e, 0.72, cfg.pick(0.34, 0.54)), 0.12));
    }
    for (s, e) in [-1.0, 1.0].into_iter().zip(eyes.iter().copied()) {
        let o = v(s * 0.42, -1.0, 0.0).unit();
        let rz = rot(0.0, 0.0, 23.0 * s) * rot(0.0, -26.0 * s, 0.0); // slanted down to the middle
        fc.push(sub(Ellipsoid(e - o * 0.1, v(1.55, 1.7, 0.95), rz), 0.2));
        let qq =
            linspace(0.0, 2.0 * PI, 21).map(|t| e + o * 0.15 + rz * v(1.75 * t.cos(), 0.0, 1.15 * t.sin())).collect::<Vec<_>>();
        fc.push(add(Tube::new(&qq, &vec![0.42; 21], true), 0.45));
        fc.push(add(Sphere(e - o * 0.85, 0.85), 0.05));
        let b = [[-s * 1.9, 0.75], [0.0, 1.35], [s * 2.4, 1.2]]
            .into_iter()
            .map(|[x, z]| e + o * 0.2 + rz * v(x, 0.0, z))
            .collect::<Vec<_>>();
        // brow
        fc.push(add(
            Tube::new(
                &spline(&b, 5),
                &(0..11).map(|i| interp(i as f64, &[0.0, 5.0, 10.0], &[0.85, 0.8, 0.45])).collect::<Vec<_>>(),
                true,
            ),
            0.6,
        ));
    }
    f.apply_ops(&fc);
    // axe, bracket fungus, nest
    let mut ex = Vec::new();
    let p = f.surface_point(on_axis(11.0), v(-0.9, -0.55, 0.0), 9.0).ok_or("no skin where p belongs")?;
    let n = v(-0.9, -0.55, 0.0).unit();
    ex.extend(axe(cfg, p, v(-0.55, -0.55, 0.6).unit(), -n + v(0.0, 0.0, -0.35)));
    for [z, x, y, q] in [
        [9.8, 1.0, -0.5, 1.7],
        [11.9, 1.0, -0.25, 1.4],
        [13.6, 1.0, -0.6, 1.15],
        [16.0, 0.4, 1.0, 1.6],
        [18.2, 0.7, 1.0, 1.3],
        [9.0, 0.3, 1.0, 1.5],
    ] {
        if let Some(s) = f.surface_point(on_axis(z), v(x, y, 0.0), 9.0) {
            let shelf = Ellipsoid(s, v(q, q, cfg.pick(0.62, 0.72)), M3::ID);
            let (lo, hi) = shelf.bbox();
            ex.push(add(Func(move |p: V3| shelf.at(p).max(s[2] - 0.32 - p[2]), lo, hi), 0.1));
        }
    }
    f.apply_ops(&ex);
    let nest = vv(3.9, 4.3, 32.6); // in the fork beside the middle limb, so its hollow does not cut into it
    let mut nd = vec![
        add(Ellipsoid(nest, v(2.9, 2.9, 1.7), M3::ID), 0.3),
        sub(Ellipsoid(nest + v(0.0, 0.0, 1.5), v(2.0, 2.0, 1.5), M3::ID), 0.1),
    ];
    for i in 0..20 {
        let a = i as f64 * 2.4;
        let z = -0.7 + 1.9 * modulo(i as f64 * 0.618, 1.0);
        let q =
            linspace(-0.7, 0.7, 6).map(|t| nest + v(2.65 * (a + t).cos(), 2.65 * (a + t).sin(), z + 0.5 * t)).collect::<Vec<_>>();
        nd.push(add(Tube::new(&q, &vec![cfg.pick(0.34, 0.5); 6], false), 0.05));
    }
    for a in [0.4_f64, 2.5, 4.6] {
        nd.push(add(Ellipsoid(nest + v(0.85 * a.cos(), 0.85 * a.sin(), 0.55), v(0.72, 0.72, 0.95), M3::ID), 0.05));
    }
    f.apply_ops(&nd);
    // ground
    let mut g = Vec::new();
    g.extend(cut_wood(cfg, v(13.6, -13.6, hh - 0.3), v(0.05, -0.04, 1.0), 3.3, 3.9));
    for t in [0.5_f64, 2.0, 3.3, 4.7] {
        // stump roots
        let o = v(t.cos(), t.sin(), 0.0);
        g.push(add(Cone(vv(13.6, -13.6, 0.9) + o * 2.8, vv(13.6, -13.6, 0.0) + o * 4.6, 1.0, 0.55), 0.4));
    }
    g.extend(cut_wood(cfg, v(-4.4, -18.2, hh + 1.45), v(1.0, 0.12, 0.0), 1.45, 6.4));
    g.extend(cut_wood(cfg, v(-3.6, -14.9, hh + 1.35), v(1.0, -0.1, 0.0), 1.35, 5.6));
    let nz = Arc::new(Noise3::new(1.0, seed + 3));
    for (x, y, q) in [(-13.0, -15.5, 1.8), (-15.6, -13.8, 1.2), (17.6, 9.4, 1.7), (-10.5, 18.0, 1.4), (6.4, -19.8, 1.1)] {
        let e = Ellipsoid(vv(x, y, 0.25), v(q, q * 0.8, q * 0.75), rot(0.0, 0.0, x * 17.0));
        let ((lo, hi), nz) = (e.bbox(), nz.clone());
        g.push(add(Func(move |p: V3| e.at(p) + 0.2 * nz.at(p * 0.9), lo - V3::splat(0.2), hi + V3::splat(0.2)), 0.1));
    }
    f.apply_ops(&g);
    let (n2, n3) = (Noise2::new(3.2, seed + 5), Noise2::new(0.9, seed + 6));
    let rt = ww.p.iter().filter(|p| p[2] < hh + 2.6).map(|p| v(p[0], p[1], 0.0)).collect::<Vec<_>>();
    let roots = Cells::new(&rt, 2.0);
    let soil = |p: V3| {
        let (xxx, yyy) = (p[0], p[1]);
        let q = roots.nearest::<1>(v(xxx, yyy, 0.0))[0].1;
        let t = 0.35 + 0.28 * n2.at(xxx, yyy) + 0.12 * n3.at(xxx, yyy);
        // earth thrown up along the roots
        let t = t + 0.75 * (-((q - 1.5) / 0.9).powi(2)).exp() * (1.0 + 0.5 * n3.at(xxx, yyy));
        let r = (xxx.powi(2) + yyy.powi(2)).sqrt();
        (p[2] - hh - t + 2.4 * ((r - r_top + 3.0) / 3.0).clamp(0.0, 1.0).powi(2)) * 0.75
    };
    f.add(Func(soil, v(-rrr, -rrr, hh - 0.8), v(rrr, rrr, hh + 2.4)), 0.3);
    f.floor(hh - 0.6);
    f.within(r_top - 0.2);
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    let man = f.to_solid()?;
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    figure(one_piece(base.union(&man))?, &[])
}

//! Roc, Gargantuan, shown on the 50 mm Large base: the giant bird of prey of Arabian and Persian folklore, so large
//! that it carries off elephants to feed its young. It has just landed on a crag with a seized elephant under its left
//! foot, wings still thrown high, and screams over the kill. Its single great egg lies beside it in a nest of whole tree
//! trunks. The elephant and the trunks give the scale.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{interp, linspace, rot, v, M3, V3};
use crate::kits::monster::num::{largest, FieldExt};
use crate::kits::place::Local;
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Cuboid, Displace, Ellipsoid, Field, Op, Prim, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::Arc;

const DIAM: f64 = 50.0;

/// A vane from the quill p along d (length L, half width w, thickness 2 t), facing n. `bend` curves it along n and
/// `sweep` sideways, both as a fraction of the length reached at the tip; `point` 0 is a round tip, 1 a lance.
struct Feather {
    p: V3,
    f: V3,
    nn: V3,
    s: V3,
    l: f64,
    w: f64,
    t: f64,
    bend: f64,
    sweep: f64,
    point: f64,
    barbs: f64,
}

impl Feather {
    pub fn new(p: V3, d: V3, n: V3, l: f64, w: f64, t: f64, bend: f64, sweep: f64, point: f64, barbs: f64) -> Feather {
        let f = d.unit();
        let nn = (n - f * n.dot(f)).unit();
        let s = f.cross(nn);
        Feather { p, f, nn, s, l, w, t, bend, sweep, point, barbs }
    }
}

impl Prim for Feather {
    fn bbox(&self) -> (V3, V3) {
        let on = |u: f64| self.p + (self.f * u + (self.nn * self.bend + self.s * self.sweep) * (u * u)) * self.l;
        let (lo, hi) =
            linspace(0.0, 1.0, 9).map(on).fold((V3::splat(f64::INFINITY), V3::splat(-f64::INFINITY)), |b, q| (b.0.min(q), b.1.max(q)));
        let e = V3::splat(self.w + self.t + 0.25);
        (lo - e, hi + e)
    }
    fn at(&self, p: V3) -> f64 {
        let (x, y, z) = (p[0] - self.p[0], p[1] - self.p[1], p[2] - self.p[2]);
        let a = x * self.f[0] + y * self.f[1] + z * self.f[2];
        let b = x * self.s[0] + y * self.s[1] + z * self.s[2];
        let c = x * self.nn[0] + y * self.nn[1] + z * self.nn[2];
        let u = (a / self.l).clamp(0.0, 1.0);
        let b = (b - self.sweep * u * u * self.l).abs();
        let c = (c - self.bend * u * u * self.l).abs();
        let m = 0.72 - 0.4 * self.point; // where the vane starts to narrow
        let tip = (1.0 - ((u - m).clamp(0.0, 1.0) / (1.0 - m)).powi(2)).clamp(0.0, 1.0).sqrt();
        let hw = self.w * (0.55 + 0.45 * (u / 0.4).clamp(0.0, 1.0)) * tip.powf(1.0 + 0.8 * self.point);
        let edge = ((b - hw) * 0.8).max((-a).max(a - self.l));
        let mut th = self.t + 0.14 * (-(b / 0.24).powi(2)).exp();
        if self.barbs != 0.0 {
            th = th - self.barbs * (0.5 + 0.5 * (2.0 * PI * (a - 0.9 * b) / 0.62).sin()) * ((b - 0.2) / 0.2).clamp(0.0, 1.0);
        }
        smax(edge, c - th, 0.12)
    }
}

fn normal(f: &Field, q: V3) -> V3 {
    f.grad(q, f.h * 1.5).unit()
}

/// Height of the topmost surface in the column at (x, y), below zmax.
fn ground(f: &Field, x: f64, y: f64, zmax: f64) -> f64 {
    let i = ((x - f.lo[0]) / f.h).round_ties_even() as usize;
    let j = ((y - f.lo[1]) / f.h).round_ties_even() as usize;
    let top = ((zmax - f.lo[2]) / f.h) as usize;
    let nz = f.n[2];
    match f.d[(i * f.n[1] + j) * nz..][..top.min(nz)].iter().rposition(|&d| d < 0.0) {
        Some(k) => f.lo[2] + f.h * k as f64,
        None => f.lo[2] + 0.7,
    }
}

/// Shingles along a body axis. rows: (u along the axis, count, length, half width, point, lift).
fn plumage(cfg: &Cfg, f: &mut Field, axis: &[V3], rows: &[[f64; 6]], seed: u64, t_max: f64) {
    let mut rng = Rng::new(seed);
    let aa = axis;
    let (mut out, t) = (Vec::new(), cfg.pick(0.3, 0.42));
    for (r, [u, n, l, w, point, lift]) in rows.iter().copied().enumerate() {
        let x = u * (aa.len() as f64 - 1.0);
        let i = (x as usize).min(aa.len() - 2);
        let (c, ax) = (aa[i] + (aa[i + 1] - aa[i]) * (x - i as f64), (aa[i + 1] - aa[i]).unit()); // the axis runs head to tail
        let e1 = ax.cross(v(1.0, 0.0, 0.0)).unit();
        let e2 = ax.cross(e1);
        for k in 0..n as usize {
            let a = 2.0 * PI * (k as f64 + 0.5 * (r % 2) as f64 + rng.uniform(-0.12, 0.12)) / n;
            let Some(q) = f.surface_point(c, e1 * a.cos() + e2 * a.sin(), t_max) else {
                continue;
            };
            let nr = normal(f, q);
            let d = (ax - nr * ax.dot(nr)).unit();
            let j = rng.uniform(0.9, 1.12);
            out.push(Feather::new(q - nr * 0.05 - d * l * 0.2, d + nr * lift, nr, l * j, w, t, -0.02, 0.0, point, 0.0));
        }
    }
    for p in &out {
        f.add(p, 0.1);
    }
}

/// Raised, open wing: (arm ops, feathers). Laid out in span (s) and chord (c) millimetres from the shoulder.
fn wing(cfg: &Cfg, sx: f64, sh: V3) -> (Vec<Op>, Vec<Feather>) {
    let s = v(sx * 0.46, 0.1, 0.88).unit();
    let c = v(sx * 0.5, 0.86, -0.1);
    let c = (c - s * c.dot(s)).unit();
    let n = s.cross(c) * sx; // the back (dorsal) face
    let ww = |a: f64, b: f64, o: f64| sh + s * a + c * b + n * o;
    let d = |deg: f64| s * deg.to_radians().cos() + c * deg.to_radians().sin();
    let (el, wr, hd) = (ww(5.6, 2.6, 0.0), ww(12.2, -0.6, 0.0), ww(16.0, 0.0, 0.0));
    let arm = vec![
        add(Cone(sh, el, 2.0, 1.35), 0.9),
        add(Cone(el, wr, 1.35, 1.0), 0.5),
        add(Cone(wr, hd, 1.0, 0.65), 0.4),
        add(Ellipsoid(ww(2.8, 0.6, 0.0), v(2.0, 1.7, 1.4), M3([s, c, n])), 0.9),
        add(Ellipsoid(ww(5.5, 1.4, 0.0), v(6.0, 2.6, 0.75), M3([s, c, n])), 0.6),
        add(Cone(ww(1.0, -1.0, 0.0), ww(11.5, -1.0, 0.0), 0.75, 0.7), 1.2),
    ]; // the skin fold along the leading edge
    let (t, bar) = (cfg.pick(0.36, 0.5), cfg.pick(0.07, 0.0));
    let mut fe = Vec::new();
    for i in 0..9 {
        // primaries, tips parted
        let u = i as f64 / 8.0;
        fe.push(Feather::new(
            ww(15.8 - 4.2 * u, 0.1, -0.12 + 0.24 * (i % 2) as f64),
            d(3.0 + 72.0 * u.powf(0.9)),
            n,
            12.6 - 2.6 * u,
            0.98 + 0.2 * u,
            t,
            -0.09,
            0.05 * sx,
            0.3,
            bar,
        ));
    }
    for i in 0..9 {
        // secondaries and tertials
        let u = i as f64 / 8.0;
        fe.push(Feather::new(
            ww(11.2 - 10.4 * u, 0.6 + 1.2 * (PI * u).sin(), -0.12 + 0.24 * (i % 2) as f64),
            d(80.0 + 24.0 * u),
            n,
            9.8 - 2.6 * u,
            1.15,
            t,
            -0.08,
            0.0,
            0.0,
            bar,
        ));
    }
    for face in [1.0, -1.0] {
        // coverts lie on both faces
        for (l, w, o, m, b0) in [(5.6, 1.0, 0.55, 14, 0.4), (3.3, 0.9, 0.95, 14, 0.0)] {
            for i in 0..m {
                let u = i as f64 / (m as f64 - 1.0);
                let a = 15.6 - 14.6 * u;
                let b = b0 - 0.3 + 1.6 * (PI * ((13.0 - a) / 12.0).clamp(0.0, 1.0)).sin();
                fe.push(Feather::new(
                    ww(a, b, face * o),
                    d(22.0 + 74.0 * 1.0f64.min(u * 1.9)) + n * face * 0.02,
                    n * face,
                    l,
                    w,
                    t,
                    -0.03,
                    0.0,
                    0.1,
                    bar,
                ));
            }
        }
    }
    (arm, fe)
}

/// Four knuckled toes from the ankle that follow the ground below them, each with a long hooked talon.
fn foot(cfg: &Cfg, f: &mut Field, ankle: V3, yaw: f64, reach: f64, zmax: f64) -> Vec<Op> {
    let mut ops = vec![add(Sphere(ankle, 1.25), 0.4)];
    for (deg, l) in [(-38.0, 0.92), (0.0, 1.0), (38.0, 0.92), (180.0, 0.7)] {
        let d = rot(0.0, 0.0, yaw + deg) * v(0.0, -1.0, 0.0);
        let mut pp = vec![ankle];
        for (q, up) in [(0.45, 0.95), (0.8, 0.8), (1.0, 0.55)] {
            let p = ankle + d * reach * l * q;
            let g = ground(f, p[0], p[1], zmax).max(ankle[2] - 3.4);
            pp.push(v(p[0], p[1], (g + up).min(ankle[2] + 0.2)));
        }
        for (i, r) in [0.85, 0.75, 0.7].into_iter().enumerate() {
            ops.push(add(Cone(pp[i], pp[i + 1], r, r * 0.88), 0.2));
            ops.push(add(Sphere(pp[i + 1] + v(0.0, 0.0, 0.1), r * 1.08), 0.15));
        }
        let e = pp[pp.len() - 1];
        let tal =
            spline(&[e - d * 0.2, e + d * 0.95 + v(0.0, 0.0, 0.45), e + d * 1.8 - v(0.0, 0.0, 0.15), e + d * 2.1 - v(0.0, 0.0, 1.15)], 6);
        ops.push(add(Tube::new(&tal, &linspace(0.62, cfg.tip(cfg.pick(0.3, 0.45)), tal.len()).collect::<Vec<_>>(), false), 0.06));
    }
    ops
}

/// An elephant on its right side: head toward +X, spine toward the bird, legs toward the viewer.
fn elephant(cfg: &Cfg, c: V3) -> (Vec<Op>, Local) {
    let fw = v(0.96, -0.22, 0.05).unit();
    let up = (v(0.2, 0.9, 0.12) - fw * v(0.2, 0.9, 0.12).dot(fw)).unit();
    let sd = fw.cross(up); // the side that lies uppermost
    let m = M3([fw, up, sd]);
    let e = Local::new(c, m, 1.0);
    let mut ops = vec![
        add(e.ell([0.0, 0.0, 0.0], [4.9, 3.0, 2.6]), 0.0),
        add(e.ell([-3.0, 0.1, 0.0], [2.4, 2.7, 2.3]), 0.8),
        add(e.ell([2.9, 0.2, 0.0], [2.2, 2.7, 2.2]), 0.8),
        add(e.ell([5.9, 0.7, 0.0], [2.1, 2.2, 1.75]), 0.7),
    ];
    for z in [-0.65, 0.65] {
        // the twin domes of the crown
        ops.push(add(e.ell([6.1, 2.2, z], [1.3, 0.9, 0.8]), 0.4));
    }
    for (x, z, a, l) in [(3.2, 1.2, 0.35, 4.7), (2.7, -1.2, -0.1, 4.6), (-3.4, 1.2, -0.3, 4.5), (-3.0, -1.2, 0.15, 4.6)] {
        let d = v(a, -1.0, 0.03 * z).unit();
        let h = v(x, -1.4, z);
        let (k, q) = (h + d * l * 0.5 + v(0.25, 0.0, 0.0), h + d * l);
        ops.push(add(e.cone(h.0, k.0, 1.35, 1.05), 0.6));
        ops.push(add(e.cone(k.0, q.0, 1.0, 1.0), 0.25));
        ops.push(add(e.cone(q.0, (q + d * 0.35).0, 1.12, 1.12), 0.15));
        for j in [-1.0, 0.0, 1.0] {
            // toenails
            ops.push(add(e.sphere((q + d * 0.5 + v(0.95, 0.0, 0.6 * j)).0, 0.32), 0.06));
        }
    }
    let tr = spline(
        &[v(7.3, 0.4, 0.0), v(8.9, -0.9, -0.3), v(9.7, -2.8, -0.9), v(9.5, -4.8, -1.5), v(8.4, -6.1, -1.7), v(7.5, -5.5, -1.4)]
            .into_iter()
            .map(|q| e.at(q))
            .collect::<Vec<_>>(),
        8,
    );
    ops.push(add(Tube::new(&tr, &linspace(1.15, 0.5, tr.len()).collect::<Vec<_>>(), false), 0.4));
    if !cfg.fdm {
        for i in (6..tr.len() - 3).step_by(2) {
            // trunk rings
            let r = linspace(1.15, 0.5, tr.len()).collect::<Vec<_>>()[i];
            ops.push(sub(Cone(tr[i] + sd * (r + 0.06) - up * 0.5 * r, tr[i] + sd * (r + 0.06) + up * 0.5 * r, 0.13, 0.13), 0.05));
        }
    }
    for z in [-0.95, 0.95] {
        let tk =
            spline(&[v(6.9, -0.7, z), v(7.7, -2.1, z * 1.5), v(8.9, -2.8, z * 1.75)].into_iter().map(|q| e.at(q)).collect::<Vec<_>>(), 6);
        ops.push(add(Tube::new(&tk, &linspace(0.48, cfg.tip(cfg.pick(0.32, 0.5)), tk.len()).collect::<Vec<_>>(), false), 0.08));
    }
    // the upper ear, fallen back over the shoulder
    ops.push(add(e.ell_r([3.9, 0.3, 2.35], [1.9, 2.3, cfg.pick(0.42, 0.55)], rot(6.0, 8.0, 12.0)), 0.12));
    ops.push(sub(e.ell_r([3.8, 0.2, 2.95], [1.2, 1.5, 0.32], rot(6.0, 8.0, 12.0)), 0.2));
    ops.push(add(e.sphere([6.75, 0.75, 1.42], 0.36), 0.05));
    ops.push(add(e.ell([6.7, 1.1, 1.45], [0.65, 0.25, 0.3]), 0.12));
    let tl = spline(&[v(-5.0, 0.9, 0.2), v(-6.2, 0.0, -0.4), v(-6.6, -1.6, -1.3)].into_iter().map(|q| e.at(q)).collect::<Vec<_>>(), 6);
    ops.push(add(Tube::new(&tl, &linspace(0.5, cfg.pick(0.34, 0.5), tl.len()).collect::<Vec<_>>(), false), 0.2));
    ops.push(add(Sphere(tl[tl.len() - 1], 0.6), 0.2));
    (ops, e)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1156;
    let dd = DIAM;
    let (r_b, top, r_top) = base_dims(dd);
    let h = cfg.vox(0.155);
    let pt = |x: f64, y: f64, z: f64| v(x, y, top + z);
    let mut f = Field::new(v(-r_b, -r_b, top - 0.7), v(r_b, r_b, top + 54.0), h);
    // ---- crag: split, tilted blocks
    let (n1, n2) = (Arc::new(Noise3::new(2.6, seed)), Arc::new(Noise3::new(0.9, seed + 1)));
    let rough = move |p: V3| 0.45 * n1.at(p) + 0.16 * n2.at(p);
    let mut ops = Vec::new();
    for (c, e, r) in [
        (v(-3.5, 7.0, 2.4), v(9.5, 8.5, 3.6), v(5.0, -4.0, 14.0)),
        (v(-4.0, 4.6, 6.0), v(6.3, 6.2, 2.7), v(-6.0, 5.0, 38.0)),
        (v(3.5, 11.5, 3.6), v(5.2, 5.0, 3.4), v(8.0, 6.0, -20.0)),
        (v(-12.8, 8.0, 1.6), v(3.6, 4.2, 2.6), v(0.0, 14.0, 55.0)),
        (v(3.0, -8.6, 0.4), v(10.5, 5.4, 1.3), v(3.0, -2.0, -10.0)),
        (v(12.6, 5.0, 0.9), v(3.0, 3.6, 2.0), v(-10.0, 9.0, 25.0)),
        (v(-15.4, 1.0, 0.4), v(1.6, 1.3, 1.2), v(12.0, 9.0, 70.0)),
        (v(16.2, -1.4, 0.3), v(1.3, 1.6, 1.0), v(8.0, -12.0, 20.0)),
    ] {
        ops.push(add(Displace(Cuboid(pt(c[0], c[1], c[2]), e, 0.35, rot(r[0], r[1], r[2])), rough.clone(), 0.62), 0.12));
    }
    f.apply_ops(&ops);
    // ---- elephant, with wrinkled hide
    // built round the origin on a grid finer by ES, then scaled up onto the main grid
    let (es, ec) = (1.32, pt(1.4, -8.8, 5.0));
    let (eo, ee) = elephant(cfg, V3::splat(0.0));
    let lo = eo.iter().map(|o| o.prim.bbox().0).reduce(V3::min).expect("no parts") - V3::splat(1.0);
    let hi = eo.iter().map(|o| o.prim.bbox().1).reduce(V3::max).expect("no parts") + V3::splat(1.0);
    let off = V3(((ec + lo * es - f.lo) / h).0.map(f64::floor));
    let mut g = Field::new((f.lo + off * h - ec) / es, hi, h / es);
    g.apply_ops(&eo);
    let w1 = Noise3::new(1.1, seed + 2);
    g.map(|p, d| {
        if d.abs() < 0.45 {
            d + cfg.pick(0.03, 0.02) * (9.0 * p.dot(ee.r.0[0]) + 5.0 * w1.at(p)).sin() + 0.05 * w1.at(p * 2.0)
        } else {
            d
        }
    });
    let f_lo = f.lo;
    f.map(|p, d| {
        let i: [f64; 3] = std::array::from_fn(|a| ((p[a] - f_lo[a]) / h).round() - off[a]);
        if (0..3).any(|a| i[a] < 0.0 || i[a] >= g.n[a] as f64) {
            return d;
        }
        d.min(f64::from(g.d[(i[0] as usize * g.n[1] + i[1] as usize) * g.n[2] + i[2] as usize]) * es)
    });
    // ---- nest of tree trunks round the egg
    let mut rng = Rng::new(seed);
    let nc = pt(-14.6, -9.4, 0.0);
    for i in 0..17 {
        let a = 2.0 * PI * i as f64 / 17.0 + rng.uniform(-0.1, 0.1);
        let r = 4.3 + 0.35 * (i % 3) as f64;
        let m = nc + v(r * a.cos(), r * a.sin(), 0.5 + 0.75 * (i % 3) as f64);
        let d = v(-a.sin() + rng.uniform(-0.35, 0.35), a.cos() + rng.uniform(-0.35, 0.35), rng.uniform(-0.16, 0.22)).unit();
        let (l, q) = (rng.uniform(2.1, 2.9), rng.uniform(0.5, 0.66));
        f.add(Cone(m - d * l, m + d * l, q, q * 0.85), 0.1);
        if i % 2 != 0 {
            // a broken branch
            f.add(Cone(m + d * 0.4, m + d * 1.1 + (m - nc + v(0.0, 0.0, 1.5)).unit() * 1.2, 0.42, cfg.pick(0.34, 0.5)), 0.1);
        }
    }
    f.add(Ellipsoid(nc + v(0.0, 0.0, 0.1), v(4.2, 4.2, 1.2), M3::ID), 0.4);
    f.add(Ellipsoid(nc + v(0.0, 0.0, 3.5), v(2.75, 2.75, 3.6), rot(12.0, -14.0, 0.0)), 0.05);
    // ---- the bird: body leaning over the prey
    let (tail, chest, hc) = (pt(0.0, 11.2, 16.2), pt(0.0, 0.6, 20.6), pt(1.0, -6.6, 29.6));
    let mb = rot(-24.0, 0.0, 0.0);
    let k = Local::new(hc, rot(10.0, 0.0, 14.0), 1.12);
    let mut ops = vec![
        add(Ellipsoid(pt(0.0, 4.0, 19.2), v(4.9, 7.6, 5.0), mb), 0.0),
        add(Ellipsoid(chest, v(4.6, 4.4, 5.2), mb), 1.4),
        add(Cone(pt(0.0, 8.0, 17.6), tail, 3.6, 2.0), 1.4),
        add(Cone(pt(0.0, -1.0, 23.2), pt(0.5, -4.4, 27.2), 3.7, 2.6), 1.6),
        add(Cone(pt(0.5, -4.4, 27.2), hc, 2.6, 2.3), 1.0),
    ];
    ops.push(add(k.ell([0.0, 0.2, 0.3], [2.15, 2.7, 2.05]), 0.7));
    ops.push(add(k.ell([0.0, -1.4, -0.1], [1.6, 1.7, 1.5]), 0.5));
    let mut f_b = Field::new(f.lo, f.lo + V3(f.n.map(|n| (n - 1) as f64)) * h, h); // trunk and head first, so the plumage probes meet nothing else
    f_b.apply_ops(&ops);
    let axis = spline(&[pt(0.6, -5.2, 28.2), pt(0.2, -2.6, 25.0), pt(0.0, 1.0, 21.2), pt(0.0, 6.0, 18.4), tail], 5);
    let mut rows = (0..7).map(|i| [0.03 + 0.05 * i as f64, 13.0 + i as f64, 2.5, 0.72, 0.8, 0.17]).collect::<Vec<_>>(); // hackles
    for i in 0..10 {
        rows.push([0.37 + 0.062 * i as f64, 19.0 - f64::from(i > 6) * 4.0, 3.1, 1.0, 0.25, 0.17]);
    }
    plumage(cfg, &mut f_b, &axis, &rows, seed + 3, 8.5);
    let mut ops = Vec::new();
    let ank = [pt(-5.0, 2.0, 10.4), pt(0.6, -7.6, 10.3)];
    for (sx, hk) in [(-1.0, pt(-4.6, 5.0, 13.2)), (1.0, pt(3.4, -3.6, 14.2))] {
        // feathered thighs, then the heel
        let hip = pt(sx * 3.4, 3.0 - 1.4 * f64::from(sx > 0.0), 18.0);
        ops.push(add(Cone(hip, hk, 3.1, 1.55), 1.0));
    }
    let mut wings = Vec::new();
    for sx in [-1.0, 1.0] {
        let (a, fe) = wing(cfg, sx, pt(sx * 3.9, 2.6, 23.6));
        ops.extend(a);
        wings.extend(fe);
    }
    f_b.apply_ops(&ops);
    for (sx, hk) in [(-1.0, pt(-4.6, 5.0, 13.2)), (1.0, pt(3.4, -3.6, 14.2))] {
        // breeches over the thighs
        let hip = pt(sx * 3.4, 3.0 - 1.4 * f64::from(sx > 0.0), 18.0);
        plumage(
            cfg,
            &mut f_b,
            &[hip, (hip + hk) / 2.0, hk],
            &[[0.45, 11.0, 2.7, 0.85, 0.5, 0.12], [0.68, 10.0, 2.6, 0.8, 0.6, 0.12], [0.9, 9.0, 2.5, 0.7, 0.8, 0.1]],
            if sx < 0.0 { seed + 8 } else { seed + 10 },
            3.5,
        );
    }
    for q in &wings {
        f_b.add(q, 0.06);
    }
    for i in 0..9 {
        // fan tail
        let a = (-38.0 + 9.5 * i as f64).to_radians();
        let d = v(a.sin(), a.cos(), -0.62).unit();
        f_b.add(
            Feather::new(
                tail + v(0.25 * (i as f64 - 4.0), -0.6, 0.16 * (i % 2) as f64 - 0.05 * (i as f64 - 4.0).abs()),
                d,
                v(0.0, 0.5, 1.0),
                11.0 - 0.25 * (i as f64 - 4.0).abs(),
                1.2,
                cfg.pick(0.38, 0.52),
                0.08,
                0.0,
                0.0,
                cfg.pick(0.07, 0.0),
            ),
            0.08,
        );
    }
    f.zip(&f_b, |_, d, e| d.min(e));
    // shanks and feet, on whatever lies below them
    for (sx, hk) in [(-1.0, pt(-4.6, 5.0, 13.2)), (1.0, pt(3.4, -3.6, 14.2))] {
        let an = ank[usize::from(sx > 0.0)];
        f.add(Cone(hk, an, 1.35, 1.05), 0.5);
        for j in 0..if cfg.fdm { 4 } else { 6 } {
            // scutes down the front of the shank
            let q = hk + (an - hk) * (0.3 + 0.65 * j as f64 / cfg.pick(6.0, 4.0));
            f.add(Ellipsoid(q + v(0.0, -0.55, 0.1), v(0.85, 0.75, 0.42), M3::ID), 0.08);
        }
        let ops = foot(cfg, &mut f, an, if sx < 0.0 { -12.0 } else { 10.0 }, 4.0, an[2] - 0.3);
        f.apply_ops(&ops);
    }
    // ---- head: beak open in a scream
    f.apply_ops(&[add(k.ell([0.0, -2.5, 0.15], [1.15, 1.2, 1.1]), 0.35)]); // cere
    let up = spline(
        &[v(0.0, -2.4, 0.3), v(0.0, -3.9, 0.45), v(0.0, -5.1, -0.1), v(0.0, -5.55, -1.3), v(0.0, -5.35, -2.0)]
            .into_iter()
            .map(|q| k.at(q))
            .collect::<Vec<_>>(),
        6,
    );
    f.add(
        Tube::new(
            &up,
            &linspace(0.0, 1.0, up.len())
                .map(|a| interp(a, &[0.0, 0.35, 0.65, 1.0], &[1.12, 0.95, 0.68, cfg.tip(0.32)]))
                .collect::<Vec<_>>(),
            false,
        ),
        0.12,
    );
    let lw = spline(&[v(0.0, -1.3, -1.3), v(0.0, -2.7, -2.1), v(0.0, -4.0, -2.75)].into_iter().map(|q| k.at(q)).collect::<Vec<_>>(), 6);
    f.add(Tube::new(&lw, &linspace(0.95, cfg.pick(0.42, 0.5), lw.len()).collect::<Vec<_>>(), false), 0.25);
    f.add(Tube::new(&[k.p(0.0, -1.6, -1.05), k.p(0.0, -2.7, -1.45), k.p(0.0, -3.5, -1.55)], &[0.55, 0.45, 0.36], false), 0.1); // tongue
    for sx in [-1.0, 1.0] {
        f.add(k.cone([sx * 0.9, -1.4, -0.6], [sx * 0.75, -3.0, -0.35], 0.42, 0.34), 0.15); // the edge of the gape
        f.sub(k.ell([sx * 1.62, -1.35, 0.55], [0.55, 0.75, 0.6]), 0.12);
        f.add(k.sphere([sx * 1.36, -1.4, 0.55], 0.62), 0.02);
        f.sub(k.sphere([sx * 1.98, -1.62, 0.55], 0.2), 0.03);
        f.add(k.cone([sx * 0.95, -2.5, 0.95], [sx * 1.75, -0.3, 1.4], 0.36, 0.46), 0.15); // brow
        f.sub(k.ell([sx * 1.02, -3.0, 0.5], [0.3, 0.32, 0.16]), 0.04); // nostril
    }
    for (_, (x, z, l, el)) in [
        (0.0, 2.0, 6.2, 40.0),
        (-0.8, 1.8, 5.6, 32.0),
        (0.8, 1.8, 5.6, 32.0),
        (-1.4, 1.3, 4.8, 20.0),
        (1.4, 1.3, 4.8, 20.0),
        (-1.8, 0.4, 4.0, 4.0),
        (1.8, 0.4, 4.0, 4.0),
    ]
    .into_iter()
    .enumerate()
    {
        // crest
        let d = k.r * v(x * 0.32, f64::to_radians(el).cos(), f64::to_radians(el).sin()).unit();
        f.add(
            Feather::new(k.p(x, 0.3, z - 0.5), d, k.r * v(x * 0.6, -0.6, 1.0).unit(), l, 0.78, cfg.pick(0.36, 0.5), -0.12, 0.0, 0.6, 0.0),
            0.15,
        );
    }
    let head_top = k.p(0.0, 0.2, 2.35)[2] - top; // -> info

    // ---- keep to the base
    f.map(|p, d| d.max(top - 0.6 - p[2]));
    f.map(|p, d| {
        let rad = (p[0] * p[0] + p[1] * p[1]).sqrt();
        d.max(if p[2] < top + 0.4 { rad - (r_top - 0.2) } else { rad - (r_b - 0.1) })
    });
    let base = textured_base(dd, Style::Rocky, seed, cfg)?;
    let parts = base.union(&f.to_solid()?);
    let solid = largest(parts);
    Ok(Built { pieces: vec![("", solid)], info: vec![("head_top", head_top)] })
}

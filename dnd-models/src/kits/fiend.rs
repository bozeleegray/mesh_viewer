//! Parts of the fiends, ghouls and trolls that several of them share: torn bone wings (`bone_devil.py`), licking flames
//! (`flameskull.py`), the troll's foot (`troll.py`), jagged stones (`glabrezu.py`), smoke ribbons
//! (`shadow.py`), tongues of fire (`balor_demon.py`).
use crate::Cfg;
use crate::geom::{M3, UP, V3, frame, interp, linspace, rot, v};
use crate::kits::common::tube_chunks;
use crate::kits::monster::young_dragon::catmull;
use crate::kits::parts::{Panel, membrane, polyline};
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Func, Local, Op, Prim, Sphere, add, smax, sub};

/// Point at t of a cubic Bezier curve (`_cubic`).
pub fn cubic(c: &[V3], t: f64) -> V3 {
    let u = 1.0 - t;
    c[0] * u.powi(3) + c[1] * (3.0 * u.powi(2) * t) + c[2] * (3.0 * u * t * t) + c[3] * t.powi(3)
}

/// Some rotation whose third column is z, for ellipsoids along a direction (`_frame_z`).
pub fn frame_z(z: V3) -> M3 {
    let z = z.unit();
    let hint = if z[2].abs() < 0.9 { v(0.3, 0.1, 1.0) } else { v(1.0, 0.0, 0.0) };
    let x = hint.cross(z).unit();
    M3([x, z.cross(x), z])
}

/// Rotation whose third column is `ax`, the second as close to `hint` as possible (`_frame` of `troll.py`).
pub fn frame_to(ax: V3, hint: V3) -> M3 {
    let z = ax.unit();
    let y = hint - z * hint.dot(z);
    let y = if y.len() > 1e-6 { y.unit() } else { z.cross(v(1.0, 0.0, 0.0)).unit() };
    M3([y.cross(z), y, z])
}

/// Cones from point to point, the radius going evenly from r0 to r1 but not under `min` (`_tube`).
pub fn tube(ops: &mut Vec<Op>, pts: &[V3], r0: f64, r1: f64, k: f64, min: f64) {
    let r = |i: usize| (r0 + (r1 - r0) * i as f64 / (pts.len() - 1) as f64).max(min);
    ops.extend((1..pts.len()).map(|i| add(Cone(pts[i - 1], pts[i], r(i - 1), r(i)), k)));
}

/// Half-raised bony wing on side sx: arm, three finger bones and torn membranes between them. Returns its parts and the
/// (center, radius) of the rents to cut out of it.
pub fn bone_wing(cfg: &Cfg, sx: f64, root: V3, rng: &mut Rng, t_mem: f64, torn: bool) -> (Vec<Op>, Vec<(V3, f64)>) {
    let vv = |x: f64, y: f64, z: f64| root + v(sx * x, y, z);
    let (el, wr) = (vv(5.0, 3.6, 5.0), vv(9.0, 4.4, 10.0));
    let tips = [vv(13.0, 1.6, 13.0), vv(16.0, 4.0, 7.0), vv(15.0, 6.0, 0.5), vv(10.0, 5.4, -5.5)];
    let mut ops = Vec::new();
    tube(&mut ops, &[root, el], 1.1, 0.8, 0.4, 0.3);
    tube(&mut ops, &[el, wr], 0.8, 0.6, 0.2, 0.3);
    ops.push(add(Sphere(el, 0.95), 0.2));
    ops.push(add(Sphere(wr, 0.8), 0.2));
    ops.push(add(Cone(wr, wr + v(sx * 0.6, -1.0, 1.4), 0.5, cfg.r_feature(0.3)), 0.1)); // thumb claw
    let mut lines = Vec::new();
    for &tp in &tips[..3] {
        let mid = (wr + tp) / 2.0 + v(0.0, 0.8, 0.4);
        let pts: Vec<V3> =
            linspace(0.0, 1.0, 9).map(|u| wr * (1.0 - u).powi(2) + mid * (2.0 * (1.0 - u) * u) + tp * (u * u)).collect();
        tube(&mut ops, &pts, 0.5, cfg.r_feature(0.34), 0.08, 0.3);
        ops.push(add(Sphere(pts[3], 0.62), 0.12)); // knuckled finger joints
        ops.push(add(Sphere(pts[6], 0.5), 0.12));
        let tg = (pts[8] - pts[7]).unit();
        ops.push(add(Cone(pts[8], pts[8] + tg * 0.9 + v(0.0, 0.0, -0.5), cfg.r_feature(0.36), cfg.r_feature(0.3)), 0.05)); // hooked claw
        lines.push(pts);
    }
    lines.push(vec![root + v(sx * 0.6, 1.0, -3.0), root + v(sx * 1.6, 2.2, -8.0), tips[3]]);
    let hint = v(0.0, 1.0, 0.0);
    // torn trailing edges: each panel scalloped by a different amount
    for a in 0..3 {
        let scallop = if torn { rng.uniform(0.32, 0.5) * cfg.pick(1.0, 0.75) } else { 0.22 };
        let panel = Panel { t: t_mem, nu: 9, nv: 4, scallop, sag: 0.9, hint, ..Panel::default() };
        ops.extend(membrane(polyline(&lines[a]), polyline(&lines[a + 1]), panel));
    }
    let fore = polyline(&[root, (root + wr) / 2.0 + v(0.0, -0.4, 0.6), wr]);
    let panel = Panel { t: t_mem, nu: 6, nv: 2, sag: 0.2, hint, closed: true, ..Panel::default() };
    ops.extend(membrane(polyline(&[root, el, wr]), fore, panel));
    let mut holes = Vec::new();
    for a in 0..if torn { 3 } else { 0 } {
        let (p, q) = (polyline(&lines[a]), polyline(&lines[a + 1]));
        // rents of varied size, fewer for FDM
        for _ in 0..if cfg.fdm { 1 } else { rng.integers(2, 4) } {
            let (u, w) = (rng.uniform(0.3, 0.8), rng.uniform(0.3, 0.7));
            holes.push((p(u) * (1.0 - w) + q(u) * w, rng.uniform(0.45, 1.25)));
        }
    }
    (ops, holes)
}

/// Licking flame: a thick root sweeping into an S-curve and tapering fast to a sharp tip, with an optional side fork
/// splitting off two-thirds of the way up (`lick`).
#[allow(clippy::too_many_arguments)]
pub fn lick(cfg: &Cfg, ops: &mut Vec<Op>, p0: V3, d0: V3, length: f64, r0: f64, rng: &mut Rng, curl: V3, fork: bool, n: usize) {
    let (d0, cu) = (d0.unit(), curl.unit());
    let cr = d0.cross(cu);
    let side = if cr.len() > 1e-3 { cr.unit() } else { v(1.0, 0.0, 0.0) };
    let wob = rng.uniform(0.15, 0.35) * if rng.unit() < 0.5 { 1.0 } else { -1.0 };
    let ctrl = [
        p0,
        p0 + d0 * length * 0.35 + side * wob * length * 0.5,
        p0 + (d0 * 0.6 + cu * 0.4).unit() * length * 0.7 - side * wob * length * 0.3,
        p0 + (d0 * 0.35 + cu * 0.65).unit() * length,
    ];
    let tip = cfg.r_feature(0.14);
    let pts: Vec<V3> = linspace(0.0, 1.0, n).map(|t| cubic(&ctrl, t)).collect();
    let rs: Vec<f64> = linspace(0.0, 1.0, n).map(|t| tip.max(r0 * (1.0 - t).powf(1.4) + tip * t)).collect();
    for i in 0..n - 1 {
        ops.push(add(Cone(pts[i], pts[i + 1], rs[i], rs[i + 1]), if i > 0 { 0.12 } else { 0.35 }));
    }
    if fork && length > 2.2 {
        let j = (n as f64 * 0.55) as usize;
        let fd = (pts[j + 1] - pts[j] + side * if wob < 0.0 { 0.9 } else { -0.9 }).unit();
        lick(cfg, ops, pts[j], fd, length * 0.4, rs[j] * 0.9, rng, curl, false, 6);
    }
}

/// Splayed three-toed clawed foot (`_foot` of `troll.py`).
pub fn troll_foot(cfg: &Cfg, ops: &mut Vec<Op>, an: V3, fwd: V3, s: f64) {
    let f = v(fwd[0], fwd[1], 0.0).unit();
    let sd = v(-f[1], f[0], 0.0);
    let g = an[2] - 1.5 * s;
    ops.push(add(Ellipsoid(v(an[0], an[1], g + 0.75 * s) + f * 1.1 * s, v(1.1, 2.3, 0.75) * s, M3([sd, f, UP])), 0.6 * s));
    ops.push(add(Sphere(an - f * 0.6 * s + v(0.0, 0.0, -0.5 * s), 0.85 * s), 0.4 * s)); // heel
    for a in [-1.0, 0.0, 1.0] {
        let d = (f + sd * a * 0.45).unit();
        let b = v(an[0], an[1], g + 0.6 * s) + f * 2.2 * s + sd * a * 0.7 * s;
        let k = b + d * 1.4 * s + v(0.0, 0.0, 0.15 * s);
        let t = k + d * s + v(0.0, 0.0, -0.35 * s);
        ops.push(add(Cone(b, k, 0.5 * s, 0.4 * s), 0.25 * s));
        ops.push(add(Sphere(k, 0.42 * s), 0.15 * s));
        ops.push(add(Cone(k, t, 0.38 * s, 0.3 * s), 0.12 * s));
        ops.push(add(Cone(t, t + d * 0.9 * s + v(0.0, 0.0, -0.55 * s), 0.28 * s, cfg.tip(0.14)), 0.06 * s)); // claw
    }
}

/// Edge notches and rust pits for a blade made by `bones::sword` with the same tip, direction and spin
/// (`notch_and_rust_ops` of `undead.py`).
#[allow(clippy::too_many_arguments)]
pub fn notch_and_rust(
    cfg: &Cfg,
    tip: V3,
    direction: V3,
    blade_len: f64,
    seed: u64,
    spin: f64,
    notches: usize,
    pits: usize,
) -> Vec<Op> {
    let (a, b, w) = frame(direction, UP);
    let l = Local { c: tip, r: M3([a, b, w]) * rot(0.0, 0.0, spin), s: 1.0 };
    let t = (cfg.min_feature() / 2.0 + 0.2).max(0.5);
    let mut rng = Rng::new(seed);
    let mut ops = Vec::new();
    for _ in 0..notches {
        let z = rng.uniform(1.8, blade_len - 1.0);
        let sg = rng.choice(&[-1.0, 1.0]);
        ops.push(sub(l.sphere(v(sg * 1.05, 0.0, z), rng.uniform(0.3, 0.4)), 0.04));
    }
    for _ in 0..pits {
        let z = rng.uniform(1.2, blade_len - 0.4);
        let x = rng.uniform(-0.6, 0.6);
        let sg = rng.choice(&[-1.0, 1.0]);
        ops.push(sub(l.sphere(v(x, sg * (t + 0.1), z), rng.uniform(0.17, 0.24)), 0.05));
    }
    ops
}

/// Jagged stone: a convex polyhedron cut by nine random planes, taller than wide, leaning by `lean` degrees about X and Y
/// (`_shard` of `glabrezu.py`). Blunt edges for FDM; sharp ones are under 1 mm thick.
pub fn shard(cfg: &Cfg, c: V3, size: f64, rng: &mut Rng, lean: [f64; 2]) -> impl Prim {
    let mut planes: Vec<(V3, f64)> = (0..9)
        .map(|_| {
            let n = rng.normal3(0.0, 1.0);
            let n = v(n[0], n[1], 0.55 * n[2]).unit();
            (n, size * rng.uniform(0.75, 1.05) * (1.0 + 0.9 * n[2].max(0.0)))
        })
        .collect();
    let r = rot(lean[0], lean[1], rng.uniform(0.0, 360.0));
    planes.iter_mut().for_each(|p| p.0 = r * p.0);
    let (fdm, grow) = (cfg.fdm, cfg.pick(0.0, 0.2));
    let f = move |p: V3| {
        let q = p - c;
        let cut = |d: f64, &(n, o): &(V3, f64)| {
            if fdm { smax(d, n.dot(q) - o, 0.7) } else { d.max(n.dot(q) - o) }
        };
        planes.iter().fold(q[2] - 3.0 * size, cut) - grow
    };
    Func(f, c - V3::splat(3.2 * size), c + V3::splat(3.2 * size))
}

/// Parts built round the origin, scaled by k, turned by m, moved to c and then grown by `grow` mm, so that thin parts
/// stay printable (`_Grown` of `couatl.py`, `_Xform` of `pit_fiend.py`).
pub fn placed(ops: Vec<Op>, k: f64, m: M3, c: V3, grow: f64) -> Vec<Op> {
    ops.into_iter().map(|o| Op { cut: o.cut, prim: Box::new(Placed { p: o.prim, k, m, c, grow }), k: o.k * k }).collect()
}

struct Placed {
    p: Box<dyn Prim>,
    k: f64,
    m: M3,
    c: V3,
    grow: f64,
}

impl Prim for Placed {
    fn bbox(&self) -> (V3, V3) {
        let (lo, hi) = self.p.bbox();
        let mid = self.c + self.m * ((lo + hi) / 2.0) * self.k;
        let e = self.m.extent((hi - lo) / 2.0) * self.k + V3::splat(self.grow);
        (mid - e, mid + e)
    }
    fn at(&self, p: V3) -> f64 {
        self.p.at(self.m.inv(p - self.c) / self.k) * self.k - self.grow
    }
    fn pad(&self) -> f64 {
        self.p.pad() * self.k + self.grow
    }
}

/// A flat smoke ribbon peeling off at p0: it drifts along d, then rolls up at its tip like a
/// scroll (turning about the axis across d and up). Built as a chain of flattened ellipsoids,
/// wide across the curl axis, a printable sheet thick.
#[allow(clippy::too_many_arguments)]
pub fn ribbon(cfg: &Cfg, f: &mut Field, p0: V3, d: V3, up: V3, ll: f64, sign: f64, w0: f64, n: usize, curl: f64, twist: f64) {
    let (d, up) = (d.unit(), up.unit());
    let ax = (d.cross(up) + V3::splat(1e-06)).unit();
    let th = cfg.pick(0.34, 0.76);
    let wmin = cfg.pick(0.34, 0.76);
    let (mut head, mut p) = (d, p0);
    let ds = ll / n as f64;
    for i in 0..n {
        let t = i as f64 / (n as f64 - 1.0);
        let a = sign * ds * curl * (0.2 + 3.2 * t.powi(2)); // curvature rises toward the tip
        let (c, sn) = (a.cos(), a.sin());
        head = (head * c + ax.cross(head) * sn + ax * ax.dot(head) * (1.0 - c)).unit();
        let q = p + head * ds;
        let tw = twist * t;
        let wdir = (ax * tw.cos() + head.cross(ax) * tw.sin()).unit();
        let ndir = head.cross(wdir).unit();
        let mm = M3([wdir, ndir, head]);
        let w = wmin.max(w0 * (1.0 - t).powf(0.5) + 0.32 * t);
        f.add(Ellipsoid((p + q) / 2.0, v(w, th, ds * 0.9 + th), mm), 0.12);
        p = q;
    }
}

/// Tapered tube on a spline; rs are radii at the control points. Returns the spline (`_path` of `balor_demon.py`).
pub fn path(ops: &mut Vec<Op>, pts: &[V3], rs: &[f64], k: f64, n_per: usize) -> Vec<V3> {
    let q = catmull(pts, n_per);
    let knots: Vec<f64> = (0..pts.len()).map(|i| i as f64).collect();
    let r: Vec<f64> = linspace(0.0, pts.len() as f64 - 1.0, q.len()).map(|t| interp(t, &knots, rs)).collect();
    ops.extend(tube_chunks(&q, &r, 10, true).into_iter().map(|c| add(c, k)));
    q
}

/// Belly of a muscle from a to b: half width w, half thickness t, `over` how far it reaches past its ends.
#[allow(clippy::too_many_arguments)]
pub fn muscle(ops: &mut Vec<Op>, a: V3, b: V3, w: f64, t: f64, k: f64, over: f64, up: V3) {
    let (x, y, d) = frame(b - a, up);
    ops.push(add(Ellipsoid((a + b) / 2.0, v(w, t, (b - a).len() / 2.0 * over), M3([x, y, d])), k));
}

/// Goat-jointed leg on a cloven hoof whose sole is at ft (`leg` of `balor_demon.py`).
pub fn goat_leg(ops: &mut Vec<Op>, hip: V3, kn: V3, hk: V3, ft: V3, sg: f64) {
    let up = v(0.0, -1.0, 0.0);
    ops.push(add(Cone(hip, kn, 2.9, 2.0), 0.7));
    muscle(ops, hip + v(sg * 0.9, -0.8, 0.6), kn + (hip - kn) * 0.12, 2.6, 2.9, 0.6, 1.12, up);
    muscle(ops, hip + v(-sg * 0.3, 1.5, -0.2), kn + (hip - kn) * 0.25 + v(0.0, 1.5, 0.0), 2.3, 2.1, 0.6, 1.12, up);
    ops.push(add(Sphere(kn, 2.05), 0.4));
    ops.push(add(Cone(kn, hk, 1.95, 1.4), 0.5));
    muscle(ops, kn + (hk - kn) * 0.05 + v(0.0, 0.7, -0.8), kn + (hk - kn) * 0.72 + v(0.0, 0.2, -0.3), 2.0, 2.0, 0.5, 1.12, up);
    ops.push(add(Sphere(hk, 1.65), 0.4));
    let fet = ft + v(0.0, 0.5, 2.5);
    ops.push(add(Cone(hk, fet, 1.5, 1.45), 0.4));
    ops.push(add(Sphere(fet + v(0.0, -0.1, 0.1), 1.75), 0.35));
}

/// A tongue of fire: swells above the root, then draws out into an S-curved point (`balor_demon.flame`).
pub fn tongue(cfg: &Cfg, ops: &mut Vec<Op>, p: V3, d: V3, len: f64, r: f64, curl: V3, k: f64) {
    let (d, l) = (d.unit(), len);
    let c = curl - d * curl.dot(d);
    let c = if c.len() > 1e-6 { c.unit() } else { c };
    let pts = [
        p - d * 0.4,
        p + d * 0.25 * l + c * 0.10 * l,
        p + d * 0.55 * l + c * 0.12 * l,
        p + d * 0.8 * l - c * 0.02 * l,
        p + d * l - c * 0.16 * l,
    ];
    let q = catmull(&pts, 7);
    let rs = [0.8 * r, r, 0.8 * r, 0.52 * r, cfg.pick(0.34, 0.54)];
    let rs: Vec<f64> = linspace(0.0, 4.0, q.len()).map(|t| interp(t, &[0.0, 1.0, 2.0, 3.0, 4.0], &rs)).collect();
    ops.extend(tube_chunks(&q, &rs, 10, true).into_iter().map(|c| add(c, k)));
}

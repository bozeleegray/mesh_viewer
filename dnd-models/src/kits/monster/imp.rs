//! Parts of `detailed/imp.py` that other figures use.
use crate::Cfg;
use crate::geom::{M3, V3, interp, linspace, v};
use crate::kits::monster::num::arclen;
use crate::kits::monster::sheet::Slab;
use crate::kits::monster::{kobold, membrane};
use crate::kits::place::frame;
use crate::kits::snake::ProfileLimb;
use crate::kits::undead::spline;
use crate::sdf::{Cone, Ellipsoid, Func, Op, Prim, Sphere, Tube, add};
use std::f64::consts::PI;

pub fn perp(d: V3, e: V3) -> V3 {
    (d - e * d.dot(e)).unit()
}

pub fn rot_axis(d: V3, ax: V3, deg: f64) -> V3 {
    let t = deg.to_radians();
    d * t.cos() + ax.cross(d) * t.sin() + ax * (ax.dot(d) * (1.0 - t.cos()))
}

pub fn bump(u: f64, c: f64, w: f64) -> f64 {
    (-((u - c) / w).powi(2)).exp()
}

/// Seamless tapered tube along a spline through ctrl; r(u) is the radius at the part u of its length. Returns its points too.
pub fn rtube(ctrl: &[V3], r: impl Fn(f64) -> f64, n_per: usize) -> (Tube, Vec<V3>) {
    let q = spline(ctrl, n_per);
    let l = arclen(&q);
    (Tube::new(&q, &l.iter().map(|x| r(x / l[l.len() - 1])).collect::<Vec<_>>(), false), q)
}

/// Limb from a to b with an elliptical section and rounded ends. prof rows: (t from a to b, half width, half depth, shift
/// toward `front`).
pub fn limb(a: V3, b: V3, front: V3, prof: &[[f64; 4]], rmin: f64) -> impl Prim {
    let l = (b - a).len();
    let e = (b - a) / l;
    let fr = perp(front, e);
    let sd = e.cross(fr);
    let size = kobold::catmull(&prof.iter().map(|r| v(r[0], r[1], r[2])).collect::<Vec<_>>(), 6);
    let shift = kobold::catmull(&prof.iter().map(|r| v(r[0], r[3], 0.0)).collect::<Vec<_>>(), 6);
    let col = |rows: &[V3], i: usize, lo: f64| rows.iter().map(|r| r[i].max(lo)).collect::<Vec<_>>();
    let ts = col(&size, 0, f64::NEG_INFINITY);
    let (ww, dd, oo) = (col(&size, 1, rmin), col(&size, 2, rmin), col(&shift, 1, f64::NEG_INFINITY));
    let m = ww.iter().copied().chain(dd.iter().zip(&oo).map(|(d, o)| d + o.abs())).fold(0.0, f64::max) + 0.1;
    let f = move |p: V3| {
        let q = p - a;
        let s = q.dot(e);
        let t = (s / l).clamp(0.0, 1.0);
        let (w, d, o) = (interp(t, &ts, &ww), interp(t, &ts, &dd), interp(t, &ts, &oo));
        let past = s - s.clamp(0.0, l);
        let r = w.min(d);
        (((q.dot(sd) / w).powi(2) + ((q.dot(fr) - o) / d).powi(2) + (past / r).powi(2)).sqrt() - 1.0) * r
    };
    Func(f, a.min(b) - V3::splat(m), a.max(b) + V3::splat(m))
}

/// Hooked claw from p along d, turning about ax by `curl` degrees over its length.
#[allow(clippy::too_many_arguments)]
pub fn claw(cfg: &Cfg, p: V3, d: V3, ax: V3, r0: f64, len: f64, curl: f64) -> Op {
    let (mut pts, mut d) = (vec![p], d.unit());
    for i in 0..5 {
        d = rot_axis(d, ax, curl / 5.0 * (0.6 + 0.2 * i as f64)).unit();
        pts.push(pts[i] + d * (len / 5.0));
    }
    let tip = cfg.pick(0.13, 0.5);
    let rs: Vec<f64> = (0..6).map(|i| r0 + (tip - r0) * (i as f64 / 5.0).powf(2.8)).collect();
    add(Tube::new(&pts, &rs, false), 0.04)
}

/// Skin between the edges a and b (u -> point, together at u = 0), as rounded slabs `t` thick. scallop: how far the free
/// edge (u = 1) is cut in at its middle; sag: billow along the normal, toward `hint`; closed: the edges meet at u = 1 too.
pub struct Panel<A, B> {
    a: A,
    b: B,
    t: f64,
    scallop: f64,
    sag: f64,
    closed: bool,
    up: V3,
}

impl<A: Fn(f64) -> V3, B: Fn(f64) -> V3> Panel<A, B> {
    pub fn new(a: A, b: B, t: f64, scallop: f64, sag: f64, hint: V3, closed: bool) -> Self {
        let n = (a(0.6) - a(0.0)).cross(b(0.6) - a(0.0));
        let n = if n.len() > 1e-9 { n.unit() } else { v(0.0, 0.0, 1.0) };
        Panel { a, b, t, scallop, sag, closed, up: if n.dot(hint) < 0.0 { -n } else { n } }
    }
    fn point(&self, s: f64, w: f64) -> V3 {
        let arch = (PI * w).sin().max(0.0);
        let u = (1.0 - self.scallop * arch.powf(0.75)) * s;
        let prof = if self.closed { (PI * u).sin() } else { (0.5 * PI * (u * 1.3).min(1.0)).sin() };
        (self.a)(u) * (1.0 - w) + (self.b)(u) * w + self.up * (self.sag * arch * prof)
    }
    fn normal(&self, s: f64, w: f64) -> V3 {
        let e = 0.02;
        let du = self.point((s + e).min(1.0), w) - self.point((s - e).max(0.0), w);
        let dw = self.point(s, (w + e).min(1.0)) - self.point(s, (w - e).max(0.0));
        let n = du.cross(dw);
        if n.len() < 1e-9 {
            return self.up;
        }
        n.unit() * if n.dot(self.up) >= 0.0 { 1.0 } else { -1.0 }
    }
    /// The slabs, `n` = (rows, columns), with the usual rim along the free edge if it is open.
    pub fn ops(&self, cfg: &Cfg, n: (usize, usize)) -> Vec<Op> {
        self.ops_hem(n, self.t * 0.5 + cfg.pick(0.08, 0.05))
    }
    /// The slabs, `n` = (rows, columns), and a rim of radius `hem` along the free edge if it is open.
    pub fn ops_hem(&self, n: (usize, usize), hem: f64) -> Vec<Op> {
        let q = |i: usize, j: usize| self.point(i as f64 / n.0 as f64, j as f64 / n.1 as f64);
        let mut ops = Vec::new();
        for i in 0..n.0 {
            for j in 0..n.1 {
                for [a, b, c] in [[q(i, j), q(i + 1, j), q(i + 1, j + 1)], [q(i, j), q(i + 1, j + 1), q(i, j + 1)]] {
                    if (b - a).cross(c - a).len() > 1e-4 {
                        ops.push(add(Slab(a, b, c, self.t), 0.04));
                    }
                }
            }
        }
        if !self.closed {
            let pts: Vec<V3> = linspace(0.0, 1.0, 3 * n.1 + 1).map(|w| self.point(1.0, w)).collect();
            ops.push(add(Tube::new(&pts, &vec![hem; pts.len()], false), 0.05));
        }
        ops
    }
    /// Raised line on one face along path(x) -> (s, w), fading out at both ends. prot: its height, r: its radius.
    pub fn ridge(&self, path: impl Fn(f64) -> (f64, f64), side: f64, prot: f64, r: f64) -> Op {
        let pts: Vec<V3> = linspace(0.0, 1.0, 10)
            .map(|x| {
                let (s, w) = path(x);
                let off = self.t * 0.5 + prot * (PI * x).sin().max(0.0).powf(0.6) - r;
                self.point(s, w) + self.normal(s, w) * (side * off)
            })
            .collect();
        add(Tube::new(&pts, &vec![r; pts.len()], false), 0.06)
    }
}

/// Cylinder of radius r centred at c along unit axis a, half length hl, edges rounded by rr.
pub struct Cyl {
    c: V3,
    a: V3,
    r: f64,
    hl: f64,
    rr: f64,
}

impl Cyl {
    pub fn new(c: V3, a: V3, r: f64, hl: f64, rr: f64) -> Cyl {
        Cyl { c, a: a.unit(), r, hl, rr }
    }
}

impl Prim for Cyl {
    fn bbox(&self) -> (V3, V3) {
        let m = V3::splat(self.r + self.hl);
        (self.c - m, self.c + m)
    }
    fn at(&self, p: V3) -> f64 {
        let d = p - self.c;
        let t = d.dot(self.a);
        let rad = (d.dot(d) - t * t).max(0.0).sqrt();
        let (q0, q1) = (rad - self.r + self.rr, t.abs() - self.hl + self.rr);
        q0.max(0.0).hypot(q1.max(0.0)) + q0.max(q1).min(0.0) - self.rr
    }
}

/// One bat wing (sx = +1 left, -1 right) from shoulder sh, built as a hand. Returns (bone ops,
/// membrane ops).
pub fn wing(cfg: &Cfg, sx: f64, sh: V3, hip_anchor: V3) -> (Vec<Op>, Vec<Op>) {
    let z = |x: f64, y: f64, zz: f64| sh + v(sx * x, y, zz);
    let (el, wr) = (z(2.2, 1.9, 2.3), z(4.0, 1.5, 4.7));
    let tips = vec![z(5.7, -0.7, 8.2), z(7.8, 1.2, 7.2), z(8.5, 3.5, 4.6), z(6.9, 5.0, 1.1)];
    let bends = vec![v(sx * 0.1, 0.35, 0.25), v(sx * 0.2, 0.45, 0.1), v(sx * 0.1, 0.45, -0.1), v(sx * 0.0, 0.35, -0.25)];
    let t_mem = cfg.pick(0.72, 1.1);
    let bend = (el - (sh + wr) * 0.5).unit(); // the outside of the elbow
    let hint = v(0.0, 1.0, 0.2);
    let mut bones = Vec::new();
    // humerus: a muscled upper arm from the shoulder, wasting to the elbow
    let hum_front = ((el - sh).cross(v(0.0, 1.0, 0.0)) * sx + v(0.0, -0.3, 0.5)).unit();
    bones.push(add(
        limb(
            sh,
            el,
            hum_front,
            &[[0.0, 0.72, 0.7, 0.0], [0.3, 0.6, 0.62, 0.06], [0.75, 0.42, 0.44, 0.02], [1.0, 0.46, 0.42, -0.02]],
            cfg.pick(0.4, 0.6),
        ),
        0.3,
    ));
    // forearm (radius): long, bowed toward the leading edge, swelling at the elbow, slim to the wrist
    let lead = v(0.0, -1.0, 0.35).unit();
    let (fa, _) = rtube(
        &[el, (el + wr) / 2.0 + lead * 0.25, wr],
        |u: f64| cfg.pick(0.48, 0.62) * (1.0 - 0.25 * u) + 0.1 * bump(u, 0.0, 0.18),
        6,
    );
    bones.push(add(fa, 0.12));
    bones.push(add(Ellipsoid(el + bend * 0.22, v(0.36, 0.36, 0.4), frame((wr - sh).unit(), bend)), 0.12)); // olecranon
    bones.push(add(Ellipsoid(wr, v(0.55, 0.5, 0.5), frame((wr - el).unit(), v(0.0, 0.0, 1.0))), 0.1)); // wrist knob

    // thumb: metacarpal and phalanx on the leading edge, ending in a big hooked claw
    let th1 = wr + v(sx * 0.15, -0.55, 0.42);
    let th2 = th1 + v(sx * 0.05, -0.38, 0.12);
    let rt = cfg.pick(0.34, 0.52);
    bones.push(add(Tube::new(&[wr, th1, th2], &[rt * 1.15, rt * 1.05, rt], false), 0.06));
    bones.push(add(Sphere(th1, rt * 1.18), 0.04));
    let tcl = v(0.0, -0.6, -0.8).unit();
    bones.push(claw(cfg, th2, (th2 - th1).unit(), (th2 - th1).unit().cross(tcl).unit(), rt * 0.95, 0.75, 80.0));
    // digits 2-5: metacarpal and two phalanges, tapering, with knuckle swellings, a hooked talon at the end
    let mut digits = Vec::new();
    let r0 = cfg.pick(0.47, 0.64);
    let r1 = cfg.pick(0.36, 0.56);
    for (i, (tp, bd)) in tips.iter().copied().zip(bends.iter().copied()).enumerate() {
        let k1 = wr + (tp - wr) * 0.42 + bd * 0.95;
        let k2 = wr + (tp - wr) * 0.74 + bd * 0.62;
        let ctrl = vec![wr, k1, k2, tp];
        let rr0 = r0 - 0.025 * i as f64;
        let rfun = |u: f64| {
            let base = rr0 + (r1 - rr0) * u;
            base * (1.0 + 0.16 * bump(u, 0.43, 0.045) + 0.13 * bump(u, 0.75, 0.04)
                - 0.05 * bump(u, 0.6, 0.08)
                - 0.05 * bump(u, 0.88, 0.05))
        };
        let (tb, q) = rtube(&ctrl, rfun, 5);
        bones.push(add(tb, 0.05));
        let dend = (q[q.len() - 1] - q[q.len() - 3]).unit();
        let hook = perp(v(0.0, 1.0, -0.3), dend);
        bones.push(claw(cfg, q[q.len() - 1], dend, dend.cross(hook).unit(), r1 * 0.95, 0.6, 55.0));
        digits.push(membrane::polyline(&q));
    }
    let mut mem = Vec::new();
    let pro = Panel::new(
        membrane::polyline(&[sh, wr]),
        membrane::polyline(&[sh, el + (wr - el) * 0.2, wr]),
        t_mem,
        0.0,
        0.2,
        hint,
        true,
    );
    let hem = t_mem * 0.5 + cfg.pick(0.08, 0.05);
    mem.extend(pro.ops_hem((6, 2), 0.0));
    let mut hand = Vec::new();
    for (i, w) in digits.windows(2).enumerate() {
        let p = Panel::new(&w[0], &w[1], t_mem, 0.2 + 0.06 * i as f64, 0.42, hint, false);
        mem.extend(p.ops_hem((11, 5), hem));
        hand.push(p);
    }
    let flank = z(0.5, 0.9, -2.2);
    let arm = [vec![sh, el, wr], linspace(0.1, 1.0, 6).map(|u| digits[digits.len() - 1](u)).collect::<Vec<_>>()].concat();
    let plag = Panel::new(membrane::polyline(&arm), membrane::polyline(&[sh, flank, hip_anchor]), t_mem, 0.18, 0.55, hint, false);
    mem.extend(plag.ops_hem((14, 6), hem));
    if !cfg.fdm {
        // tension ridges radiating from the wrist, on alternating faces
        for p in &hand {
            for (kk, vv) in [0.35, 0.68].into_iter().enumerate() {
                mem.push(p.ridge(|x| (0.1 + 0.62 * x, vv + 0.05 * x), if kk == 0 { 1.0 } else { -1.0 }, 0.12, 0.19));
            }
        }
        for vv in [0.3, 0.6] {
            mem.push(plag.ridge(|x| (0.25 + 0.5 * x, vv), 1.0, 0.12, 0.19));
        }
    }
    (bones, mem)
}

/// Finger or toe: waisted phalanges with swollen knuckles, curling about curl_ax by `curl` degrees per joint, ending in a
/// hooked claw (its length and its own curl).
#[allow(clippy::too_many_arguments)]
pub fn digit(
    cfg: &Cfg,
    ops: &mut Vec<Op>,
    base: V3,
    d: V3,
    curl_ax: V3,
    lens: &[f64],
    r: f64,
    curl: f64,
    nail: (f64, f64),
    dorsal: Option<V3>,
) {
    let (mut p, mut d, ax) = (base, d.unit(), curl_ax.unit());
    let rmin = cfg.pick(0.29, 0.5);
    let mut rr = r;
    for (i, &l) in lens.iter().enumerate() {
        let q = p + d * l;
        rr = r * (1.0 - 0.1 * i as f64);
        let prof = [(0.0, rr * 1.16, rr * 1.12, 0.02), (0.5, rr * 0.88, rr * 0.84, 0.0), (1.0, rr * 1.04, rr, 0.01)];
        ops.push(add(ProfileLimb::with_min(rmin, p, q, perp(dorsal.unwrap_or(ax.cross(d)), d), &prof), 0.06));
        p = q;
        d = rot_axis(d, ax, curl).unit();
    }
    ops.push(claw(cfg, p, d, ax, (rr * 0.85).max(rmin + 0.02), nail.0, nail.1));
}

/// Digitigrade foot from the hock to the ball: a ridged metatarsus, a pad, three knuckled toes along `fwd` with their claws
/// hooked over the ground at height `ground`, and a dewclaw. toe: radius of the toes.
pub fn foot(cfg: &Cfg, ops: &mut Vec<Op>, hock: V3, ball: V3, fwd: V3, ground: f64, toe: f64) {
    let f = v(fwd[0], fwd[1], 0.0).unit();
    let (sd, up) = (v(-f[1], f[0], 0.0), v(0.0, 0.0, 1.0));
    let ax = (ball - hock).unit();
    let top = perp(up * 0.4 - f, ax); // front of the metatarsus
    let prof = [[0.0, 0.4, 0.38, -0.03], [0.4, 0.34, 0.3, 0.0], [0.85, 0.44, 0.3, 0.0], [1.0, 0.5, 0.32, 0.0]];
    ops.push(add(limb(hock, ball, top, &prof, cfg.pick(0.28, 0.5)), 0.18));
    ops.push(add(Ellipsoid(ball - up * 0.02 - f * 0.05, v(0.6, 0.62, 0.36), M3([sd, f, up])), 0.18));
    let tr = cfg.pick(0.1, 0.42);
    for a in [-1.0_f64, 0.0, 1.0] {
        let d = (rot_axis(f, up, a * 24.0) + up * 0.02).unit();
        let mut st = ball + d * 0.3 + sd * a * 0.12;
        st[2] = st[2].max(ground + toe * 0.95);
        ops.push(add(Cone(hock + top * 0.28 + sd * a * 0.06, st + up * toe * 0.7, tr, tr), 0.1)); // extensor tendon
        let n0 = 0.55 - 0.08 * a.abs();
        digit(cfg, ops, st, d, up.cross(d), &[n0, n0 * 0.72], toe, 12.0, (0.55, 70.0), Some(up));
    }
    let dc = ball + (hock - ball) * 0.38 - top * 0.25;
    let d = (-f * 0.3 - up - top * 0.4).unit();
    digit(cfg, ops, dc, d, sd, &[0.28], cfg.r_feature(0.27), 0.0, (0.38, 50.0), Some(sd.cross(d)));
}

//! Wizards in robes: the falling robe, bell sleeves, mantle, book and staff crystal of `detailed/wizard_mentor.py`.
use crate::Cfg;
use crate::geom::{M3, UP, V3, basis, linspace, modulo, v};
use crate::kits::common::{Local, arange};
use crate::kits::place::Union;
use crate::kits::pose::Joints;
use crate::kits::{biped, pose};
use crate::sdf::{Cone, Cuboid, Field, Func, Op, Prim, Sphere, bounds};
use std::f64::consts::PI;

/// Hexagonal prism of apothem a along axis m.0[2] through c, from -h.0 to h.1, closed by six-sided pyramids.
pub struct Crystal {
    c: V3,
    m: M3,
    a: f64,
    h: (f64, f64),
    tilt: (f64, f64),
    spin: f64,
}

impl Crystal {
    /// `alpha`: angle of the facets of the points; `spin`: turn round the axis (degrees).
    pub fn new(c: V3, axis: V3, a: f64, h: (f64, f64), alpha: f64, spin: f64) -> Crystal {
        let (sa, ca) = alpha.to_radians().sin_cos();
        Crystal { c, m: basis(axis, v(0.3, 0.2, 0.9)), a, h, tilt: (ca, sa), spin: spin.to_radians() }
    }
}

impl Prim for Crystal {
    fn bbox(&self) -> (V3, V3) {
        let e = V3::splat(self.h.0.max(self.h.1) + self.a * 2.0 + 0.2);
        (self.c - e, self.c + e)
    }
    fn at(&self, p: V3) -> f64 {
        let V3([x, y, z]) = self.m.inv(p - self.c);
        let (ca, sa) = self.tilt;
        let side = |i: usize| {
            let (s, c) = (self.spin + i as f64 * PI / 3.0).sin_cos();
            let out = x * c + y * s;
            (out - self.a).max((out - self.a) * ca + (z - self.h.1).max(-z - self.h.0) * sa)
        };
        (0..6).map(side).fold(f64::MIN, f64::max)
    }
}

/// Long robe round the vertical axis through c: radii r at z_top, growing by `flare` per mm downward, with a fuller back,
/// irregular folds that widen toward the floor, gathers under the belt, and a beaded hem that pools on the floor and is
/// lifted over the feet at the front.
#[derive(Clone)]
pub struct Robe {
    pub c: V3,
    pub r: (f64, f64),
    pub z_top: f64,
    pub ground: f64,
    pub flare: f64,
    /// Angle, width, depth and how far down it starts.
    pub folds: Vec<[f64; 4]>,
    pub pool: f64,
    pub lift: f64,
    pub back: f64,
    pub gather: f64,
}

impl Prim for Robe {
    fn bbox(&self) -> (V3, V3) {
        let r = self.r.0.max(self.r.1) + self.flare * (self.z_top - self.ground) + self.pool + self.back + 1.5;
        (v(self.c[0] - r, self.c[1] - r, self.ground - 0.2), v(self.c[0] + r, self.c[1] + r, self.z_top + 0.2))
    }
    fn at(&self, p: V3) -> f64 {
        let (x, y, z) = (p[0] - self.c[0], p[1] - self.c[1], p[2]);
        let th = x.atan2(-y); // 0 at the front
        let depth = (self.z_top - z).max(0.0);
        let frac = (depth / (self.z_top - self.ground)).clamp(0.0, 1.0);
        let mut rc = 1.0 / (th.sin() / self.r.0).hypot(th.cos() / self.r.1) + self.flare * depth;
        rc += self.back * (-th.cos()).clamp(0.0, 1.0).powi(2) * frac;
        for [t0, w, a, d0] in &self.folds {
            let dth = modulo(th - t0 + PI, 2.0 * PI) - PI;
            rc += a * ((depth - d0) / 4.0).clamp(0.0, 1.0) * (-(dth / (w * (0.55 + 0.7 * frac))).powi(2)).exp();
        }
        rc += self.gather * (17.0 * th + 0.4).sin() * (-depth / 1.6).exp();
        let front = (-(th / 0.62).powi(2)).exp();
        let spread = 1.0 + 0.35 * (3.0 * th + 0.7).sin() + 0.2 * (5.0 * th + 2.0).sin();
        rc += self.pool * spread * (1.0 - 0.85 * front) * (1.0 - (z - self.ground) / 1.7).clamp(0.0, 1.0).powi(2);
        let hem = self.ground + self.lift * front;
        let r = x.hypot(y);
        let bead = (r - rc + 0.08).hypot(z - hem - 0.34) - 0.36;
        ((r - rc) * 0.78).max(hem - z).max(z - self.z_top).min(bead.max(z - self.z_top))
    }
}

/// `pose::torso` without the balls of the shoulders, which a mantle and the caps of the sleeves shape.
pub fn torso(jt: &Joints, belly: f64, chest: f64) -> Vec<Op> {
    let ball = |o: &Op| {
        let (lo, hi) = o.prim.bbox();
        [-1.0, 1.0].into_iter().any(|sx| ((lo + hi) / 2.0 - jt.sh[sx]).len() < 1e-6)
    };
    pose::torso(jt, belly, chest).into_iter().filter(|o| !ball(o)).collect()
}

/// Sleeve segment from a to b: a round tube (radius ra -> rb) whose underside hangs down by da -> db
/// (a 2D capsule in each cross-section stretched along the downward direction), flat-capped
/// ext0 / ext1 beyond the ends. Returns (prim, gravity dir, side dir).
fn sleeve_prim(a: V3, b: V3, ra: f64, rb: f64, da: f64, db: f64, ext0: f64, ext1: f64, pw: f64) -> (impl Prim, V3, V3) {
    let ll = (b - a).len();
    let ax = (b - a) / ll;
    let g = -UP - ax * (-UP).dot(ax);
    let g = if g.len() > 0.001 { g.unit() } else { ax.cross(v(1.0, 0.0, 0.0)).unit() };
    let vd = ax.cross(g);
    let fn_ = move |p: V3| {
        let (dx, dy, dz) = (p[0] - a[0], p[1] - a[1], p[2] - a[2]);
        let sp = dx * ax[0] + dy * ax[1] + dz * ax[2];
        let t = (sp / ll).clamp(0.0, 1.0);
        let qu = dx * g[0] + dy * g[1] + dz * g[2];
        let qv = dx * vd[0] + dy * vd[1] + dz * vd[2];
        let r = ra + (rb - ra) * t;
        let dr = da + (db - da) * t.powf(pw);
        let uu = qu - qu.max(0.0).min(dr);
        let d2 = (uu * uu + qv * qv).sqrt() - r;
        let al = (-sp - ext0).max(sp - ll - ext1);
        (d2.max(0.0).powi(2) + al.max(0.0).powi(2)).sqrt() + d2.max(al).min(0.0)
    };
    let e = ra.max(rb) + ext0.max(ext1) + 0.3;
    let (lo, hi) = bounds([(a, b), (a + g * da, b + g * db), (b, a), (b + g * db, a + g * da)]);
    (Func(fn_, lo - V3::splat(e), hi + V3::splat(e)), g, vd)
}

/// Book centred at c: local x toward the fore-edge, local y across the boards, z up the spine.
pub fn book(cfg: &Cfg, f: &mut Field, c: V3, rr: M3) {
    let ll = Local { c: c, r: rr, s: 1.0 };
    let ov = cfg.pick(0.18, 0.05);
    let bt = cfg.pick(0.2, 0.32);
    f.add(ll.cuboid(v(0.1 - ov / 2.0, 0.0, 0.0), v(2.0 - ov / 2.0, 0.55, 1.6 - ov), 0.1, M3::ID), 0.0); // page block
    for sg in [-1.0, 1.0] {
        f.add(ll.cuboid(v(0.1, sg * (0.55 + bt), 0.0), v(2.05, bt, 1.62), 0.13, M3::ID), 0.05); // boards
    }
    f.add(ll.cone(v(-1.9, 0.0, -1.6), v(-1.9, 0.0, 1.6), 0.88, 0.88), 0.15); // rounded spine
    for z in [-0.9, 0.0, 0.9] {
        f.add(ll.cone(v(-1.9, 0.0, z - 0.13), v(-1.9, 0.0, z + 0.13), 1.0, 1.0), 0.05); // raised bands
    }
    for y in [-0.36, -0.12, 0.12, 0.36] {
        // page lines
        f.sub(ll.cone(v(1.95, y, -1.35), v(1.95, y, 1.35), 0.05, 0.05), 0.02);
        f.sub(ll.cone(v(-1.4, y, 1.6), v(1.8, y, 1.6), 0.05, 0.05), 0.02);
    }
    for sz in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            f.add(ll.cuboid(v(1.72, sy * (0.55 + bt * 2.0), 1.3 * sz), v(0.36, 0.14, 0.36), 0.1, M3::ID), 0.06); // corner caps
        }
    }
    // cover boss and an engraved border on the outer board
    let yo = 0.55 + 2.0 * bt;
    f.add(ll.ell(v(0.15, yo, 0.0), v(0.55, 0.2, 0.55), M3::ID), 0.06);
    f.sub(ll.ell(v(0.15, yo + 0.2, 0.0), v(0.22, 0.1, 0.22), M3::ID), 0.03);
    let cr = [[-1.35, -1.25], [1.65, -1.25], [1.65, 1.25], [-1.35, 1.25]];
    for ([x0, z0], [x1, z1]) in cr.into_iter().zip(cr.into_iter().cycle().skip(1)) {
        f.sub(ll.cone(v(x0, yo, z0), v(x1, yo, z1), cfg.pick(0.06, 0.1), cfg.pick(0.06, 0.1)), 0.02);
    }
    f.add(ll.cuboid(v(2.05, 0.0, 0.0), v(0.32, 1.0, 0.34), 0.1, M3::ID), 0.08); // clasp across the fore-edge
    f.add(ll.sphere(v(2.3, 0.0, 0.0), cfg.r_feature(0.22)), 0.03);
    // bookmark ribbons hanging from the bottom edge
    let (w, t) = (cfg.fdm_min(0.62, 1.05), cfg.pick(0.62, 0.75));
    for (x, sway, ln) in [(-0.6, 0.25, 3.0), (0.2, -0.2, 2.5), (0.9, 0.35, 3.4)] {
        let pts = vec![
            ll.p(v(x, 0.0, -1.4)),
            ll.p(v(x + 0.15 * sway, 0.12, -2.5)),
            ll.p(v(x + 0.5 * sway, 0.2, -1.6 - ln * 0.65)),
            ll.p(v(x + 0.75 * sway, 0.1, -1.6 - ln)),
        ];
        for (a, b) in pts.windows(2).map(|w| (w[0], w[1])) {
            let mm = basis(b - a, rr * v(0.0, 1.0, 0.0));
            f.add(Cuboid(a + (b - a) * 0.5, v(w / 2.0, t / 2.0, (b - a).len() / 2.0 + 0.12), 0.1, mm), 0.08);
        }
        let (e, d) = (pts[pts.len() - 1], (pts[pts.len() - 1] - pts[pts.len() - 2]).unit());
        let mm = basis(d, rr * v(0.0, 1.0, 0.0));
        for sg in [-1.0, 1.0] {
            // swallow-tail end
            f.add(Cuboid(e + d * 0.3 + mm.0[0] * sg * w * 0.25, v(w * 0.22, t / 2.0, 0.35), 0.08, mm), 0.04);
        }
    }
}

/// Bell sleeves with hanging drapes, hollow mouths, rolled stitched hems and drape folds.
pub fn sleeves(cfg: &Cfg, f: &mut Field, jt: &Joints) -> [[V3; 3]; 2] {
    let s = jt.s;
    let wall = cfg.pick(0.85, 1.25);
    [-1.0, 1.0].map(|sx: f64| {
        let (sh, el, wr) = (jt.sh[sx], jt.elbow[sx], jt.wrist[sx]);
        let ax = (wr - el).unit();
        let cuff = wr + ax * 0.45;
        let drop = (if sx < 0.0 { 2.6 } else { 2.0 }) * s;
        let (r0, r1) = (1.22 * s, 2.0 * s);
        let (upper, _, _) = sleeve_prim(sh + UP * 0.1, el, 1.12 * s, 1.32 * s, 0.0, 0.45 * s, 0.0, 0.3, 1.3);
        let (fore, g, vd) = sleeve_prim(el - ax * 0.3, cuff, r0, r1, 0.45 * s, drop, 0.0, 0.0, 1.3);
        f.add(Union(vec![Box::new(upper), Box::new(Sphere(el, 1.3 * s)), Box::new(fore)], 0.5), 0.45);
        // drape folds running diagonally down both faces of the hanging part
        let lf = (cuff - (el - ax * 0.3)).len();
        let a0 = el - ax * 0.3;
        for sg in [-1.0, 1.0] {
            for (t0, t1, u1) in [(0.15, 0.7, 0.9), (0.35, 0.88, 0.95), (0.55, 0.97, 0.7)] {
                let mut pts = Vec::new();
                for t in linspace(t0, t1, 6) {
                    let r = r0 + (r1 - r0) * t;
                    let dr = 0.45 * s + (drop - 0.45 * s) * t.powf(1.3);
                    let uf = u1 * (t - t0) / (t1 - t0);
                    pts.push(a0 + ax * lf * t + g * dr * uf + vd * sg * r * 1.0);
                }
                let rr = (0..6).map(|i| 0.08 + 0.07 * (i as f64 / 5.0)).collect::<Vec<_>>();
                biped::tube(f, &pts, &cfg.choose(rr, vec![0.14; 6]), 0.1, true);
            }
        }
        // hollow mouth
        let (hollow, _, _) = sleeve_prim(
            el + (cuff - el) * 0.5,
            cuff,
            r0 + (r1 - r0) * 0.5 - wall,
            r1 - wall,
            0.45 * s + (drop - 0.45 * s) * 0.5_f64.powf(1.3) - wall * 0.8,
            drop - wall * 1.0,
            0.0,
            2.0,
            1.3,
        );
        f.sub(hollow, 0.15);
        // rolled hem round the mouth (stadium outline), stitches behind it
        let mut loop_ = Vec::new();
        let n = 26;
        for i in 0..n {
            let a = 2.0 * PI * i as f64 / n as f64;
            let (ca, sa) = (a.cos(), a.sin());
            loop_.push((ca * (r1 - 0.1) + (if ca > 0.0 { drop } else { 0.0 }), sa * (r1 - 0.1)));
        }
        // insert straight sides
        let mut ring = Vec::new();
        for i in 0..n {
            let (u0, v0) = loop_[i];
            let (u11, v1) = loop_[(i + 1) % n];
            ring.push(cuff - ax * 0.15 + g * u0 + vd * v0);
            if (u11 - u0).abs() > 0.6 * drop {
                for t in [0.25, 0.5, 0.75] {
                    ring.push(cuff - ax * 0.15 + g * (u0 + (u11 - u0) * t) + vd * (v0 + (v1 - v0) * t));
                }
            }
        }
        for (aa, b) in ring.iter().copied().zip(ring.iter().copied().cycle().skip(1)) {
            f.add(Cone(aa, b, cfg.r_feature(cfg.pick(0.3, 0.5)), cfg.r_feature(cfg.pick(0.3, 0.5))), 0.12);
        }
        if !cfg.fdm {
            for (aa, b) in ring.iter().copied().zip(ring.iter().copied().cycle().skip(1)) {
                for t in [0.0, 0.5] {
                    let q = aa + (b - aa) * t - ax * 0.55;
                    let o = q - cuff;
                    let o = o - ax * o.dot(ax);
                    f.sub(Sphere(q + o.unit() * 0.12, 0.085), 0.02);
                }
            }
        }
        [cuff, ax, g]
    })
}

/// Rolled and stitched hem, drape grooves and hood folds of a mantle; pc places points in the frame of the chest.
pub fn mantle_details(cfg: &Cfg, f: &mut Field, jt: &Joints, pc: impl Fn(V3) -> V3, up: V3, fwd: V3) {
    let s = jt.s;
    let hc = pc(v(0.0, 2.95, 1.75));
    let nrm = (up - fwd * 0.42).unit();
    let c0 = pc(v(0.0, 0.2, 0.1)) + nrm * 0.35;
    let hem = pose::surface_ring(f, c0, nrm, -fwd, 60, 0.0, 8.0, None);
    let hem = hem
        .iter()
        .copied()
        .filter(|&q| (q - c0).dot(fwd) < 2.2 * s || (q - c0).dot(up.cross(fwd)).abs() > 1.2 * s)
        .collect::<Vec<_>>();
    for (aa, bb) in hem.iter().copied().zip(hem.iter().copied().cycle().skip(1)) {
        if (bb - aa).len() < 1.0 {
            f.add(Cone(aa, bb, cfg.r_feature(cfg.pick(0.3, 0.5)), cfg.r_feature(cfg.pick(0.3, 0.5))), 0.12);
        }
    }
    // drape grooves radiating down from the neck
    for a in arange(-150.0, -30.0, 16.0).chain(arange(30.0, 151.0, 16.0)).map(f64::to_radians) {
        let mut pts = Vec::new();
        for el in linspace(55.0, 5.0, 6).map(f64::to_radians).collect::<Vec<_>>() {
            let d = (fwd.cross(up) * a.sin() * -1.0 + (fwd * a.cos())) * el.cos() + (up * el.sin());
            if let Some(q) = f.surface_point(pc(v(0.0, 0.4, 0.4)), d, 9.0) {
                if (q - c0).dot(nrm) > 0.25 && (q - hc).len() > 2.9 * s {
                    pts.push(q);
                }
            }
        }
        if pts.len() > 2 {
            for (i, (p0, p1)) in pts.windows(2).map(|w| (w[0], w[1])).enumerate() {
                if (p1 - p0).len() < 1.6 {
                    f.sub(
                        Cone(
                            p0,
                            p1,
                            (0.06 + 0.04 * i as f64) * cfg.pick(1.0, 1.6),
                            (0.06 + 0.04 * i as f64) * cfg.pick(1.0, 1.6),
                        ),
                        0.1,
                    );
                }
            }
        }
    }
    if !cfg.fdm {
        // stitch line above the hem
        for i in 0..hem.len() - 1 {
            let q = hem[i] + nrm * 0.62;
            if let Some(q2) = f.surface_point(c0 + nrm * 0.62, (q - c0 - nrm * 0.62).unit(), 8.0) {
                if (q2 - q).len() < 0.8 {
                    f.sub(Sphere(q2, 0.08), 0.02);
                }
            }
        }
    }
    // hood: the folded rim of its opening as arcs over the top, and folds running into the point
    let sd = up.cross(fwd);
    for (beta, [a0, a1], r) in [(38.0_f64, [15.0_f64, 165.0_f64], 0.13_f64), (62.0, [-10.0, 190.0], 0.16)] {
        let mut pts = Vec::new();
        for a in linspace(a0, a1, 11).map(f64::to_radians).collect::<Vec<_>>() {
            let b = beta.to_radians();
            let d = ((-fwd * b.cos()) + (sd * a.cos() * 1.5 + (up * a.sin())) * b.sin()).unit();
            if let Some(q) = f.surface_point(hc, d, 5.0) {
                pts.push(q);
            }
        }
        for (aa, bb) in pts.windows(2).map(|w| (w[0], w[1])) {
            if (bb - aa).len() < 1.2 {
                f.sub(Cone(aa, bb, r * cfg.pick(1.0, 1.3), r * cfg.pick(1.0, 1.3)), 0.1);
            }
        }
    }
    for sg in [-1.0, 1.0] {
        let p0 = f.surface_point(hc, ((-fwd) + sd * sg * 0.6 - (up * 0.45)).unit(), 5.0);
        let p1 = f.surface_point(pc(v(0.0, 1.6, -1.2)), ((-fwd) + sd * sg * 0.12).unit(), 5.0);
        if let (Some(p0), Some(p1)) = (p0, p1) {
            f.sub(Cone(p0, p1, cfg.pick(0.12, 0.17), cfg.pick(0.12, 0.17)), 0.12);
        }
    }
}

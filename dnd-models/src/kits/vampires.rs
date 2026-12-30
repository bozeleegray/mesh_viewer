//! What the vampires and their servants (#1083; no Python original) have in common: a gaunt face with fangs, a hand with claws, a
//! standing collar, bats, wisps of shadow and a goblet.
use crate::geom::{linspace, v, M3, UP, V3};
use crate::kits::city::{brows, combed, talking};
use crate::kits::courtly::Sheet;
use crate::kits::common::Blade;
use crate::kits::faces::pointed_ears;
use crate::kits::folk::{self, curve, Local, Mouth};
use crate::kits::pose::Joints;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Sphere};
use crate::Cfg;

/// Gaunt face with fangs, pointed ears and hair combed back from a widow's peak. look: as in `folk::face`; open: how far the mouth is
/// open (half its height), 0 for lips that only let the fangs show.
pub fn head(cfg: &Cfg, l: &Local, look: (f64, f64), open: f64) -> Vec<Op> {
    let mut o = folk::face(cfg, l, Mouth::Shut, look, (0.42, 0.3), 1.0);
    if open > 0.0 {
        o.extend(talking(cfg, l, 0.62, open));
    }
    let tip = cfg.pick(0.1, 0.3);
    let top = if open > 0.0 { -1.32 + open } else { -1.3 };
    for s in [-1.0, 1.0] {
        o.push(add(l.cone([s * 0.36, -1.98, top + 0.1], [s * 0.34, -2.12, top - 0.55], cfg.pick(0.2, 0.32), tip), 0.03));
    }
    o.extend(brows(cfg, l, [(0.42, 0.82); 2], 0.2));
    o.extend(pointed_ears(cfg, l, [0.75, 0.9, 1.5]));
    o.extend(combed(cfg, l, [0.0, 2.35, -0.7], 78.0));
    o.push(add(l.cone([0.0, -1.35, 1.85], [0.0, -1.88, 1.1], 0.5, cfg.pick(0.26, 0.4)), 0.1)); // widow's peak
    o
}

/// Hand with long claws: wrist w, fingers along `fwd`, bent toward `palm` by `curl` (0 straight, 1 hooked). s: size, len: length of the
/// claws, left: of the left arm.
#[allow(clippy::too_many_arguments)]
pub fn talons(cfg: &Cfg, w: V3, fwd: V3, palm: V3, s: f64, curl: f64, len: f64, left: bool) -> Vec<Op> {
    let f = fwd.unit();
    let pn = palm.perp(f).unit();
    let sd = pn.cross(f) * if left { -1.0 } else { 1.0 }; // away from the thumb
    let c = w + f * (0.75 * s);
    let mut o = vec![add(Cone(w - f * (0.3 * s), c, 0.62 * s, 0.6 * s), 0.15), add(Ellipsoid(c, v(0.85, 0.45, 0.95) * s, M3([sd, pn, f])), 0.2)];
    let (r, tip) = (cfg.pick(0.32, 0.5) * s.max(1.0), cfg.pick(0.14, 0.42));
    let n = cfg.choose(4, 3);
    for (i, x) in linspace(-0.62, 0.62, n).enumerate() {
        let k = s * (1.0 - 0.09 * (i as f64 - 1.2).abs());
        let d = (f + sd * (0.6 * x)).unit();
        let a = c + sd * (x * s) + f * (0.6 * s);
        let b = a + (d - pn * 0.12).unit() * (1.05 * k);
        let e = b + (d + pn * (0.9 * curl)).unit() * (0.9 * k);
        let t = e + (d * (1.0 - 0.6 * curl) + pn * (1.1 * curl)).unit() * len;
        o.push(add(curve(&[a, b, e, t], &[1.05 * r, r, 0.95 * r, tip]), 0.08));
        o.push(add(Sphere(b, 1.18 * r), 0.06));
    }
    let a = c - sd * (0.55 * s) - f * (0.2 * s);
    let b = a - sd * (0.7 * s) + f * (0.45 * s) + pn * (0.3 * s);
    let t = b + (f * 0.8 + pn * (0.4 + 0.5 * curl) - sd * 0.15).unit() * (0.6 * s + 0.7 * len);
    o.push(add(curve(&[a, b, t], &[1.2 * r, 1.05 * r, tip]), 0.1));
    o
}

/// Stiff collar that stands up behind the head. rise: its height at the back, flare: how far it leans out.
pub fn collar(cfg: &Cfg, j: &Joints, rise: f64, flare: f64) -> Vec<Op> {
    let l = Local(j.neck - j.rc * v(0.0, 0.0, 0.9 * j.s), j.rc, j.s);
    let half = 128.0;
    let q = |a: f64, t: f64| {
        let u = a / half;
        let (s, c) = (180.0 + a).to_radians().sin_cos();
        let r = 2.2 + flare * t * (1.0 - 0.25 * u * u);
        // two points beside the ears, a dip behind the head
        let h = rise * (0.86 + 0.5 * u * u - 0.75 * u.powi(4));
        l.p(1.12 * r * s, 0.2 - r * c, h * t)
    };
    let mut p = Vec::new();
    for a in linspace(-half, half, 110) {
        p.extend(linspace(0.0, 1.0, 40).map(|t| q(a, t)));
    }
    let edge: Vec<V3> = linspace(-half, half, 30).map(|a| q(a, 1.0)).collect();
    vec![add(Sheet::new(p, cfg.pick(0.9, 1.15)), 0.2), add(curve(&edge, &[cfg.pick(0.5, 0.62)]), 0.1)]
}

/// Bat in flight, 7.5 units from wing to wing, looking along -y of l.
pub fn bat(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let r = cfg.pick(0.32, 0.5);
    let mut o = vec![add(l.ell([0.0, 0.1, 0.0], [0.65, 1.15, 0.62]), 0.1), add(l.sphere([0.0, -1.05, 0.25], 0.62), 0.15)];
    o.push(add(l.sphere([0.0, -1.6, 0.12], 0.3), 0.08));
    for s in [-1.0, 1.0] {
        o.push(add(Cone(l.p(s * 0.32, -0.95, 0.6), l.p(s * 0.6, -0.8, 1.45), 0.36 * l.s, cfg.pick(0.2, 0.42)), 0.06));
        let w = [l.p(s * 0.3, 0.1, 0.1), l.p(s * 1.9, 0.0, 0.85), l.p(s * 3.5, 0.45, 0.3)];
        let m = l.s;
        o.push(add(Blade::new(&w, &[0.85 * m, 1.0 * m, 0.35 * m], cfg.pick(0.62, 1.0), l.dir(-0.1 * s, 0.0, 1.0)), 0.06));
        // the arm in front, the fingers to the points of the wing
        o.push(add(l.tube(&[[s * 0.3, -0.3, 0.2], [s * 1.8, -0.95, 1.0], [s * 3.7, 0.3, 0.3]], &[r]), 0.06));
        for q in [[s * 1.15, 1.6, 0.35], [s * 2.5, 1.65, 0.5]] {
            o.push(add(l.tube(&[[s * 1.8, -0.8, 0.95], [0.5 * (s * 1.8 + q[0]), 0.4, 0.8], q], &[r]), 0.08));
        }
    }
    o
}

/// Wisp of shadow through points. r: radius at its root and its end.
pub fn wisp(cfg: &Cfg, p: &[V3], r: [f64; 2]) -> Op {
    let e = r[1].max(cfg.pick(0.3, 0.5));
    add(curve(p, &[r[0].max(e), (0.6 * r[0] + 0.4 * r[1]).max(e), e]), 0.25)
}

/// Goblet that stands on the origin of l, 3.6 units high, filled.
pub fn goblet(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let mut o = vec![
        add(l.disc([0.0, 0.0, -0.1], [0.0, 0.0, 0.35], 0.95, 0.75, 0.12), 0.05),
        add(Cone(l.p(0.0, 0.0, 0.2), l.p(0.0, 0.0, 1.7), cfg.r_haft(0.42), cfg.r_haft(0.42)), 0.1),
        add(l.sphere([0.0, 0.0, 1.05], 0.6), 0.08),
        add(l.disc([0.0, 0.0, 1.6], [0.0, 0.0, 3.6], 0.7, 1.15, 0.15), 0.15),
    ];
    let t = cfg.pick(0.33, 0.52) / l.s;
    o.push(sub(l.disc([0.0, 0.0, 3.05], [0.0, 0.0, 4.2], 1.02 - t, 1.2 - t, 0.05), 0.04));
    o
}

/// Cravat of three falls with a stone on it, in the frame of the chest.
pub fn jabot(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.chest, j.rc, j.s);
    let mut o = Vec::new();
    for (i, z) in [2.4, 1.4, 0.3].into_iter().enumerate() {
        let w = 0.95 - 0.12 * i as f64;
        for k in [-1.0, 0.0, 1.0] {
            o.push(add(l.ell([0.62 * w * k, -2.45 - 0.18 * i as f64 + 0.12 * k * k, z], [cfg.pick(0.36, 0.5), 0.55, 0.75]), 0.08));
        }
    }
    o.push(add(l.sphere([0.0, -2.8, 2.75], cfg.pick(0.46, 0.56)), 0.05));
    o
}

/// Pool of shadow on the ground round p, and its arms: (direction in degrees from the front, length).
pub fn pool(cfg: &Cfg, p: V3, r: f64, arms: &[(f64, f64)]) -> Vec<Op> {
    let mut o = vec![add(Ellipsoid(p, v(r, r, 0.75), M3::ID), 0.4)];
    for &(a, len) in arms {
        let (s, c) = a.to_radians().sin_cos();
        let (d, n) = (v(s, -c, 0.0), v(c, s, 0.0));
        let q = [p + d * (0.5 * r), p + d * (0.5 * (r + len)) + n * 0.7 + UP * 0.15, p + d * len - n * 0.2 + UP * 0.1];
        o.push(add(curve(&q, &[1.1, 0.75, cfg.pick(0.4, 0.55)]), 0.35));
    }
    o
}

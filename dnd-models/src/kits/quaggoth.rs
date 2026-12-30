//! Head, hands and feet of the Quaggoth (#1073), for any figure of its kind.
use crate::geom::{rot, v, M3, V3};
use crate::kits::monster::loft::cord;
use crate::kits::place::Local;
use crate::sdf::{add, sub, Cone, Ellipsoid, Field, Op, Prim, Sphere};
use crate::Cfg;

const DOWN: V3 = v(0.0, 0.0, -1.0);

/// Where parts go: straight into a field, or into a list of parts.
pub trait Parts {
    fn add(&mut self, p: impl Prim + 'static, k: f64);
    fn sub(&mut self, p: impl Prim + 'static, k: f64);
}

impl Parts for Field {
    fn add(&mut self, p: impl Prim + 'static, k: f64) {
        Field::add(self, p, k);
    }
    fn sub(&mut self, p: impl Prim + 'static, k: f64) {
        Field::sub(self, p, k);
    }
}

impl Parts for Vec<Op> {
    fn add(&mut self, p: impl Prim + 'static, k: f64) {
        self.push(add(p, k));
    }
    fn sub(&mut self, p: impl Prim + 'static, k: f64) {
        self.push(sub(p, k));
    }
}

/// Hooked claw from e along t, curling toward `bend`.
fn claw<P: Parts>(cfg: &Cfg, f: &mut P, e: V3, t: V3, bend: V3, r: f64, l: f64) {
    f.add(cord(&[e - t * 0.2, e + t * 0.45 * l, e + (t + bend * 0.45).unit() * l], &[r, r * 0.85, cfg.pick(0.2, 0.46)]), 0.06);
}

/// Four thick fingers and a thumb round the palm centre c. curl: bend of the finger joints in degrees.
#[allow(clippy::too_many_arguments)]
pub fn hand<P: Parts>(cfg: &Cfg, f: &mut P, wr: V3, c: V3, fwd: V3, palm: V3, s: f64, curl: &[f64; 2], spread: f64, thumb: f64, l_claw: f64) {
    let fwd = fwd.unit();
    let pn = (palm - fwd * palm.dot(fwd)).unit();
    let sd = pn.cross(fwd);
    f.add(Cone(wr, c, 1.25 * s, 1.35 * s), 0.5);
    f.add(Ellipsoid(c, v(1.95, 1.0, 1.7) * s, M3([sd, pn, fwd])), 0.5);
    let finger = |o: V3, d: V3, seg: &[f64; 2], r: f64, cu: &[f64; 2], f: &mut P| {
        let (mut p, mut a) = (o, 0.0);
        for (i, (l, b)) in seg.iter().zip(cu).enumerate() {
            a += b.to_radians();
            let q = p + (d * a.cos() + pn * a.sin()) * *l * s;
            f.add(Cone(p, q, r * s, r * s * 0.94), if i == 0 { 0.25 } else { 0.1 });
            f.add(Sphere(q - pn * 0.1 * s, r * s * 1.06), 0.08);
            p = q;
        }
        claw(cfg, f, p, d * a.cos() + pn * a.sin(), pn, (0.52 * s).max(0.4), l_claw);
    };
    for i in 0..4 {
        let u = i as f64 - 1.5;
        finger(
            c + sd * u * 0.98 * s + fwd * 1.1 * s,
            (fwd + sd * spread * u).unit(),
            if i == 1 || i == 2 { &[1.75, 1.35] } else { &[1.5, 1.2] },
            0.7,
            curl,
            f,
        );
    }
    finger(
        c + sd * thumb * 1.5 * s - fwd * 0.3 * s,
        (fwd * 0.6 + sd * thumb).unit(),
        &[1.3, 1.1],
        0.72,
        &[curl[0] * 0.6, curl[1] * 0.7],
        f,
    );
}

/// Broad foot under the ankle an; c: on the ground under its middle.
pub fn foot<P: Parts>(cfg: &Cfg, f: &mut P, an: V3, c: V3, yaw: f64, s: f64) {
    let a = yaw.to_radians();
    let (ff, ss, up) = (v(a.sin(), -a.cos(), 0.0), v(a.cos(), a.sin(), 0.0), v(0.0, 0.0, 1.0));
    f.add(Cone(an, c + up * 1.2 * s - ff * 1.3 * s, 1.6 * s, 1.35 * s), 0.5);
    f.add(Cone(an - up * 0.4 * s, c + up * 0.9 * s + ff * 1.4 * s, 1.5 * s, 1.0 * s), 0.5);
    f.add(Ellipsoid(c + up * 0.6 * s + ff * 0.6 * s, v(2.0, 2.8, 0.9) * s, rot(0.0, 0.0, yaw)), 0.4);
    for i in 0..4 {
        let u = i as f64 - 1.5;
        let d = (ff + ss * 0.18 * u).unit();
        let q = c + ss * u * 0.98 * s + ff * (2.8 - 0.18 * u * u) * s + up * 0.72 * s;
        f.add(Ellipsoid(q, v(0.66, 0.95, 0.7) * s, rot(0.0, 0.0, yaw)), 0.15);
        claw(cfg, f, q + d * 0.6 * s, d, DOWN, 0.42, 1.5 * s);
    }
}

/// Head between bear and ape in the frame k, the jaws open.
pub fn head<P: Parts>(cfg: &Cfg, f: &mut P, k: &Local) {
    f.add(k.ell([0.0, 0.5, 0.5], [2.8, 3.0, 2.6]), 0.8);
    f.add(k.ell_r([0.0, -2.2, -0.35], [2.0, 2.3, 1.35], rot(-6.0, 0.0, 0.0)), 0.6); // muzzle
    f.add(k.ell_r([0.0, -1.4, -3.0], [1.6, 2.5, 0.85], rot(26.0, 0.0, 0.0)), 0.5); // dropped jaw
    f.sub(k.ell_r([0.0, -3.0, -1.95], [1.3, 2.6, 0.85], rot(12.0, 0.0, 0.0)), 0.15); // gape
    f.add(k.ell_r([0.0, -1.9, -2.55], [0.75, 1.7, 0.4], rot(24.0, 0.0, 0.0)), 0.12); // tongue
    f.add(k.ell([0.0, -4.25, 0.25], [1.05, 0.6, 0.68]), 0.15); // nose
    for x in [-1.0, 1.0] {
        f.sub(k.ell([x * 0.42, -4.75, 0.15], [0.24, 0.35, 0.2]), 0.05);
        f.sub(k.ell([x * 1.3, -2.3, 1.1], [0.7, 0.75, 0.5]), 0.15);
        f.add(k.sphere([x * 1.28, -1.95, 1.05], 0.52), 0.03);
        f.sub(k.sphere([x * 1.36, -2.5, 1.02], 0.16), 0.02);
        f.add(
            cord(
                &[v(x * 0.3, -2.7, 1.2), v(x * 1.2, -2.6, 1.8), v(x * 2.2, -1.5, 1.95), v(x * 2.7, -0.4, 1.5)]
                    .into_iter()
                    .map(|q| k.at(q))
                    .collect::<Vec<_>>(),
                &[0.5, 0.62, 0.58, 0.4].iter().map(|&a| a * k.s).collect::<Vec<_>>(),
            ),
            0.25,
        );
        f.add(k.ell([x * 1.8, -1.5, -0.1], [0.85, 1.0, 0.65]), 0.35);
        f.add(k.ell_r([x * 2.6, 0.7, 2.5], [1.15, 0.7, 1.2], rot(0.0, x * 25.0, 0.0)), 0.25); // round ears
        f.sub(k.ell_r([x * 2.7, 0.05, 2.6], [0.65, 0.5, 0.7], rot(0.0, x * 25.0, 0.0)), 0.12);
        for j in 0..3 {
            // snarl creases
            f.sub(
                cord(
                    &[
                        k.p(x * (0.7 + 0.22 * j as f64), -3.7 + 0.5 * j as f64, 0.95),
                        k.p(x * (1.35 + 0.2 * j as f64), -3.5 + 0.55 * j as f64, 0.0),
                    ],
                    &[0.1, 0.13],
                ),
                0.06,
            );
        }
        f.add(k.cone([x * 1.0, -3.65, -1.0], [x * 0.98, -3.85, -2.3], 0.48, cfg.pick(0.26, 0.46)), 0.08);
        f.add(k.cone([x * 1.0, -3.2, -3.5], [x * 1.08, -3.55, -2.3], 0.48, cfg.pick(0.26, 0.46)), 0.08);
        f.add(k.cone([x * 0.38, -4.0, -1.1], [x * 0.38, -4.1, -1.65], cfg.pick(0.36, 0.46), cfg.pick(0.29, 0.45)), 0.05);
        f.add(k.cone([x * 0.36, -3.5, -3.75], [x * 0.36, -3.65, -3.2], cfg.pick(0.36, 0.46), cfg.pick(0.29, 0.45)), 0.05);
        for j in 0..2 {
            f.add(
                k.cone(
                    [x * 1.2, -2.7 + 0.8 * j as f64, -1.1],
                    [x * 1.18, -2.7 + 0.8 * j as f64, -1.7],
                    cfg.pick(0.36, 0.46),
                    cfg.pick(0.29, 0.45),
                ),
                0.05,
            );
        }
    }
}

//! Legs of four-footed beasts: the wolf's (`detailed/wolf.py`), the horse's hoof (`detailed/horse.py`) and the lion's
//! stance (`skeleton` in `detailed/lion.py`).
use crate::Cfg;
use crate::geom::{M3, V3, rot, v};
use crate::kits::parts::paw_frame;
use crate::kits::place::frame;
use crate::sdf::{Cone, Ellipsoid, Op, Sphere, add, sub};

/// Joints of a standing cat, 25 mm frame. Forelegs: point of the shoulder, elbow, wrist, paw; hind legs: hip, stifle,
/// hock, paw. The left forepaw is raised.
pub struct Stance {
    pub head: V3,
    pub head_r: M3,
    pub rf: [V3; 4],
    pub lf: [V3; 4],
    pub rh: [V3; 4],
    pub lh: [V3; 4],
}

/// The lion's stance on the ground at height g.
pub fn lion_stance(g: f64) -> Stance {
    let leg = |p: [[f64; 3]; 4]| p.map(|q| v(q[0], q[1], g + q[2]));
    Stance {
        head: v(0.3, -7.2, g + 8.2),
        head_r: rot(-8.0, 0.0, 10.0),
        rf: leg([[-1.7, -3.9, 8.0], [-2.0, -2.5, 4.8], [-1.9, -4.3, 1.9], [-1.9, -4.8, 0.85]]),
        lf: leg([[1.7, -3.9, 8.0], [2.0, -2.4, 5.2], [2.0, -4.3, 3.9], [2.0, -5.0, 3.2]]),
        lh: leg([[1.65, 5.4, 8.4], [2.0, 2.6, 5.0], [1.9, 7.2, 2.9], [1.9, 6.5, 0.85]]),
        rh: leg([[-1.65, 5.4, 8.4], [-2.0, 3.2, 4.8], [-1.9, 7.8, 2.7], [-1.9, 7.2, 0.85]]),
    }
}

/// Ellipsoid on the segment a-b at fraction t (radii: to the side, towards `up`, along the segment), moved by `off`.
pub fn seg_ell(a: V3, b: V3, t: f64, radii: V3, off: V3, up: V3) -> Ellipsoid {
    let w = (b - a).unit();
    Ellipsoid(a + (b - a) * t + off, radii, frame(w, (up - w * up.dot(w)).unit()))
}

/// The front side of a leg segment from a to b.
pub fn front_of(a: V3, b: V3) -> V3 {
    let f = v(1.0, 0.0, 0.0).cross((b - a).unit()).unit();
    if f[1] > 0.0 { -f } else { f }
}

/// Wolf's foreleg: upper arm, point of the elbow, forearm with its muscle, flat wrist with its pad, sloping pastern.
pub fn foreleg(cfg: &Cfg, j: &[V3; 4]) -> Vec<Op> {
    let [sh, el, wr, pw] = *j;
    let f = front_of(el, wr);
    let down = (wr - el).unit();
    vec![
        add(Cone(sh, el, 1.1, 0.82), 0.45),
        add(Cone(el, wr, 0.9, cfg.r_haft(0.56)), 0.3),
        add(Cone(wr, pw, cfg.r_haft(0.56), cfg.r_haft(0.53)), 0.18),
        add(seg_ell(sh, el, 0.35, v(0.95, 1.05, 1.6), f * 0.2, f), 0.5), // triceps
        add(seg_ell(el, wr, 0.24, v(0.84, 0.95, 1.75), f * 0.1, f), 0.35), // forearm muscle
        add(Sphere(el - f * 0.55 + down * 0.1, 0.48), 0.3),
        add(seg_ell(el, wr, 0.3, v(0.5, 0.5, 1.4), -f * 0.45, f), 0.35), // feathering behind the forearm
        add(seg_ell(el, wr, 0.97, v(0.56, 0.58, 0.5), V3::default(), f), 0.15),
        add(Sphere(wr - f * 0.38 - down * 0.05, 0.27), 0.1),
    ]
}

/// Wolf's hind leg: thigh, gaskin with its muscle, Achilles tendon to the point of the hock, long metatarsus.
pub fn hindleg(cfg: &Cfg, j: &[V3; 4]) -> Vec<Op> {
    let [hp, st, hk, pw] = *j;
    let back = v(0.0, 1.0, 0.0);
    vec![
        add(Cone(hp, st, 1.35, 0.85), 0.5),
        add(Cone(st, hk, 0.95, cfg.r_haft(0.56)), 0.3),
        add(Cone(hk, pw, cfg.r_haft(0.62), cfg.r_haft(0.56)), 0.15),
        add(seg_ell(st, hk, 0.26, v(0.72, 0.98, 1.4), back * 0.3, -back), 0.35),
        add(Cone(st + (hk - st) * 0.3 + back * 0.6, hk + back * 0.42 + v(0.0, 0.0, 0.1), 0.42, 0.3), 0.3), // Achilles
        add(Sphere(hk + back * 0.38 + (hk - st).unit() * 0.08, 0.34), 0.18),
        add(Sphere(st - back * 0.35, 0.5), 0.3),
    ]
}

/// Compact oval paw of a wolf or lion, its sole centered at c; f: toe direction, u: dorsal direction, side: 1 left, -1
/// right. Four arched toes with claws, a dewclaw on a forepaw, and pads where the sole shows. Body ops, then detail ops.
#[allow(clippy::too_many_arguments)]
pub fn wolf_paw(cfg: &Cfg, c: V3, f: V3, u: V3, s: f64, front: bool, side: f64, pads: bool) -> (Vec<Op>, Vec<Op>) {
    let m = paw_frame(f, u);
    let p = |x: f64, y: f64, z: f64| c + m * v(x, y, z) * s;
    let claw = |a: V3, b: V3, ra: f64, rb: f64| add(Cone(a, b, cfg.r_feature(ra * s), cfg.r_feature(rb * s)), 0.04);
    let mut body = vec![add(Ellipsoid(p(0.0, -0.15, 0.55), v(0.72, 0.98, 0.55) * s, m), 0.0)];
    let mut det = Vec::new();
    let toes = [(-0.47, 0.6), (-0.16, 0.9), (0.16, 0.9), (0.47, 0.6)];
    for (x, y) in toes {
        body.push(add(Ellipsoid(p(x, y, 0.4), v(0.25, 0.36, 0.34) * s, m), 0.14 * s));
        det.push(claw(p(x, y + 0.28, 0.42), p(x * 1.04, y + 0.5, 0.1), 0.15, 0.1));
    }
    det.extend([-0.31, 0.0, 0.31].map(|x| sub(Cone(p(x, 0.58, 0.85), p(x, 1.2, 0.5), 0.07 * s, 0.07 * s), 0.06 * s))); // clefts
    if front {
        let x = side * 0.6;
        body.push(add(Sphere(p(x, -0.45, 1.3), 0.22 * s), 0.12 * s));
        det.push(claw(p(x * 1.05, -0.35, 1.25), p(x * 1.12, -0.1, 0.95), 0.13, 0.1));
    }
    if pads {
        det.push(add(Ellipsoid(p(0.0, -0.2, 0.06), v(0.46, 0.36, 0.2) * s, m), 0.05 * s));
        det.extend(toes.map(|(x, y)| add(Ellipsoid(p(x * 0.95, y - 0.02, 0.08), v(0.2, 0.22, 0.14) * s, m), 0.03 * s)));
    }
    (body, det)
}

/// Hoof of scale r whose sole is centered at c: a flared cone raked forward, with a coronet band.
pub fn hoof(c: V3, fwd: V3, r: f64) -> [Op; 3] {
    let f = v(fwd[0], fwd[1], 0.0).unit();
    let up = |z: f64| v(0.0, 0.0, z);
    let top = c + up(1.25 * r) - f * 0.25 * r;
    [
        add(Cone(c + up(0.35 * r) + f * 0.12 * r, top, 1.12 * r, 0.82 * r), 0.12),
        add(Ellipsoid(c + up(0.3 * r) + f * 0.1 * r, v(1.15, 1.2, 0.32) * r, M3::ID), 0.15),
        add(Ellipsoid(top - up(0.05), v(0.92, 0.92, 0.25) * r, M3::ID), 0.12),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::{beast, fur, monster, wolf};

    /// The left paw stands at x > 0 when the figure faces -y, so its inner side is toward -x. A raised paw that points
    /// down with its sole to the rear keeps the same inner side.
    #[test]
    fn dewclaw_on_the_inner_side() {
        let cfg = &Cfg::default();
        for (f, u) in [(v(0.0, -1.0, 0.0), v(0.0, 0.0, 1.0)), (v(0.0, 0.34, -0.94), v(0.0, -0.94, -0.34))] {
            for side in [-1.0, 1.0] {
                let o = V3::default();
                let bodies = [
                    ("quadruped", wolf_paw(cfg, o, f, u, 1.0, true, side, false).0),
                    ("wolf", wolf::paw_ops(cfg, o, f, u, 1.0, true, side, false).0),
                    ("fur", fur::paw_ops(cfg, o, f, u, 1.0, true, side, false, 1.0).0),
                    ("beast", beast::paw_ops(o, f, u, 1.0, true, side, false, 1.0).0),
                    ("monster::wolf", monster::wolf::paw_ops(cfg, o, f, u, 1.0, true, side, false).into_iter().next().unwrap()),
                    ("monster::canine", monster::canine::paw_ops(cfg, o, f, u, 1.0, true, side, false, 1.0).into_iter().next().unwrap()),
                ];
                for (kit, body) in bodies {
                    let (lo, hi) = body.last().unwrap().prim.bbox(); // the dewclaw is the last part of the body
                    assert!((lo[0] + hi[0]) * side < -0.5, "{kit}: dewclaw of side {side} at x {}", (lo[0] + hi[0]) / 2.0);
                }
            }
        }
    }
}

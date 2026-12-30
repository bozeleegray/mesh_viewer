//! Archmage (#1065), Medium, 25 mm base: someone is shooting at him. The left hand holds up a Shield, in which the bolts have stuck; the
//! wand in the right one is about to answer. He looks at neither. He looks down, to see whether the cat behind the Shield is still asleep.
use crate::geom::{basis, rot, v, UP, V3};
use crate::kits::cult::{belt, cape, hem, robe, sigil, sleeve};
use crate::kits::folk::{at, curve, face, grip, lock, shoe, sleeping_cat, Local, Mouth, H};
use crate::kits::legends::floor;
use crate::kits::pose::{self, Joints, Pose, Sides};
use crate::kits::sculpt::{self, courses};
use crate::sdf::{add, smax, sub, Cone, Ellipsoid, Func, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const FEET: [V3; 2] = [at(-2.1, 0.6, 1.5), at(2.1, -0.4, 1.5)];
const WAND: V3 = at(-7.4, -3.4, 27.2);
/// The Shield is part of a sphere: its center, its radius, where it faces, and half its angle.
const MID: V3 = at(0.5, 1.0, 16.6);
const R: f64 = 8.7;
const SPAN: f64 = 45.0;

fn ward() -> V3 {
    v(0.62, -0.78, 0.08).unit()
}

fn palm() -> V3 {
    MID + ward() * (R - 0.95)
}

fn joints() -> Joints {
    Pose {
        pelvis: at(0.0, 0.7, 15.0),
        chest_rot: v(-1.0, 0.0, 4.0),
        head_rot: v(15.0, 0.0, 12.0),
        ankle: Sides(FEET[0], FEET[1]),
        hand: Sides(WAND, palm()),
        elbow_pole: Sides(v(-1.0, 0.4, -0.7), v(1.0, 0.2, -0.7)),
        toe: Sides(v(-0.35, -1.0, 0.0), v(0.3, -1.0, 0.0)),
        ..Pose::default()
    }
    .solve()
}

fn clothes(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = pose::torso(j, 0.3, 1.0);
    let g = robe(j, H + 0.7, 0.0, [4.9, 4.3], 9.0);
    o.push(hem(cfg, &g));
    o.extend(belt(cfg, &g, 34.0, 6.0));
    // stole with a sign on each end
    for s in [-1.0, 1.0] {
        let line = g.line(&[(s * 24.0, 5.4), (s * 17.0, 0.6), (s * 16.0, -5.0), (s * 15.0, -10.6)], 0.15);
        for d in [-0.72, 0.0, 0.72] {
            let q: Vec<V3> = line.iter().map(|p| *p + v(d, 0.0, 0.0)).collect();
            o.push(add(curve(&q, &[cfg.pick(0.42, 0.52)]), 0.12));
        }
        let (p, n) = g.on(s * 15.4, -8.4, 0.5);
        o.push(add(Ring(p, n, 0.72, cfg.pick(0.26, 0.4)), 0.04));
        o.push(add(Cone(p - UP * 0.7, p + UP * 0.7, cfg.pick(0.24, 0.36), cfg.pick(0.24, 0.36)), 0.04));
    }
    o.push(add(g, 0.3));
    for s in [-1.0, 1.0] {
        o.extend(shoe(j.ankle[s], j.toe[s], 1.0));
        o.extend(sleeve(cfg, j, s, 0.78));
    }
    // cloak to the floor, with a high collar
    let top = j.chest[2] + 2.9;
    let rows = [[2.7, top], [3.9, top - 2.6], [4.5, top - 8.0], [5.2, top - 14.0], [6.2, H + 2.0], [7.6, H + 0.9], [9.2, H + 0.7]];
    o.push(cape(cfg, v(0.0, 0.8, 0.0), &rows, [84.0, 62.0], 9.0));
    let n = Local(j.neck, j.rc, 1.0);
    let ring: Vec<[f64; 3]> = (0..=16).map(|i| { let (s, c) = f64::to_radians(-120.0 + 15.0 * f64::from(i)).sin_cos(); [2.75 * s, 0.3 + 2.45 * c, -0.7 + 0.4 * c] }).collect();
    for (z, k, r) in [(0.0, 1.0, 0.85), (0.8, 1.05, 0.65), (1.5, 1.12, cfg.pick(0.45, 0.55))] {
        let q: Vec<[f64; 3]> = ring.iter().map(|p| [k * p[0], k * p[1], p[2] + z]).collect();
        o.push(add(n.tube(&q, &[r]), 0.3));
    }
    // clasp
    for s in [-1.0, 1.0] {
        o.push(add(n.tube(&[[s * 2.3, -1.0, -0.9], [s * 1.2, -2.3, -1.9], [0.0, -2.75, -2.3]], &[cfg.pick(0.34, 0.46)]), 0.08));
    }
    o.push(add(n.sphere([0.0, -2.8, -2.3], 0.72), 0.06));
    o
}

fn head(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.head, j.rh, j.hs);
    let mut o = vec![add(Cone(j.neck - UP, j.on_head(v(0.0, 0.3, -0.8)), 1.2, 1.1), 0.3)];
    o.extend(face(cfg, &l, Mouth::Shut, (0.12, -0.14), (0.5, 0.38), 0.45));
    // hair down to the collar
    o.push(add(l.ell([0.0, 0.75, -0.1], [2.05, 1.85, 2.0]), 0.2));
    for a in [70.0, 100.0, 130.0, 160.0, 200.0, 230.0, 260.0, 290.0f64] {
        let (s, c) = a.to_radians().sin_cos();
        let q = [[1.75 * s, 0.45 - 1.75 * c, 0.5], [2.1 * s, 0.5 - 2.1 * c, -1.0], [2.2 * s, 0.6 - 2.3 * c, -2.7]];
        o.extend(lock(cfg, &l, &q, [c, s, 0.0], 0.45, 3, (0.4, 0.26), 0.12));
    }
    // hat: a wide brim, a cone with two creases, its tip bent back
    let t = cfg.pick(0.3, 0.42);
    let h = Local(l.p(0.0, 0.15, 1.35), j.rh * rot(-6.0, 0.0, 0.0), j.hs);
    o.push(add(h.disc([0.0, 0.0, -t], [0.0, 0.0, t], 3.7, 3.6, 0.6 * t), 0.08));
    o.push(add(h.tube(&[[0.0, 0.0, 0.0], [0.0, 0.1, 2.2], [0.1, 0.5, 4.4], [0.4, 1.7, 6.4], [0.9, 3.4, 7.0]], &[2.45, 1.95, 1.35, 0.85, cfg.pick(0.4, 0.55)]), 0.2));
    o.push(add(Ring(h.p(0.0, 0.0, 0.7), h.dir(0.0, 0.0, 1.0), 2.15 * h.s, cfg.pick(0.4, 0.5)), 0.06));
    o.push(add(h.ell([0.0, -2.2, 0.8], [0.62, 0.45, 0.62]), 0.05)); // stone on the band
    for (z, r) in [(2.7, 1.86), (4.1, 1.5)] {
        let q: Vec<[f64; 3]> = [-70.0, -35.0, 0.0, 35.0, 70.0f64].map(|a| { let (s, c) = a.to_radians().sin_cos(); [r * s, 0.3 - r * c, z - 0.3 * c] }).to_vec();
        o.push(sub(h.tube(&q, &[0.1, cfg.pick(0.2, 0.28), 0.1]), 0.12));
    }
    // brows and beard
    for s in [-1.0, 1.0] {
        o.push(add(l.tube(&[[s * 0.2, -2.05, 0.5], [s * 0.8, -2.05, 0.75], [s * 1.6, -1.6, 0.45]], &[0.26, 0.32, cfg.pick(0.2, 0.32)]), 0.08));
        o.push(add(l.tube(&[[s * 0.1, -2.35, -1.0], [s * 0.8, -2.3, -1.3], [s * 1.2, -2.1, -2.5]], &[0.32, 0.36, cfg.pick(0.24, 0.36)]), 0.08));
    }
    for (x, k) in [(-1.3, 0.55), (-0.85, 0.8), (-0.4, 1.0), (0.0, 1.1), (0.4, 1.0), (0.85, 0.8), (1.3, 0.55)] {
        let q = [[x, -1.3 - 0.2 * (1.3 - f64::abs(x)), -1.7], [0.95 * x, -2.4, -3.2], [0.55 * x, -2.5, -2.4 - 4.2 * k]];
        o.extend(lock(cfg, &l, &q, [1.0, 0.0, 0.0], 0.36, 3, (0.42, 0.27), 0.14));
    }
    o
}

/// The wand in his fist, and the burst that gathers at its tip.
fn wand(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let h = j.hand[-1.0];
    let d = v(-0.12, -0.22, 1.0).unit();
    let r = cfg.r_haft(0.42);
    let tip = h + d * 6.8;
    let mut o = vec![add(Cone(h - d * 1.9, tip, 1.15 * r, r), 0.05), add(Sphere(h - d * 2.0, 0.72), 0.06), add(Ring(h + d * 1.5, d, r, 0.34), 0.05)];
    let back = (h - j.elbow[-1.0]).perp(d).unit() * -1.0;
    o.extend(grip(cfg, h, d, back, r, 0.96, 1.0));
    o.push(add(Cone(j.wrist[-1.0], h + back * (r + 0.4), 0.7, 0.65), 0.2));
    o.push(add(Sphere(tip, 1.15), 0.1));
    let n = cfg.choose(16, 10);
    for i in 0..n {
        // rays of force, long and short, in all directions but back along the wand
        let z = 1.0 - 1.7 * (f64::from(i) + 0.5) / f64::from(n);
        let (s, c) = (2.39996 * f64::from(i)).sin_cos();
        let q = (1.0 - z * z).sqrt();
        let e = basis(d, v(0.0, 1.0, 0.0)) * v(q * s, q * c, z);
        o.push(add(Cone(tip + e * 0.6, tip + e * if i % 2 == 0 { 2.9 } else { 2.1 }, 0.5, cfg.pick(0.22, 0.46)), 0.1));
    }
    o
}

/// The Shield: six-sided plates of force on a sphere, a thicker rim, a stream that feeds it from the floor, and the bolts in it.
fn shield(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let d = ward();
    let m = basis(d, UP);
    let half = SPAN.to_radians();
    let t = cfg.pick(0.45, 0.65);
    let deep = cfg.pick(0.16, 0.2);
    let plates = move |p: V3| {
        let q = m.inv(p - MID);
        let r = q.len().max(1e-6);
        let a = (q[2] / r).clamp(-1.0, 1.0).acos();
        let flat = q[0].hypot(q[1]).max(1e-6);
        let (x, y) = (R * a * q[0] / flat, R * a * q[1] / flat);
        // distance from the middle of the nearest plate
        let far = |ox: f64, oy: f64| {
            let (w, h) = (3.0, 3.0 * 3f64.sqrt());
            let (a, b) = ((x - ox + 0.5 * w).rem_euclid(w) - 0.5 * w, (y - oy + 0.5 * h).rem_euclid(h) - 0.5 * h);
            a.abs().max(0.5 * a.abs() + 0.866 * b.abs())
        };
        let seam = 1.5 - far(0.0, 0.0).min(far(1.5, 1.5 * 3f64.sqrt()));
        let groove = deep * (1.0 - seam / 0.28).max(0.0);
        smax(((r - R).abs() - t + groove) * 0.85, R * (a - half), 0.2)
    };
    let e = V3::splat(R + 1.0);
    let mut o = vec![add(Func(plates, MID - e, MID + e), 0.06)];
    let on = |a: f64, b: f64| {
        // point on the sphere: a degrees from its middle, turned by b from its top
        let ((sa, ca), (sb, cb)) = (a.to_radians().sin_cos(), b.to_radians().sin_cos());
        MID + m * v(sa * sb, sa * cb, ca) * R
    };
    let rim: Vec<V3> = (0..=36).map(|i| on(SPAN, 10.0 * f64::from(i))).collect();
    o.push(add(curve(&rim, &[cfg.pick(0.6, 0.75)]), 0.08));
    // the palm that holds it, and the force between them
    let h = j.hand[1.0];
    o.extend(pose::open_hand(cfg, h, UP + d * -0.05, d, 1.0, 1.0));
    o.push(add(Cone(h, MID + d * R, 0.7, 1.3), 0.15));
    let foot = on(SPAN, 180.0);
    let w = [cfg.r_haft(0.95), cfg.r_haft(0.62), cfg.r_haft(0.62), cfg.r_haft(0.7)];
    o.push(add(curve(&[at(8.6, -2.6, 0.2), at(9.0, -1.6, 3.6), at(6.8, -3.4, 7.4), foot], &w), 0.2));
    o.push(add(curve(&[at(9.6, 0.2, 0.2), at(8.0, -0.4, 4.2), at(8.4, -2.0, 8.0), on(SPAN, 140.0)], &w), 0.2));
    // bolts, short and heavy, in three plates
    for (a, b, len) in [(32.0, 8.0, 4.0), (17.0, 300.0, 3.3), (24.0, 80.0, 3.0)] {
        let q = on(a, b);
        let n = (q - MID).unit();
        let r = cfg.r_haft(0.38);
        let end = q + n * len;
        o.push(add(Cone(q, end, r, r), 0.06));
        o.push(add(Cone(q + n * 0.2, q + n * 0.9, 0.95, 0.5), 0.1)); // the force closes round it
        let f = basis(n, UP);
        for k in 0..3 {
            let (s, c) = f64::to_radians(120.0 * f64::from(k)).sin_cos();
            let e = f.0[0] * s + f.0[1] * c;
            o.push(add(Ellipsoid(end - n * 0.6 + e * 0.55, v(cfg.pick(0.26, 0.42), 0.75, 0.8), basis(n, e)), 0.05));
        }
    }
    o
}

fn parts(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = vec![floor(DIAM, |x, y| 0.42 + courses(x, y, 3.1, 3.4))];
    o.extend(sigil(cfg, at(0.0, 0.0, 0.42), 8.8, 7, 3));
    o.extend(clothes(cfg, j));
    o.extend(head(cfg, j));
    o.extend(wand(cfg, j));
    o.extend(shield(cfg, j));
    o.extend(sleeping_cat(cfg, &Local(at(1.6, -6.9, 0.3), rot(0.0, 0.0, -8.0), 0.88)));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let j = joints();
    figure(sculpt::finish(cfg, DIAM, 0.1, 0.0, &parts(cfg, &j))?, &[("top", j.crown[2] - H)])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::gith;

    #[test]
    fn limbs_reach() {
        let j = joints();
        for (a, b) in [(j.hand[-1.0], WAND), (j.hand[1.0], palm()), (j.ankle[-1.0], FEET[0]), (j.ankle[1.0], FEET[1])] {
            assert!((a - b).len() < 0.05, "{a:?} {b:?}");
        }
    }

    #[test]
    fn one_piece() {
        gith::assert_whole(DIAM, |cfg| parts(cfg, &joints()));
    }
}

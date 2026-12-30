//! Vampire Umbral Lord (#1083), Medium, 25 mm base: the void has excellent manners when it is asked properly. Over the lord's palm hangs a
//! hole in the world with too many arms. One more has come up through the floor of the crypt, to hold the glass.
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::animal_lord::neck;
use crate::kits::cult::cape;
use crate::kits::folk::{at, curve, Local, H};
use crate::kits::legends::floor;
use crate::kits::person::open_hand;
use crate::kits::pose::{Joints, Pose, Sides};
use crate::kits::sculpt;
use crate::kits::toughs::belt;
use crate::kits::troupe::{boot, coat, dressed};
use crate::kits::vampires::{self, goblet, jabot, talons, wisp};
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const FEET: [V3; 2] = [at(-2.1, -0.8, 1.5), at(2.3, 0.9, 1.5)];
const PALM: V3 = at(6.4, -4.4, 25.4);
const CLAW: V3 = at(-5.2, -7.4, 20.6);
/// Middle and radius of the hole in the world.
const VOID: (V3, f64) = (at(6.2, -4.9, 29.6), 2.3);
/// Where the glass stands on the coil of the servant.
const GLASS: V3 = at(-7.6, -2.2, 12.2);

fn joints() -> Joints {
    Pose {
        pelvis: at(0.0, 0.6, 15.2),
        pelvis_rot: v(-2.0, 0.0, -6.0),
        chest_rot: v(-3.0, 0.0, 2.0),
        head_rot: v(5.0, 0.0, -8.0),
        leg_mul: 1.03,
        ankle: Sides(FEET[0], FEET[1]),
        hand: Sides(CLAW, PALM),
        elbow_pole: Sides(v(-1.0, 0.2, -0.6), v(1.0, 0.2, -0.8)),
        toe: Sides(v(-0.2, -1.0, 0.0), v(0.55, -1.0, 0.0)),
        ..Pose::default()
    }
    .solve()
}

/// Slabs of a crypt; they break where the arm comes up.
fn crypt(cfg: &Cfg) -> Vec<Op> {
    let hole = at(-7.0, -5.0, 0.0);
    let mut o = vec![floor(DIAM, |x, y| {
        let f = |a: f64| { let u = a.rem_euclid(1.0); u.min(1.0 - u) };
        let row = (y / 5.2 + 0.4).floor();
        let d = (f(y / 5.2 + 0.4) * 5.2).min(f(x / 6.4 + 0.5 * row.rem_euclid(2.0) + 0.3) * 6.4);
        0.15 + 0.45 * (d / 0.3).min(1.0)
    })];
    let w = cfg.pick(0.26, 0.36);
    for (a, e) in [(40.0, 5.6), (100.0, 4.6), (165.0, 5.2), (300.0, 3.6f64)] {
        let (s, k) = f64::to_radians(a).sin_cos();
        let q = |r: f64, b: f64| hole + v(r * s - b * k, r * k + b * s, 0.65);
        o.push(sub(curve(&[q(1.0, 0.0), q(0.5 * e, 0.45), q(0.75 * e, -0.3), q(e, 0.2)], &[1.4 * w, w, 0.7 * w]), 0.05));
    }
    // pieces of the slab, tilted up round the hole
    for (i, a) in [15.0, 80.0, 140.0, 200.0, 325.0f64].into_iter().enumerate() {
        let (s, k) = a.to_radians().sin_cos();
        let c = hole + v(1.9 * s, 1.9 * k, 0.75);
        let m = basis(v(-0.55 * s, -0.55 * k, 1.0), v(s, k, 0.0));
        o.push(add(Cuboid(c, v(0.95 + 0.12 * (i % 2) as f64, 0.95, 0.42), 0.1, m), 0.06));
    }
    o
}

fn clothes(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let (mut o, edge) = coat(cfg, j, H + 3.4, -4.0, [4.7, 4.6], [20.0, 44.0]);
    o.extend(dressed(j, 1.0, 1.08, 0.98));
    o.extend(edge);
    for s in [-1.0, 1.0] {
        o.extend(boot(cfg, j, s, 0.7));
        let (e, w) = (j.elbow[s], j.wrist[s]);
        // wide cuff, lace under it
        o.push(add(Cone(e.lerp(w, 0.45), e.lerp(w, 0.85), 1.1, 1.45), 0.08));
        for i in 0..cfg.choose(8, 5) {
            let m = basis((w - e).unit(), UP);
            let (a, b) = (std::f64::consts::TAU * f64::from(i) / f64::from(cfg.choose(8, 5))).sin_cos();
            let q = e.lerp(w, 0.88) + (m.0[0] * a + m.0[1] * b) * 0.8;
            o.push(add(Cone(q, q + (w - e).unit() * 0.7 + (m.0[0] * a + m.0[1] * b) * 0.25, 0.45, cfg.pick(0.36, 0.48)), 0.1));
        }
        let c = Local(j.chest, j.rc, 1.0);
        for z in [0.4, -1.1, -2.6] {
            o.push(add(c.sphere([1.35 * s, -2.55 + 0.02 * z * z, z], cfg.pick(0.34, 0.46)), 0.05));
        }
    }
    o.extend(belt(cfg, j, 1.6, [3.1, 2.4]));
    o.extend(jabot(cfg, j));
    o
}

/// Cape down to the floor and along it, lined with ribs like a wing; the standing collar.
fn mantle(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let top = j.chest[2] + 2.9;
    let c = v(j.chest[0], j.chest[1] + 0.3, 0.0);
    let rows = [[2.8, top], [4.0, top - 2.5], [4.6, top - 8.0], [5.5, top - 14.0], [6.6, H + 2.4], [7.8, H + 1.15], [9.4, H + 0.95]];
    let mut o = vec![cape(cfg, c, &rows, [84.0, 66.0], 8.0)];
    let line: Vec<V3> = rows.iter().map(|q| v(q[0], 0.0, q[1])).collect();
    for a in linspace(-58.0, 58.0, 6) {
        // the ribs end in points on the floor
        let (s, k) = (180.0 + a).to_radians().sin_cos();
        let q: Vec<V3> = line[1..].iter().map(|p| c.with_z(p[2] + 0.1) + v((p[0] + 0.25) * s, -(p[0] + 0.25) * k, 0.0)).collect();
        o.push(add(curve(&q, &[0.4, 0.5, 0.55, 0.5, cfg.pick(0.35, 0.5)]), 0.2));
    }
    o.extend(vampires::collar(cfg, j, 5.4, 2.3));
    // clasp and chain
    let l = Local(j.chest, j.rc, 1.0);
    for s in [-1.0, 1.0] {
        o.push(add(l.sphere([2.5 * s, -1.7, 2.5], 0.72), 0.08));
    }
    o.push(add(l.tube(&[[-2.5, -1.9, 2.4], [-1.3, -2.7, 0.9], [0.0, -2.95, 0.4], [1.3, -2.7, 0.9], [2.5, -1.9, 2.4]], &[cfg.pick(0.34, 0.46)]), 0.06));
    o
}

/// Fangs behind closed lips, a crown of black thorns.
fn head(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.head, j.rh, j.hs);
    let mut o = vec![neck(j, [1.2, 1.05])];
    o.extend(vampires::head(cfg, &l, (0.0, -0.06), 0.0));
    let q = |a: f64, r: f64, z: f64| { let (s, c) = a.to_radians().sin_cos(); [1.03 * r * s, 0.4 - 1.08 * r * c, z] };
    let ring: Vec<[f64; 3]> = (0..=30).map(|i| q(12.0 * f64::from(i), 1.98, 1.25)).collect();
    o.push(add(l.tube(&ring, &[cfg.pick(0.38, 0.5)]), 0.06));
    let n = cfg.choose(9, 7);
    for i in 0..n {
        let a = 360.0 * f64::from(i) / f64::from(n);
        let h = if i == 0 { 2.9 } else { 1.7 + 0.6 * f64::from(i % 2) };
        o.push(add(l.tube(&[q(a, 1.98, 1.2), q(a, 2.2, 1.25 + 0.5 * h), q(a + 7.0, 2.1, 1.25 + h)], &[0.45, 0.4, cfg.pick(0.2, 0.42)]), 0.08));
    }
    o.push(add(l.ell(q(0.0, 2.15, 1.4), [0.42, 0.4, 0.55]), 0.05));
    o
}

/// The hole in the world: a dark sphere in a ring of light bent round it, and the arms that feel their way out.
fn void(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let (c, r) = VOID;
    let mut o = open_hand(cfg, j.hand[1.0], v(-0.1, -0.55, 0.45), v(0.0, 0.5, 1.0), 1.1, 0.35, 0.7, true);
    o.push(add(Sphere(c, r), 0.1));
    o.push(wisp(cfg, &[j.hand[1.0], j.hand[1.0] + v(0.1, -0.3, 1.0), c - UP * (0.7 * r)], [0.85, 0.8])); // it hangs on a thread of the lord's will
    let m = rot(24.0, 18.0, 0.0);
    o.push(add(Ring(c, m.0[2], 1.35 * r, cfg.pick(0.42, 0.52)), 0.1));
    for i in 0..3 {
        // spokes under the ring
        let (s, k) = (120.0 * f64::from(i) + 40.0).to_radians().sin_cos();
        o.push(add(Cone(c, c + (m.0[0] * s + m.0[1] * k) * (1.35 * r), 0.5, 0.45), 0.15));
    }
    for (d, e, n) in [(v(-0.8, -0.3, 0.6), 3.4, v(0.2, 0.0, 1.0)), (v(-0.2, 0.6, 0.9), 3.4, v(-1.0, 0.0, 0.2)), (v(0.5, -0.5, 0.8), 2.6, v(-0.6, 0.6, 0.5)), (v(-0.4, -0.9, -0.1), 2.9, v(-1.0, 0.0, 0.3)), (v(0.4, 0.8, -0.1), 2.8, v(0.0, 0.2, 1.0)), (v(-0.9, 0.5, -0.1), 3.0, v(0.0, 0.4, 1.0))] {
        let (d, n) = (d.unit(), n.perp(d.unit()).unit());
        let p = [c + d * (0.7 * r), c + d * (r + 0.4 * e) - n * 0.5, c + d * (r + 0.85 * e) + n * 0.5, c + d * (r + 0.8 * e) + n * 1.8, c + d * (r + 0.45 * e) + n * 1.9];
        o.push(add(curve(&p, &[1.0, 0.8, 0.62, 0.5, cfg.pick(0.36, 0.5)]), 0.2));
    }
    o
}

/// The arm out of the floor: suckers on the inside, its tip wound round the stem of the goblet.
fn servant(cfg: &Cfg) -> Vec<Op> {
    let p = [at(-7.0, -5.0, -0.2), at(-8.2, -4.6, 3.0), at(-7.0, -5.6, 6.2), at(-8.4, -4.4, 9.2), GLASS + v(0.2, -1.5, -0.2)];
    let mut line = p.to_vec();
    for a in [60.0, 150.0, 240.0, 330.0f64] {
        let (s, k) = a.to_radians().sin_cos();
        line.push(GLASS + v(1.05 * s, -1.05 * k, 0.05 + 0.0022 * a));
    }
    let mut o = vec![add(curve(&line, &[1.5, 1.35, 1.15, 0.95, 0.8, 0.68, 0.6, 0.55, cfg.pick(0.42, 0.52)]), 0.2)];
    let q = sculpt::spline(&p, 5);
    for i in (2..q.len() - 1).step_by(cfg.choose(2, 3)) {
        let t = i as f64 / q.len() as f64;
        let d = (q[i + 1] - q[i - 1]).unit();
        let out = v(0.75, 0.55, 0.0).perp(d).unit();
        let r = 1.45 - 0.62 * t;
        o.push(add(Ellipsoid(q[i] + out * r, v(1.0, 1.0, 0.7) * cfg.pick(0.52 - 0.12 * t, 0.56), basis(out, UP)), 0.06));
        if !cfg.fdm {
            o.push(sub(Sphere(q[i] + out * (r + 0.42), 0.24), 0.05));
        }
    }
    o.extend(goblet(cfg, &Local(GLASS - UP * 0.6, M3::ID, 1.0)));
    o
}

/// The hand that takes a life at a distance: beads of it already gather under the claws.
fn ray(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let w = j.wrist[-1.0];
    let f = v(0.1, -1.0, 0.1).unit();
    let mut o = talons(cfg, w, f, v(0.15, 0.0, -1.0), 1.1, 0.55, 1.6, false);
    let c = w + f * 2.0 - UP * 1.55;
    o.push(add(Sphere(c, 0.95), 0.1));
    for (a, b) in [(0.0, 0.9), (140.0, 0.7), (250.0, 0.8f64)] {
        let (s, k) = f64::to_radians(a).sin_cos();
        o.push(wisp(cfg, &[c, c + v(0.9 * s, 0.6 * k, -1.2 * b), c + v(0.4 * s, 1.1 * k, -2.6 * b), c + v(0.9 * s, 0.6 * k, -3.6 * b)], [0.62, 0.32]));
    }
    o.push(add(Cone(w + f * 0.9, c, 0.55, 0.6), 0.2));
    o
}

fn parts(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = crypt(cfg);
    o.extend(clothes(cfg, j));
    o.extend(mantle(cfg, j));
    o.extend(head(cfg, j));
    o.extend(void(cfg, j));
    o.extend(servant(cfg));
    o.extend(ray(cfg, j));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let j = joints();
    figure(sculpt::finish(cfg, DIAM, 0.1, 0.0, &parts(cfg, &j))?, &[("top", j.crown[2] - H)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limbs_reach() {
        let j = joints();
        for (a, b) in [(j.hand[-1.0], CLAW), (j.hand[1.0], PALM), (j.ankle[-1.0], FEET[0]), (j.ankle[1.0], FEET[1])] {
            assert!((a - b).len() < 0.05, "{a:?} {b:?}");
        }
    }

    #[test]
    fn one_piece() {
        crate::kits::gith::assert_whole(DIAM, |cfg| parts(cfg, &joints()));
    }
}

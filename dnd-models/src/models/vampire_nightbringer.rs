//! Vampire Nightbringer (#1083), Medium, 25 mm base: the lamplighter's worst evening. It rises out of its own shadow and pinches out the
//! street lamp between two claws. Where its cloak ends, the bats begin.
use crate::bases::stones;
use crate::geom::{rot, v, UP, V3};
use crate::kits::animal_lord::neck;
use crate::kits::cult::cape;
use crate::kits::folk::{at, curve, lock, tongue, Local, H};
use crate::kits::gith::coil;
use crate::kits::legends::floor;
use crate::kits::pose::{self, Joints, Pose, Sides};
use crate::kits::sculpt::{self, disc};
use crate::kits::vampires::{self, bat, pool, talons, wisp};
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
/// Foot of the street lamp and the height of its lantern's floor.
const LAMP: (V3, f64) = (at(7.6, -4.2, 0.0), 18.4);
const PINCH: V3 = at(6.3, -3.0, 26.6);
const CLAW: V3 = at(-8.0, -4.6, 20.0);
const SHADE: V3 = at(-0.6, 0.6, 0.5);

fn joints() -> Joints {
    Pose {
        pelvis: at(-0.8, 0.6, 16.6),
        pelvis_rot: v(6.0, 0.0, 6.0),
        chest_rot: v(8.0, 6.0, 4.0),
        head_rot: v(-4.0, 6.0, 16.0),
        ankle: Sides(at(-1.6, 1.8, 3.6), at(0.4, 1.8, 3.6)),
        hand: Sides(CLAW, PINCH),
        elbow_pole: Sides(v(-1.0, 0.5, -0.5), v(0.7, 0.8, 0.6)),
        ..Pose::default()
    }
    .solve()
}

/// From the hips down it is nothing but a twist of darkness.
fn body(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = pose::torso(j, -0.5, 0.98);
    let hip = j.pelvis + UP * 0.6;
    let line = [hip, at(-0.2, 0.9, 12.4), at(-1.7, 1.7, 8.4), at(-0.1, 1.3, 4.6), SHADE];
    o.push(add(curve(&line, &[2.75, 2.5, 1.95, 1.7, 2.7]), 0.6));
    for (i, a) in [0.0, 120.0, 240.0].into_iter().enumerate() {
        let c = coil(v(-0.9, 1.2, 0.0), [4.4 - 0.4 * i as f64, 2.3], [H + 0.6, H + 14.5 - i as f64], 0.95, a);
        o.push(add(curve(&c, &[0.85, 0.75, 0.62, cfg.pick(0.42, 0.52)]), 0.35));
    }
    let c = Local(j.chest, j.rc, 1.0);
    for s in [-1.0, 1.0] {
        o.extend(pose::arm(j, s, 0.92, true));
        // torn sleeve
        let (sh, e) = (j.sh[s], j.elbow[s]);
        o.push(add(Cone(sh, sh.lerp(e, 0.8), 1.5, 1.42), 0.3));
        let d = (e - sh).unit();
        let m = crate::geom::basis(d, UP);
        for k in 0..5 {
            let (a, b) = (72.0 * f64::from(k)).to_radians().sin_cos();
            let q = sh.lerp(e, 0.78) + (m.0[0] * a + m.0[1] * b) * 1.1;
            o.push(add(Cone(q, q + d * (1.4 + 0.5 * f64::from(k % 2)), 0.55, cfg.pick(0.25, 0.46)), 0.12));
        }
        // ribs under the thin skin of the coat
        for z in [0.7, -0.5, -1.7] {
            o.push(sub(c.tube(&[[0.5 * s, -2.6, z + 0.3], [1.7 * s, -2.3, z], [2.8 * s, -1.3, z + 0.3]], &[cfg.pick(0.18, 0.26)]), 0.12));
        }
    }
    o
}

fn head(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.head, j.rh, j.hs);
    let mut o = vec![neck(j, [1.15, 1.0])];
    o.extend(vampires::head(cfg, &l, (0.12, 0.06), 0.5));
    // long hair that the night wind takes
    for (i, (x, z, e)) in [(-1.2, 0.6, 4.6), (-0.6, 1.5, 5.6), (0.1, 1.0, 6.2), (0.7, 1.6, 5.2), (1.2, 0.5, 4.4), (0.0, -0.3, 5.0)].into_iter().enumerate() {
        let w = 0.5 * (1.7 * i as f64).sin();
        let q = [[x, 1.2, z], [1.1 * x - 0.4, 2.8, z + 0.5 + w], [1.3 * x - 1.0, 0.75 * e + 0.6, z - 0.2], [1.5 * x - 1.6, e + 0.6, z + 0.6 + w]];
        o.extend(lock(cfg, &l, &q, [1.0, 0.0, 0.3], 0.5, 3, (0.5, 0.28), 0.15));
    }
    o
}

/// The cloak from the shoulders; its hem comes apart into bats.
fn cloak(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let top = j.chest[2] + 2.8;
    let c = v(j.chest[0], j.chest[1] + 0.6, 0.0);
    let rows = [[2.6, top], [3.8, top - 2.4], [4.5, top - 6.5], [5.4, top - 11.0], [6.6, top - 15.0]];
    let mut o = vec![cape(cfg, c, &rows, [80.0, 72.0], 7.0)];
    let on = |a: f64, r: f64, z: f64| {
        let (s, k) = (180.0 + a).to_radians().sin_cos();
        c.with_z(z) + v(r * s, -r * k, 0.0)
    };
    // tatters
    let n = cfg.choose(11, 7);
    for i in 0..n {
        let a = -66.0 + 132.0 * f64::from(i) / f64::from(n - 1);
        let e = 2.6 + 1.6 * (2.3 * f64::from(i)).sin();
        let z = top - 14.6;
        o.push(add(curve(&[on(a, 6.3, z + 1.0), on(a + 3.0, 6.9, z - 0.5 * e), on(a - 2.0, 7.3, z - e)], &[0.95, 0.7, cfg.pick(0.3, 0.5)]), 0.2));
    }
    o.extend(vampires::collar(cfg, j, 4.2, 1.7));
    // (angle, distance, height, turn, size)
    for (a, r, z, turn, s) in [(58.0, 6.7, top - 12.4, 40.0, 0.72), (-52.0, 6.6, top - 10.0, -150.0, 0.8), (4.0, 7.4, top - 14.6, 160.0, 0.78)] {
        let p = on(a, r, z);
        o.extend(bat(cfg, &Local(p, rot(-24.0, 10.0, turn), s)));
        o.push(wisp(cfg, &[on(a - 6.0, r - 1.2, z + 2.4), on(a - 2.0, r - 0.3, z + 1.0), p], [0.9, 0.6]));
    }
    o
}

/// Street lamp of iron, its flame bent away from the claws; a last thread of smoke.
fn lamp(cfg: &Cfg) -> Vec<Op> {
    let (f, z) = LAMP;
    let r = cfg.pick(0.55, 0.62);
    let p = |x: f64, y: f64, h: f64| f + v(x, y, h);
    let mut o = vec![
        add(disc(p(0.0, 0.0, -0.3), p(0.0, 0.0, 1.5), 1.6, 1.2, 0.2), 0.08),
        add(disc(p(0.0, 0.0, 1.2), p(0.0, 0.0, 3.4), 0.95, 0.7, 0.15), 0.1),
        add(Cone(p(0.0, 0.0, 1.0), p(0.0, 0.0, z), r, r), 0.05),
        add(disc(p(0.0, 0.0, z - 0.8), p(0.0, 0.0, z + 0.1), 0.6, 1.5, 0.1), 0.06),
        add(disc(p(0.0, 0.0, z), p(0.0, 0.0, z + 0.6), 1.6, 1.6, 0.1), 0.04),
    ];
    for h in [3.6, 9.5, z - 1.4] {
        o.push(add(Ring(p(0.0, 0.0, h), UP, r + 0.15, cfg.pick(0.34, 0.46)), 0.06));
    }
    o.push(add(Cone(p(-1.7, 0.0, z - 2.6), p(1.7, 0.0, z - 2.6), 0.45, 0.45), 0.06)); // for the ladder
    let (rp, h) = (cfg.pick(0.34, 0.5), 3.7);
    for i in 0..4 {
        let (s, c) = (90.0 * f64::from(i) + 45.0).to_radians().sin_cos();
        o.push(add(Cone(p(1.35 * s, 1.35 * c, z + 0.3), p(1.6 * s, 1.6 * c, z + h), rp, rp), 0.05));
        o.push(add(Cone(p(1.6 * s, 1.6 * c, z + h), p(0.35 * s, 0.35 * c, z + h + 1.3), rp, rp), 0.05));
    }
    o.push(add(Ring(p(0.0, 0.0, z + h), UP, 1.6, rp), 0.05));
    o.push(add(tongue_base(p(0.0, 0.0, z + 0.4)), 0.1));
    o.push(tongue(cfg, p(0.0, 0.0, z + 0.9), v(0.75, -0.5, 0.0), 2.5, 0.62));
    // smoke that goes up past the claws
    o.push(wisp(cfg, &[p(0.0, 0.0, z + h + 1.0), p(0.6, -0.4, z + h + 3.0), p(-0.2, -0.7, z + h + 5.0), p(0.5, -0.4, z + h + 7.0)], [0.6, 0.36]));
    o
}

/// Burner under the flame.
fn tongue_base(p: V3) -> Ellipsoid {
    Ellipsoid(p, v(0.75, 0.75, 0.7), crate::geom::M3::ID)
}

fn parts(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let s = stones(2.7, 1084, 0.42, 0.45);
    let mut o = vec![floor(DIAM, move |x, y| 0.15 + s(x, y))];
    o.extend(pool(cfg, SHADE, 4.6, &[(-30.0, 9.6), (20.0, 9.8), (-85.0, 9.4), (-140.0, 10.0), (165.0, 9.6), (100.0, 9.8)]));
    o.extend(body(cfg, j));
    o.extend(head(cfg, j));
    o.extend(cloak(cfg, j));
    o.extend(lamp(cfg));
    o.extend(talons(cfg, j.wrist[-1.0], v(-0.25, -1.0, 0.25), v(0.4, -0.1, -1.0), 1.15, 0.7, 1.9, false));
    // the other hand reaches down over the lamp
    o.extend(talons(cfg, j.wrist[1.0], v(0.35, -0.35, -0.85), v(0.75, -0.6, -0.2), 1.1, 0.35, 1.8, true));
    o.push(add(Sphere(j.wrist[1.0], 0.72), 0.2));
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
        for (a, b) in [(j.hand[-1.0], CLAW), (j.hand[1.0], PINCH)] {
            assert!((a - b).len() < 0.05, "{a:?} {b:?}");
        }
    }

    #[test]
    fn one_piece() {
        crate::kits::gith::assert_whole(DIAM, |cfg| parts(cfg, &joints()));
    }
}
